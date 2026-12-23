use toki_core::{rules::*, FlagValue};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guarded_visit_reset_keeps_shared_and_detached_nodes_after_save_and_reopen() {
        use crate::{
            editor_services::{commands, documents},
            project::ProjectManager,
            ui::{editor_ui, EditorUI},
        };
        let dir = crate::test_support::example("Bellwake");
        let mut manager = ProjectManager::new();
        manager.open_project(dir.path().to_owned()).unwrap();
        let mut ui = EditorUI::new();
        ui.scenes = manager.load_scenes().unwrap();
        let room = "02_Mosswalk";
        let scene = ui.scenes.iter_mut().find(|s| s.name == room).unwrap();
        scene.rules = serde_json::from_str(
            r#"{"rules":[
            {"id":"timer","trigger":"OnUpdate","actions":[{"ClearFlag":{"flag":"won"}}]},
            {"id":"other","trigger":"OnStart","actions":[{"ClearFlag":{"flag":"won"}}]}]}"#,
        )
        .unwrap();
        let before = scene.rules.clone();
        let mut graph = crate::rule_graph::RuleGraph::from_rule_set(&before);
        let id = graph.add_condition_node(RuleCondition::Always).unwrap();
        graph.set_node_position(id, [3., 77.]).unwrap();
        editor_ui::set_rule_graph_for_scene(&mut ui, room.to_owned(), graph.clone());
        let mut after = before.clone();
        VisitReset {
            values: vec![("won".into(), FlagValue::Int(0))],
            guards: vec!["timer".into()],
        }
        .apply(&mut after)
        .unwrap();
        assert!(editor_ui::edit_scene_rules(
            &mut ui,
            room,
            before,
            after.clone()
        ));
        assert!(commands::undo(&mut ui, None));
        assert_eq!(editor_ui::rule_graph_for_scene(&ui, room), Some(&graph));
        assert!(commands::redo(&mut ui, None));
        let docs = documents::working(&ui, manager.current_project.as_ref().unwrap()).unwrap();
        manager.save_current_project(docs).unwrap();
        manager.open_project(dir.path().to_owned()).unwrap();
        let saved = &manager
            .current_project
            .as_ref()
            .unwrap()
            .metadata
            .editor
            .rule_graph_drafts[room];
        assert_eq!(saved.to_rule_set().unwrap(), after);
        assert!(saved
            .nodes
            .iter()
            .any(|node| node.id == id && node.position == [3., 77.]));
        let path = |graph: &crate::rule_graph::RuleGraph, index: usize| {
            graph
                .chain_node_sequence(graph.chains[index].trigger_node_id)
                .unwrap()
        };
        assert_eq!(path(saved, 0).last(), path(&graph, 0).last());
        assert_eq!(path(saved, 1), path(&graph, 1));
    }

    #[test]
    fn warn_when_a_return_resets_the_counter_but_keeps_defeated_monsters_gone() {
        let mut room: toki_core::Scene = serde_json::from_str(include_str!(
            "../../../../example_project/Bellwake/scenes/02_Mosswalk.json"
        ))
        .unwrap();
        assert!(counter_resets(&room, &room.rules, false).is_empty());
        assert_eq!(
            counter_resets(&room, &room.rules, true),
            [("won".to_owned(), "enter_battle".to_owned())]
        );
        room.entity_mut(54).unwrap().persistent_across_saves = true;
        assert_eq!(counter_resets(&room, &room.rules, false).len(), 1);
        let reset = room
            .rules
            .rules
            .iter_mut()
            .find(|r| r.id == "enter_battle")
            .unwrap();
        reset.conditions = vec![RuleCondition::EntryReason {
            any_of: vec![EntryReason::Start],
        }];
        assert!(counter_resets(&room, &room.rules, true).is_empty());
    }

    #[test]
    fn reset_on_visit_inserts_a_guard_before_a_timer_and_keeps_other_actions() {
        let mut rules = RuleSet {
            rules: vec![Rule {
                id: "countdown".into(),
                enabled: true,
                priority: 0,
                log_enabled: false,
                once: false,
                trigger: RuleTrigger::OnUpdate,
                conditions: vec![RuleCondition::FlagGreaterThan {
                    flag: "timer".into(),
                    value: 0,
                }],
                actions: vec![RuleAction::IncrementFlag {
                    flag: "timer".into(),
                    amount: RuleIntSource::Literal(-1),
                }],
            }],
        };
        let reset = VisitReset {
            values: vec![
                ("timer".into(), FlagValue::Int(0)),
                ("won".into(), FlagValue::Int(0)),
            ],
            guards: vec!["countdown".into()],
        };
        reset.apply(&mut rules).unwrap();
        assert_eq!(rules.rules.len(), 2);
        assert!(matches!(rules.rules[1].trigger, RuleTrigger::OnStart));
        assert_eq!(rules.rules[1].actions.len(), 2);
        assert_eq!(
            rules.rules[0].conditions[0],
            RuleCondition::EntryReason {
                any_of: vec![EntryReason::Restore, EntryReason::Later]
            }
        );
        assert_eq!(rules.rules[0].conditions.len(), 2);
        assert_eq!(rules.rules[0].actions.len(), 1);
    }
}

