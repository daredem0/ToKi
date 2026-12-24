use super::*;
use toki_core::animation::AnimationState;
use toki_core::rules::{RuleIntSource, RuleVec2IntSource};

struct RuleActionEditorContext<'a> {
    scene_name: &'a str,
    rule_index: usize,
    action_index: usize,
}

pub(in super::super) struct RuleEditorContext<'a> {
    pub focused: bool,
    pub scene_name: &'a str,
    pub rule_index: usize,
    pub validation_issues: &'a [RuleValidationIssue],
    pub audio_choices: &'a RuleAudioChoices,
    pub choices: crate::ui::editor_domain::ActionChoices<'a>,
    pub map_size: Option<(u32, u32)>,
}

impl RuleActionEditorContext<'_> {
    fn id_salt(&self) -> String {
        format!(
            "{}_{}_{}",
            self.scene_name, self.rule_index, self.action_index
        )
    }
}

impl InspectorSystem {
    pub(super) fn render_rule_editor(
        ui: &mut egui::Ui,
        rule: &mut Rule,
        ctx: RuleEditorContext<'_>,
    ) -> RuleEditorOutcome {
        let RuleEditorContext {
            focused,
            scene_name,
            rule_index,
            validation_issues,
            audio_choices,
            choices,
            map_size,
        } = ctx;
        let available_dialog_outcomes = choices.dialogs;
        let mut outcome = RuleEditorOutcome::default();
        let has_rule_issues = validation_issues
            .iter()
            .any(|issue| issue.rule_index == rule_index && issue.action_index.is_none());

        let header = if has_rule_issues {
            format!("Warning · {} ({:?})", rule.id, rule.trigger)
        } else {
            format!("{} ({:?})", rule.id, rule.trigger)
        };
        let jump = ui.ctx().data_mut(|d| {
            d.remove_temp::<crate::ui::playtest::Part>(crate::ui::playtest::focus_id(
                scene_name, &rule.id,
            ))
        });
        egui::CollapsingHeader::new(header)
            .open((focused || jump.is_some()).then_some(true))
            .id_salt(format!("rule_header_{}_{}", scene_name, rule_index))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("Duplicate").clicked() {
                        outcome.command = Some(RuleEditorCommand::Duplicate(rule_index));
                    }
                    if ui.small_button("Up").clicked() {
                        outcome.command = Some(RuleEditorCommand::MoveUp(rule_index));
                    }
                    if ui.small_button("Down").clicked() {
                        outcome.command = Some(RuleEditorCommand::MoveDown(rule_index));
                    }
                    if ui.small_button("Remove rule").clicked() {
                        outcome.command = Some(RuleEditorCommand::Remove(rule_index));
                    }
                });

                outcome.changed |= edit_rule_id(ui, rule, scene_name, rule_index, choices.scenes);

                ui.horizontal(|ui| {
                    outcome.changed |= ui.checkbox(&mut rule.enabled, "Enabled").changed();
                    outcome.changed |= ui.checkbox(&mut rule.once, "Once").changed();
                });

                ui.horizontal(|ui| {
                    ui.label("Priority:");
                    outcome.changed |= ui
                        .add(egui::DragValue::new(&mut rule.priority).speed(1.0))
                        .changed();
                });

                ui.horizontal(|ui| {
                    if jump == Some(crate::ui::playtest::Part::Trigger) {
                        ui.scroll_to_cursor(Some(egui::Align::Center));
                    }
                    ui.label("Trigger:");
                    let mut trigger_kind = Self::trigger_kind(&rule.trigger);
                    egui::ComboBox::from_id_salt(format!(
                        "rule_trigger_{}_{}",
                        scene_name, rule_index
                    ))
                    .selected_text(Self::trigger_kind_label(trigger_kind))
                    .show_ui(ui, |ui| {
                        for candidate in RuleTriggerKind::iter() {
                            outcome.changed |= ui
                                .selectable_value(
                                    &mut trigger_kind,
                                    candidate,
                                    Self::trigger_kind_label(candidate),
                                )
                                .changed();
                        }
                    });
                    if trigger_kind != Self::trigger_kind(&rule.trigger) {
                        Self::set_rule_trigger_kind(rule, trigger_kind);
                    }
                });

                if let RuleTrigger::OnKey { key } = &mut rule.trigger {
                    ui.horizontal(|ui| {
                        ui.label("Key:");
                        egui::ComboBox::from_id_salt(format!(
                            "rule_trigger_key_{}_{}",
                            scene_name, rule_index
                        ))
                        .selected_text(Self::rule_key_label(*key))
                        .show_ui(ui, |ui| {
                            for candidate in RuleKey::iter() {
                                outcome.changed |= ui
                                    .selectable_value(
                                        key,
                                        candidate,
                                        Self::rule_key_label(candidate),
                                    )
                                    .changed();
                            }
                        });
                    });
                }

                if let RuleTrigger::OnDialogComplete {
                    dialog_id,
                    outcome_id,
                } = &mut rule.trigger
                {
                    ui.horizontal(|ui| {
                        ui.label("Dialog Id:");
                        if available_dialog_outcomes.is_empty() {
                            let mut dialog_id_value = dialog_id.to_string();
                            if ui.text_edit_singleline(&mut dialog_id_value).changed() {
                                *dialog_id = dialog_id_value.into();
                                outcome.changed = true;
                            }
                        } else {
                            egui::ComboBox::from_id_salt(format!(
                                "rule_trigger_dialog_id_{}_{}",
                                scene_name, rule_index
                            ))
                            .selected_text(if dialog_id.is_empty() {
                                "<select dialog>"
                            } else {
                                dialog_id.as_str()
                            })
                            .show_ui(ui, |ui| {
                                for candidate in available_dialog_outcomes.keys() {
                                    outcome.changed |= ui
                                        .selectable_value(
                                            dialog_id,
                                            candidate.clone().into(),
                                            candidate.as_str(),
                                        )
                                        .changed();
                                }
                            });
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Outcome Id:");
                        if let Some(outcomes) = available_dialog_outcomes.get(dialog_id.as_str()) {
                            egui::ComboBox::from_id_salt(format!(
                                "rule_trigger_dialog_outcome_{}_{}",
                                scene_name, rule_index
                            ))
                            .selected_text(if outcome_id.is_empty() {
                                "<select outcome>"
                            } else {
                                outcome_id.as_str()
                            })
                            .show_ui(ui, |ui| {
                                for candidate in outcomes {
                                    outcome.changed |= ui
                                        .selectable_value(
                                            outcome_id,
                                            candidate.clone(),
                                            candidate.as_str(),
                                        )
                                        .changed();
                                }
                            });
                        } else {
                            outcome.changed |= ui.text_edit_singleline(outcome_id).changed();
                        }
                    });
                }

                if let RuleTrigger::OnTileEnter { x, y } | RuleTrigger::OnTileExit { x, y } =
                    &mut rule.trigger
                {
                    ui.horizontal(|ui| {
                        ui.label("Tile X:");
                        let mut x_val = *x as i32;
                        if ui
                            .add(egui::DragValue::new(&mut x_val).speed(1.0).range(0..=9999))
                            .changed()
                        {
                            *x = x_val.max(0) as u32;
                            outcome.changed = true;
                        }
                    });
                    // Validation warning for X coordinate
                    if let Some((map_width, _)) = map_size {
                        if *x >= map_width {
                            ui.colored_label(
                                egui::Color32::from_rgb(255, 150, 80),
                                format!(
                                    "Warning · X coordinate {} is out of bounds (map width: {})",
                                    *x, map_width
                                ),
                            );
                        }
                    }

                    ui.horizontal(|ui| {
                        ui.label("Tile Y:");
                        let mut y_val = *y as i32;
                        if ui
                            .add(egui::DragValue::new(&mut y_val).speed(1.0).range(0..=9999))
                            .changed()
                        {
                            *y = y_val.max(0) as u32;
                            outcome.changed = true;
                        }
                    });
                    // Validation warning for Y coordinate
                    if let Some((_, map_height)) = map_size {
                        if *y >= map_height {
                            ui.colored_label(
                                egui::Color32::from_rgb(255, 150, 80),
                                format!(
                                    "Warning · Y coordinate {} is out of bounds (map height: {})",
                                    *y, map_height
                                ),
                            );
                        }
                    }
                }

                ui.separator();
                super::rule_hints(ui, rule);
                ui.label("Conditions");

                let mut remove_condition_index = None;
                for (condition_index, condition) in rule.conditions.iter_mut().enumerate() {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            if jump == Some(crate::ui::playtest::Part::Condition(condition_index)) {
                                ui.scroll_to_cursor(Some(egui::Align::Center));
                                ui.strong("Inspected");
                            }
                            ui.label(format!("Condition {}", condition_index + 1));
                            if ui.small_button("✕").clicked() {
                                remove_condition_index = Some(condition_index);
                            }
                        });
                        outcome.changed |= Self::render_rule_condition_editor(
                            ui,
                            scene_name,
                            rule_index,
                            condition_index,
                            condition,
                        );
                    });
                }

                if let Some(index) = remove_condition_index {
                    outcome.changed |= Self::remove_condition(rule, index);
                }

                ui.horizontal_wrapped(|ui| {
                    for kind in RuleConditionKind::iter() {
                        let label = format!("+ {}", Self::condition_kind_label(kind));
                        if ui.small_button(label).clicked() {
                            Self::add_condition(rule, kind);
                            outcome.changed = true;
                        }
                    }
                });

                for issue in validation_issues
                    .iter()
                    .filter(|issue| issue.rule_index == rule_index && issue.action_index.is_none())
                {
                    ui.colored_label(egui::Color32::from_rgb(255, 210, 80), &issue.message);
                }

                ui.separator();
                ui.label("Actions");

                let mut remove_action_index = None;
                for (action_index, action) in rule.actions.iter_mut().enumerate() {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            if jump == Some(crate::ui::playtest::Part::Action(action_index)) {
                                ui.scroll_to_cursor(Some(egui::Align::Center));
                                ui.strong("Inspected");
                            }
                            ui.label(format!("Action {}", action_index + 1));
                            if ui.small_button("✕").clicked() {
                                remove_action_index = Some(action_index);
                            }
                        });
                        outcome.changed |= Self::render_rule_action_editor(
                            ui,
                            RuleActionEditorContext {
                                scene_name,
                                rule_index,
                                action_index,
                            },
                            action,
                            audio_choices,
                            choices,
                        );
                    });
                }

                if let Some(index) = remove_action_index {
                    outcome.changed |= Self::remove_action(rule, index);
                }

                ui.horizontal_wrapped(|ui| {
                    for kind in RuleActionKind::iter() {
                        let label = format!("+ {}", Self::action_kind_label(kind));
                        if ui.small_button(label).clicked() {
                            Self::add_action(rule, kind);
                            outcome.changed = true;
                        }
                    }
                });
            });

        outcome
    }

    fn render_rule_action_editor(
        ui: &mut egui::Ui,
        ctx: RuleActionEditorContext<'_>,
        action: &mut RuleAction,
        audio_choices: &RuleAudioChoices,
        choices: crate::ui::editor_domain::ActionChoices<'_>,
    ) -> bool {
        let mut changed = false;
        let id_salt = ctx.id_salt();

        let (selected_kind, kind_changed) =
            Self::render_rule_action_kind_picker(ui, action, &id_salt);
        changed |= kind_changed;
        let current_kind = Self::action_kind(action);
        if selected_kind != current_kind {
            Self::switch_action_kind(action, selected_kind);
        }

        match action {
            RuleAction::PlayCue(c) => {
                changed |= ui
                    .push_id(&id_salt, |ui| crate::ui::audio::action(ui, c))
                    .inner
            }
            RuleAction::CancelCueGroup { group } => {
                changed |= ui
                    .push_id(&id_salt, |ui| crate::ui::audio::group(ui, group))
                    .inner
            }
            RuleAction::PlaySound { channel, sound_id } => {
                changed |= Self::render_play_sound_action_editor(
                    ui,
                    &id_salt,
                    channel,
                    sound_id,
                    audio_choices,
                );
            }
            RuleAction::Atmosphere(cmd) => changed |= crate::ui::atmosphere::action(ui, cmd),
            RuleAction::Lighting {
                target,
                position,
                command,
            } => changed |= crate::ui::lighting::action(ui, target, position, command),
            RuleAction::PlayMusic { track_id } => {
                changed |=
                    Self::render_play_music_action_editor(ui, &id_salt, track_id, audio_choices);
            }
            RuleAction::PlayAnimation { target, state } => {
                changed |=
                    Self::render_play_animation_action_editor(ui, &ctx, &id_salt, target, state);
            }
            RuleAction::SetVelocity { target, velocity } => {
                changed |= Self::render_set_velocity_action_editor(ui, &ctx, target, velocity);
            }
            RuleAction::Spawn {
                entity_type,
                position,
            } => {
                changed |= Self::render_spawn_action_editor(ui, &id_salt, entity_type, position);
            }
            RuleAction::DestroySelf { target } => {
                changed |= Self::render_target_only_action_editor(ui, &ctx, target);
            }
            RuleAction::SwitchScene {
                scene_name: target,
                spawn_point_id,
                transition,
                duration_ms,
            } => {
                changed |= crate::ui::action_editor::switch_scene(
                    ui,
                    &id_salt,
                    choices.scenes,
                    target,
                    spawn_point_id,
                    crate::ui::editor_domain::FadeOverride {
                        transition,
                        duration_ms,
                    },
                )
            }
            RuleAction::StartDialog { dialog_id } => {
                changed |=
                    crate::ui::action_editor::start_dialog(ui, &id_salt, dialog_id, choices.dialogs)
            }
            RuleAction::DamageEntity { target, amount } => {
                changed |= Self::render_targeted_amount_action_editor(ui, &ctx, target, amount);
            }
            RuleAction::HealEntity { target, amount } => {
                changed |= Self::render_targeted_amount_action_editor(ui, &ctx, target, amount);
            }
            RuleAction::AddInventoryItem {
                target,
                item_id,
                count,
            } => {
                changed |= Self::render_inventory_action_editor(ui, &ctx, target, item_id, count);
            }
            RuleAction::RemoveInventoryItem {
                target,
                item_id,
                count,
            } => {
                changed |= Self::render_inventory_action_editor(ui, &ctx, target, item_id, count);
            }
            RuleAction::SetEntityActive { target, active } => {
                changed |= Self::render_set_active_action_editor(ui, &ctx, target, active);
            }
            RuleAction::TeleportEntity {
                target,
                tile_x,
                tile_y,
            } => {
                changed |= Self::render_teleport_action_editor(ui, &ctx, target, tile_x, tile_y);
            }
            RuleAction::SetFlag { flag, value } => {
                changed |= crate::ui::action_editor::set_flag(ui, &id_salt, flag, value)
            }
            RuleAction::IncrementFlag { flag, amount } => {
                changed |= crate::ui::action_editor::flag_name(ui, flag);
                changed |= Self::render_rule_int_source_editor(
                    ui,
                    format!("{id_salt}_increment_flag"),
                    "Amount:",
                    amount,
                );
            }
            RuleAction::ClearFlag { flag } => {
                changed |= crate::ui::action_editor::flag_name(ui, flag);
            }
            RuleAction::SaveGame { slot } | RuleAction::LoadGame { slot } => {
                changed |= Self::render_save_slot_editor(ui, slot);
            }
            RuleAction::ShowUi { ui_id } | RuleAction::HideUi { ui_id } => {
                ui.horizontal(|ui| {
                    ui.label("UI Id:");
                    let mut ui_id_value = ui_id.to_string();
                    if ui.text_edit_singleline(&mut ui_id_value).changed() {
                        *ui_id = ui_id_value.into();
                        changed = true;
                    }
                });
            }
            RuleAction::UpdateUiBinding {
                ui_id,
                binding_key,
                value,
            } => {
                ui.horizontal(|ui| {
                    ui.label("UI Id:");
                    let mut ui_id_value = ui_id.to_string();
                    if ui.text_edit_singleline(&mut ui_id_value).changed() {
                        *ui_id = ui_id_value.into();
                        changed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Binding Key:");
                    changed |= ui.text_edit_singleline(binding_key).changed();
                });
                changed |= crate::ui::action_editor::value_source(
                    ui,
                    format!("{id_salt}_ui_binding_value"),
                    value,
                );
            }
        }

        crate::ui::action_editor::show_issues(ui, choices, action);
        changed
    }

    fn render_rule_action_kind_picker(
        ui: &mut egui::Ui,
        action: &RuleAction,
        id_salt: &str,
    ) -> (RuleActionKind, bool) {
        let current_kind = Self::action_kind(action);
        let mut selected_kind = current_kind;
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Type:");
            egui::ComboBox::from_id_salt(format!("rule_action_kind_{id_salt}"))
                .selected_text(Self::action_kind_label(current_kind))
                .show_ui(ui, |ui| {
                    for candidate in RuleActionKind::iter() {
                        changed |= ui
                            .selectable_value(
                                &mut selected_kind,
                                candidate,
                                Self::action_kind_label(candidate),
                            )
                            .changed();
                    }
                });
        });
        (selected_kind, changed)
    }

    fn render_play_sound_action_editor(
        ui: &mut egui::Ui,
        id_salt: &str,
        channel: &mut RuleSoundChannel,
        sound_id: &mut String,
        audio_choices: &RuleAudioChoices,
    ) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Channel:");
            egui::ComboBox::from_id_salt(format!("rule_sound_channel_{id_salt}"))
                .selected_text(match channel {
                    RuleSoundChannel::Movement => "Movement",
                    RuleSoundChannel::Collision => "Collision",
                })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(channel, RuleSoundChannel::Movement, "Movement")
                        .changed();
                    changed |= ui
                        .selectable_value(channel, RuleSoundChannel::Collision, "Collision")
                        .changed();
                });
        });
        ui.horizontal(|ui| {
            ui.label("Sound Id:");
            changed |= ui.text_edit_singleline(sound_id).changed();
        });
        changed
            | Self::render_audio_choice_picker(
                ui,
                format!("rule_sfx_picker_{id_salt}"),
                "SFX",
                sound_id,
                &audio_choices.sfx,
            )
    }

    fn render_play_music_action_editor(
        ui: &mut egui::Ui,
        id_salt: &str,
        track_id: &mut String,
        audio_choices: &RuleAudioChoices,
    ) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Track Id:");
            changed |= ui.text_edit_singleline(track_id).changed();
        });
        changed
            | Self::render_audio_choice_picker(
                ui,
                format!("rule_music_picker_{id_salt}"),
                "Music",
                track_id,
                &audio_choices.music,
            )
    }

    fn render_play_animation_action_editor(
        ui: &mut egui::Ui,
        ctx: &RuleActionEditorContext<'_>,
        id_salt: &str,
        target: &mut RuleTarget,
        state: &mut AnimationState,
    ) -> bool {
        let mut changed = Self::render_rule_target_editor(
            ui,
            ctx.scene_name,
            ctx.rule_index,
            ctx.action_index,
            target,
        );
        ui.horizontal(|ui| {
            ui.label("State:");
            egui::ComboBox::from_id_salt(format!("rule_animation_state_{id_salt}"))
                .selected_text(animation_state_label(*state))
                .show_ui(ui, |ui| {
                    for candidate in animation_state_options() {
                        changed |= ui
                            .selectable_value(state, candidate, animation_state_label(candidate))
                            .changed();
                    }
                });
        });
        changed
    }

    fn render_set_velocity_action_editor(
        ui: &mut egui::Ui,
        ctx: &RuleActionEditorContext<'_>,
        target: &mut RuleTarget,
        velocity: &mut RuleVec2IntSource,
    ) -> bool {
        let mut changed = Self::render_rule_target_editor(
            ui,
            ctx.scene_name,
            ctx.rule_index,
            ctx.action_index,
            target,
        );
        changed |= Self::render_rule_vec2_source_editor(
            ui,
            (
                "rule_set_velocity",
                ctx.scene_name,
                ctx.rule_index,
                ctx.action_index,
            ),
            "Velocity:",
            velocity,
        );
        changed
    }

    fn render_spawn_action_editor(
        ui: &mut egui::Ui,
        id_salt: &str,
        entity_type: &mut RuleSpawnEntityType,
        position: &mut RuleVec2IntSource,
    ) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Entity Type:");
            egui::ComboBox::from_id_salt(format!("rule_spawn_type_{id_salt}"))
                .selected_text(Self::spawn_entity_type_label(*entity_type))
                .show_ui(ui, |ui| {
                    for candidate in RuleSpawnEntityType::iter() {
                        changed |= ui
                            .selectable_value(
                                entity_type,
                                candidate,
                                Self::spawn_entity_type_label(candidate),
                            )
                            .changed();
                    }
                });
        });
        changed |=
            Self::render_rule_vec2_source_editor(ui, (id_salt, "spawn"), "Position:", position);
        changed
    }

    fn render_target_only_action_editor(
        ui: &mut egui::Ui,
        ctx: &RuleActionEditorContext<'_>,
        target: &mut RuleTarget,
    ) -> bool {
        Self::render_rule_target_editor(
            ui,
            ctx.scene_name,
            ctx.rule_index,
            ctx.action_index,
            target,
        )
    }

    fn render_targeted_amount_action_editor(
        ui: &mut egui::Ui,
        ctx: &RuleActionEditorContext<'_>,
        target: &mut RuleTarget,
        amount: &mut RuleIntSource,
    ) -> bool {
        let mut changed = Self::render_rule_target_editor(
            ui,
            ctx.scene_name,
            ctx.rule_index,
            ctx.action_index,
            target,
        );
        changed |= Self::render_rule_int_source_editor(
            ui,
            (
                "rule_amount",
                ctx.scene_name,
                ctx.rule_index,
                ctx.action_index,
            ),
            "Amount:",
            amount,
        );
        changed
    }

    fn render_inventory_action_editor(
        ui: &mut egui::Ui,
        ctx: &RuleActionEditorContext<'_>,
        target: &mut RuleTarget,
        item_id: &mut String,
        count: &mut u32,
    ) -> bool {
        let mut changed = Self::render_rule_target_editor(
            ui,
            ctx.scene_name,
            ctx.rule_index,
            ctx.action_index,
            target,
        );
        ui.horizontal(|ui| {
            ui.label("Item Id:");
            changed |= ui.text_edit_singleline(item_id).changed();
        });
        ui.horizontal(|ui| {
            ui.label("Count:");
            changed |= ui
                .add(egui::DragValue::new(count).speed(1.0).range(1..=9999))
                .changed();
        });
        changed
    }

    fn render_set_active_action_editor(
        ui: &mut egui::Ui,
        ctx: &RuleActionEditorContext<'_>,
        target: &mut RuleTarget,
        active: &mut bool,
    ) -> bool {
        let mut changed = Self::render_rule_target_editor(
            ui,
            ctx.scene_name,
            ctx.rule_index,
            ctx.action_index,
            target,
        );
        ui.horizontal(|ui| {
            changed |= ui.checkbox(active, "Active").changed();
        });
        changed
    }

    fn render_teleport_action_editor(
        ui: &mut egui::Ui,
        ctx: &RuleActionEditorContext<'_>,
        target: &mut RuleTarget,
        tile_x: &mut RuleIntSource,
        tile_y: &mut RuleIntSource,
    ) -> bool {
        let mut changed = Self::render_rule_target_editor(
            ui,
            ctx.scene_name,
            ctx.rule_index,
            ctx.action_index,
            target,
        );
        changed |= Self::render_rule_int_source_editor(
            ui,
            (
                "rule_teleport_x",
                ctx.scene_name,
                ctx.rule_index,
                ctx.action_index,
            ),
            "Tile X:",
            tile_x,
        );
        changed |= Self::render_rule_int_source_editor(
            ui,
            (
                "rule_teleport_y",
                ctx.scene_name,
                ctx.rule_index,
                ctx.action_index,
            ),
            "Tile Y:",
            tile_y,
        );
        changed
    }

    pub(in super::super) fn render_rule_condition_editor(
        ui: &mut egui::Ui,
        scene_name: &str,
        rule_index: usize,
        condition_index: usize,
        condition: &mut RuleCondition,
    ) -> bool {
        let mut changed = false;

        let current_kind = Self::condition_kind(condition);
        let mut selected_kind = current_kind;
        ui.horizontal(|ui| {
            ui.label("Type:");
            egui::ComboBox::from_id_salt(format!(
                "rule_condition_kind_{}_{}_{}",
                scene_name, rule_index, condition_index
            ))
            .selected_text(Self::condition_kind_label(current_kind))
            .show_ui(ui, |ui| {
                for candidate in RuleConditionKind::iter() {
                    changed |= ui
                        .selectable_value(
                            &mut selected_kind,
                            candidate,
                            Self::condition_kind_label(candidate),
                        )
                        .changed();
                }
            });
        });
        if selected_kind != current_kind {
            Self::switch_condition_kind(condition, selected_kind);
        }

        match condition {
            RuleCondition::Always | RuleCondition::TriggerOtherIsPlayer => {}
            RuleCondition::Expression { expression } => {
                ui.horizontal(|ui| {
                    ui.label("Expression:");
                    changed |= ui.text_edit_singleline(expression).changed();
                });
            }
            RuleCondition::TargetExists { target } => {
                changed |= Self::render_rule_condition_target_editor(
                    ui,
                    scene_name,
                    rule_index,
                    condition_index,
                    target,
                );
            }
            RuleCondition::KeyHeld { key } => {
                ui.horizontal(|ui| {
                    ui.label("Key:");
                    egui::ComboBox::from_id_salt(format!(
                        "rule_condition_key_{}_{}_{}",
                        scene_name, rule_index, condition_index
                    ))
                    .selected_text(Self::rule_key_label(*key))
                    .show_ui(ui, |ui| {
                        for candidate in RuleKey::iter() {
                            changed |= ui
                                .selectable_value(key, candidate, Self::rule_key_label(candidate))
                                .changed();
                        }
                    });
                });
            }
            RuleCondition::EntityActive { target, is_active } => {
                changed |= Self::render_rule_condition_target_editor(
                    ui,
                    scene_name,
                    rule_index,
                    condition_index,
                    target,
                );
                ui.horizontal(|ui| {
                    changed |= ui.checkbox(is_active, "Target Is Active").changed();
                });
            }
            RuleCondition::HealthBelow { target, threshold }
            | RuleCondition::HealthAbove { target, threshold } => {
                changed |= Self::render_rule_condition_target_editor(
                    ui,
                    scene_name,
                    rule_index,
                    condition_index,
                    target,
                );
                ui.horizontal(|ui| {
                    ui.label("Threshold:");
                    changed |= ui
                        .add(egui::DragValue::new(threshold).range(0..=1000))
                        .changed();
                });
            }
            RuleCondition::EntityIsKind { target, kind } => {
                changed |= Self::render_rule_condition_target_editor(
                    ui,
                    scene_name,
                    rule_index,
                    condition_index,
                    target,
                );
                changed |= Self::render_entity_kind_editor(
                    ui,
                    &format!("rule_condition_kind_{}_{}", rule_index, condition_index),
                    kind,
                );
            }
            RuleCondition::TriggerOtherIsKind { kind } => {
                changed |= Self::render_entity_kind_editor(
                    ui,
                    &format!(
                        "rule_condition_other_kind_{}_{}",
                        rule_index, condition_index
                    ),
                    kind,
                );
            }
            RuleCondition::EntityHasTag { target, tag } => {
                changed |= Self::render_rule_condition_target_editor(
                    ui,
                    scene_name,
                    rule_index,
                    condition_index,
                    target,
                );
                ui.horizontal(|ui| {
                    ui.label("Tag:");
                    changed |= ui.text_edit_singleline(tag).changed();
                });
            }
            RuleCondition::TriggerOtherHasTag { tag } => {
                ui.horizontal(|ui| {
                    ui.label("Tag:");
                    changed |= ui.text_edit_singleline(tag).changed();
                });
            }
            RuleCondition::HasInventoryItem {
                target,
                item_id,
                min_count,
            } => {
                changed |= Self::render_rule_condition_target_editor(
                    ui,
                    scene_name,
                    rule_index,
                    condition_index,
                    target,
                );
                ui.horizontal(|ui| {
                    ui.label("Item ID:");
                    changed |= ui.text_edit_singleline(item_id).changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Min Count:");
                    changed |= ui
                        .add(egui::DragValue::new(min_count).range(1..=999))
                        .changed();
                });
            }
            RuleCondition::FlagEquals { flag, value } => {
                changed |= crate::ui::action_editor::flag_name(ui, flag);
                changed |= crate::ui::action_editor::flag_value(
                    ui,
                    format!("flag_equals_{scene_name}_{rule_index}_{condition_index}"),
                    value,
                );
            }
            RuleCondition::FlagSet { flag } => {
                changed |= crate::ui::action_editor::flag_name(ui, flag);
            }
            RuleCondition::WithinRange { .. } | RuleCondition::InteractionFocus { .. } => {
                changed |= ui
                    .push_id((scene_name, rule_index, condition_index), |ui| {
                        crate::ui::spatial::edit_check(ui, condition)
                    })
                    .inner;
            }
            RuleCondition::EntryReason { any_of } => {
                changed |= crate::ui::rule_presets::entry_picker(ui, any_of);
            }
            RuleCondition::FlagGreaterThan { flag, value } => {
                changed |= crate::ui::action_editor::flag_name(ui, flag);
                ui.horizontal(|ui| {
                    ui.label("Threshold:");
                    changed |= ui.add(egui::DragValue::new(value).speed(1.0)).changed();
                });
            }
        }

        changed
    }

    pub(in super::super) fn render_audio_choice_picker(
        ui: &mut egui::Ui,
        id_salt: String,
        label: &str,
        selected_name: &mut String,
        choices: &[String],
    ) -> bool {
        if choices.is_empty() {
            return false;
        }

        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(format!("{label} Picker:"));
            egui::ComboBox::from_id_salt(id_salt)
                .selected_text(if selected_name.is_empty() {
                    "(Select)".to_string()
                } else {
                    selected_name.clone()
                })
                .show_ui(ui, |ui| {
                    for choice in choices {
                        changed |= ui
                            .selectable_value(selected_name, choice.clone(), choice)
                            .changed();
                    }
                });
        });
        changed
    }

    pub(in super::super) fn render_rule_target_editor(
        ui: &mut egui::Ui,
        scene_name: &str,
        rule_index: usize,
        action_index: usize,
        target: &mut RuleTarget,
    ) -> bool {
        let mut changed = false;

        ui.horizontal(|ui| {
            ui.label("Target:");
            egui::ComboBox::from_id_salt(format!(
                "rule_target_{}_{}_{}",
                scene_name, rule_index, action_index
            ))
            .selected_text(match target {
                RuleTarget::Player => "Player",
                RuleTarget::Entity(_) => "Entity",
                RuleTarget::RuleOwner => "RuleOwner",
                RuleTarget::TriggerSelf => "TriggerSelf",
                RuleTarget::TriggerOther => "TriggerOther",
            })
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(matches!(target, RuleTarget::Player), "Player")
                    .clicked()
                    && !matches!(target, RuleTarget::Player)
                {
                    *target = RuleTarget::Player;
                    changed = true;
                }

                if ui
                    .selectable_label(matches!(target, RuleTarget::Entity(_)), "Entity")
                    .clicked()
                    && !matches!(target, RuleTarget::Entity(_))
                {
                    *target = RuleTarget::Entity(1);
                    changed = true;
                }

                if ui
                    .selectable_label(matches!(target, RuleTarget::TriggerSelf), "TriggerSelf")
                    .clicked()
                    && !matches!(target, RuleTarget::TriggerSelf)
                {
                    *target = RuleTarget::TriggerSelf;
                    changed = true;
                }

                if ui
                    .selectable_label(matches!(target, RuleTarget::TriggerOther), "TriggerOther")
                    .clicked()
                    && !matches!(target, RuleTarget::TriggerOther)
                {
                    *target = RuleTarget::TriggerOther;
                    changed = true;
                }

                if ui
                    .selectable_label(matches!(target, RuleTarget::RuleOwner), "RuleOwner")
                    .clicked()
                    && !matches!(target, RuleTarget::RuleOwner)
                {
                    *target = RuleTarget::RuleOwner;
                    changed = true;
                }
            });
        });

        if let RuleTarget::Entity(entity_id) = target {
            ui.horizontal(|ui| {
                ui.label("Entity Id:");
                let mut value = *entity_id as i64;
                if ui
                    .add(
                        egui::DragValue::new(&mut value)
                            .speed(1.0)
                            .range(1..=u32::MAX as i64),
                    )
                    .changed()
                {
                    *entity_id = value as u32;
                    changed = true;
                }
            });
        }

        changed
    }

    pub(in super::super) fn render_rule_condition_target_editor(
        ui: &mut egui::Ui,
        scene_name: &str,
        rule_index: usize,
        condition_index: usize,
        target: &mut RuleTarget,
    ) -> bool {
        let mut changed = false;

        ui.horizontal(|ui| {
            ui.label("Target:");
            egui::ComboBox::from_id_salt(format!(
                "rule_condition_target_{}_{}_{}",
                scene_name, rule_index, condition_index
            ))
            .selected_text(match target {
                RuleTarget::Player => "Player",
                RuleTarget::Entity(_) => "Entity",
                RuleTarget::RuleOwner => "RuleOwner",
                RuleTarget::TriggerSelf => "TriggerSelf",
                RuleTarget::TriggerOther => "TriggerOther",
            })
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(matches!(target, RuleTarget::Player), "Player")
                    .clicked()
                    && !matches!(target, RuleTarget::Player)
                {
                    *target = RuleTarget::Player;
                    changed = true;
                }

                if ui
                    .selectable_label(matches!(target, RuleTarget::Entity(_)), "Entity")
                    .clicked()
                    && !matches!(target, RuleTarget::Entity(_))
                {
                    *target = RuleTarget::Entity(1);
                    changed = true;
                }

                if ui
                    .selectable_label(matches!(target, RuleTarget::TriggerSelf), "TriggerSelf")
                    .clicked()
                    && !matches!(target, RuleTarget::TriggerSelf)
                {
                    *target = RuleTarget::TriggerSelf;
                    changed = true;
                }

                if ui
                    .selectable_label(matches!(target, RuleTarget::TriggerOther), "TriggerOther")
                    .clicked()
                    && !matches!(target, RuleTarget::TriggerOther)
                {
                    *target = RuleTarget::TriggerOther;
                    changed = true;
                }

                if ui
                    .selectable_label(matches!(target, RuleTarget::RuleOwner), "RuleOwner")
                    .clicked()
                    && !matches!(target, RuleTarget::RuleOwner)
                {
                    *target = RuleTarget::RuleOwner;
                    changed = true;
                }
            });
        });

        if let RuleTarget::Entity(entity_id) = target {
            ui.horizontal(|ui| {
                ui.label("Entity Id:");
                let mut value = *entity_id as i64;
                if ui
                    .add(
                        egui::DragValue::new(&mut value)
                            .speed(1.0)
                            .range(1..=u32::MAX as i64),
                    )
                    .changed()
                {
                    *entity_id = value as u32;
                    changed = true;
                }
            });
        }

        changed
    }
}

