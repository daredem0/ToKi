use toki_core::game::RuleSystem;
use toki_core::menu::{
    build_dialog_layout, build_menu_layout, compose_dialog_output, compose_menu_output,
    dialog_entry_index_from_widget_id, menu_entry_index_from_widget_id, resolve_dialog_appearance,
    resolve_menu_appearance, DialogThemeOverride, MenuAppearance, MenuInput, MenuThemeOverride,
};
use toki_core::playtest::Button;
use toki_core::ui::UiCommand;
use toki_core::ui_layout::UiBindingContext;
use toki_core::DialogStartRequest;

use super::App;

const EMPTY_TRIGGER_CONTEXT: toki_core::rules::TriggerContext = toki_core::rules::TriggerContext {
    trigger_self: None,
    trigger_other: None,
};

impl App {
    fn authored_ui_binding_context<'a>(
        &'a self,
        binding_overrides: &'a std::collections::HashMap<String, toki_core::FlagValue>,
    ) -> UiBindingContext<'a, 'static, 'a> {
        UiBindingContext {
            value_paths: toki_core::value_path::ValuePathContext {
                entity_manager: self.game_system.game_state.world().entity_manager(),
                game_flags: self.game_system.game_state.game_flags(),
                player_id: self.game_system.game_state.world().player_id(),
                trigger_context: &EMPTY_TRIGGER_CONTEXT,
            },
            binding_overrides,
            declared_flags: &self.launch_options.flags.declarations,
        }
    }

    pub(super) fn render_authored_ui(&mut self) {
        let viewport = self.authored_ui_viewport();
        if let Some(frame) = self.game_system.game_state.presentation_frame() {
            if !self.is_menu_open() && !self.is_dialog_open() {
                let hint = super::app_presentation::skip_hint(viewport, frame);
                self.rendering.render_logical_viewport_ui_composition(&hint);
            }
            return;
        }
        let surfaces = self.ui_controller.render_visible_surfaces(
            &self.launch_options.ui.theme,
            viewport,
            self.authored_ui_binding_context(&std::collections::HashMap::new()),
        );
        let mut warnings = std::collections::BTreeSet::new();
        for mut surface in surfaces {
            for warning in self
                .ui_icons
                .materialize_linear(&mut surface.output.composition)
            {
                warnings.insert(format!("Layout {}: {warning}", surface.layout_id));
            }
            self.rendering
                .render_logical_viewport_ui_composition(&surface.output.composition);
        }
        for warning in warnings.difference(&self.ui_icon_warnings) {
            tracing::warn!("{warning}");
        }
        self.ui_icon_warnings = warnings;
    }

    pub(super) fn handle_authored_ui_pointer_click(&mut self, position: glam::Vec2) -> bool {
        if self.game_system.game_state.is_presenting() {
            return false;
        }
        let viewport = self.authored_ui_viewport();
        let Some(position) = self.authored_ui_position(position) else {
            return false;
        };
        let theme = self.launch_options.ui.theme.clone();
        let declared_flags = self.launch_options.flags.declarations.clone();
        let empty_overrides = std::collections::HashMap::new();
        let game_state = &self.game_system.game_state;
        let handled = self.ui_controller.handle_pointer_click(
            &theme,
            viewport,
            position,
            UiBindingContext {
                value_paths: toki_core::value_path::ValuePathContext {
                    entity_manager: game_state.world().entity_manager(),
                    game_flags: game_state.game_flags(),
                    player_id: game_state.world().player_id(),
                    trigger_context: &EMPTY_TRIGGER_CONTEXT,
                },
                binding_overrides: &empty_overrides,
                declared_flags: &declared_flags,
            },
        );
        self.menu_coordinator
            .pending_ui_events
            .extend(self.ui_controller.take_emitted_events());
        handled
    }

    pub(super) fn focus_next_authored_ui_widget(&mut self) -> bool {
        let theme = self.launch_options.ui.theme.clone();
        let declared_flags = self.launch_options.flags.declarations.clone();
        let empty_overrides = std::collections::HashMap::new();
        let game_state = &self.game_system.game_state;
        let handled = self.ui_controller.focus_next(
            &theme,
            self.authored_ui_viewport(),
            UiBindingContext {
                value_paths: toki_core::value_path::ValuePathContext {
                    entity_manager: game_state.world().entity_manager(),
                    game_flags: game_state.game_flags(),
                    player_id: game_state.world().player_id(),
                    trigger_context: &EMPTY_TRIGGER_CONTEXT,
                },
                binding_overrides: &empty_overrides,
                declared_flags: &declared_flags,
            },
        );
        self.menu_coordinator
            .pending_ui_events
            .extend(self.ui_controller.take_emitted_events());
        handled
    }

    pub(super) fn activate_focused_authored_ui_widget(&mut self) -> bool {
        let theme = self.launch_options.ui.theme.clone();
        let declared_flags = self.launch_options.flags.declarations.clone();
        let empty_overrides = std::collections::HashMap::new();
        let game_state = &self.game_system.game_state;
        let handled = self.ui_controller.activate_focused(
            &theme,
            self.authored_ui_viewport(),
            UiBindingContext {
                value_paths: toki_core::value_path::ValuePathContext {
                    entity_manager: game_state.world().entity_manager(),
                    game_flags: game_state.game_flags(),
                    player_id: game_state.world().player_id(),
                    trigger_context: &EMPTY_TRIGGER_CONTEXT,
                },
                binding_overrides: &empty_overrides,
                declared_flags: &declared_flags,
            },
        );
        self.menu_coordinator
            .pending_ui_events
            .extend(self.ui_controller.take_emitted_events());
        handled
    }

    pub(super) fn runtime_ui_scale_factor(&self) -> f32 {
        if self.rendering.has_gpu() {
            self.rendering
                .viewport_presentation()
                .runtime_ui_scale_factor()
        } else {
            1.0
        }
    }

    pub(super) fn scaled_runtime_menu_appearance(
        &self,
        appearance: &MenuAppearance,
    ) -> MenuAppearance {
        appearance.scaled(self.runtime_ui_scale_factor())
    }

    pub(super) fn resolved_runtime_menu_appearance(
        &self,
        theme_override: &MenuThemeOverride,
    ) -> MenuAppearance {
        let appearance = resolve_menu_appearance(&self.launch_options.ui.theme, theme_override);
        self.scaled_runtime_menu_appearance(&appearance)
    }

    fn screen_layout(
        &self,
        view: &toki_core::menu::MenuView,
        appearance: &MenuAppearance,
        viewport: glam::Vec2,
    ) -> toki_core::menu::MenuLayout {
        if !self.menu_system.is_entry_root() {
            return build_menu_layout(view, appearance, viewport);
        }
        // Leave the left of the first frame clear for authored title art.
        let mut compact = appearance.clone();
        compact.menu_width_percent = compact.menu_width_percent.min(43);
        compact.menu_height_percent = 20;
        let mut layout = build_menu_layout(view, &compact, viewport);
        let right = (viewport.x * 0.94 - layout.panel.width).max(0.);
        let top = ((viewport.y - layout.panel.height) / 2.).max(0.);
        let dx = (right - layout.panel.x).round();
        let dy = (top - layout.panel.y).round();
        for rect in [
            &mut layout.panel,
            &mut layout.title.rect,
            &mut layout.hint.rect,
        ]
        .into_iter()
        .chain(layout.entries.iter_mut().map(|e| &mut e.rect))
        {
            rect.x += dx;
            rect.y += dy;
        }
        layout
    }

    fn resolved_runtime_dialog_appearance(
        &self,
        theme_override: &DialogThemeOverride,
    ) -> MenuAppearance {
        let appearance = resolve_dialog_appearance(&self.launch_options.ui.theme, theme_override);
        self.scaled_runtime_menu_appearance(&appearance)
    }

    fn runtime_menu_viewport(&self) -> glam::Vec2 {
        if self.rendering.has_gpu() {
            self.rendering.viewport_surface_size()
        } else {
            let size = self.camera_system.viewport_size();
            glam::Vec2::new(size.x as f32, size.y as f32)
        }
    }

    fn runtime_menu_position(&self, position: glam::Vec2) -> Option<glam::Vec2> {
        if self.rendering.has_gpu() {
            self.rendering.surface_to_viewport_position(position)
        } else {
            Some(position)
        }
    }

    fn authored_ui_viewport(&self) -> glam::Vec2 {
        if self.rendering.has_gpu() {
            self.rendering.viewport_logical_size()
        } else {
            let size = self.camera_system.viewport_size();
            glam::Vec2::new(size.x as f32, size.y as f32)
        }
    }

    fn authored_ui_position(&self, position: glam::Vec2) -> Option<glam::Vec2> {
        if self.rendering.has_gpu() {
            self.rendering
                .surface_to_logical_viewport_position(position)
        } else {
            Some(position)
        }
    }

    pub(super) fn sync_entry_menu(&mut self) {
        let state = &self.game_system.game_state;
        let visit = state.scene_visit();
        if self.menu_coordinator.entered_visit == Some(visit) {
            return;
        }
        self.menu_coordinator.entered_visit = Some(visit);
        if let Some(id) = state.presentation_menu() {
            if !self.menu_system.enter_presentation_menu(Some(id)) {
                tracing::warn!("Unknown presentation entry menu '{id}'");
            }
        }
    }

    pub(super) fn close_runtime_menu(&mut self) {
        self.menu_system.close();
        self.menu_coordinator.runtime_overlay = None;
        self.game_system.clear_runtime_inputs();
    }

    pub(super) fn is_dialog_open(&self) -> bool {
        self.dialog_system.is_open()
    }

    pub(super) fn is_menu_open(&self) -> bool {
        self.menu_system.is_open()
    }

    pub(super) fn should_gate_gameplay_for_menu(&self) -> bool {
        should_gate_gameplay(
            self.dialog_system.is_open(),
            self.dialog_system.active_dialog_gates_gameplay(),
            self.menu_system.is_open(),
            self.menu_system.settings().gate_gameplay_when_open
                || self.game_system.game_state.is_presenting(),
        )
    }

    pub(super) fn open_pause_menu(&mut self) {
        self.menu_system.open_pause_root();
        self.menu_coordinator.runtime_overlay = None;
        self.game_system.clear_runtime_inputs();
    }

    pub(super) fn handle_menu_input(&mut self, input: MenuInput) {
        if self.handle_dialog_input(input) {
            return;
        }
        if self.handle_runtime_overlay_input(input) {
            return;
        }
        if let Some(command) = self.menu_system.handle_input(input) {
            self.apply_menu_command(command);
        }
    }

    pub(super) fn handle_menu_pointer_click(&mut self, position: glam::Vec2) -> bool {
        let viewport = self.runtime_menu_viewport();
        let Some(position) = self.runtime_menu_position(position) else {
            return false;
        };

        if self.menu_coordinator.runtime_overlay.is_some() {
            let handled = self.handle_runtime_overlay_pointer_click(position, viewport);
            if handled {
                self.unsupported_pointer();
            }
            return handled;
        }

        if self.dialog_system.is_open() {
            let Some(dialog_view) = self.dialog_system.current_view() else {
                return false;
            };
            let appearance =
                self.resolved_runtime_dialog_appearance(&self.launch_options.dialog_theme_override);
            let layout = build_dialog_layout(&dialog_view, &appearance, viewport);
            if let Some(entry_index) = dialog_entry_at_position(&layout, &appearance, position) {
                self.record_button(Button::Choice(entry_index), true);
                let result = self
                    .dialog_system
                    .activate_entry(entry_index, &self.game_system.game_state);
                self.apply_dialog_advance_result(result);
                return true;
            }
            return false;
        }

        if self.menu_coordinator.runtime_overlay.is_some() || !self.menu_system.is_open() {
            let handled = self.handle_authored_ui_pointer_click(position);
            if handled {
                self.unsupported_pointer();
            }
            return handled;
        }

        if let Some(dialog_view) = self.menu_system.current_dialog_view() {
            let appearance =
                self.resolved_runtime_menu_appearance(&self.menu_system.settings().theme_override);
            let layout = build_dialog_layout(&dialog_view, &appearance, viewport);
            if let Some(entry_index) = dialog_entry_at_position(&layout, &appearance, position) {
                return self.dispatch_menu_entry(entry_index, true, true);
            }
            return false;
        }

        let inventory = self.game_system.game_state.player_inventory_entries();
        let Some(menu_view) = self.menu_system.current_view(&inventory) else {
            return false;
        };
        let appearance =
            self.resolved_runtime_menu_appearance(&self.menu_system.settings().theme_override);
        let layout = self.screen_layout(&menu_view, &appearance, viewport);
        if let Some(entry_index) = menu_entry_at_position(&layout, &appearance, position) {
            return self.dispatch_menu_entry(entry_index, true, false);
        }
        false
    }

    pub(super) fn handle_menu_pointer_hover(&mut self, position: glam::Vec2) -> bool {
        let viewport = self.runtime_menu_viewport();
        let Some(position) = self.runtime_menu_position(position) else {
            return false;
        };

        if self.menu_coordinator.runtime_overlay.is_some() {
            return self.handle_runtime_overlay_pointer_hover(position, viewport);
        }

        if self.dialog_system.is_open() {
            let Some(dialog_view) = self.dialog_system.current_view() else {
                return false;
            };
            let appearance =
                self.resolved_runtime_dialog_appearance(&self.launch_options.dialog_theme_override);
            let layout = build_dialog_layout(&dialog_view, &appearance, viewport);
            if let Some(entry_index) = dialog_entry_at_position(&layout, &appearance, position) {
                self.record_button(Button::Highlight(entry_index), true);
                self.dialog_system.select_entry(entry_index);
                return true;
            }
            return false;
        }

        if self.menu_coordinator.runtime_overlay.is_some() || !self.menu_system.is_open() {
            return false;
        }

        if let Some(dialog_view) = self.menu_system.current_dialog_view() {
            let appearance =
                self.resolved_runtime_menu_appearance(&self.menu_system.settings().theme_override);
            let layout = build_dialog_layout(&dialog_view, &appearance, viewport);
            if let Some(entry_index) = dialog_entry_at_position(&layout, &appearance, position) {
                return self.dispatch_menu_entry(entry_index, false, true);
            }
            return false;
        }

        let inventory = self.game_system.game_state.player_inventory_entries();
        let Some(menu_view) = self.menu_system.current_view(&inventory) else {
            return false;
        };
        let appearance =
            self.resolved_runtime_menu_appearance(&self.menu_system.settings().theme_override);
        let layout = self.screen_layout(&menu_view, &appearance, viewport);
        menu_entry_at_position(&layout, &appearance, position)
            .is_some_and(|entry_index| self.dispatch_menu_entry(entry_index, false, false))
    }

    pub(super) fn dispatch_menu_entry(
        &mut self,
        index: usize,
        confirm: bool,
        dialog: bool,
    ) -> bool {
        self.record_button(
            Button::MenuEntry {
                index,
                confirm,
                dialog,
            },
            true,
        );
        if dialog {
            if confirm {
                if let Some(command) = self.menu_system.activate_dialog_entry(index) {
                    self.apply_menu_command(command);
                }
            } else {
                self.menu_system.select_dialog_entry(index);
            }
            return true;
        }
        let inventory = self.game_system.game_state.player_inventory_entries();
        if !self.menu_system.select_screen_view_entry(&inventory, index) {
            return false;
        }
        if confirm {
            if let Some(command) = self.menu_system.handle_input(MenuInput::Confirm) {
                self.apply_menu_command(command);
            }
        }
        true
    }

    pub(super) fn handle_menu_pointer_drag(&mut self, position: glam::Vec2) -> bool {
        let viewport = self.runtime_menu_viewport();
        let Some(position) = self.runtime_menu_position(position) else {
            return false;
        };
        let handled = self.handle_runtime_overlay_pointer_drag(position, viewport);
        if handled {
            self.unsupported_pointer();
        }
        handled
    }

    pub(super) fn clear_menu_pointer_drag(&mut self) {
        self.clear_runtime_overlay_pointer_drag();
    }

    pub(super) fn apply_dialog_start_request(&mut self, request: DialogStartRequest) {
        if let Err(error) = self.dialog_system.start_dialog(
            &self.game_system.game_state,
            &request.dialog_id,
            request.context,
        ) {
            tracing::warn!(
                "Failed to start dialog '{}' from rule request: {:?}",
                request.dialog_id,
                error
            );
        } else {
            self.menu_coordinator.runtime_overlay = None;
            self.game_system.clear_runtime_inputs();
        }
    }

    fn handle_dialog_input(&mut self, input: MenuInput) -> bool {
        if !self.dialog_system.is_open() {
            return false;
        }

        let result = self
            .dialog_system
            .handle_input(input, &self.game_system.game_state);
        self.apply_dialog_advance_result(result);
        true
    }

    pub(super) fn apply_dialog_advance_result(
        &mut self,
        result: toki_core::dialog_runtime::DialogAdvanceResult,
    ) {
        if let toki_core::dialog_runtime::DialogAdvanceResult::Closed(completion) = result {
            if let Some(outcome_id) = completion.outcome_id.as_deref() {
                RuleSystem::record_dialog_completion(
                    &mut self.game_system.game_state,
                    completion.dialog_id.clone(),
                    outcome_id,
                );
            }
        }
    }

    pub(super) fn render_runtime_menu_overlay(&mut self) {
        if self.dialog_system.is_open() {
            let Some(dialog_view) = self.dialog_system.current_view() else {
                return;
            };
            let viewport = self.runtime_menu_viewport();
            let appearance =
                self.resolved_runtime_dialog_appearance(&self.launch_options.dialog_theme_override);
            let dialog_layout = build_dialog_layout(&dialog_view, &appearance, viewport);
            let dialog_composition = compose_dialog_output(&dialog_layout, &appearance).composition;
            self.rendering
                .render_viewport_ui_composition(&dialog_composition);
            return;
        }

        if !self.menu_system.is_open() {
            return;
        }

        let inventory = self.game_system.game_state.player_inventory_entries();
        let Some(view) = self.menu_system.current_view(&inventory) else {
            return;
        };

        let viewport = self.runtime_menu_viewport();
        let appearance =
            self.resolved_runtime_menu_appearance(&self.menu_system.settings().theme_override);

        if self.render_runtime_settings_overlay(&appearance, viewport) {
            return;
        }

        let dialog_view = self.menu_system.current_dialog_view();
        let should_hide_main_menu = dialog_view.as_ref().is_some_and(|d| d.hide_main_menu);

        if !should_hide_main_menu {
            let layout = self.screen_layout(&view, &appearance, viewport);
            let composition = compose_menu_output(&layout, &appearance).composition;
            self.rendering.render_viewport_ui_composition(&composition);
        }

        if let Some(dialog_view) = dialog_view {
            let dialog_layout = build_dialog_layout(&dialog_view, &appearance, viewport);
            let dialog_composition = compose_dialog_output(&dialog_layout, &appearance).composition;
            self.rendering
                .render_viewport_ui_composition(&dialog_composition);
        }
    }

    fn apply_menu_command(&mut self, command: UiCommand) {
        match command {
            UiCommand::SaveGame { slot } => {
                tracing::info!("Runtime menu requested save to slot {}", slot);
                if let Err(error) = self.save_to_slot(slot) {
                    tracing::error!("Failed to save slot {} from runtime menu: {}", slot, error);
                } else {
                    self.close_runtime_menu();
                }
            }
            UiCommand::LoadGame { slot } => {
                tracing::info!("Runtime menu requested load from slot {}", slot);
                if let Err(error) = self.load_from_slot(slot) {
                    tracing::error!("Failed to load slot {} from runtime menu: {}", slot, error);
                    self.menu_system.notify("No usable save");
                } else {
                    self.close_runtime_menu();
                }
            }
            other => apply_menu_command(
                &mut self.menu_coordinator.exit_requested,
                &mut self.menu_coordinator.pending_ui_events,
                &mut self.menu_coordinator.runtime_overlay,
                other,
            ),
        }
    }
}

