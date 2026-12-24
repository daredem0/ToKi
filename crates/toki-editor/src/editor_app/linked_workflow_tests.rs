//! Exercise the real session, journal and history against disposable game copies.
use super::*;
use crate::{
    editor_services::{
        behavior::Blueprint,
        behaviors::{self, Edit, Proposal, Value},
        commands,
    },
    rule_graph::RuleGraph,
    test_support::example,
    ui::{editor_ui, EditorUI},
};
use toki_core::rules::{Rule, RuleAction, RuleCondition};

const BELLS: &str = "03_TwoBells";
const ROSE: &str = "06_Rebloom";

fn rule<'a>(ui: &'a EditorUI, room: &str, id: &str) -> &'a Rule {
    ui.get_scene(room)
        .unwrap()
        .rules
        .rules
        .iter()
        .find(|r| r.id == id)
        .unwrap()
}
fn cost(ui: &EditorUI, room: &str, entity: u32) -> i32 {
    let RuleAction::IncrementFlag {
        amount: toki_core::rules::RuleIntSource::Literal(amount),
        ..
    } = rule(ui, room, &format!("splash_{entity}")).actions[0]
    else {
        panic!()
    };
    amount
}
fn prepare(app: &EditorApp, edit: Edit) -> anyhow::Result<Proposal> {
    let project = app.core.project_manager.current_project.as_ref().unwrap();
    behaviors::preview(&app.tabs.ui, project, edit)
}
fn apply(app: &mut EditorApp, plan: Proposal) -> anyhow::Result<()> {
    let project = app.core.project_manager.current_project.as_ref().unwrap();
    plan.apply(&mut app.tabs.ui, project)
}
fn perform(app: &mut EditorApp, edit: Edit) {
    let plan = prepare(app, edit).unwrap();
    apply(app, plan).unwrap();
}

fn extract(app: &mut EditorApp, room: &str, actors: &[u32], name: &str) -> u64 {
    let scene = app.tabs.ui.get_scene(room).unwrap();
    let project = app.core.project_manager.current_project.as_ref().unwrap();
    let grid = behaviors::grid(project, scene).unwrap();
    let mut recipe = Blueprint::capture(scene, actors, grid).unwrap();
    recipe.name = name.into();
    perform(app, Edit::Extract(Box::new(recipe)));
    *app.tabs
        .ui
        .project
        .behaviors
        .library()
        .definitions
        .keys()
        .next_back()
        .unwrap()
}

fn candidates(app: &EditorApp, definition: u64, rooms: &[&str]) -> behaviors::Scan {
    let project = app.core.project_manager.current_project.as_ref().unwrap();
    behaviors::scan(&app.tabs.ui, project, definition, rooms).unwrap()
}

fn link_three(app: &mut EditorApp) -> (u64, u64, u64, u64) {
    let def = extract(app, BELLS, &[16], "Sinking Pad");
    let scan = candidates(app, def, &[BELLS, ROSE]);
    let selected = scan
        .matches
        .into_iter()
        .filter(|m| matches!((m.scene.as_str(), m.host()), (BELLS, 17) | (ROSE, 16)))
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 2);
    perform(
        app,
        Edit::Adopt {
            definition: def,
            selected,
        },
    );
    let library = app.tabs.ui.project.behaviors.library();
    let instance = |name: &str, entity: u32| library.for_entity(name, entity).next().unwrap().0;
    let key = library.definitions[&def]
        .parameters()
        .into_iter()
        .find(|p| p.value == Value::Integer(1))
        .unwrap()
        .id;
    (def, key, instance(BELLS, 17), instance(BELLS, 16))
}

#[test]
fn one_shared_penalty_skips_a_local_override_a_detached_copy_and_the_manual_retry() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let ui = &mut app.tabs.ui;
        let old = ui.get_scene(ROSE).unwrap().rules.clone();
        let retry = rule(ui, ROSE, "retry").clone();
        let rose = rule(ui, ROSE, "bloom_33").clone();
        let mut graph = RuleGraph::from_rule_set(&old);
        let draft = graph.add_condition_node(RuleCondition::Always).unwrap();
        graph.set_node_position(draft, [300., 249.]).unwrap();
        editor_ui::set_rule_graph_for_scene(ui, ROSE.into(), graph.clone());
        let (definition, field, other, detached) = link_three(&mut app);
        assert_eq!(app.tabs.ui.get_scene(ROSE).unwrap().rules, old);
        perform(
            &mut app,
            Edit::Override {
                instance: other,
                field,
                value: Some(Value::Integer(3)),
            },
        );
        perform(&mut app, Edit::Detach(detached));
        let proposal = prepare(
            &app,
            Edit::Default {
                definition,
                field,
                value: Value::Integer(5),
            },
        )
        .unwrap();
        assert_eq!(proposal.changes.len(), 1);
        assert_eq!(proposal.skipped.len(), 1);
        assert_eq!(cost(&app.tabs.ui, ROSE, 16), 1);
        apply(&mut app, proposal).unwrap();
        let ui = &mut app.tabs.ui;
        assert_eq!(
            [cost(ui, ROSE, 16), cost(ui, BELLS, 17), cost(ui, BELLS, 16)],
            [5, 3, 1]
        );
        assert_eq!(rule(ui, ROSE, "retry"), &retry);
        assert_eq!(rule(ui, ROSE, "bloom_33"), &rose);
        let edited = editor_ui::rule_graph_for_scene(ui, ROSE).unwrap();
        assert_eq!(
            edited
                .nodes
                .iter()
                .find(|n| n.id == draft)
                .unwrap()
                .position,
            [300., 249.]
        );
        assert_eq!(
            edited.to_rule_set().unwrap(),
            ui.get_scene(ROSE).unwrap().rules
        );
        assert!(commands::undo(ui, None));
        assert_eq!(ui.get_scene(ROSE).unwrap().rules, old);
        assert_eq!(editor_ui::rule_graph_for_scene(ui, ROSE), Some(&graph));
        assert_eq!(cost(ui, BELLS, 17), 3);
        assert!(commands::redo(ui, None));
        app.save_working_project().unwrap();
        let reopened = opened(dir.path());
        let ui = &reopened.tabs.ui;
        assert_eq!(
            [cost(ui, ROSE, 16), cost(ui, BELLS, 17), cost(ui, BELLS, 16)],
            [5, 3, 1]
        );
        assert_eq!(ui.project.behaviors.library().instances.len(), 2);
        assert!(!ui.project.behaviors.is_dirty());
        assert_eq!(rule(ui, ROSE, "retry"), &retry);
        assert_eq!(rule(ui, ROSE, "bloom_33"), &rose);
    })
}

