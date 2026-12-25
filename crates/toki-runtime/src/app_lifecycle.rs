use std::time::Instant;

use directories::ProjectDirs;
use toki_core::game::SceneSystem;
use toki_core::menu::MenuInput;
use toki_core::serialization::{load_save_data_from_slot, save_game_to_slot, save_slot_file_path};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
use winit::window::WindowId;

use super::{App, PersistenceCoordinator, RuntimeLaunchOptions};

impl App {
    fn event_matches_key(event: &KeyEvent, physical: KeyCode, logical: NamedKey) -> bool {
        matches!(event.physical_key, PhysicalKey::Code(keycode) if keycode == physical)
            || matches!(&event.logical_key, Key::Named(named) if *named == logical)
            || matches!(event.key_without_modifiers(), Key::Named(named) if named == logical)
    }

    pub(super) fn resolve_save_root_from_base(
        base: Option<&std::path::Path>,
        cwd: Option<&std::path::Path>,
        project_path: Option<&std::path::Path>,
    ) -> std::path::PathBuf {
        let project_name = project_path
            .and_then(std::path::Path::file_name)
            .and_then(|name| name.to_str())
            .unwrap_or("default");

        base.map(std::path::Path::to_path_buf)
            .or_else(|| cwd.map(std::path::Path::to_path_buf))
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join("toki")
            .join(project_name)
            .join("saves")
    }

    pub(super) fn resolve_save_root(&self) -> std::path::PathBuf {
        Self::resolve_save_root_for_launch_options(&self.launch_options)
    }

    pub(super) fn resolve_save_root_for_launch_options(
        launch_options: &super::RuntimeLaunchOptions,
    ) -> std::path::PathBuf {
        if let Some(dir) = &launch_options.playtest {
            return dir.join("saves");
        }
        let data_dir =
            ProjectDirs::from("", "", "toki").map(|dirs| dirs.data_local_dir().to_path_buf());
        Self::resolve_save_root_from_base(
            data_dir.as_deref(),
            std::env::current_dir().ok().as_deref(),
            launch_options.project_path.as_deref(),
        )
    }

    pub(super) fn save_to_slot(&mut self, slot: u8) -> anyhow::Result<std::path::PathBuf> {
        anyhow::ensure!(
            !self.game_system.game_state.is_presenting(),
            "Wait until the presentation finishes before saving"
        );
        let active_scene_name = self.game_system.active_scene_name().map(str::to_string);
        self.persistence.save_to_slot(
            &mut self.game_system.game_state,
            &self.launch_options,
            active_scene_name.as_deref(),
            slot,
        )
    }

    pub(super) fn load_from_slot(&mut self, slot: u8) -> anyhow::Result<()> {
        let active_scene_name = self.persistence.load_from_slot(
            &mut self.game_system.game_state,
            &self.launch_options,
            slot,
        )?;
        self.refresh_runtime_after_scene_restore();
        tracing::info!("Loaded slot {} (scene='{}')", slot, active_scene_name);
        Ok(())
    }

    fn handle_keyboard_input_event(&mut self, event: winit::event::KeyEvent) {
        let pressed = event.state == ElementState::Pressed;
        if pressed
            && !event.repeat
            && !self.is_dialog_open()
            && Self::event_matches_key(&event, KeyCode::F2, NamedKey::F2)
            && (self.launch_options.lighting.enabled || self.atmosphere_available())
        {
            if !self.is_menu_open() {
                self.open_pause_menu();
            }
            self.menu_coordinator.runtime_overlay = Some(super::RuntimeMenuOverlay::graphics());
            return;
        }
        if pressed && Self::event_matches_key(&event, KeyCode::F3, NamedKey::F3) {
            self.performance.toggle_hud_display();
            return;
        }
        if pressed && Self::event_matches_key(&event, KeyCode::F7, NamedKey::F7) {
            self.performance.toggle_console_display();
            return;
        }
        let key = if Self::event_matches_key(&event, KeyCode::F5, NamedKey::F5) {
            KeyCode::F5
        } else if Self::event_matches_key(&event, KeyCode::F6, NamedKey::F6) {
            KeyCode::F6
        } else if let PhysicalKey::Code(code) = event.physical_key {
            code
        } else {
            return;
        };
        let presenting = self.game_system.game_state.is_presenting();
        if self
            .presentation_keys
            .ignore(key, pressed, event.repeat, presenting)
            || (presenting && self.render_coordinator.splash_active && pressed)
        {
            return;
        }
        if event.repeat
            && !self.is_menu_open()
            && !self.is_dialog_open()
            && crate::systems::game_manager::action_keys(self.launch_options.controls)
                .any(|(_, code)| code == key)
        {
            return;
        }
        if self.playtest.is_some() && self.intercept_playtest_key(key, pressed, event.repeat) {
            return;
        }
        self.dispatch_runtime_key(key, pressed);
    }