fn apply_menu_command(
    exit_requested: &mut bool,
    pending_ui_events: &mut Vec<String>,
    runtime_overlay: &mut Option<super::RuntimeMenuOverlay>,
    command: UiCommand,
) {
    match command {
        UiCommand::ExitRuntime => {
            *exit_requested = true;
        }
        UiCommand::OpenAudioSettings => {
            *runtime_overlay = Some(super::RuntimeMenuOverlay::audio());
        }
        UiCommand::OpenDisplaySettings => {
            *runtime_overlay = Some(super::RuntimeMenuOverlay::display());
        }
        UiCommand::OpenGraphicsSettings => {
            *runtime_overlay = Some(super::RuntimeMenuOverlay::graphics());
        }
        UiCommand::SaveGame { .. } | UiCommand::LoadGame { .. } => {}
        UiCommand::EmitEvent { event_id } => pending_ui_events.push(event_id),
    }
}

fn should_gate_gameplay(
    dialog_open: bool,
    dialog_gate_gameplay: bool,
    menu_open: bool,
    menu_gate_gameplay: bool,
) -> bool {
    (dialog_open && dialog_gate_gameplay) || (menu_open && menu_gate_gameplay)
}

fn dialog_entry_at_position(
    layout: &toki_core::menu::MenuDialogLayout,
    appearance: &MenuAppearance,
    position: glam::Vec2,
) -> Option<usize> {
    compose_dialog_output(layout, appearance)
        .hitboxes
        .iter()
        .find(|hitbox| {
            hitbox.enabled
                && position.x >= hitbox.rect.x
                && position.x <= hitbox.rect.x + hitbox.rect.width
                && position.y >= hitbox.rect.y
                && position.y <= hitbox.rect.y + hitbox.rect.height
        })
        .and_then(|hitbox| dialog_entry_index_from_widget_id(&hitbox.widget_id))
}