#[test]
fn discovery_never_links_missing_ambiguous_or_unapproved_rules() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let room = app
            .tabs
            .ui
            .scenes
            .iter_mut()
            .find(|s| s.name == BELLS)
            .unwrap();
        let rules = &mut room.rules.rules;
        let RuleAction::IncrementFlag { amount, .. } = &mut rules
            .iter_mut()
            .find(|r| r.id == "splash_17")
            .unwrap()
            .actions[0]
        else {
            panic!()
        };
        amount.set_literal(7);
        rules.retain(|r| r.id != "sink_18");
        let mut duplicate = rules.iter().find(|r| r.id == "splash_19").unwrap().clone();
        duplicate.id = "an_identical_duplicate".into();
        rules.push(duplicate);
        rules.iter_mut().find(|r| r.id == "sink_20").unwrap().id = "arbitrary_rule_name".into();
        let original = room.rules.clone();
        let definition = extract(&mut app, BELLS, &[16], "Sinking Pad");
        let scan = candidates(&app, definition, &[BELLS]);
        let exact = scan.matches.iter().find(|m| m.host() == 20).unwrap();
        assert!(exact.overrides.is_empty());
        let different = scan.matches.iter().find(|m| m.host() == 17).unwrap();
        assert_eq!(
            different.overrides.values().collect::<Vec<_>>(),
            [&Value::Integer(7)]
        );
        assert!(scan
            .exclusions
            .iter()
            .any(|e| e.host == Some(18) && e.reason.contains("missing")));
        assert!(scan
            .exclusions
            .iter()
            .any(|e| e.host == Some(19) && e.reason.contains("ambiguous")));
        assert!(!scan
            .matches
            .iter()
            .any(|m| matches!(m.host(), 16 | 18 | 19)));
        assert!(scan
            .matches
            .iter()
            .all(|m| m.rules.values().all(|id| id != "retry")));
        let selected = vec![exact.clone(), different.clone()];
        let preview = prepare(
            &app,
            Edit::Adopt {
                definition,
                selected: selected.clone(),
            },
        )
        .unwrap();
        drop(preview);
        assert_eq!(app.tabs.ui.project.behaviors.library().instances.len(), 1);
        perform(
            &mut app,
            Edit::Adopt {
                definition,
                selected,
            },
        );
        assert_eq!(app.tabs.ui.project.behaviors.library().instances.len(), 3);
        assert_eq!(app.tabs.ui.get_scene(BELLS).unwrap().rules, original);
        assert!(commands::undo(&mut app.tabs.ui, None));
        assert_eq!(app.tabs.ui.project.behaviors.library().instances.len(), 1);
        assert_eq!(app.tabs.ui.get_scene(BELLS).unwrap().rules, original);
    })
}

#[test]
fn cancel_or_a_stale_impact_review_never_changes_a_single_target() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let (definition, field, _, _) = link_three(&mut app);
        app.save_working_project().unwrap();
        let edit = || Edit::Default {
            definition,
            field,
            value: Value::Integer(2),
        };
        drop(prepare(&app, edit()).unwrap());
        assert!(!app.has_pending_work());
        let plan = prepare(&app, edit()).unwrap();
        let before = app.tabs.ui.command_history.undo_len();
        let idx = app
            .tabs
            .ui
            .scenes
            .iter()
            .position(|s| s.name == ROSE)
            .unwrap();
        let rule_idx = app.tabs.ui.scenes[idx]
            .rules
            .rules
            .iter()
            .position(|r| r.id == "splash_16")
            .unwrap();
        app.tabs.ui.scenes[idx].rules.rules[rule_idx].priority += 1;
        assert!(apply(&mut app, plan).is_err());
        assert!(prepare(&app, edit()).is_err());
        assert_eq!(cost(&app.tabs.ui, BELLS, 16), 1);
        app.tabs.ui.scenes[idx].rules.rules[rule_idx].priority -= 1;
        for path in ["scenes/06_Rebloom.json", behaviors::FILE, "project.toml"] {
            let path = dir.path().join(path);
            let plan = prepare(&app, edit()).unwrap();
            let text = fs::read_to_string(&path).unwrap();
            fs::write(&path, format!("{text}\n")).unwrap();
            assert!(apply(&mut app, plan).is_err(), "{}", path.display());
            assert_eq!(cost(&app.tabs.ui, BELLS, 16), 1);
            assert_eq!(app.tabs.ui.command_history.undo_len(), before);
            fs::write(&path, text).unwrap();
        }
    })
}

#[test]
fn an_explicit_equal_override_survives_reload_until_reset_and_a_missing_file_is_optional() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let (definition, field, instance, _) = link_three(&mut app);
        perform(
            &mut app,
            Edit::Override {
                instance,
                field,
                value: Some(Value::Integer(1)),
            },
        );
        app.save_working_project().unwrap();
        let mut app = opened(dir.path());
        perform(
            &mut app,
            Edit::Default {
                definition,
                field,
                value: Value::Integer(4),
            },
        );
        assert_eq!(cost(&app.tabs.ui, BELLS, 17), 1);
        perform(
            &mut app,
            Edit::Override {
                instance,
                field,
                value: None,
            },
        );
        assert_eq!(cost(&app.tabs.ui, BELLS, 17), 4);
        app.save_working_project().unwrap();
        fs::remove_file(dir.path().join(behaviors::FILE)).unwrap();
        let mut detached = opened(dir.path());
        assert_eq!(cost(&detached.tabs.ui, BELLS, 17), 4);
        assert!(detached
            .tabs
            .ui
            .project
            .behaviors
            .library()
            .instances
            .is_empty());
        detached.save_working_project().unwrap();
        assert!(!dir.path().join(behaviors::FILE).exists());
    })
}