#[derive(Default, Clone)]
struct VisitReset {
    values: Vec<(String, FlagValue)>,
    guards: Vec<String>,
}
impl VisitReset {
    fn apply(&self, rules: &mut RuleSet) -> Result<(), String> {
        if self.values.is_empty() {
            return Err("Choose a flag to reset".into());
        }
        let mut id = "reset_on_visit".to_string();
        let mut suffix = 1;
        while rules.rules.iter().any(|r| r.id == id) {
            suffix += 1;
            id = format!("reset_on_visit_{suffix}");
        }
        let guard = RuleCondition::EntryReason {
            any_of: EntryReason::RESUME.to_vec(),
        };
        for r in &mut rules.rules {
            if r.trigger == RuleTrigger::OnUpdate
                && self.guards.contains(&r.id)
                && !r.conditions.contains(&guard)
            {
                r.conditions.insert(0, guard.clone());
            }
        }
        let actions = self
            .values
            .iter()
            .map(|(name, v)| RuleAction::SetFlag {
                flag: name.clone(),
                value: RuleFlagValueSource::Literal(v.clone()),
            })
            .collect();
        rules.rules.push(Rule {
            id,
            enabled: true,
            priority: 0,
            log_enabled: false,
            once: false,
            trigger: RuleTrigger::OnStart,
            conditions: vec![RuleCondition::EntryReason {
                any_of: EntryReason::VISIT.to_vec(),
            }],
            actions,
        });
        Ok(())
    }
}

pub fn entry_picker(ui: &mut egui::Ui, any_of: &mut Vec<EntryReason>) -> bool {
    let mut changed = false;
    ui.label("Allow any checked moment");
    ui.horizontal_wrapped(|ui| {
        use EntryReason::*;
        for (reason, label) in [
            (Start, "Project start"),
            (Transition, "Room change"),
            (Restore, "Slot restore"),
            (Later, "Later ticks"),
        ] {
            let mut selected = any_of.contains(&reason);
            if ui.checkbox(&mut selected, label).changed() {
                if selected {
                    any_of.push(reason);
                } else {
                    any_of.retain(|v| *v != reason);
                }
                changed = true;
            }
        }
    });
    if any_of.is_empty() {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            "No moment can pass this condition.",
        );
    }
    changed
}

/// Warn about a possible conflict. The editor cannot know what gate or
/// optional reward a counter controls, so never change the author's rules.
fn counter_resets(
    scene: &toki_core::Scene,
    rules: &RuleSet,
    persistent: bool,
) -> Vec<(String, String)> {
    use std::collections::BTreeSet;
    let enabled = rules.rules.iter().filter(|r| r.enabled);
    let mut counters = BTreeSet::new();
    for rule in enabled.clone() {
        let RuleTrigger::OnDeath { entity } = rule.trigger else {
            continue;
        };
        let kept = persistent
            || matches!(entity, Some(RuleTarget::Entity(id))
            if scene.entity(id).is_some_and(|e| e.persistent_across_saves));
        if kept {
            for action in &rule.actions {
                if let RuleAction::IncrementFlag { flag, .. } = action {
                    counters.insert(flag);
                }
            }
        }
    }
    let mut conflicts = BTreeSet::new();
    for rule in enabled {
        if rule.trigger != RuleTrigger::OnStart || rule.conditions.iter().any(|c| {
            matches!(c, RuleCondition::EntryReason { any_of } if !any_of.contains(&EntryReason::Transition))
        }) {
            continue;
        }
        for action in &rule.actions {
            match action {
                RuleAction::SetFlag {
                    flag,
                    value: RuleFlagValueSource::Literal(_),
                }
                | RuleAction::ClearFlag { flag }
                    if counters.contains(flag) =>
                {
                    conflicts.insert((flag.clone(), rule.id.clone()));
                }
                _ => {}
            }
        }
    }
    conflicts.into_iter().collect()
}

fn rule_link(ui: &mut egui::Ui, scene: &str, id: &str, label: String) {
    if ui.link(label).clicked() {
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                super::playtest::focus_id(scene, id),
                super::playtest::Part::Trigger,
            )
        });
    }
}