fn menu_entry_at_position(
    layout: &toki_core::menu::MenuLayout,
    appearance: &MenuAppearance,
    position: glam::Vec2,
) -> Option<usize> {
    compose_menu_output(layout, appearance)
        .hitboxes
        .iter()
        .find(|hitbox| {
            hitbox.enabled
                && position.x >= hitbox.rect.x
                && position.x <= hitbox.rect.x + hitbox.rect.width
                && position.y >= hitbox.rect.y
                && position.y <= hitbox.rect.y + hitbox.rect.height
        })
        .and_then(|hitbox| menu_entry_index_from_widget_id(&hitbox.widget_id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use toki_core::menu::{
        menu_fill_color_rgba, menu_hex_color_rgba, MenuAppearance, MenuDialogLayout, MenuLayout,
        MenuView, MenuViewEntry,
    };
    use toki_core::ui::UiCommand;

    #[test]
    fn menu_hex_color_rgba_parses_valid_hex_triplet() {
        assert_eq!(
            menu_hex_color_rgba("#7CFF7C"),
            Some([124.0 / 255.0, 1.0, 124.0 / 255.0, 1.0])
        );
    }

    #[test]
    fn menu_hex_color_rgba_rejects_invalid_hex() {
        assert!(menu_hex_color_rgba("#12").is_none());
        assert!(menu_hex_color_rgba("#GGFF7C").is_none());
    }

    #[test]
    fn exit_runtime_menu_command_sets_exit_requested_flag() {
        let mut exit_requested = false;
        let mut pending_ui_events = Vec::new();
        let mut runtime_overlay = None;

        apply_menu_command(
            &mut exit_requested,
            &mut pending_ui_events,
            &mut runtime_overlay,
            UiCommand::ExitRuntime,
        );

        assert!(exit_requested);
        assert!(pending_ui_events.is_empty());
    }

    #[test]
    fn emit_event_menu_command_is_queued_for_runtime_consumers() {
        let mut exit_requested = false;
        let mut pending_ui_events = Vec::new();
        let mut runtime_overlay = None;

        apply_menu_command(
            &mut exit_requested,
            &mut pending_ui_events,
            &mut runtime_overlay,
            UiCommand::EmitEvent {
                event_id: "start_game".to_string(),
            },
        );

        assert!(!exit_requested);
        assert_eq!(pending_ui_events, vec!["start_game".to_string()]);
    }

    #[test]
    fn open_graphics_settings_menu_command_activates_overlay() {
        let mut exit_requested = false;
        let mut pending_ui_events = Vec::new();
        let mut runtime_overlay = None;

        apply_menu_command(
            &mut exit_requested,
            &mut pending_ui_events,
            &mut runtime_overlay,
            UiCommand::OpenGraphicsSettings,
        );

        assert_eq!(
            runtime_overlay,
            Some(super::super::RuntimeMenuOverlay::graphics())
        );
    }

    #[test]
    fn open_display_settings_menu_command_activates_overlay() {
        let mut exit_requested = false;
        let mut pending_ui_events = Vec::new();
        let mut runtime_overlay = None;

        apply_menu_command(
            &mut exit_requested,
            &mut pending_ui_events,
            &mut runtime_overlay,
            UiCommand::OpenDisplaySettings,
        );

        assert_eq!(
            runtime_overlay,
            Some(super::super::RuntimeMenuOverlay::display())
        );
    }

    #[test]
    fn save_and_load_menu_commands_are_ignored_by_the_pure_overlay_helper() {
        let mut exit_requested = false;
        let mut pending_ui_events = Vec::new();
        let mut runtime_overlay = None;

        apply_menu_command(
            &mut exit_requested,
            &mut pending_ui_events,
            &mut runtime_overlay,
            UiCommand::SaveGame { slot: 1 },
        );
        apply_menu_command(
            &mut exit_requested,
            &mut pending_ui_events,
            &mut runtime_overlay,
            UiCommand::LoadGame { slot: 2 },
        );

        assert!(!exit_requested);
        assert!(pending_ui_events.is_empty());
        assert_eq!(runtime_overlay, None);
    }

    #[test]
    fn runtime_menu_layout_uses_shared_geometry() {
        let layout = build_menu_layout(
            &MenuView {
                screen_id: "pause".to_string(),
                title: "Paused".to_string(),
                title_border_style_override: None,
                entries: vec![
                    MenuViewEntry {
                        text: "Resume".to_string(),
                        selected: true,
                        selectable: true,
                        border_style_override: None,
                    },
                    MenuViewEntry {
                        text: "Inventory".to_string(),
                        selected: false,
                        selectable: true,
                        border_style_override: None,
                    },
                ],
            },
            &MenuAppearance::default(),
            glam::Vec2::new(320.0, 180.0),
        );

        assert_eq!(layout.panel.width, 208.0);
        assert_eq!(layout.entries.len(), 2);
        assert_eq!(layout.entries[0].rect.width, 176.0);
    }

    #[test]
    fn menu_fill_color_rgba_supports_transparent_backgrounds() {
        assert_eq!(
            menu_fill_color_rgba("#112233", true, 100),
            Some([17.0 / 255.0, 34.0 / 255.0, 51.0 / 255.0, 0.0])
        );
        assert_eq!(
            menu_fill_color_rgba("#112233", false, 100),
            Some([17.0 / 255.0, 34.0 / 255.0, 51.0 / 255.0, 1.0])
        );
        assert_eq!(
            menu_fill_color_rgba("#112233", false, 50),
            Some([17.0 / 255.0, 34.0 / 255.0, 51.0 / 255.0, 0.5])
        );
    }

    #[test]
    fn narrative_dialogs_use_dedicated_dialog_appearance() {
        let mut launch_options = super::super::RuntimeLaunchOptions::default();
        launch_options.menu.theme_override.menu_width_percent = 55;
        launch_options.dialog_theme_override.width_percent = 72;

        let dialog_appearance = resolve_dialog_appearance(
            &launch_options.ui.theme,
            &launch_options.dialog_theme_override,
        );
        let menu_appearance = resolve_menu_appearance(
            &launch_options.ui.theme,
            &launch_options.menu.theme_override,
        );

        assert_eq!(menu_appearance.menu_width_percent, 55);
        assert_eq!(dialog_appearance.menu_width_percent, 72);
    }

    #[test]
    fn dialog_entry_hit_testing_uses_rendered_entry_rects() {
        let layout = MenuDialogLayout {
            panel: toki_core::ui::UiRect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
            title: toki_core::menu::MenuLayoutBlock {
                rect: toki_core::ui::UiRect {
                    x: 0.0,
                    y: 0.0,
                    width: 100.0,
                    height: 10.0,
                },
                text: String::new(),
                border_style: toki_core::menu::MenuBorderStyle::Square,
            },
            body: toki_core::menu::MenuLayoutBlock {
                rect: toki_core::ui::UiRect {
                    x: 0.0,
                    y: 10.0,
                    width: 100.0,
                    height: 10.0,
                },
                text: String::new(),
                border_style: toki_core::menu::MenuBorderStyle::Square,
            },
            entries: vec![toki_core::menu::MenuEntryLayout {
                rect: toki_core::ui::UiRect {
                    x: 10.0,
                    y: 30.0,
                    width: 80.0,
                    height: 16.0,
                },
                text: "Ok".to_string(),
                selected: true,
                selectable: true,
                border_style: toki_core::menu::MenuBorderStyle::Square,
            }],
        };

        assert_eq!(
            dialog_entry_at_position(
                &layout,
                &MenuAppearance::default(),
                glam::Vec2::new(20.0, 35.0)
            ),
            Some(0)
        );
        assert_eq!(
            dialog_entry_at_position(
                &layout,
                &MenuAppearance::default(),
                glam::Vec2::new(5.0, 5.0)
            ),
            None
        );
    }

    #[test]
    fn menu_entry_hit_testing_uses_rendered_entry_rects() {
        let layout = MenuLayout {
            panel: toki_core::ui::UiRect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
            title: toki_core::menu::MenuLayoutBlock {
                rect: toki_core::ui::UiRect {
                    x: 0.0,
                    y: 0.0,
                    width: 100.0,
                    height: 10.0,
                },
                text: String::new(),
                border_style: toki_core::menu::MenuBorderStyle::Square,
            },
            entries: vec![toki_core::menu::MenuEntryLayout {
                rect: toki_core::ui::UiRect {
                    x: 10.0,
                    y: 30.0,
                    width: 80.0,
                    height: 16.0,
                },
                text: "Resume".to_string(),
                selected: true,
                selectable: true,
                border_style: toki_core::menu::MenuBorderStyle::Square,
            }],
            hint: toki_core::menu::MenuLayoutBlock {
                rect: toki_core::ui::UiRect {
                    x: 0.0,
                    y: 90.0,
                    width: 100.0,
                    height: 10.0,
                },
                text: String::new(),
                border_style: toki_core::menu::MenuBorderStyle::None,
            },
        };

        assert_eq!(
            menu_entry_at_position(
                &layout,
                &MenuAppearance::default(),
                glam::Vec2::new(20.0, 35.0)
            ),
            Some(0)
        );
        assert_eq!(
            menu_entry_at_position(
                &layout,
                &MenuAppearance::default(),
                glam::Vec2::new(5.0, 5.0)
            ),
            None
        );
    }

    #[test]
    fn gameplay_gate_requires_active_system_and_enabled_flag() {
        assert!(!should_gate_gameplay(true, false, false, false));
        assert!(should_gate_gameplay(true, true, false, false));
        assert!(!should_gate_gameplay(false, false, true, false));
        assert!(should_gate_gameplay(false, false, true, true));
    }
}