#[test]
fn adopting_all_217_ferry_pairs_preserves_the_original_scene_bytes_and_undo_after_save() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let before = crate::test_support::files_in(&dir.path().join("scenes"));
        let definition = extract(&mut app, BELLS, &[16], "Sinking Pad");
        let rooms = app
            .tabs
            .ui
            .scenes
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>();
        let scan = candidates(&app, definition, &rooms);
        assert!(scan.exclusions.is_empty(), "{:?}", scan.exclusions);
        assert_eq!(scan.matches.len(), 216);
        assert!(scan.matches.iter().all(|m| m.overrides.is_empty()));
        perform(
            &mut app,
            Edit::Adopt {
                definition,
                selected: scan.matches,
            },
        );
        let library = app.tabs.ui.project.behaviors.library();
        assert_eq!(library.instances.len(), 217);
        let rooms = library
            .instances
            .values()
            .map(|i| i.scene.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(rooms.len(), 9);
        assert_eq!(
            library
                .instances
                .values()
                .map(|i| i.rules.len())
                .sum::<usize>(),
            434
        );
        app.save_working_project().unwrap();
        assert!(before == crate::test_support::files_in(&dir.path().join("scenes")));
        assert!(!app.has_pending_work());
        let reopened = opened(dir.path());
        assert_eq!(
            reopened.tabs.ui.project.behaviors.library().instances.len(),
            217
        );
        assert!(commands::undo(&mut app.tabs.ui, None));
        app.save_working_project().unwrap();
        assert_eq!(
            opened(dir.path())
                .tabs
                .ui
                .project
                .behaviors
                .library()
                .instances
                .len(),
            1
        );
        assert!(commands::redo(&mut app.tabs.ui, None));
        app.save_working_project().unwrap();
        assert_eq!(
            opened(dir.path())
                .tabs
                .ui
                .project
                .behaviors
                .library()
                .instances
                .len(),
            217
        );
        assert!(before == crate::test_support::files_in(&dir.path().join("scenes")));
    })
}

#[test]
fn a_corrupt_or_newer_library_remains_untouched_and_concrete_rules_still_load() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let path = dir.path().join(behaviors::FILE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        for text in [
            "{",
            r#"{"version":50,"definitions":{},"instances":{},"next_id":1}"#,
        ] {
            fs::write(&path, text).unwrap();
            let mut app = opened(dir.path());
            assert!(app.tabs.ui.project.behaviors.error().is_some());
            assert_eq!(cost(&app.tabs.ui, ROSE, 16), 1);
            let scene = app.tabs.ui.get_scene(ROSE).unwrap();
            let p = app.core.project_manager.current_project.as_ref().unwrap();
            let recipe =
                Blueprint::capture(scene, &[16], behaviors::grid(p, scene).unwrap()).unwrap();
            assert!(prepare(&app, Edit::Extract(Box::new(recipe))).is_err());
            app.save_working_project().unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), text);
        }
    })
}

fn place(
    app: &mut EditorApp,
    definition: u64,
    room: &str,
    x: i32,
    y: i32,
    dock: Option<&str>,
) -> u32 {
    let mut dest = crate::editor_services::behavior::Placement::at(glam::IVec2::new(x, y));
    dest.dock = dock.map(str::to_owned);
    perform(
        app,
        Edit::Place {
            definition,
            room: room.into(),
            dest: Box::new(dest),
        },
    );
    app.tabs
        .ui
        .project
        .behaviors
        .library()
        .instances
        .values()
        .next_back()
        .unwrap()
        .host()
}

#[test]
fn placing_a_pad_binds_the_room_tile_and_dock_and_leaves_the_rose_external() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let definition = extract(&mut app, BELLS, &[16], "Sinking Pad");
        let before = app.tabs.ui.get_scene(ROSE).unwrap().rules.clone();
        let id = place(&mut app, definition, ROSE, 6, 6, Some("dock"));
        let ui = &mut app.tabs.ui;
        let instance = ui
            .project
            .behaviors
            .library()
            .for_entity(ROSE, id)
            .next()
            .unwrap()
            .1;
        let splash = rule(ui, ROSE, &instance.rules["splash_16"]);
        assert_eq!(splash.trigger.tile_coordinates(), Some((6, 6)));
        assert!(
            matches!(&splash.actions[2],RuleAction::SwitchScene{scene_name,spawn_point_id,..} if scene_name.as_str()==ROSE&&spawn_point_id=="dock")
        );
        assert!(crate::editor_services::rule_links::Links::inspect(splash).mentions(id));
        assert_eq!(
            ui.get_scene(ROSE).unwrap().rules.rules[..before.rules.len()],
            before.rules
        );
        assert!(commands::undo(ui, None));
        assert_eq!(ui.get_scene(ROSE).unwrap().rules, before);
        assert!(ui.get_scene(ROSE).unwrap().entity(id).is_none());
        assert!(commands::redo(ui, None));
        app.save_working_project().unwrap();
        let app = opened(dir.path());
        assert_eq!(
            app.tabs
                .ui
                .project
                .behaviors
                .library()
                .for_entity(ROSE, id)
                .count(),
            1
        );
    })
}