fn visit_summary(ui: &mut egui::Ui, scene: &toki_core::Scene, rules: &RuleSet, persistent: bool) {
    use crate::editor_services::rule_links::Links;

    ui.label("The game starts with the authored room, starting inventory and flag defaults. Inventory and flags carry over between rooms.");
    ui.strong(if persistent {
        "Room persistence is on. A return visit keeps the previous room state."
    } else {
        "Room persistence is off. Only entities marked persistent keep their changes on return."
    });
    for (flag, id) in counter_resets(scene, rules, persistent) {
        ui.colored_label(ui.visuals().warn_fg_color, format!(
            "Defeated enemies can stay gone while {flag} resets on return. Check whether the player can still reach the required count."
        ));
        rule_link(ui, &scene.name, &id, format!("Review {id}"));
    }
    ui.label("Loading a slot restores the visit, player, inventory and flags. OnStart runs again. Entry reason tells these cases apart for one tick.");
    ui.collapsing("Room entities", |ui| {
        for entity in scene.entities() {
            let behavior = if persistent || entity.persistent_across_saves {
                "keep"
            } else {
                "reset"
            };
            ui.label(format!(
                "{} #{} · {behavior} on return",
                entity.category, entity.id
            ));
        }
    });
    ui.collapsing("Rules that change state", |ui| {
        for rule in &rules.rules {
            let links = Links::inspect(rule);
            if links.flag_writes.is_empty() && links.writes.is_empty() && links.items.is_empty() {
                continue;
            }
            rule_link(
                ui,
                &scene.name,
                &rule.id,
                format!("{} · {:?}", rule.id, rule.trigger),
            );
            let keys = links
                .flag_writes
                .iter()
                .chain(&links.items)
                .cloned()
                .chain(links.writes.iter().map(|id| format!("#{id}")))
                .collect::<Vec<_>>();
            ui.small(keys.join(", "));
        }
    });
}

impl VisitReset {
    fn choose_flags(
        &mut self,
        ui: &mut egui::Ui,
        flags: &[toki_core::project_runtime::ProjectFlagDefinition],
    ) {
        self.values
            .retain(|(n, _)| flags.iter().any(|f| &f.id == n));
        if flags.is_empty() {
            ui.small("Declare a project flag first.");
        }
        for flag in flags {
            let mut on = self.values.iter().any(|(n, _)| n == &flag.id);
            ui.horizontal(|ui| {
                if ui.checkbox(&mut on, &flag.id).changed() {
                    if on {
                        self.values
                            .push((flag.id.clone(), flag.default_value.clone()));
                    } else {
                        self.values.retain(|(n, _)| n != &flag.id);
                    }
                }
                if let Some((_, value)) = self.values.iter_mut().find(|(n, _)| n == &flag.id) {
                    match value {
                        FlagValue::Bool(b) => ui.checkbox(b, "On"),
                        FlagValue::Int(n) => ui.add(egui::DragValue::new(n)),
                        FlagValue::String(s) => ui.text_edit_singleline(s),
                    };
                }
            });
        }
    }

    fn can_guard(&self, rule: &Rule) -> bool {
        rule.trigger == RuleTrigger::OnUpdate
            && rule.actions.iter().any(|action| match action {
                RuleAction::IncrementFlag { flag, .. } | RuleAction::SetFlag { flag, .. } => {
                    self.values.iter().any(|(name, _)| name == flag)
                }
                _ => false,
            })
    }

    fn choose_guards(&mut self, ui: &mut egui::Ui, rules: &RuleSet) {
        let eligible: Vec<_> = rules
            .rules
            .iter()
            .filter(|r| self.can_guard(r))
            .map(|r| &r.id)
            .collect();
        self.guards.retain(|id| eligible.contains(&id));
        for id in eligible {
            let mut on = self.guards.contains(id);
            if ui
                .checkbox(&mut on, format!("Skip {id} during reset"))
                .changed()
            {
                if on {
                    self.guards.push(id.clone());
                } else {
                    self.guards.retain(|n| n != id);
                }
            }
        }
    }
}

pub fn visit_section(
    ui: &mut egui::Ui,
    scene: &toki_core::Scene,
    rules: &mut RuleSet,
    flags: &[toki_core::project_runtime::ProjectFlagDefinition],
    persistent: bool,
) -> bool {
    let mut changed = false;
    ui.collapsing("Room state and reset on visit", |ui| {
        visit_summary(ui, scene, rules, persistent);
        ui.separator();
        ui.strong("Reset on visit");
        ui.small("Reset selected flags at project start and on room changes. Guard countdowns so they skip the reset tick and continue after a load.");
        let key = ui.make_persistent_id(("reset-visit", &scene.name));
        let mut reset = ui.ctx().data(|d| d.get_temp::<VisitReset>(key)).unwrap_or_default();
        reset.choose_flags(ui, flags);
        reset.choose_guards(ui, rules);
        if ui.add_enabled(!reset.values.is_empty(), egui::Button::new("Add reset and guards")).clicked() {
            changed = reset.apply(rules).is_ok();
            reset = Default::default();
        }
        ui.ctx().data_mut(|d| d.insert_temp(key, reset));
    });
    changed
}
