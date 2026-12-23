use super::*;
use crate::rule_graph_ui::{
    rule_graph_action_summary, rule_graph_condition_summary, rule_graph_trigger_summary,
    RuleGraphSummaryStyle,
};
use toki_core::rules::{InteractionMode, RuleFlagValueSource, RuleIntSource, RuleVec2IntSource};
use toki_core::FlagValue;

impl PanelSystem {
    pub(super) fn trigger_summary(trigger: RuleTrigger) -> String {
        rule_graph_trigger_summary(trigger, RuleGraphSummaryStyle::Compact)
    }

    pub(super) fn condition_summary(condition: &RuleCondition) -> String {
        rule_graph_condition_summary(condition, RuleGraphSummaryStyle::Compact)
    }

    pub(super) fn action_summary(action: &RuleAction) -> String {
        rule_graph_action_summary(action, RuleGraphSummaryStyle::Compact)
    }

    pub(super) fn key_label(key: RuleKey) -> &'static str {
        shared_rule_key_label(key)
    }

    pub(super) fn graph_trigger_kind(trigger: RuleTrigger) -> GraphTriggerKind {
        shared_rule_trigger_kind(&trigger)
    }

    pub(super) fn graph_trigger_kind_label(kind: GraphTriggerKind) -> &'static str {
        shared_rule_trigger_kind_label(kind)
    }

    pub(super) fn graph_default_trigger(kind: GraphTriggerKind) -> RuleTrigger {
        shared_default_rule_trigger(kind)
    }

    pub(super) fn graph_condition_kind(condition: &RuleCondition) -> GraphConditionKind {
        shared_rule_condition_kind(condition)
    }

    pub(super) fn graph_condition_kind_label(kind: GraphConditionKind) -> &'static str {
        shared_rule_condition_kind_label(kind)
    }

    pub(super) fn graph_default_condition(kind: GraphConditionKind) -> RuleCondition {
        shared_default_rule_condition(kind)
    }

    pub(super) fn graph_action_kind(action: &RuleAction) -> GraphActionKind {
        shared_rule_action_kind(action)
    }

    pub(super) fn graph_action_kind_label(kind: GraphActionKind) -> &'static str {
        shared_rule_action_kind_label(kind)
    }

    pub(super) fn graph_default_action(kind: GraphActionKind) -> RuleAction {
        match kind {
            GraphActionKind::DamageEntity => RuleAction::DamageEntity {
                target: RuleTarget::TriggerOther,
                amount: RuleIntSource::Literal(10),
            },
            GraphActionKind::SetEntityActive => RuleAction::SetEntityActive {
                target: RuleTarget::TriggerOther,
                active: false,
            },
            _ => shared_default_rule_action(kind),
        }
    }

    pub(super) fn edit_graph_condition_payload(
        ui: &mut egui::Ui,
        condition: &mut RuleCondition,
        id_prefix: &str,
    ) -> bool {
        match condition {
            RuleCondition::Always | RuleCondition::TriggerOtherIsPlayer => false,
            RuleCondition::Expression { expression } => {
                ui.text_edit_singleline(expression).changed()
            }
            RuleCondition::TargetExists { target } => {
                Self::edit_rule_target(ui, target, &format!("{id_prefix}::target"))
            }
            RuleCondition::KeyHeld { key } => {
                Self::edit_rule_key(ui, key, &format!("{id_prefix}::key"))
            }
            RuleCondition::EntityActive { target, is_active } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::entity_target"));
                changed |= ui.checkbox(is_active, "Active").changed();
                changed
            }
            RuleCondition::HealthBelow { target, threshold }
            | RuleCondition::HealthAbove { target, threshold } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::target"));
                ui.horizontal(|ui| {
                    ui.label("Threshold:");
                    changed |= ui.add(egui::DragValue::new(threshold)).changed();
                });
                changed
            }
            RuleCondition::EntityIsKind { target, kind } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::target"));
                changed |= Self::edit_entity_kind(ui, kind, &format!("{id_prefix}::kind"));
                changed
            }
            RuleCondition::TriggerOtherIsKind { kind } => {
                Self::edit_entity_kind(ui, kind, &format!("{id_prefix}::kind"))
            }
            RuleCondition::EntityHasTag { target, tag } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::target"));
                ui.horizontal(|ui| {
                    ui.label("Tag:");
                    changed |= ui.text_edit_singleline(tag).changed();
                });
                changed
            }
            RuleCondition::TriggerOtherHasTag { tag } => {
                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.label("Tag:");
                    changed |= ui.text_edit_singleline(tag).changed();
                });
                changed
            }
            RuleCondition::HasInventoryItem {
                target,
                item_id,
                min_count,
            } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::target"));
                ui.horizontal(|ui| {
                    ui.label("Item ID:");
                    changed |= ui.text_edit_singleline(item_id).changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Min Count:");
                    let mut count_i32 = *min_count as i32;
                    if ui
                        .add(egui::DragValue::new(&mut count_i32).range(0..=i32::MAX))
                        .changed()
                    {
                        *min_count = count_i32.max(0) as u32;
                        changed = true;
                    }
                });
                changed
            }
            RuleCondition::FlagEquals { flag, value } => {
                let mut changed = Self::edit_flag_name(ui, flag);
                changed |= Self::edit_flag_value(ui, &format!("{id_prefix}::flag_value"), value);
                changed
            }
            RuleCondition::FlagSet { flag } => Self::edit_flag_name(ui, flag),
            RuleCondition::WithinRange { .. } | RuleCondition::InteractionFocus { .. } => {
                ui.push_id(id_prefix, |ui| {
                    crate::ui::spatial::edit_check(ui, condition)
                })
                .inner
            }
            RuleCondition::EntryReason { any_of } => {
                crate::ui::rule_presets::entry_picker(ui, any_of)
            }
            RuleCondition::FlagGreaterThan { flag, value } => {
                let mut changed = Self::edit_flag_name(ui, flag);
                ui.horizontal(|ui| {
                    ui.label("Threshold:");
                    changed |= ui.add(egui::DragValue::new(value).speed(1.0)).changed();
                });
                changed
            }
        }
    }

    pub(super) fn edit_graph_action_payload(
        ui: &mut egui::Ui,
        action: &mut RuleAction,
        id_prefix: &str,
    ) -> bool {
        match action {
            RuleAction::PlaySound { channel, sound_id } => {
                let mut changed = false;
                egui::ComboBox::from_id_salt((id_prefix, "channel"))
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
                changed |= ui.text_edit_singleline(sound_id).changed();
                changed
            }
            RuleAction::PlayMusic { track_id } => ui.text_edit_singleline(track_id).changed(),
            RuleAction::PlayAnimation { target, state } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::anim_target"));
                egui::ComboBox::from_id_salt((id_prefix, "anim_state"))
                    .selected_text(animation_state_label(*state))
                    .show_ui(ui, |ui| {
                        for candidate in animation_state_options() {
                            changed |= ui
                                .selectable_value(
                                    state,
                                    candidate,
                                    animation_state_label(candidate),
                                )
                                .changed();
                        }
                    });
                changed
            }
            RuleAction::SetVelocity { target, velocity } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::vel_target"));
                changed |= Self::edit_rule_vec2_source(
                    ui,
                    &format!("{id_prefix}::velocity"),
                    "Velocity:",
                    velocity,
                );
                changed
            }
            RuleAction::Spawn {
                entity_type,
                position,
            } => {
                let mut changed = false;
                egui::ComboBox::from_id_salt((id_prefix, "spawn_type"))
                    .selected_text(match entity_type {
                        RuleSpawnEntityType::PlayerLikeNpc => "PlayerLikeNpc",
                        RuleSpawnEntityType::Npc => "Npc",
                        RuleSpawnEntityType::Item => "Item",
                        RuleSpawnEntityType::Decoration => "Decoration",
                        RuleSpawnEntityType::Trigger => "Trigger",
                    })
                    .show_ui(ui, |ui| {
                        for candidate in [
                            RuleSpawnEntityType::PlayerLikeNpc,
                            RuleSpawnEntityType::Npc,
                            RuleSpawnEntityType::Item,
                            RuleSpawnEntityType::Decoration,
                            RuleSpawnEntityType::Trigger,
                        ] {
                            changed |= ui
                                .selectable_value(
                                    entity_type,
                                    candidate,
                                    match candidate {
                                        RuleSpawnEntityType::PlayerLikeNpc => "PlayerLikeNpc",
                                        RuleSpawnEntityType::Npc => "Npc",
                                        RuleSpawnEntityType::Item => "Item",
                                        RuleSpawnEntityType::Decoration => "Decoration",
                                        RuleSpawnEntityType::Trigger => "Trigger",
                                    },
                                )
                                .changed();
                        }
                    });
                changed |= Self::edit_rule_vec2_source(
                    ui,
                    &format!("{id_prefix}::position"),
                    "Position:",
                    position,
                );
                changed
            }
            RuleAction::DestroySelf { target } => {
                Self::edit_rule_target(ui, target, &format!("{id_prefix}::destroy_target"))
            }
            RuleAction::SwitchScene {
                scene_name,
                spawn_point_id,
                duration_ms,
                ..
            } => {
                let mut scene_name_value = scene_name.to_string();
                let mut changed = ui.text_edit_singleline(&mut scene_name_value).changed();
                if changed {
                    *scene_name = scene_name_value.into();
                }
                ui.end_row();
                ui.label("Spawn Point");
                changed |= ui.text_edit_singleline(spawn_point_id).changed();
                ui.end_row();
                ui.label("Fade Override (ms)");
                let mut value = duration_ms.unwrap_or(0) as i64;
                if ui
                    .add(
                        egui::DragValue::new(&mut value)
                            .speed(1.0)
                            .range(0..=60_000),
                    )
                    .changed()
                {
                    *duration_ms = if value <= 0 { None } else { Some(value as u32) };
                    changed = true;
                }
                changed
            }
            RuleAction::StartDialog { dialog_id } => {
                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.label("Dialog Id");
                    let mut dialog_id_value = dialog_id.to_string();
                    if ui.text_edit_singleline(&mut dialog_id_value).changed() {
                        *dialog_id = dialog_id_value.into();
                        changed = true;
                    }
                });
                changed
            }
            RuleAction::DamageEntity { target, amount } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::damage_target"));
                changed |= Self::edit_rule_int_source(
                    ui,
                    &format!("{id_prefix}::damage_amount"),
                    "Amount:",
                    amount,
                );
                changed
            }
            RuleAction::HealEntity { target, amount } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::heal_target"));
                changed |= Self::edit_rule_int_source(
                    ui,
                    &format!("{id_prefix}::heal_amount"),
                    "Amount:",
                    amount,
                );
                changed
            }
            RuleAction::AddInventoryItem {
                target,
                item_id,
                count,
            } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::add_inv_target"));
                changed |= ui.text_edit_singleline(item_id).changed();
                changed |= ui.add(egui::DragValue::new(count).speed(1.0)).changed();
                changed
            }
            RuleAction::RemoveInventoryItem {
                target,
                item_id,
                count,
            } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::rem_inv_target"));
                changed |= ui.text_edit_singleline(item_id).changed();
                changed |= ui.add(egui::DragValue::new(count).speed(1.0)).changed();
                changed
            }
            RuleAction::SetEntityActive { target, active } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::active_target"));
                changed |= ui.checkbox(active, "Active").changed();
                changed
            }
            RuleAction::TeleportEntity {
                target,
                tile_x,
                tile_y,
            } => {
                let mut changed =
                    Self::edit_rule_target(ui, target, &format!("{id_prefix}::teleport_target"));
                changed |= Self::edit_rule_int_source(
                    ui,
                    &format!("{id_prefix}::tile_x"),
                    "Tile X:",
                    tile_x,
                );
                changed |= Self::edit_rule_int_source(
                    ui,
                    &format!("{id_prefix}::tile_y"),
                    "Tile Y:",
                    tile_y,
                );
                changed
            }
            RuleAction::SetFlag { flag, value } => {
                let mut changed = Self::edit_flag_name(ui, flag);
                changed |= Self::edit_rule_flag_value_source(
                    ui,
                    &format!("{id_prefix}::flag_value"),
                    value,
                );
                changed
            }
            RuleAction::IncrementFlag { flag, amount } => {
                let mut changed = Self::edit_flag_name(ui, flag);
                changed |= Self::edit_rule_int_source(
                    ui,
                    &format!("{id_prefix}::increment"),
                    "Amount:",
                    amount,
                );
                changed
            }
            RuleAction::ClearFlag { flag } => Self::edit_flag_name(ui, flag),
            RuleAction::SaveGame { slot } | RuleAction::LoadGame { slot } => {
                Self::edit_save_slot(ui, slot)
            }
            RuleAction::ShowUi { ui_id } | RuleAction::HideUi { ui_id } => {
                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.label("UI Id:");
                    let mut ui_id_value = ui_id.to_string();
                    if ui.text_edit_singleline(&mut ui_id_value).changed() {
                        *ui_id = ui_id_value.into();
                        changed = true;
                    }
                });
                changed
            }
            RuleAction::UpdateUiBinding {
                ui_id,
                binding_key,
                value,
            } => {
                let mut changed = false;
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
                changed |= Self::edit_rule_flag_value_source(
                    ui,
                    &format!("{id_prefix}::ui_binding_value"),
                    value,
                );
                changed
            }
        }
    }

    fn edit_flag_name(ui: &mut egui::Ui, flag: &mut String) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Flag:");
            changed |= ui.text_edit_singleline(flag).changed();
        });
        changed
    }

    fn edit_flag_value(ui: &mut egui::Ui, id_salt: &str, value: &mut FlagValue) -> bool {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum FlagValueKind {
            Bool,
            Int,
            String,
        }

        let mut changed = false;
        let current_kind = match value {
            FlagValue::Bool(_) => FlagValueKind::Bool,
            FlagValue::Int(_) => FlagValueKind::Int,
            FlagValue::String(_) => FlagValueKind::String,
        };
        let mut selected_kind = current_kind;
        ui.horizontal(|ui| {
            ui.label("Value Type:");
            egui::ComboBox::from_id_salt((id_salt, "kind"))
                .selected_text(match current_kind {
                    FlagValueKind::Bool => "Bool",
                    FlagValueKind::Int => "Int",
                    FlagValueKind::String => "String",
                })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(&mut selected_kind, FlagValueKind::Bool, "Bool")
                        .changed();
                    changed |= ui
                        .selectable_value(&mut selected_kind, FlagValueKind::Int, "Int")
                        .changed();
                    changed |= ui
                        .selectable_value(&mut selected_kind, FlagValueKind::String, "String")
                        .changed();
                });
        });
        if selected_kind != current_kind {
            *value = match selected_kind {
                FlagValueKind::Bool => FlagValue::Bool(false),
                FlagValueKind::Int => FlagValue::Int(0),
                FlagValueKind::String => FlagValue::String(String::new()),
            };
        }
        match value {
            FlagValue::Bool(value) => {
                ui.horizontal(|ui| {
                    ui.label("Value:");
                    changed |= ui.checkbox(value, "Enabled").changed();
                });
            }
            FlagValue::Int(value) => {
                ui.horizontal(|ui| {
                    ui.label("Value:");
                    changed |= ui.add(egui::DragValue::new(value).speed(1.0)).changed();
                });
            }
            FlagValue::String(value) => {
                ui.horizontal(|ui| {
                    ui.label("Value:");
                    changed |= ui.text_edit_singleline(value).changed();
                });
            }
        }
        changed
    }

    fn edit_rule_int_source(
        ui: &mut egui::Ui,
        id_salt: &str,
        label: &str,
        value: &mut RuleIntSource,
    ) -> bool {
        let mut changed = false;
        let is_expression = matches!(value, RuleIntSource::Expression { .. });
        let mut selected_expression = is_expression;
        ui.horizontal(|ui| {
            ui.label(label);
            egui::ComboBox::from_id_salt((id_salt, "mode"))
                .selected_text(if is_expression { "Expr" } else { "Literal" })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(&mut selected_expression, false, "Literal")
                        .changed();
                    changed |= ui
                        .selectable_value(&mut selected_expression, true, "Expression")
                        .changed();
                });
        });
        if selected_expression != is_expression {
            if selected_expression {
                value.set_expression(value.as_literal().unwrap_or_default().to_string());
            } else {
                value.set_literal(value.as_literal().unwrap_or_default());
            }
        }
        match value {
            RuleIntSource::Literal(literal) => {
                ui.horizontal(|ui| {
                    ui.label("Value:");
                    changed |= ui.add(egui::DragValue::new(literal).speed(1.0)).changed();
                });
            }
            RuleIntSource::Expression { expr } => {
                ui.horizontal(|ui| {
                    ui.label("Expr:");
                    changed |= ui.text_edit_singleline(expr).changed();
                });
            }
        }
        changed
    }

    fn edit_rule_vec2_source(
        ui: &mut egui::Ui,
        id_salt: &str,
        label: &str,
        value: &mut RuleVec2IntSource,
    ) -> bool {
        let mut changed = false;
        let is_expression = matches!(value, RuleVec2IntSource::Expression { .. });
        let mut selected_expression = is_expression;
        ui.horizontal(|ui| {
            ui.label(label);
            egui::ComboBox::from_id_salt((id_salt, "mode"))
                .selected_text(if is_expression { "Per Axis" } else { "Literal" })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(&mut selected_expression, false, "Literal")
                        .changed();
                    changed |= ui
                        .selectable_value(&mut selected_expression, true, "Per Axis")
                        .changed();
                });
        });
        if selected_expression != is_expression {
            if selected_expression {
                let [x, y] = value.as_literal().unwrap_or([0, 0]);
                value.set_expression(RuleIntSource::Literal(x), RuleIntSource::Literal(y));
            } else {
                value.set_literal(value.as_literal().unwrap_or([0, 0]));
            }
        }
        match value {
            RuleVec2IntSource::Literal(literal) => {
                ui.horizontal(|ui| {
                    ui.label("X:");
                    changed |= ui
                        .add(egui::DragValue::new(&mut literal[0]).speed(1.0))
                        .changed();
                    ui.label("Y:");
                    changed |= ui
                        .add(egui::DragValue::new(&mut literal[1]).speed(1.0))
                        .changed();
                });
            }
            RuleVec2IntSource::Expression { x, y } => {
                changed |= Self::edit_rule_int_source(ui, &format!("{id_salt}::x"), "X:", x);
                changed |= Self::edit_rule_int_source(ui, &format!("{id_salt}::y"), "Y:", y);
            }
        }
        changed
    }

    fn edit_rule_flag_value_source(
        ui: &mut egui::Ui,
        id_salt: &str,
        value: &mut RuleFlagValueSource,
    ) -> bool {
        let mut changed = false;
        let is_expression = matches!(value, RuleFlagValueSource::Expression { .. });
        let mut selected_expression = is_expression;
        ui.horizontal(|ui| {
            ui.label("Value Source:");
            egui::ComboBox::from_id_salt((id_salt, "source_mode"))
                .selected_text(if is_expression {
                    "Expression"
                } else {
                    "Literal"
                })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(&mut selected_expression, false, "Literal")
                        .changed();
                    changed |= ui
                        .selectable_value(&mut selected_expression, true, "Expression")
                        .changed();
                });
        });
        if selected_expression != is_expression {
            if selected_expression {
                value.set_expression(String::new());
            } else {
                value.set_literal(FlagValue::Bool(false));
            }
        }
        match value {
            RuleFlagValueSource::Literal(literal) => {
                changed |= Self::edit_flag_value(ui, &format!("{id_salt}::literal"), literal);
            }
            RuleFlagValueSource::Expression { expr } => {
                ui.horizontal(|ui| {
                    ui.label("Expr:");
                    changed |= ui.text_edit_singleline(expr).changed();
                });
            }
        }
        changed
    }

    fn edit_save_slot(ui: &mut egui::Ui, slot: &mut u8) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Slot:");
            let mut slot_i32 = (*slot).clamp(1, 3) as i32;
            if ui
                .add(egui::DragValue::new(&mut slot_i32).speed(1.0).range(1..=3))
                .changed()
            {
                *slot = slot_i32.clamp(1, 3) as u8;
                changed = true;
            }
        });
        changed
    }

    pub(super) fn edit_rule_target(
        ui: &mut egui::Ui,
        target: &mut RuleTarget,
        id_salt: &str,
    ) -> bool {
        let mut changed = false;
        egui::ComboBox::from_id_salt((id_salt, "kind"))
            .selected_text(match target {
                RuleTarget::Player => "Player",
                RuleTarget::Entity(_) => "Entity",
                RuleTarget::RuleOwner => "RuleOwner",
                RuleTarget::TriggerSelf => "TriggerSelf",
                RuleTarget::TriggerOther => "TriggerOther",
            })
            .show_ui(ui, |ui| {
                changed |= ui
                    .selectable_value(target, RuleTarget::Player, "Player")
                    .changed();
                let entity_label = match target {
                    RuleTarget::Entity(entity_id) => format!("Entity({})", entity_id),
                    RuleTarget::Player
                    | RuleTarget::RuleOwner
                    | RuleTarget::TriggerSelf
                    | RuleTarget::TriggerOther => "Entity(0)".to_string(),
                };
                if ui
                    .selectable_label(matches!(target, RuleTarget::Entity(_)), entity_label)
                    .clicked()
                    && !matches!(target, RuleTarget::Entity(_))
                {
                    *target = RuleTarget::Entity(0);
                    changed = true;
                }
                changed |= ui
                    .selectable_value(target, RuleTarget::TriggerSelf, "TriggerSelf")
                    .changed();
                changed |= ui
                    .selectable_value(target, RuleTarget::TriggerOther, "TriggerOther")
                    .changed();
                changed |= ui
                    .selectable_value(target, RuleTarget::RuleOwner, "RuleOwner")
                    .changed();
            });

        if let RuleTarget::Entity(entity_id) = target {
            let mut entity_id_i64 = *entity_id as i64;
            let id_changed = ui
                .add(
                    egui::DragValue::new(&mut entity_id_i64)
                        .speed(1.0)
                        .range(0_i64..=u32::MAX as i64),
                )
                .changed();
            if id_changed {
                *entity_id = entity_id_i64 as u32;
                changed = true;
            }
        }
        changed
    }

    pub(super) fn edit_rule_key(ui: &mut egui::Ui, key: &mut RuleKey, id_salt: &str) -> bool {
        let mut changed = false;
        egui::ComboBox::from_id_salt(id_salt)
            .selected_text(Self::key_label(*key))
            .show_ui(ui, |ui| {
                for candidate in [
                    RuleKey::Up,
                    RuleKey::Down,
                    RuleKey::Left,
                    RuleKey::Right,
                    RuleKey::DebugToggle,
                    RuleKey::Interact,
                    RuleKey::AttackPrimary,
                    RuleKey::AttackSecondary,
                    RuleKey::Inventory,
                    RuleKey::Pause,
                ] {
                    changed |= ui
                        .selectable_value(key, candidate, Self::key_label(candidate))
                        .changed();
                }
            });
        changed
    }

    pub(super) fn edit_entity_kind(
        ui: &mut egui::Ui,
        kind: &mut EntityKind,
        id_salt: &str,
    ) -> bool {
        let mut changed = false;
        egui::ComboBox::from_id_salt(id_salt)
            .selected_text(format!("{:?}", kind))
            .show_ui(ui, |ui| {
                for candidate in [
                    EntityKind::Player,
                    EntityKind::Npc,
                    EntityKind::Item,
                    EntityKind::Decoration,
                    EntityKind::Trigger,
                    EntityKind::Projectile,
                ] {
                    changed |= ui
                        .selectable_value(kind, candidate, format!("{:?}", candidate))
                        .changed();
                }
            });
        changed
    }

    pub(super) fn render_graph_selected_node_editor(
        ui: &mut egui::Ui,
        graph: &RuleGraph,
        node_badges: &HashMap<u64, String>,
        node_id: u64,
        scene_name: &str,
    ) -> Option<GraphCommand> {
        let Some(node_kind) = graph
            .nodes
            .iter()
            .find(|node| node.id == node_id)
            .map(|node| node.kind.clone())
        else {
            ui.label("Selected node no longer exists.");
            return None;
        };

        let display_label = Self::rule_graph_node_label(graph, node_badges, node_id)
            .unwrap_or_else(|| format!("node {node_id}"));
        ui.horizontal(|ui| {
            ui.monospace(display_label);
        });

        let mut command = None;
        ui.horizontal(|ui| {
            if ui.button("Disconnect All").clicked() {
                command = Some(GraphCommand::DisconnectNode(node_id));
            }
            if ui.button("Delete Node").clicked() {
                command = Some(GraphCommand::RemoveNode(node_id));
            }
        });

        ui.separator();

        match node_kind {
            RuleGraphNodeKind::Trigger(trigger) => {
                let mut trigger_value = trigger.clone();
                let mut kind = Self::graph_trigger_kind(trigger.clone());
                let kind_salt = format!("graph_canvas_trigger_kind::{scene_name}::{node_id}");
                egui::ComboBox::from_id_salt(kind_salt)
                    .selected_text(Self::graph_trigger_kind_label(kind))
                    .show_ui(ui, |ui| {
                        for candidate in [
                            GraphTriggerKind::Start,
                            GraphTriggerKind::Update,
                            GraphTriggerKind::PlayerMove,
                            GraphTriggerKind::Key,
                            GraphTriggerKind::Collision,
                            GraphTriggerKind::Damaged,
                            GraphTriggerKind::Death,
                            GraphTriggerKind::Trigger,
                            GraphTriggerKind::Interact,
                            GraphTriggerKind::DialogComplete,
                            GraphTriggerKind::TileEnter,
                            GraphTriggerKind::TileExit,
                        ] {
                            ui.selectable_value(
                                &mut kind,
                                candidate,
                                Self::graph_trigger_kind_label(candidate),
                            );
                        }
                    });
                if kind != Self::graph_trigger_kind(trigger.clone()) {
                    trigger_value = Self::graph_default_trigger(kind);
                }
                if let RuleTrigger::OnKey { key } = &mut trigger_value {
                    let key_salt = format!("graph_canvas_trigger_key::{scene_name}::{node_id}");
                    let _ = Self::edit_rule_key(ui, key, &key_salt);
                }
                if let RuleTrigger::OnInteract { mode, .. } = &mut trigger_value {
                    let interact_salt =
                        format!("graph_canvas_trigger_interact::{scene_name}::{node_id}");
                    egui::ComboBox::from_id_salt((interact_salt.as_str(), "mode"))
                        .selected_text(match mode {
                            InteractionMode::Overlap => "Overlap (Same Tile)",
                            InteractionMode::Adjacent => "Adjacent (Within Reach)",
                            InteractionMode::InFront => "In Front",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                mode,
                                InteractionMode::Overlap,
                                "Overlap (Same Tile)",
                            );
                            ui.selectable_value(
                                mode,
                                InteractionMode::Adjacent,
                                "Adjacent (Within Reach)",
                            );
                            ui.selectable_value(mode, InteractionMode::InFront, "In Front");
                        });
                }
                if let RuleTrigger::OnDialogComplete {
                    dialog_id,
                    outcome_id,
                } = &mut trigger_value
                {
                    ui.horizontal(|ui| {
                        ui.label("Dialog Id:");
                        let mut dialog_id_value = dialog_id.to_string();
                        if ui.text_edit_singleline(&mut dialog_id_value).changed() {
                            *dialog_id = dialog_id_value.into();
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Outcome Id:");
                        let _ = ui.text_edit_singleline(outcome_id);
                    });
                }
                if command.is_none() && trigger_value != trigger {
                    command = Some(GraphCommand::SetTrigger(node_id, trigger_value));
                }
            }
            RuleGraphNodeKind::Condition(condition) => {
                let mut edited_condition = condition.clone();
                let mut kind = Self::graph_condition_kind(&condition);
                let kind_salt = format!("graph_canvas_condition_kind::{scene_name}::{node_id}");
                egui::ComboBox::from_id_salt(kind_salt)
                    .selected_text(Self::graph_condition_kind_label(kind))
                    .show_ui(ui, |ui| {
                        for candidate in [
                            GraphConditionKind::Always,
                            GraphConditionKind::TargetExists,
                            GraphConditionKind::KeyHeld,
                            GraphConditionKind::EntityActive,
                            GraphConditionKind::HealthBelow,
                            GraphConditionKind::HealthAbove,
                            GraphConditionKind::TriggerOtherIsPlayer,
                            GraphConditionKind::EntityIsKind,
                            GraphConditionKind::TriggerOtherIsKind,
                            GraphConditionKind::EntityHasTag,
                            GraphConditionKind::TriggerOtherHasTag,
                            GraphConditionKind::HasInventoryItem,
                        ] {
                            ui.selectable_value(
                                &mut kind,
                                candidate,
                                Self::graph_condition_kind_label(candidate),
                            );
                        }
                    });
                if kind != Self::graph_condition_kind(&condition) {
                    edited_condition = Self::graph_default_condition(kind);
                }
                let _ = Self::edit_graph_condition_payload(
                    ui,
                    &mut edited_condition,
                    &format!("graph_canvas_condition_payload::{scene_name}::{node_id}"),
                );
                if command.is_none() && edited_condition != condition {
                    command = Some(GraphCommand::SetCondition(node_id, edited_condition));
                }
            }
            RuleGraphNodeKind::Action(action) => {
                let mut edited_action = action.clone();
                let mut kind = Self::graph_action_kind(&action);
                let kind_salt = format!("graph_canvas_action_kind::{scene_name}::{node_id}");
                egui::ComboBox::from_id_salt(kind_salt)
                    .selected_text(Self::graph_action_kind_label(kind))
                    .show_ui(ui, |ui| {
                        for candidate in [
                            GraphActionKind::PlaySound,
                            GraphActionKind::PlayMusic,
                            GraphActionKind::PlayAnimation,
                            GraphActionKind::SetVelocity,
                            GraphActionKind::Spawn,
                            GraphActionKind::DestroySelf,
                            GraphActionKind::SwitchScene,
                            GraphActionKind::DamageEntity,
                            GraphActionKind::HealEntity,
                            GraphActionKind::AddInventoryItem,
                            GraphActionKind::RemoveInventoryItem,
                            GraphActionKind::SetEntityActive,
                            GraphActionKind::TeleportEntity,
                        ] {
                            ui.selectable_value(
                                &mut kind,
                                candidate,
                                Self::graph_action_kind_label(candidate),
                            );
                        }
                    });
                if kind != Self::graph_action_kind(&action) {
                    edited_action = Self::graph_default_action(kind);
                }
                let _ = Self::edit_graph_action_payload(
                    ui,
                    &mut edited_action,
                    &format!("graph_canvas_action_payload::{scene_name}::{node_id}"),
                );
                if command.is_none() && edited_action != action {
                    command = Some(GraphCommand::SetAction(node_id, edited_action));
                }
            }
        }

        command
    }
}