#[test]
fn mosswalk_links_a_sprout_and_its_inactive_reward_without_owning_the_victory_threshold() {
    isolated(|| {
        let dir = example("Bellwake");
        let room = "02_Mosswalk";
        let mut app = opened(dir.path());
        let gate = rule(&app.tabs.ui, room, "open_road").clone();
        let definition = extract(&mut app, room, &[54, 55], "Sprout and shell");
        let scan = candidates(&app, definition, &[room]);
        let second = scan.matches.into_iter().find(|i| i.host() == 56).unwrap();
        assert_eq!(second.actors, [56, 57]);
        perform(
            &mut app,
            Edit::Adopt {
                definition,
                selected: vec![second],
            },
        );
        let host = place(&mut app, definition, room, 8, 7, None);
        let params = app.tabs.ui.project.behaviors.library().definitions[&definition].parameters();
        let damage = params
            .iter()
            .find(|p| p.label.contains("pulse") && p.label.contains("Damage"))
            .unwrap()
            .id;
        let count = params
            .iter()
            .find(|p| p.value == Value::Count(1))
            .unwrap()
            .id;
        perform(
            &mut app,
            Edit::Default {
                definition,
                field: damage,
                value: Value::Integer(14),
            },
        );
        perform(
            &mut app,
            Edit::Default {
                definition,
                field: count,
                value: Value::Count(4),
            },
        );
        app.save_working_project().unwrap();
        let app = opened(dir.path());
        let ui = &app.tabs.ui;
        let scene = ui.get_scene(room).unwrap();
        assert_eq!(rule(ui, room, "open_road"), &gate);
        for id in [54, 56, host] {
            let i = ui
                .project
                .behaviors
                .library()
                .for_entity(room, id)
                .next()
                .unwrap()
                .1;
            assert_eq!(i.rules.len(), 4);
            let loot = i.actors[1];
            assert!(!scene.entity(loot).unwrap().active);
            assert_eq!(scene.components().pickup(loot).unwrap().count, 4);
            let reward = rule(ui, room, &i.rules["sprout_54_reward"]);
            assert!(crate::editor_services::rule_links::Links::inspect(reward)
                .writes
                .contains(&loot));
            let hit = rule(ui, room, &i.rules["sprout_54_pulse"]);
            assert!(
                matches!(&hit.actions[0],RuleAction::DamageEntity{amount,..} if amount.as_literal()==Some(14))
            );
            let shot = rule(ui, room, &i.rules["sprout_54_shot"]);
            assert!(crate::editor_services::rule_links::Links::inspect(shot)
                .reads
                .contains(&id));
        }
    })
}

#[test]
fn flag_rename_updates_templates_bindings_and_recorded_revisions_in_one_undo() {
    isolated(|| {
        use crate::editor_services::flags::{self, FlagOperation};
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let (definition, field, _, _) = link_three(&mut app);
        let ui = &mut app.tabs.ui;
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        let rename = FlagOperation::Rename {
            from: "retries".into(),
            to: "falls".into(),
        };
        let preview = flags::preview(ui, project, rename).unwrap();
        assert!(preview.sites.iter().any(|s| s.contains(behaviors::FILE)));
        flags::confirm(ui, project, preview).unwrap();
        let has = |ui: &EditorUI, flag: &str| {
            ui.project.behaviors.library().definitions[&definition]
                .recipe
                .candidates
                .iter()
                .any(|rule| {
                    crate::editor_services::rule_links::Links::inspect(rule)
                        .flag_writes
                        .contains(flag)
                })
        };
        assert!(has(ui, "falls"));
        assert!(commands::undo(ui, Some(project)));
        assert!(has(ui, "retries"));
        assert!(commands::redo(ui, Some(project)));
        app.save_working_project().unwrap();
        let mut app = opened(dir.path());
        perform(
            &mut app,
            Edit::Default {
                definition,
                field,
                value: Value::Integer(8),
            },
        );
        assert!(
            matches!(&rule(&app.tabs.ui,ROSE,"splash_16").actions[0],RuleAction::IncrementFlag{flag,..} if flag=="falls")
        );
        assert_eq!(cost(&app.tabs.ui, ROSE, 16), 8);
    })
}

#[test]
fn linked_objects_and_rules_require_detachment_for_destructive_local_edits() {
    isolated(|| {
        use crate::ui::undo_redo::{EditorCommand, IndexedEntity};
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let (_, _, _, instance) = link_three(&mut app);
        let ui = &mut app.tabs.ui;
        let scene = ui.get_scene(BELLS).unwrap();
        let remove = EditorCommand::remove_entities(
            BELLS,
            vec![IndexedEntity {
                index: scene.entity_index(16).unwrap(),
                entity: scene.stored_entity(16).unwrap(),
            }],
        );
        let before = scene.rules.clone();
        let mut after = before.clone();
        after.rules.retain(|r| r.id != "splash_16");
        let history = ui.command_history.undo_len();
        assert!(!editor_ui::edit_scene_rules(
            ui,
            BELLS,
            before.clone(),
            after.clone()
        ));
        assert!(!commands::execute(ui, remove.clone()));
        assert_eq!(ui.command_history.undo_len(), history);
        assert!(ui
            .project
            .error
            .as_ref()
            .unwrap()
            .to_lowercase()
            .contains("detach"));
        ui.project.error = None;
        perform(&mut app, Edit::Detach(instance));
        assert!(editor_ui::edit_scene_rules(
            &mut app.tabs.ui,
            BELLS,
            before,
            after
        ));
        assert!(commands::execute(&mut app.tabs.ui, remove));
    })
}

#[test]
fn a_linked_move_carries_its_tile_rules_while_an_independent_copy_stays_local() {
    isolated(|| {
        use crate::editor_services::behavior::{self, Placement};
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let (definition, field, _, _) = link_three(&mut app);
        let scene = app.tabs.ui.get_scene(ROSE).unwrap();
        let rose = rule(&app.tabs.ui, ROSE, "bloom_33").clone();
        let grid = behaviors::grid(
            app.core.project_manager.current_project.as_ref().unwrap(),
            scene,
        )
        .unwrap();
        let recipe = Blueprint::capture(scene, &[16], grid).unwrap();
        let mut dest = Placement::at(glam::IVec2::new(4, 4));
        let copy = recipe.preview(scene, grid, &dest).unwrap();
        let id = copy.ids[&16];
        behavior::commit(&mut app.tabs.ui, copy).unwrap();
        assert_eq!(
            app.tabs
                .ui
                .project
                .behaviors
                .library()
                .for_entity(ROSE, id)
                .count(),
            0
        );
        dest.tile = glam::IVec2::new(6, 4);
        dest.moving = true;
        let moved = recipe
            .preview(app.tabs.ui.get_scene(ROSE).unwrap(), grid, &dest)
            .unwrap();
        behavior::commit(&mut app.tabs.ui, moved).unwrap();
        assert!(commands::undo(&mut app.tabs.ui, None));
        assert_eq!(
            rule(&app.tabs.ui, ROSE, "splash_16")
                .trigger
                .tile_coordinates(),
            Some((10, 2))
        );
        assert!(commands::redo(&mut app.tabs.ui, None));
        perform(
            &mut app,
            Edit::Default {
                definition,
                field,
                value: Value::Integer(6),
            },
        );
        app.save_working_project().unwrap();
        let app = opened(dir.path());
        let ui = &app.tabs.ui;
        assert_eq!(
            rule(ui, ROSE, "splash_16").trigger.tile_coordinates(),
            Some((6, 4))
        );
        assert_eq!(
            rule(ui, ROSE, "sink_16").trigger.tile_coordinates(),
            Some((6, 4))
        );
        assert_eq!(rule(ui, ROSE, "bloom_33"), &rose);
        assert_eq!(cost(ui, ROSE, 16), 6);
        assert!(
            matches!(&rule(ui,ROSE,"splash_16_copy_1").actions[0],RuleAction::IncrementFlag{amount,..} if amount.as_literal()==Some(1))
        );
    })
}