    pub(super) fn dispatch_runtime_key(&mut self, key: KeyCode, pressed: bool) {
        let menu = self.is_dialog_open() || self.is_menu_open();
        if !pressed {
            if !menu || self.game_system.game_state.is_presenting() {
                self.game_system.handle_keyboard_input(key, false);
            }
            return;
        }
        match key {
            KeyCode::F5 => {
                if let Err(e) = self.save_to_slot(1) {
                    tracing::error!("Failed to save game: {}", e);
                }
            }
            KeyCode::F6 => {
                if let Err(e) = self.load_from_slot(1) {
                    tracing::error!("Failed to load game: {}", e);
                }
            }
            KeyCode::Escape if menu => self.handle_menu_input(MenuInput::Back),
            KeyCode::Escape => self.open_pause_menu(),
            KeyCode::ArrowUp | KeyCode::KeyW if menu => self.handle_menu_input(MenuInput::Up),
            KeyCode::ArrowDown | KeyCode::KeyS if menu => self.handle_menu_input(MenuInput::Down),
            KeyCode::ArrowLeft | KeyCode::KeyA if menu => self.handle_menu_input(MenuInput::Left),
            KeyCode::ArrowRight | KeyCode::KeyD if menu => self.handle_menu_input(MenuInput::Right),
            KeyCode::Enter | KeyCode::Space if menu => self.handle_menu_input(MenuInput::Confirm),
            _ if menu => (),
            _ if self.game_system.game_state.is_presenting() => {
                self.game_system.handle_keyboard_input(key, true);
            }
            KeyCode::Tab if self.focus_next_authored_ui_widget() => (),
            KeyCode::Enter | KeyCode::Space if self.activate_focused_authored_ui_widget() => (),
            _ => self.game_system.handle_keyboard_input(key, true),
        }
    }

    fn handle_resize_event(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        self.rendering.resize(new_size);
        let world_bounds = self.current_world_bounds();
        self.sync_runtime_viewport_to_window(world_bounds);
        self.platform.request_redraw();
    }

    fn handle_redraw_request_event(&mut self) {
        let frame_start = Instant::now();
        self.performance.record_frame_interval(frame_start);
        self.platform.pre_present_notify();

        if self.rendering.has_gpu() {
            if self.render_coordinator.splash_active {
                let started_at = self
                    .render_coordinator
                    .splash_started_at
                    .unwrap_or_else(|| {
                        let now = Instant::now();
                        self.render_coordinator.splash_started_at = Some(now);
                        now
                    });

                let elapsed = started_at.elapsed();
                if self.tick_coordinator.paused()
                    || elapsed < self.render_coordinator.splash_config.duration
                {
                    self.render_startup_splash(elapsed);
                    return;
                }

                self.render_coordinator.splash_active = false;
                self.rendering.set_tilemap_render_enabled(true);
                self.restore_runtime_sprite_texture_after_splash();
                let world_bounds = self.current_world_bounds();
                self.sync_runtime_viewport_to_window(world_bounds);
                self.refresh_tilemap_vertices_for_current_camera();
                self.tick();
                self.tick_coordinator.reset_clocks();
                self.platform.request_redraw();
            }

            let world_bounds = self.current_world_bounds();
            self.sync_runtime_viewport_to_window(world_bounds);
            let left = self.camera_system.position().x;
            let top = self.camera_system.position().y;
            let right = left + self.camera_system.viewport_size().x as i32;
            let bottom = top + self.camera_system.viewport_size().y as i32;

            tracing::trace!(
                "Camera Viewport in world space: left={}, right={}, top={}, bottom={}",
                left,
                right,
                top,
                bottom
            );
            tracing::trace!("Camera position: {:?}", self.camera_system.position());
            tracing::trace!("Window size: {:?}", self.platform.inner_size());
            tracing::trace!(
                "Camera projection: {:?}",
                self.camera_system.projection_matrix()
            );
            tracing::trace!("Window Scale Factor: {:?}", self.platform.scale_factor());

            let cpu_work_time = frame_start.elapsed();
            let draw_start = Instant::now();
            if let Err(error) = self.rendering.draw() {
                tracing::error!("Failed to render frame: {error}");
            }
            let draw_time = draw_start.elapsed();
            let total_frame_time = frame_start.elapsed();
            self.performance.record_performance_breakdown(
                cpu_work_time,
                draw_time,
                total_frame_time,
            );
        }
    }
}

