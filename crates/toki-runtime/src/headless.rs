//! Synchronous host for the same Inspect Play session used by the windowed runtime.
use super::{app_playtest::Playtest, App, AppBuilder, RuntimeLaunchOptions};
use std::path::Path;
use toki_core::{
    game::RuleSystem,
    playtest::{Button, Launch, Report, Session},
};

pub struct Run {
    app: App,
    _sandbox: tempfile::TempDir,
}

impl Run {
    pub fn new(root: &Path, launch: Launch, history: usize) -> anyhow::Result<Self> {
        let dir = tempfile::tempdir()?;
        let play = Playtest::new(dir.path(), launch, true);
        let mut options = RuntimeLaunchOptions {
            project_path: Some(root.into()),
            playtest: Some(dir.path().into()),
            hide_stats: true,
            ..Default::default()
        };
        options.apply_project_settings(root)?;
        play.select_scene(&mut options);
        let startup = AppBuilder::startup_parts(App::strict_project(&mut options, root)?);
        let mut app = AppBuilder::new(options).assemble(startup, Some(play), true)?;
        let session = &app.playtest.as_ref().unwrap().session;
        anyhow::ensure!(!session.finished(), "{}", session.message());
        if history == 0 {
            RuleSystem::stop_trace(&mut app.game_system.game_state);
        } else {
            RuleSystem::start_trace(&mut app.game_system.game_state, history);
        }
        Ok(Self { app, _sandbox: dir })
    }
    pub fn enable_capture(&mut self) -> anyhow::Result<toki_render::Capture> {
        let app = &mut self.app;
        let capture = app
            .rendering
            .initialize_offscreen(app.asset_load_plan.sprite_texture_path.as_deref())?;
        if let Some(name) = app.game_system.active_scene_name().map(str::to_owned) {
            app.reload_runtime_render_textures(&name);
        }
        app.sync_runtime_viewport_to_window(app.current_world_bounds());
        app.refresh_tilemap_vertices_for_current_camera();
        Ok(capture)
    }
    pub fn last_timings(&self) -> (std::time::Duration, std::time::Duration) {
        let session = self.app.playtest.as_ref().unwrap();
        (session.update_time, session.prepare_time)
    }
    pub fn menu(&self) -> Option<toki_core::menu::MenuView> {
        let inventory = self.app.game_system.game_state.player_inventory_entries();
        self.app.menu_system.current_view(&inventory)
    }
    pub fn lighting(&self) -> toki_core::lighting::LightingPreferences {
        self.app.launch_options.effective_lighting()
    }
    pub fn entity(&self, id: u32) -> Option<(bool, [i32; 2], Option<i32>)> {
        let entities = self.app.game_system.game_state.world().entity_manager();
        let entity = entities.get_entity(id)?;
        Some((
            entity.active,
            entity.position.to_array(),
            entities.combat(id).and_then(|c| c.current_stat("health")),
        ))
    }
    pub fn camera(&self) -> [i32; 2] {
        self.app.camera_system.position().to_array()
    }
    pub fn draw(
        &mut self,
        daylight: Option<toki_core::environment::DayPart>,
    ) -> anyhow::Result<()> {
        use toki_core::{
            environment::{daylight_at, Daylight},
            lighting::VisualState,
        };
        let app = &mut self.app;
        anyhow::ensure!(app.rendering.has_gpu(), "Capture not enabled");
        if app.playtest.as_ref().unwrap().session.index() == 0 {
            app.render_frame_if_ready(true, 0.);
        }
        if let Some(time) = daylight {
            let settings = &app.launch_options.lighting;
            let prefs = &app.launch_options.effective_lighting();
            let frame = app.game_system.game_state.lighting_frame_for_world(
                settings,
                prefs,
                app.current_world_bounds(),
            );
            let mut frame = frame
                .or_else(|| {
                    VisualState::from_environment(
                        Some(Daylight {
                            time,
                            fade_ticks: 0,
                        }),
                        None,
                    )
                    .frame(settings, prefs, None, |_| None)
                })
                .ok_or_else(|| anyhow::anyhow!("Lighting is disabled"))?;
            frame.ambient = daylight_at(time.minute());
            app.rendering.set_lighting(Some(frame));
        }
        Ok(app.rendering.draw()?)
    }
    pub fn step(&mut self, events: &[(Button, bool)]) {
        self.app
            .playtest
            .as_mut()
            .unwrap()
            .queued
            .extend_from_slice(events);
        self.app.tick();
    }
    pub fn session(&self) -> &Session {
        &self.app.playtest.as_ref().unwrap().session
    }
    pub fn checkpoint(&mut self) {
        self.app.playtest.as_mut().unwrap().session.checkpoint()
    }
    pub fn extend_verified(&mut self, revision: String) -> bool {
        self.app
            .playtest
            .as_mut()
            .unwrap()
            .session
            .extend_verified(revision)
    }
    pub fn ticks(&self) -> u64 {
        self.app.playtest.as_ref().unwrap().ticks
    }
    pub fn visual_tick(&self) -> u32 {
        self.app.game_system.game_state.visual_tick()
    }
    pub fn visit(&self) -> u64 {
        self.app.game_system.game_state.scene_visit()
    }
    pub fn waiting(&self) -> bool {
        self.app.should_gate_gameplay_for_menu()
    }
    pub fn dialog(&self) -> Option<toki_core::menu::MenuDialogView> {
        self.app.dialog_system.current_view()
    }
    pub fn latest_trace(&self) -> Option<&toki_core::game::trace::Tick> {
        RuleSystem::trace(&self.app.game_system.game_state)?.back()
    }
    pub fn report(&self) -> Report {
        self.app
            .playtest
            .as_ref()
            .unwrap()
            .observation(&self.app.game_system.game_state, true)
    }
}