fn overview_text(ui: &mut EditorUI) -> Vec<String> {
    use crate::ui::{
        editor_ui::{CenterPanelTab, SceneEditorSubView},
        panels::PanelSystem,
    };
    ui.set_active_tab(CenterPanelTab::SceneGraph);
    ui.rule_graph_context_mut().graph.sub_view = SceneEditorSubView::Overview;
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(920., 1000.),
        )),
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |frame| {
            PanelSystem::render_scene_graph(frame, ui, &[], None);
        });
    });
    output
        .shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_room_overview_collapses_35_linked_pads_and_keeps_ten_room_rules_visible() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let definition = extract(&mut app, BELLS, &[16], "Sinking Pad");
        let room = "10_LastCrossing";
        let selected = candidates(&app, definition, &[room]).matches;
        perform(
            &mut app,
            Edit::Adopt {
                definition,
                selected,
            },
        );
        let ui = &mut app.tabs.ui;
        ui.active_scene = Some(room.into());
        let history = ui.command_history.undo_len();
        let text = overview_text(ui);
        assert!(
            text.iter()
                .any(|t| t.contains("35 instances") && t.contains("Sinking Pad")),
            "{text:?}"
        );
        assert!(text.iter().any(|t| t.contains("10 room rules")), "{text:?}");
        assert!(text.iter().any(|t| t.contains("retry")), "{text:?}");
        assert!(!text.iter().any(|t| t.contains("splash_")));
        assert_eq!(ui.command_history.undo_len(), history);
        assert_eq!(ui.get_scene(room).unwrap().rules.rules.len(), 80);
    })
}

/// Uses actual egui input and rendered labels. No window server is required.
fn panel_frame(
    app: &mut EditorApp,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
) -> Vec<(String, egui::Pos2)> {
    let input = egui::RawInput {
        events,
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1250., 920.),
        )),
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| {
        if app.tabs.ui.behavior.has_pending_placement() {
            let project = app.core.project_manager.current_project.as_ref().unwrap();
            let scene = app
                .tabs
                .ui
                .active_scene
                .as_deref()
                .and_then(|n| app.tabs.ui.get_scene(n))
                .unwrap();
            let grid = behaviors::grid(project, scene).unwrap();
            crate::ui::behavior::show(ctx, &mut app.tabs.ui, Some(&project.path), Some(grid));
        }
        crate::ui::behaviors::show(
            ctx,
            &mut app.tabs.ui,
            app.core.project_manager.current_project.as_ref(),
        );
    });
    output
        .shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            egui::Shape::Text(t) => {
                Some((t.galley.text().to_owned(), t.pos + t.galley.size() * 0.5))
            }
            _ => None,
        })
        .collect()
}

fn press(app: &mut EditorApp, ctx: &egui::Context, label: &str) {
    panel_frame(app, ctx, vec![]);
    let buttons = panel_frame(app, ctx, vec![]);
    let pos = buttons
        .iter()
        .find(|(t, _)| t == label)
        .unwrap_or_else(|| panic!("Missing {label} in {buttons:?}"))
        .1;
    for pressed in [true, false] {
        panel_frame(
            app,
            ctx,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
}

#[test]
fn the_instance_inspector_defaults_to_local_edits_and_review_cancel_is_inert() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let (_, _, _, instance) = link_three(&mut app);
        let history = app.tabs.ui.command_history.undo_len();
        let ctx = egui::Context::default();
        app.tabs.ui.behavior_links.open_instance(instance);
        press(&mut app, &ctx, "Override");
        press(&mut app, &ctx, "Review override");
        press(&mut app, &ctx, "Cancel");
        assert_eq!(app.tabs.ui.command_history.undo_len(), history);
        press(&mut app, &ctx, "Review override");
        press(&mut app, &ctx, "Apply changes");
        assert_eq!(app.tabs.ui.command_history.undo_len(), history + 1);
        let library = app.tabs.ui.project.behaviors.library();
        assert_eq!(library.instances[&instance].overrides.len(), 1);
        assert!(library
            .instances
            .iter()
            .filter(|(k, _)| **k != instance)
            .all(|(_, i)| i.overrides.is_empty()));
        press(&mut app, &ctx, "Reset to default");
        press(&mut app, &ctx, "Apply changes");
        assert!(app.tabs.ui.project.behaviors.library().instances[&instance]
            .overrides
            .is_empty());
    })
}

#[test]
fn linked_placement_preserves_attached_scene_data_through_undo_redo_and_reopen() {
    isolated(|| {
        use toki_core::lighting::{Light, SceneLighting};
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let scene = app
            .tabs
            .ui
            .scenes
            .iter_mut()
            .find(|s| s.name == BELLS)
            .unwrap();
        scene.lighting = Some(SceneLighting {
            lights: vec![Light {
                attachment: Some(16),
                id: "firefly".into(),
                position: [1, -4],
                ..Default::default()
            }],
            ..Default::default()
        });
        let definition = extract(&mut app, BELLS, &[16], "Lit pad");
        let host = place(&mut app, definition, ROSE, 6, 6, Some("dock"));
        let attached = |ui: &EditorUI| {
            ui.get_scene(ROSE)
                .unwrap()
                .lighting
                .as_ref()
                .is_some_and(|l| {
                    l.lights
                        .iter()
                        .any(|light| light.attachment == Some(host) && light.position == [1, -4])
                })
        };
        assert!(attached(&app.tabs.ui));
        assert!(commands::undo(&mut app.tabs.ui, None));
        assert!(!attached(&app.tabs.ui));
        assert!(commands::redo(&mut app.tabs.ui, None));
        assert!(attached(&app.tabs.ui));
        app.save_working_project().unwrap();
        assert!(attached(&opened(dir.path()).tabs.ui));
    })
}

