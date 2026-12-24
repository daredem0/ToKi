use super::*;

#[path = "rules_flat.rs"]
mod rules_flat;
#[path = "rules_graph/mod.rs"]
mod rules_graph;
#[path = "rules_support.rs"]
mod rules_support;

// Re-export types needed by rules_graph submodules
use super::RuleAudioChoices;
use super::RuleValidationIssue;

pub(super) struct SceneRulesEditorParams<'a> {
    pub(super) scene_name: &'a str,
    pub(super) rule_set: &'a mut RuleSet,
    pub(super) scenes: &'a [toki_core::Scene],
    pub(super) declared_flags: &'a [toki_core::project_runtime::ProjectFlagDefinition],
    pub(super) available_dialog_outcomes: &'a std::collections::BTreeMap<String, Vec<String>>,
    pub(super) config: Option<&'a EditorConfig>,
    pub(super) map_size: Option<(u32, u32)>,
}

impl InspectorSystem {
    pub(super) fn render_scene_rules_editor(
        ui: &mut egui::Ui,
        params: SceneRulesEditorParams<'_>,
    ) -> bool {
        let SceneRulesEditorParams {
            scene_name,
            rule_set,
            scenes,
            declared_flags,
            available_dialog_outcomes,
            config,
            map_size,
        } = params;
        let mut changed = false;
        let choices = crate::ui::editor_domain::ActionChoices {
            scenes,
            dialogs: available_dialog_outcomes,
            flags: declared_flags,
        };
        let validation_issues = choices.validate(rule_set);
        let audio_choices = Self::load_rule_audio_choices(config);

        ui.label("Visual Rules");
        ui.horizontal(|ui| {
            ui.label("Count:");
            ui.label(rule_set.rules.len().to_string());
        });

        if ui.button("➕ Add Rule").clicked() {
            let rule_id = Self::add_default_rule(rule_set);
            tracing::info!("Added rule '{}' to scene '{}'", rule_id, scene_name);
            changed = true;
        }

        if !validation_issues.is_empty() {
            ui.colored_label(
                egui::Color32::from_rgb(255, 210, 80),
                format!("⚠ {} validation issues", validation_issues.len()),
            );
        }

        if rule_set.rules.is_empty() {
            ui.label("No rules configured");
            return changed;
        }

        let mut pending_command = None;
        for (rule_index, rule) in rule_set.rules.iter_mut().enumerate() {
            let outcome = Self::render_rule_editor(
                ui,
                rule,
                rules_flat::RuleEditorContext {
                    focused: false,
                    scene_name,
                    rule_index,
                    validation_issues: &validation_issues,
                    audio_choices: &audio_choices,
                    choices,
                    map_size,
                },
            );
            changed |= outcome.changed;
            if pending_command.is_none() {
                pending_command = outcome.command;
            }
        }

        if let Some(command) = pending_command {
            let previous = rule_set.clone();
            Self::apply_rule_command(rule_set, command);
            changed |= previous != *rule_set;
        }
        changed
    }

    fn apply_rule_command(rules: &mut RuleSet, command: RuleEditorCommand) -> Option<usize> {
        match command {
            RuleEditorCommand::Remove(i) => Self::remove_rule(rules, i),
            RuleEditorCommand::Duplicate(i) => Self::duplicate_rule(rules, i),
            RuleEditorCommand::MoveUp(i) => Self::move_rule_up(rules, i),
            RuleEditorCommand::MoveDown(i) => Self::move_rule_down(rules, i),
        }
    }

    pub(in crate::ui) fn append_rule(editor: &mut EditorUI, scene: &str) -> Option<String> {
        let before = editor.get_scene(scene)?.rules.clone();
        let mut after = before.clone();
        let id = Self::add_default_rule(&mut after);
        crate::ui::editor_ui::edit_scene_rules(editor, scene, before, after).then_some(id)
    }