impl PersistenceCoordinator {
    fn resolve_save_root(&self, launch_options: &RuntimeLaunchOptions) -> std::path::PathBuf {
        App::resolve_save_root_for_launch_options(launch_options)
    }

    // Both slot operations write the live room into the scene manager. In a
    // project with reset-on-entry rooms, keep that snapshot for the current
    // visit only. The next transition must still start from the original room.
    fn with_slot_snapshot<T>(
        state: &mut toki_core::GameState,
        scene_name: Option<&str>,
        scene_persistence: bool,
        operation: impl FnOnce(&mut toki_core::GameState) -> T,
    ) -> T {
        let template = scene_name
            .filter(|_| !scene_persistence)
            .and_then(|name| state.scene().scene_manager().get_scene(name))
            .cloned();
        let result = operation(state);
        if let Some(mut scene) = template {
            if let Some(snapshot) = state.scene().scene_manager().get_scene(&scene.name) {
                scene.camera_position = snapshot.camera_position;
                scene.camera_scale = snapshot.camera_scale;
            }
            SceneSystem::add_scene(state, scene);
        }
        result
    }

    fn save_to_slot(
        &self,
        game_state: &mut toki_core::GameState,
        launch_options: &RuntimeLaunchOptions,
        active_scene_name: Option<&str>,
        slot: u8,
    ) -> anyhow::Result<std::path::PathBuf> {
        let save_root = self.resolve_save_root(launch_options);
        let path = Self::with_slot_snapshot(
            game_state,
            active_scene_name,
            launch_options.scene_persistence,
            |state| save_game_to_slot(state, &save_root, slot),
        )?;
        tracing::info!(
            "Saved slot {} to '{}' (scene='{}')",
            slot,
            path.display(),
            active_scene_name.unwrap_or("<none>")
        );
        Ok(path)
    }