#[test]
fn detaching_requires_a_current_review_even_though_it_leaves_concrete_rules_untouched() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let (_, _, instance, _) = link_three(&mut app);
        app.save_working_project().unwrap();
        let reviewed = prepare(&app, Edit::Detach(instance)).unwrap();
        let scene = app
            .tabs
            .ui
            .scenes
            .iter_mut()
            .find(|s| s.name == BELLS)
            .unwrap();
        scene.rules.rules[0].priority += 1;
        let before = app.tabs.ui.command_history.undo_len();
        assert!(apply(&mut app, reviewed).is_err());
        assert_eq!(app.tabs.ui.command_history.undo_len(), before);
        assert!(app
            .tabs
            .ui
            .project
            .behaviors
            .library()
            .instances
            .contains_key(&instance));
        let path = dir.path().join("scenes/03_TwoBells.json");
        let reviewed = prepare(&app, Edit::Detach(instance)).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        fs::write(&path, format!("{text}\n")).unwrap();
        assert!(apply(&mut app, reviewed).is_err());
        assert_eq!(app.tabs.ui.command_history.undo_len(), before);
    })
}

#[test]
fn a_room_without_a_map_does_not_hide_valid_adoption_candidates_elsewhere() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let definition = extract(&mut app, BELLS, &[16], "Sinking Pad");
        app.tabs
            .ui
            .scenes
            .iter_mut()
            .find(|s| s.name == ROSE)
            .unwrap()
            .maps
            .clear();
        let scan = candidates(&app, definition, &[ROSE, BELLS]);
        assert!(!scan.matches.is_empty());
        assert!(scan.matches.iter().all(|i| i.scene == BELLS));
        assert!(scan
            .exclusions
            .iter()
            .any(|e| e.scene == ROSE && e.reason.contains("map")));
    })
}

#[test]
fn matching_and_review_keep_a_game_wide_adoption_readable_by_room() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let definition = extract(&mut app, BELLS, &[16], "Sinking Pad");
        app.tabs.ui.active_scene = Some(BELLS.into());
        let ui = &mut app.tabs.ui;
        let instance = ui
            .project
            .behaviors
            .library()
            .for_entity(BELLS, 16)
            .next()
            .unwrap()
            .0;
        ui.behavior_links.open_instance(instance);
        let history = ui.command_history.undo_len();
        let ctx = egui::Context::default();
        for button in [
            "Edit shared defaults",
            "Find copies",
            "All rooms",
            "Find matches",
        ] {
            press(&mut app, &ctx, button);
        }
        let text = panel_frame(&mut app, &ctx, vec![]);
        assert!(
            text.iter()
                .any(|(t, _)| t.contains("10_LastCrossing · 35 exact")),
            "No room summary"
        );
        assert!(!text.iter().any(|(t, _)| t.contains("#18    Exact")));
        press(&mut app, &ctx, "Select exact only");
        press(&mut app, &ctx, "Review 216 links");
        panel_frame(&mut app, &ctx, vec![]);
        let text = panel_frame(&mut app, &ctx, vec![]);
        assert!(text
            .iter()
            .any(|(t, _)| t.starts_with("10_LastCrossing · 35") && t.contains("Link 2 rules")));
        assert!(!text.iter().any(|(t, _)| t.starts_with("#18 · Link")));
        press(&mut app, &ctx, "Cancel");
        assert_eq!(app.tabs.ui.command_history.undo_len(), history);
        press(&mut app, &ctx, "Review 216 links");
        press(&mut app, &ctx, "Apply changes");
        assert_eq!(app.tabs.ui.command_history.undo_len(), history + 1);
        assert_eq!(app.tabs.ui.project.behaviors.library().instances.len(), 217);
        verify_game_wide_change(&mut app, definition, instance);
    });
}

fn verify_game_wide_change(app: &mut EditorApp, definition: u64, instance: u64) {
    let field = app.tabs.ui.project.behaviors.library().definitions[&definition]
        .parameters()
        .into_iter()
        .find(|p| p.value == Value::Integer(1))
        .unwrap()
        .id;
    perform(
        app,
        Edit::Override {
            instance,
            field,
            value: Some(Value::Integer(7)),
        },
    );
    let before = app.tabs.ui.scenes.clone();
    let plan = prepare(
        app,
        Edit::Default {
            definition,
            field,
            value: Value::Integer(3),
        },
    )
    .unwrap();
    assert_eq!((plan.changes.len(), plan.skipped.len()), (216, 1));
    apply(app, plan).unwrap();
    app.save_working_project().unwrap();
    let project = app.core.project_manager.current_project.as_ref().unwrap();
    let reloaded = opened(&project.path);
    let links = reloaded.tabs.ui.project.behaviors.library();
    assert_eq!(links.instances.len(), 217);
    let mut changed = 0;
    for old in &before {
        let now = reloaded.tabs.ui.get_scene(&old.name).unwrap();
        let mut expected = old.rules.clone();
        for rule in &mut expected.rules {
            if let Some((id, _)) = links.owner(&old.name, &rule.id) {
                if id != instance {
                    if let Some(RuleAction::IncrementFlag { amount, .. }) = rule.actions.first_mut()
                    {
                        amount.set_literal(3);
                        changed += 1;
                    }
                }
            }
        }
        assert_eq!(now.rules, expected);
    }
    assert_eq!(changed, 216);
    assert_eq!(cost(&reloaded.tabs.ui, BELLS, 16), 7);
    assert!(commands::undo(&mut app.tabs.ui, None));
    app.save_working_project().unwrap();
    let project = app.core.project_manager.current_project.as_ref().unwrap();
    let rollback = opened(&project.path);
    for old in before {
        assert_eq!(
            rollback.tabs.ui.get_scene(&old.name).unwrap().rules,
            old.rules
        );
    }
}