#[test]
fn action_controls_in_the_flat_inspector() {
    crate::ui::action_tests::exercise(|ui, action, scenes, dialogs| {
        InspectorSystem::render_rule_action_editor(
            ui,
            RuleActionEditorContext {
                scene_name: "Pond",
                rule_index: 0,
                action_index: 1,
            },
            action,
            &Default::default(),
            crate::ui::editor_domain::ActionChoices {
                scenes,
                dialogs,
                flags: &[],
            },
        )
    });
}

/// Keep partial input outside the saved rule and commit one valid rename on blur.
fn edit_rule_id(
    ui: &mut egui::Ui,
    rule: &mut Rule,
    scene: &str,
    index: usize,
    scenes: &[toki_core::Scene],
) -> bool {
    let key = egui::Id::new(("edit-rule-id", scene, &rule.id));
    let mut name = ui
        .data_mut(|d| d.remove_temp::<String>(key))
        .unwrap_or_else(|| rule.id.clone());
    let response = ui
        .horizontal(|ui| {
            ui.label("ID");
            ui.add(egui::TextEdit::singleline(&mut name).id(key))
        })
        .inner;
    if name == rule.id || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        return false;
    }
    let taken = scenes
        .iter()
        .filter(|s| s.name == scene)
        .flat_map(|s| s.rules.rules.iter().enumerate())
        .any(|(i, r)| i != index && r.id == name);
    let valid = !name.trim().is_empty() && !taken;
    if !valid {
        ui.colored_label(ui.visuals().warn_fg_color, "Choose a unique, nonempty ID.");
    }
    if response.lost_focus() {
        if valid {
            rule.id = name;
        }
        return valid;
    }
    ui.data_mut(|d| d.insert_temp(key, name));
    false
}