    pub(in crate::ui) fn edit_one_rule(
        ui: &mut egui::Ui,
        editor: &mut EditorUI,
        name: &str,
        index: usize,
        flags: &[toki_core::project_runtime::ProjectFlagDefinition],
        config: Option<&EditorConfig>,
    ) -> Option<String> {
        let room = editor.scenes.iter().position(|s| s.name == name)?;
        let before = &editor.scenes[room].rules;
        let mut rule = before.rules.get(index)?.clone();
        let choices = crate::ui::editor_domain::ActionChoices {
            scenes: &editor.scenes,
            dialogs: &editor.project.available_dialog_outcomes,
            flags,
        };
        let outcome = Self::render_rule_editor(
            ui,
            &mut rule,
            rules_flat::RuleEditorContext {
                focused: true,
                scene_name: name,
                rule_index: index,
                choices,
                validation_issues: &choices.validate(before),
                audio_choices: &Self::load_rule_audio_choices(config),
                map_size: Self::rule_map_size(editor, room),
            },
        );
        if !outcome.changed && outcome.command.is_none() {
            return Some(rule.id);
        }
        let mut next = before.clone();
        next.rules[index] = rule;
        let selected = match outcome.command {
            Some(command) => Self::apply_rule_command(&mut next, command),
            None => Some(index),
        };
        let id = selected
            .and_then(|i| next.rules.get(i))
            .map(|r| r.id.clone());
        let old_id = before.rules[index].id.clone();
        if crate::ui::editor_ui::edit_scene_rules(editor, name, before.clone(), next) {
            id
        } else {
            Some(old_id)
        }
    }
}

fn rule_hints(ui: &mut egui::Ui, rule: &Rule) {
    let links = crate::editor_services::rule_links::Links::inspect(rule);
    for warning in &links.warnings {
        ui.colored_label(ui.visuals().warn_fg_color, warning);
    }
    if matches!(
        rule.trigger,
        RuleTrigger::OnKey { .. } | RuleTrigger::OnInteract { .. }
    ) || rule
        .conditions
        .iter()
        .any(|c| matches!(c, RuleCondition::KeyHeld { .. }))
    {
        ui.small("E is held for interactions. Space requests a primary attack. Use OnDamaged to react to a hit.");
    }
    if matches!(
        rule.trigger,
        RuleTrigger::OnDeath { .. } | RuleTrigger::OnDamaged { .. }
    ) {
        ui.small("Self is the victim. Other is the attacker, if one exists.");
    }
    if matches!(rule.trigger, RuleTrigger::OnInteract { .. }) {
        ui.small("Self is the interactor. Other is the object being used.");
    }
}

fn compiled_node_hints(ui: &mut egui::Ui, graph: &crate::rule_graph::RuleGraph, selected: u64) {
    use crate::rule_graph::RulePart;
    let mut hits = Vec::new();
    let Ok(rules) = graph.compile_with_origins(|i, node, part| {
        if node == selected {
            hits.push((i, part));
        }
    }) else {
        return;
    };
    hits.sort_by_key(|(i, _)| {
        let rule = &rules.rules[*i];
        (std::cmp::Reverse(rule.priority), &rule.id)
    });
    let consumers = |ui: &mut egui::Ui| {
        for &(i, part) in &hits {
            let rule = &rules.rules[i];
            let part = match part {
                RulePart::Trigger => "Trigger".into(),
                RulePart::Condition(n) => {
                    format!("Condition {} of {}", n + 1, rule.conditions.len())
                }
                RulePart::Action(n) => format!("Action {} of {}", n + 1, rule.actions.len()),
            };
            ui.label(format!("{} · priority {} · {part}", rule.id, rule.priority));
            rule_hints(ui, rule);
        }
    };
    if hits.len() > 1 {
        ui.collapsing(format!("Used by {} rules", hits.len()), consumers);
    } else {
        consumers(ui);
    }
    ui.small("All conditions run before actions. For each trigger, priority descends and ties use rule ID.");
}