#[test]
fn cancel_restores_the_selected_objects_and_rules_for_extraction_and_placement() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let project = app.core.project_manager.current_project.as_ref().unwrap();
        let grid = behaviors::grid(project, app.tabs.ui.get_scene(BELLS).unwrap()).unwrap();
        let ui = &mut app.tabs.ui;
        ui.active_scene = Some(BELLS.into());
        ui.set_selection(editor_ui::Selection::Entity(16));
        assert!(crate::ui::behavior::begin(ui, grid, None));
        let ctx = egui::Context::default();
        for button in ["Create linked behaviour", "Cancel"] {
            press(&mut app, &ctx, button);
        }
        assert!(app.tabs.ui.behavior.has_pending_placement());
        assert!(!app.has_pending_work());
        for button in [
            "Create linked behaviour",
            "Apply changes",
            "Edit shared defaults",
            "Place linked",
            "Review placement",
            "Cancel",
        ] {
            press(&mut app, &ctx, button);
        }
        assert!(app.tabs.ui.behavior.has_pending_placement());
        assert_eq!(app.tabs.ui.project.behaviors.library().instances.len(), 1);
        press(&mut app, &ctx, "Review placement");
        press(&mut app, &ctx, "Apply changes");
        assert!(!app.tabs.ui.behavior.has_pending_placement());
        assert_eq!(app.tabs.ui.project.behaviors.library().instances.len(), 2);
    })
}

#[test]
fn local_field_labels_use_the_actual_rule_ids_of_the_selected_instance() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let (_, _, second, _) = link_three(&mut app);
        app.tabs.ui.behavior_links.open_instance(second);
        let ctx = egui::Context::default();
        panel_frame(&mut app, &ctx, vec![]);
        let labels = panel_frame(&mut app, &ctx, vec![]);
        assert!(labels
            .iter()
            .any(|(t, _)| t.contains("splash_17 · Increment retries")));
        assert!(!labels
            .iter()
            .any(|(t, _)| t.contains("splash_16 · Increment retries")));
    })
}

#[test]
fn the_same_checks_apply_to_shared_and_local_values_as_to_an_independent_rule() {
    isolated(|| {
        let dir = example("Bellwake");
        let mut app = opened(dir.path());
        let room = "02_Mosswalk";
        let definition = extract(&mut app, room, &[54, 55], "Sprout and shell");
        let links = app.tabs.ui.project.behaviors.library();
        let instance = links.for_entity(room, 54).next().unwrap().0;
        let field = links.definitions[&definition]
            .parameters()
            .into_iter()
            .find(|p| p.label.contains("pulse") && p.label.contains("Damage"))
            .unwrap()
            .id;
        let history = app.tabs.ui.command_history.undo_len();
        for bad in [
            Value::Integer(-1),
            Value::Integer(0),
            Value::Formula("entity.987.health".into()),
            Value::Formula("4 *".into()),
            Value::Sound("drop".into()),
        ] {
            let shared = Edit::Default {
                definition,
                field,
                value: bad.clone(),
            };
            let local = Edit::Override {
                instance,
                field,
                value: Some(bad.clone()),
            };
            assert!(prepare(&app, shared).is_err(), "shared {bad:?}");
            assert!(prepare(&app, local).is_err(), "local {bad:?}");
        }
        assert_eq!(app.tabs.ui.command_history.undo_len(), history);
        perform(
            &mut app,
            Edit::Override {
                instance,
                field,
                value: Some(Value::Formula("entity.54.health + 1".into())),
            },
        );
        app.save_working_project().unwrap();
        let reopened = opened(dir.path());
        assert!(reopened.tabs.ui.project.behaviors.error().is_none());
    })
}

#[test]
fn a_new_map_grid_in_the_working_copy_invalidates_preview_before_save() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let (definition, field, _, _) = link_three(&mut app);
        let edit = || Edit::Default {
            definition,
            field,
            value: Value::Integer(2),
        };
        let plan = prepare(&app, edit()).unwrap();
        let map_name = app.tabs.ui.get_scene(ROSE).unwrap().maps[0].to_owned();
        let path = toki_core::project_assets::tilemap_file_path(dir.path(), &map_name);
        let mut tilemap = toki_core::assets::tilemap::TileMap::load_from_file(path).unwrap();
        tilemap.tile_size.x *= 2;
        let state = crate::ui::editor_context::map_state_mut(&mut app.tabs.ui);
        state.active_map = Some(map_name.to_string());
        state.pending_tilemap_sync = Some(tilemap);
        state.dirty = true;
        assert!(apply(&mut app, plan).is_err());
        assert!(prepare(&app, edit()).is_err());
        assert_eq!(cost(&app.tabs.ui, BELLS, 16), 1);
    })
}

#[test]
fn a_linked_exit_requires_a_valid_destination_through_confirmation() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let scene = app
            .tabs
            .ui
            .scenes
            .iter_mut()
            .find(|s| s.name == BELLS)
            .unwrap();
        let splash = scene
            .rules
            .rules
            .iter_mut()
            .find(|r| r.id == "splash_16")
            .unwrap();
        let RuleAction::SwitchScene { scene_name, .. } = &mut splash.actions[2] else {
            panic!()
        };
        *scene_name = ROSE.into();
        let (definition, field) = {
            let definition = extract(&mut app, BELLS, &[16], "Return to rose");
            let field = app.tabs.ui.project.behaviors.library().definitions[&definition]
                .parameters()
                .into_iter()
                .find(|p| p.value == Value::Integer(1))
                .unwrap()
                .id;
            (definition, field)
        };
        let edit = || Edit::Default {
            definition,
            field,
            value: Value::Integer(4),
        };
        let plan = prepare(&app, edit()).unwrap();
        let dest = app
            .tabs
            .ui
            .scenes
            .iter_mut()
            .find(|s| s.name == ROSE)
            .unwrap();
        dest.anchors.clear();
        assert!(apply(&mut app, plan).is_err());
        assert!(prepare(&app, edit()).is_err());
        assert_eq!(cost(&app.tabs.ui, BELLS, 16), 1);
    })
}