    fn load_from_slot(
        &self,
        game_state: &mut toki_core::GameState,
        launch_options: &RuntimeLaunchOptions,
        slot: u8,
    ) -> anyhow::Result<String> {
        let save_root = self.resolve_save_root(launch_options);
        let save_path = save_slot_file_path(&save_root, slot)?;
        let save_data = load_save_data_from_slot(&save_root, slot)?;
        let active_scene_name = save_data.active_scene_name.clone();
        Self::with_slot_snapshot(
            game_state,
            Some(active_scene_name.as_str()),
            launch_options.scene_persistence,
            |state| SceneSystem::restore_from_save_data(state, &save_data),
        )?;
        tracing::info!(
            "Loaded slot {} from '{}' (scene='{}')",
            slot,
            save_path.display(),
            active_scene_name
        );
        Ok(active_scene_name.to_string())
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let content_root = self.content_root_path().map(std::path::Path::to_path_buf);

        let scale = u32::from(self.launch_options.window_scale.unwrap_or(1));
        let display = &self.launch_options.display;
        self.platform.initialize_window(
            event_loop,
            display.resolution_width.saturating_mul(scale),
            display.resolution_height.saturating_mul(scale),
        );

        if let Some(window) = self.platform.window_for_gpu() {
            if let Err(error) = self.rendering.initialize_gpu_with_textures(
                window.clone(),
                self.launch_options.display.vsync,
                None,
                self.asset_load_plan.sprite_texture_path.clone(),
            ) {
                if let Some(content_root) = content_root.as_deref() {
                    tracing::error!(
                        "Failed to initialize GPU with runtime asset plan from '{}': {}",
                        content_root.display(),
                        error
                    );
                } else {
                    tracing::error!("Failed to initialize GPU with runtime asset plan: {error}");
                }
                if let Err(fallback_error) = self
                    .rendering
                    .initialize_gpu(window, self.launch_options.display.vsync)
                {
                    tracing::error!(
                        "Failed to initialize GPU with default textures: {fallback_error}"
                    );
                }
            } else {
                self.render_coordinator.post_splash_sprite_texture_path =
                    self.asset_load_plan.sprite_texture_path.clone();
            }
        }

        if self.rendering.has_gpu() {
            if let Some(scene_name) = self.game_system.active_scene_name().map(str::to_string) {
                self.reload_runtime_render_textures(&scene_name);
            } else if let Some(content_root) = content_root.as_deref() {
                if let Err(error) = self.rendering.load_project_textures(content_root) {
                    tracing::warn!(
                        "Failed to load project textures from '{}': {}",
                        content_root.display(),
                        error
                    );
                }
            }
        }

        self.render_coordinator.post_splash_sprite_texture_path = self
            .render_coordinator
            .post_splash_sprite_texture_path
            .clone()
            .or_else(|| {
                Self::resolve_post_splash_sprite_texture_path(
                    &self.launch_options,
                    content_root.as_deref(),
                )
            });
        self.initialize_splash_resources();

        if let Some(size) = self.platform.inner_size() {
            self.rendering.update_window_size(size);
        }

        let view = self.camera_system.view_matrix();
        self.rendering.update_projection(view);
        self.rendering
            .set_post_process_settings(self.resolved_post_process_settings());

        self.platform.request_redraw();
        self.refresh_tilemap_vertices_for_current_camera();

        self.audio_system.list_available_sounds();
        if let Some(track_id) = SceneSystem::active_scene(&self.game_system.game_state)
            .and_then(|scene| scene.background_music_track_id.as_deref())
        {
            if let Err(error) = self.scene_transition.ensure_scene_music(
                &mut self.audio_system,
                Some(track_id),
                self.launch_options.audio_mix.music_percent,
            ) {
                tracing::warn!(
                    "Failed to ensure startup scene background music '{}': {}",
                    track_id,
                    error
                );
            }
        }
        if self.launch_options.scene_name.is_none()
            && SceneSystem::active_scene(&self.game_system.game_state)
                .and_then(|scene| scene.background_music_track_id.as_deref())
                .is_none()
        {
            if let Err(e) = self.audio_system.play_background_music("lavandia", -10.0) {
                tracing::warn!("Failed to start background music: {}", e);
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.playtest.as_ref().is_some_and(|p| p.exit) || self.menu_coordinator.exit_requested {
            event_loop.exit();
            return;
        }
        if self.tick_coordinator.paused() {
            return;
        }
        if self.render_coordinator.splash_active && self.rendering.has_gpu() {
            self.platform.request_redraw();
            return;
        }

        match self.launch_options.display.timing_mode {
            toki_core::TimingMode::Fixed => {
                for _ in 0..self.tick_coordinator.fixed_steps(Instant::now()) {
                    let tick_start = Instant::now();
                    self.tick();
                    let tick_time = tick_start.elapsed();
                    self.performance.record_tick_time(tick_time);
                }
            }
            toki_core::TimingMode::Delta => {
                let now = Instant::now();
                let delta_ms = self.tick_coordinator.next_delta_ms(now);

                let tick_start = Instant::now();
                self.tick_with_delta(delta_ms);
                let tick_time = tick_start.elapsed();
                self.performance.record_tick_time(tick_time);
            }
        }

        // Visual frame rate limiting (separate from game tick rate)
        let now = Instant::now();
        let wait_duration = self.frame_limiter.next_frame(now);
        if !wait_duration.is_zero() {
            std::thread::sleep(wait_duration);
        }

        self.platform.request_redraw();
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(play) = &self.playtest {
            play.report(&self.game_system.game_state, true);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        tracing::trace!("{event:?}");

        if self
            .tick_coordinator
            .update_window_activity(&event, self.playtest.is_some())
        {
            if self.tick_coordinator.paused() {
                self.game_system.clear_runtime_inputs();
                self.game_system.game_state.hold_presentation_skip(false);
                self.menu_coordinator.left_mouse_down = false;
                self.clear_menu_pointer_drag();
            } else {
                self.platform.request_redraw();
            }
            return;
        }
        if self.tick_coordinator.paused()
            && matches!(
                event,
                WindowEvent::KeyboardInput { .. }
                    | WindowEvent::MouseInput { .. }
                    | WindowEvent::CursorMoved { .. }
            )
        {
            return;
        }

        if matches!(
            event,
            WindowEvent::MouseInput { .. } | WindowEvent::CursorMoved { .. }
        ) && self
            .playtest
            .as_ref()
            .is_some_and(|p| p.session.replaying() || p.session.finished())
        {
            return;
        }
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                self.handle_keyboard_input_event(event);
                if self.menu_coordinator.exit_requested {
                    tracing::info!("Menu requested runtime exit; stopping");
                    event_loop.exit();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.menu_coordinator.cursor_position =
                    Some(glam::Vec2::new(position.x as f32, position.y as f32));
                if self.menu_coordinator.left_mouse_down {
                    self.handle_menu_pointer_drag(glam::Vec2::new(
                        position.x as f32,
                        position.y as f32,
                    ));
                }
                self.handle_menu_pointer_hover(glam::Vec2::new(
                    position.x as f32,
                    position.y as f32,
                ));
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                self.menu_coordinator.left_mouse_down = true;
                if let Some(cursor_position) = self.menu_coordinator.cursor_position {
                    self.handle_menu_pointer_click(cursor_position);
                    if self.menu_coordinator.exit_requested {
                        tracing::info!("Menu requested runtime exit; stopping");
                        event_loop.exit();
                    }
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                self.menu_coordinator.left_mouse_down = false;
                self.clear_menu_pointer_drag();
            }
            WindowEvent::CloseRequested => {
                tracing::info!("Close was requested; stopping");
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                self.handle_resize_event(new_size);
            }
            WindowEvent::RedrawRequested => {
                self.handle_redraw_request_event();
            }
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{App, PersistenceCoordinator, SceneSystem};
    use std::path::Path;
    use toki_core::{load_save_data_from_slot, save_game_to_slot, GameState, Scene};

    #[test]
    fn slot_restores_a_visit_without_overriding_the_project_reentry_setting() {
        for persist in [false, true] {
            let mut state = GameState::new_empty();
            SceneSystem::add_scene(&mut state, Scene::new("road".into()));
            SceneSystem::add_scene(&mut state, Scene::new("town".into()));
            SceneSystem::load(&mut state, "road").unwrap();
            let npc = SceneSystem::spawn_player_like_npc(&mut state, glam::IVec2::ZERO);
            SceneSystem::sync_entities_to_active_scene(&mut state);
            state.world_mut().entity_manager_mut().despawn_entity(npc);

            let root = tempfile::tempdir().unwrap();
            PersistenceCoordinator::with_slot_snapshot(&mut state, Some("road"), persist, |s| {
                save_game_to_slot(s, root.path(), 1)
            })
            .unwrap();
            let room = SceneSystem::active_scene(&state).unwrap();
            assert_eq!(room.get_entity(npc).is_some(), !persist);

            SceneSystem::load(&mut state, "town").unwrap();
            let save = load_save_data_from_slot(root.path(), 1).unwrap();
            PersistenceCoordinator::with_slot_snapshot(&mut state, Some("road"), persist, |s| {
                SceneSystem::restore_from_save_data(s, &save)
            })
            .unwrap();
            assert!(state.world().entity_manager().get_entity(npc).is_none());
            SceneSystem::load(&mut state, "town").unwrap();
            SceneSystem::load(&mut state, "road").unwrap();
            assert_eq!(
                state.world().entity_manager().get_entity(npc).is_some(),
                !persist
            );
        }
    }

    #[test]
    fn resolve_save_root_from_base_uses_project_name_when_available() {
        let root = App::resolve_save_root_from_base(
            Some(Path::new("/data")),
            None,
            Some(Path::new("/projects/Demo")),
        );

        assert_eq!(
            root,
            Path::new("/data").join("toki").join("Demo").join("saves")
        );
    }

    #[test]
    fn resolve_save_root_from_base_falls_back_to_current_dir_and_default_project() {
        let root = App::resolve_save_root_from_base(None, Some(Path::new("/cwd")), None);

        assert_eq!(
            root,
            Path::new("/cwd").join("toki").join("default").join("saves")
        );
    }
}