#[test]
fn inspecting_an_unconditional_rule_does_not_insert_an_always_condition() {
    let ctx = egui::Context::default();
    let scene: toki_core::Scene = serde_json::from_str(include_str!(
        "../../../../../example_project/StarfallFerry/scenes/03_TwoBells.json"
    ))
    .unwrap();
    let mut rules = scene.rules.clone();
    rules.rules.retain(|r| r.id == "sink_16");
    assert_eq!(rules.rules.len(), 1);
    let original = rules.clone();
    ctx.data_mut(|d| {
        d.insert_temp(
            crate::ui::playtest::focus_id(&scene.name, "sink_16"),
            crate::rule_graph::RulePart::Action(1),
        )
    });
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let changed = InspectorSystem::render_scene_rules_editor(
                ui,
                SceneRulesEditorParams {
                    scene_name: &scene.name,
                    rule_set: &mut rules,
                    scenes: std::slice::from_ref(&scene),
                    declared_flags: &[],
                    available_dialog_outcomes: &Default::default(),
                    config: None,
                    map_size: None,
                },
            );
            assert_eq!(rules, original);
            assert!(!changed);
        });
    });
}

#[test]
fn the_single_rule_editor_keeps_empty_or_duplicate_ids_in_a_local_draft() {
    let mut editor = EditorUI::new();
    let scene: toki_core::Scene = serde_json::from_str(include_str!(
        "../../../../../example_project/StarfallFerry/scenes/03_TwoBells.json"
    ))
    .unwrap();
    let name = scene.name.clone();
    let first = scene.rules.rules[0].id.clone();
    let other = scene.rules.rules[1].id.clone();
    editor.load_scenes_from_project(vec![scene]);
    let ctx = egui::Context::default();
    let id = egui::Id::new(("edit-rule-id", &name, &first));
    let frame = |editor: &mut EditorUI, events: Vec<egui::Event>| {
        let _ = ctx.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    InspectorSystem::edit_one_rule(ui, editor, &name, 0, &[], None);
                });
            },
        );
    };
    frame(&mut editor, vec![]);
    let key = |key, modifiers| egui::Event::Key {
        key,
        modifiers,
        physical_key: None,
        pressed: true,
        repeat: false,
    };
    for (candidate, expected) in [
        ("", first.as_str()),
        (&other, first.as_str()),
        ("new_name", "new_name"),
    ] {
        ctx.memory_mut(|m| m.request_focus(id));
        frame(
            &mut editor,
            vec![
                key(egui::Key::A, egui::Modifiers::COMMAND),
                key(egui::Key::Backspace, egui::Modifiers::NONE),
                egui::Event::Text(candidate.into()),
            ],
        );
        assert_eq!(editor.scenes[0].rules.rules[0].id, first);
        frame(
            &mut editor,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        assert_eq!(editor.scenes[0].rules.rules[0].id, expected);
    }
    assert!(crate::editor_services::commands::undo(&mut editor, None));
    assert_eq!(editor.scenes[0].rules.rules[0].id, first);
    assert!(!crate::editor_services::commands::can_undo(&editor));
}

#[test]
fn a_shared_node_keeps_the_editor_controls_above_the_list_of_consumers() {
    let scene: toki_core::Scene = serde_json::from_str(include_str!(
        "../../../../../example_project/StarfallFerry/scenes/10_LastCrossing.json"
    ))
    .unwrap();
    let graph = crate::rule_graph::RuleGraph::from_rule_set(&scene.rules);
    let mut target = None;
    graph
        .compile_with_origins(|i, node, part| {
            if graph.chains[i].rule_id == "retry" && part == crate::rule_graph::RulePart::Action(0)
            {
                target = Some(node);
            }
        })
        .unwrap();
    let _ = egui::Context::default().run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.set_width(290.);
            let start = ui.cursor().min.y;
            compiled_node_hints(ui, &graph, target.unwrap());
            assert!(
                ui.cursor().min.y - start < 160.,
                "36 rules push the editor out of reach"
            );
        });
    });
}