#[test]
fn discovery_excludes_an_unfinished_graph_and_can_still_adopt_the_other_rooms() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let definition = extract(&mut app, BELLS, &[16], "Sinking Pad");
        let mut draft = RuleGraph::from_rule_set(&app.tabs.ui.get_scene(ROSE).unwrap().rules);
        draft.chains[0].priority += 1;
        editor_ui::set_rule_graph_for_scene(&mut app.tabs.ui, ROSE.into(), draft.clone());
        let scan = candidates(&app, definition, &[ROSE, BELLS]);
        assert!(!scan.matches.is_empty());
        assert!(scan.matches.iter().all(|i| i.scene == BELLS));
        assert!(scan
            .exclusions
            .iter()
            .any(|e| e.scene == ROSE && e.reason.contains("draft")));
        perform(
            &mut app,
            Edit::Adopt {
                definition,
                selected: scan.matches,
            },
        );
        assert_eq!(
            editor_ui::rule_graph_for_scene(&app.tabs.ui, ROSE),
            Some(&draft)
        );
    })
}

#[test]
fn an_override_cannot_hide_a_broken_default_for_future_placements() {
    isolated(|| {
        let dir = example("Bellwake");
        let mut app = opened(dir.path());
        let room = "02_Mosswalk";
        let definition = extract(&mut app, room, &[54, 55], "Sprout");
        let links = app.tabs.ui.project.behaviors.library();
        let instance = links.for_entity(room, 54).next().unwrap().0;
        let field = links.definitions[&definition]
            .parameters()
            .into_iter()
            .find(|p| p.label.contains("Damage"))
            .unwrap()
            .id;
        perform(
            &mut app,
            Edit::Override {
                instance,
                field,
                value: Some(Value::Integer(8)),
            },
        );
        let invalid = || Edit::Default {
            definition,
            field,
            value: Value::Integer(-1),
        };
        assert!(
            prepare(&app, invalid()).is_err(),
            "all instances have local settings"
        );
        perform(&mut app, Edit::Detach(instance));
        assert!(prepare(&app, invalid()).is_err(), "no instances left");
    })
}

#[test]
fn discovery_binds_a_unique_return_anchor_and_excludes_two_plausible_returns() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        let definition = extract(&mut app, BELLS, &[16], "Sinking Pad");
        let room = app
            .tabs
            .ui
            .scenes
            .iter_mut()
            .find(|s| s.name == ROSE)
            .unwrap();
        let mut jetty = room.get_anchor("dock").unwrap().clone();
        jetty.id = "jetty".into();
        room.anchors.push(jetty);
        let change_anchor = |rule: &mut Rule| {
            let RuleAction::SwitchScene { spawn_point_id, .. } = &mut rule.actions[2] else {
                panic!()
            };
            *spawn_point_id = "jetty".into();
        };
        let rules = &mut room.rules.rules;
        change_anchor(rules.iter_mut().find(|r| r.id == "splash_16").unwrap());
        let mut second = rules.iter().find(|r| r.id == "splash_17").unwrap().clone();
        second.id = "other_return".into();
        change_anchor(&mut second);
        rules.push(second);
        let original = room.rules.clone();
        let scan = candidates(&app, definition, &[ROSE]);
        let selected = scan
            .matches
            .into_iter()
            .find(|m| m.host() == 16)
            .expect("bind the pad's actual return anchor");
        assert_eq!(selected.dock.as_deref(), Some("jetty"));
        assert!(scan
            .exclusions
            .iter()
            .any(|e| e.host == Some(17) && e.reason.contains("ambiguous")));
        let plan = prepare(
            &app,
            Edit::Adopt {
                definition,
                selected: vec![selected],
            },
        )
        .unwrap();
        assert!(plan.changes[0].detail.contains("jetty"));
        apply(&mut app, plan).unwrap();
        assert_eq!(app.tabs.ui.get_scene(ROSE).unwrap().rules, original);
        let field = app.tabs.ui.project.behaviors.library().definitions[&definition]
            .parameters()
            .into_iter()
            .find(|p| p.value == Value::Integer(1))
            .unwrap()
            .id;
        perform(
            &mut app,
            Edit::Default {
                definition,
                field,
                value: Value::Integer(4),
            },
        );
        assert_eq!(cost(&app.tabs.ui, ROSE, 16), 4);
        assert!(
            matches!(&rule(&app.tabs.ui,ROSE,"splash_16").actions[2],RuleAction::SwitchScene{spawn_point_id,..} if spawn_point_id=="jetty")
        );
    })
}

#[test]
fn an_invalid_linked_placement_can_be_cancelled_without_changing_the_project() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let mut app = opened(dir.path());
        extract(&mut app, BELLS, &[16], "Sinking Pad");
        app.save_working_project().unwrap();
        let ctx = egui::Context::default();
        let ui = &mut app.tabs.ui;
        let history = ui.command_history.undo_len();
        ui.active_scene = Some(BELLS.into());
        let project = app.core.project_manager.current_project.as_ref().unwrap();
        let grid = behaviors::grid(project, ui.get_scene(BELLS).unwrap()).unwrap();
        let id = ui
            .project
            .behaviors
            .library()
            .for_entity(BELLS, 16)
            .next()
            .unwrap()
            .0;
        ui.behavior_links.open_instance(id);
        press(&mut app, &ctx, "Edit shared defaults");
        press(&mut app, &ctx, "Place linked");
        assert!(app.tabs.ui.behavior.pick_tile(glam::vec2(40960., 0.), grid));
        let labels = panel_frame(&mut app, &ctx, vec![]);
        assert!(!labels.iter().any(|(s, _)| s == "Review placement"));
        press(&mut app, &ctx, "Cancel");
        assert!(!app.tabs.ui.behavior.has_pending_placement());
        assert_eq!(app.tabs.ui.command_history.undo_len(), history);
        assert!(!app.has_pending_work());
    })
}
