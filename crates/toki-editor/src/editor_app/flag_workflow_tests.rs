use super::*;
use crate::{
    editor_services::{
        commands,
        flags::{self, FlagOperation},
    },
    ui::{editor_context as context, editor_ui::DialogEditorState},
};
use toki_core::{dialog::DialogCondition, project_runtime::ProjectFlagDefinition, FlagValue};

fn fixture() -> TempDir {
    let dir = project("flags");
    let mut p = Project::new("flags".into(), dir.path().to_owned());
    p.load_metadata().unwrap();
    p.metadata
        .runtime
        .flags
        .declarations
        .push(ProjectFlagDefinition {
            id: "letter".into(),
            default_value: FlagValue::Int(1),
        });
    p.save_metadata().unwrap();
    let mut dialog = DialogEditorState::new_dialog(&[]).draft.unwrap();
    dialog.nodes[0].conditions.push(DialogCondition::FlagSet {
        flag: "letter".into(),
    });
    fs::create_dir(dir.path().join("dialogs")).unwrap();
    fs::write(
        dir.path().join("dialogs/dialog_1.json"),
        serde_json::to_string(&dialog).unwrap(),
    )
    .unwrap();
    for name in ["main", "pond"] {
        let mut scene = Scene::new(name.into());
        scene.rules = serde_json::from_str(
            r#"{"rules":[{
            "id":"read","trigger":"OnStart","conditions":[{"FlagSet":{"flag":"letter"}}],
            "actions":[{"ClearFlag":{"flag":"letter"}}]
        }]}"#,
        )
        .unwrap();
        fs::write(
            dir.path().join(format!("scenes/{name}.json")),
            serde_json::to_string(&scene).unwrap(),
        )
        .unwrap();
    }
    dir
}

fn preview(app: &EditorApp) -> flags::Preview {
    try_rename(app, "letter", "gate_open").unwrap()
}

fn confirm(app: &mut EditorApp, plan: flags::Preview) -> anyhow::Result<()> {
    flags::confirm(
        &mut app.tabs.ui,
        app.core.project_manager.current_project.as_mut().unwrap(),
        plan,
    )
}

fn check(app: &EditorApp, id: &str) {
    let p = app.core.project_manager.current_project.as_ref().unwrap();
    assert_eq!(p.metadata.runtime.flags.declarations[0].id, id);
    for scene in &app.tabs.ui.scenes {
        let rule = &scene.rules.rules[0];
        assert!(
            matches!(&rule.conditions[0],toki_core::rules::RuleCondition::FlagSet {flag} if flag==id)
        );
        assert!(
            matches!(&rule.actions[0],toki_core::rules::RuleAction::ClearFlag {flag} if flag==id)
        );
    }
}

#[test]
fn cross_document_rename_undo_redo_save_reopen_and_undo_after_save() {
    isolated(|| {
        let dir = fixture();
        let dialog = dir.path().join("dialogs/dialog_1.json");
        let before = fs::read(&dialog).unwrap();
        let mut app = opened(dir.path());
        change_title(&mut app);
        let plan = preview(&app);
        assert!(plan.sites.iter().any(|site| site.contains("dialog_1")));
        assert_eq!(
            plan.sites
                .iter()
                .filter(|site| site.contains("vitals"))
                .count(),
            3
        );
        check(&app, "letter");
        confirm(&mut app, plan).unwrap();
        check(&app, "gate_open");
        assert_eq!(app.tabs.ui.command_history.undo_len(), 1);
        assert_eq!(fs::read(&dialog).unwrap(), before);
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        assert!(commands::undo(&mut app.tabs.ui, Some(project)));
        check(&app, "letter");
        let layout = &context::ui_editor_state(&app.tabs.ui).ui;
        assert!(layout.dirty);
        assert_eq!(layout.draft.as_ref().unwrap().title, "unsaved owner A");
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        assert!(!project.is_dirty);
        assert!(commands::redo(&mut app.tabs.ui, Some(project)));
        app.save_working_project().unwrap();
        let loaded = opened(dir.path());
        check(&loaded, "gate_open");
        let disk = toki_core::project_assets::load_dialog_from_path(&dialog).unwrap();
        assert!(
            matches!(&disk.nodes[0].conditions[0],DialogCondition::FlagSet {flag} if flag=="gate_open")
        );
        assert!(!fs::read_to_string(dir.path().join("ui/vitals.json"))
            .unwrap()
            .contains("flags.letter"));
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        assert!(commands::undo(&mut app.tabs.ui, Some(project)));
        assert!(project.is_dirty);
        assert!(context::ui_editor_state(&app.tabs.ui).ui.dirty);
        check(&app, "letter");
        app.save_working_project().unwrap();
        check(&opened(dir.path()), "letter");
        assert!(fs::read_to_string(&dialog).unwrap().contains("letter"));
    });
}

#[test]
fn stale_preview_and_referenced_deletion_have_no_side_effects() {
    isolated(|| {
        let dir = fixture();
        let mut app = opened(dir.path());
        change_title(&mut app);
        let plan = preview(&app);
        let dialog = dir.path().join("dialogs/dialog_1.json");
        let old = fs::read_to_string(&dialog).unwrap();
        fs::write(&dialog, format!("{old}\n")).unwrap();
        assert!(confirm(&mut app, plan).is_err());
        assert_eq!(app.tabs.ui.command_history.undo_len(), 0);
        check(&app, "letter");
        let plan = preview(&app);
        app.tabs.ui.scenes[0].rules.rules[0].priority = 2;
        assert!(confirm(&mut app, plan).is_err());
        check(&app, "letter");
        let project = app.core.project_manager.current_project.as_ref().unwrap();
        let error = flags::preview(
            &app.tabs.ui,
            project,
            FlagOperation::Delete("letter".into()),
        )
        .unwrap_err();
        assert!(error.to_string().contains("dialog_1"));
        assert!(error.to_string().contains("vitals"));
        assert!(context::ui_editor_state(&app.tabs.ui).ui.dirty);
        assert!(!app.tabs.ui.command_history.can_undo());
    });
}

#[test]
fn opening_a_linked_document_before_save_displays_the_pending_edit() {
    isolated(|| {
        use crate::ui::editor_ui::{sync_dialog_registry, sync_ui_layout_registry};
        let dir = fixture();
        let mut app = opened(dir.path());
        let plan = preview(&app);
        confirm(&mut app, plan).unwrap();
        let assets = app.core.project_manager.get_project_assets_mut().unwrap();
        sync_dialog_registry(&mut app.tabs.ui, assets);
        sync_ui_layout_registry(&mut app.tabs.ui, assets);
        let dialog = context::dialog_state(&app.tabs.ui);
        assert!(dialog.dirty);
        assert!(
            matches!(&dialog.draft.as_ref().unwrap().nodes[0].conditions[0],
            DialogCondition::FlagSet{flag} if flag=="gate_open")
        );
        let layout = &context::ui_editor_state(&app.tabs.ui).ui;
        assert!(layout.dirty);
        assert!(serde_json::to_string(&layout.draft)
            .unwrap()
            .contains("flags.gate_open"));
        app.save_working_project().unwrap();
        assert!(!app.tabs.ui.project.linked.is_dirty());
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        assert!(commands::undo(&mut app.tabs.ui, Some(project)));
        assert!(context::dialog_state(&app.tabs.ui).dirty);
    });
}

#[test]
fn late_disk_edit_blocks_save_and_undo_without_mutating_other_documents() {
    isolated(|| {
        let dir = fixture();
        let mut app = opened(dir.path());
        change_title(&mut app);
        let plan = preview(&app);
        confirm(&mut app, plan).unwrap();
        let path = dir.path().join("ui/vitals.json");
        let external = format!("{VITALS}\n");
        fs::write(&path, &external).unwrap();
        assert!(app.save_working_project().is_err());
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        assert!(!commands::undo(&mut app.tabs.ui, Some(project)));
        assert_eq!(app.tabs.ui.command_history.undo_len(), 1);
        assert_eq!(fs::read_to_string(&path).unwrap(), external);
        check(&app, "gate_open");
        fs::write(&path, VITALS).unwrap();
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        assert!(commands::undo(&mut app.tabs.ui, Some(project)));
        check(&app, "letter");
    });
}

fn preset_with_flag(
    root: &Path,
) -> (
    Scene,
    crate::editor_services::behavior::Grid,
    String,
    std::path::PathBuf,
) {
    use crate::editor_services::behavior::{Blueprint, Grid};
    let source = toki_core::project_assets::load_scene_from_path(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../example_project/StarfallFerry/scenes/03_TwoBells.json"),
    )
    .unwrap();
    let grid = Grid {
        size: glam::UVec2::new(20, 15),
        tile: glam::UVec2::splat(16),
    };
    let mut recipe = Blueprint::capture(&source, &[16], grid).unwrap();
    let rule = &mut recipe.candidates[0];
    let id = rule.id.clone();
    rule.actions.push(toki_core::rules::RuleAction::ClearFlag {
        flag: "letter".into(),
    });
    recipe.selected.remove(&id);
    recipe.save(root).unwrap();
    let file = Blueprint::saved(root).pop().unwrap();
    (source, grid, id, file)
}

#[test]
fn rename_includes_unchecked_preset_candidates_and_rejects_unreadable_data() {
    isolated(|| {
        use crate::editor_services::behavior::{Blueprint, Placement};
        let dir = fixture();
        let (source, grid, id, file) = preset_with_flag(dir.path());
        let mut app = opened(dir.path());
        let plan = preview(&app);
        assert!(plan.sites.iter().any(|site| site.contains("toolbox")));
        confirm(&mut app, plan).unwrap();
        let pending = crate::ui::behavior::open_preset(&app.tabs.ui, dir.path(), &file).unwrap();
        assert!(
            pending.candidates[0].actions.iter().any(
                |a| matches!(a,toki_core::rules::RuleAction::ClearFlag {flag} if flag=="gate_open")
            ),
            "toolbox served a stale flag while Save was pending"
        );
        app.save_working_project().unwrap();
        let mut saved = Blueprint::open(&file).unwrap();
        assert!(!saved.selected.contains(&id));
        saved.selected.insert(id);
        let placed = saved
            .preview(&source, grid, &Placement::at(glam::IVec2::new(3, 3)))
            .unwrap();
        assert!(placed
            .after
            .rules
            .rules
            .iter()
            .any(|r| r.actions.iter().any(
                |a| matches!(a,toki_core::rules::RuleAction::ClearFlag {flag} if flag=="gate_open")
            )));
        fs::write(&file, "[").unwrap();
        let project = app.core.project_manager.current_project.as_ref().unwrap();
        let err = flags::preview(
            &app.tabs.ui,
            project,
            FlagOperation::Rename {
                from: "gate_open".into(),
                to: "next".into(),
            },
        )
        .unwrap_err();
        assert!(format!("{err:#}").contains("toolbox"));
    });
}

#[test]
fn an_open_placement_cannot_reintroduce_the_previous_flag_after_a_rename() {
    isolated(|| {
        let dir = fixture();
        let mut app = opened(dir.path());
        let scene: Scene = serde_json::from_str(include_str!(
            "../../../../example_project/StarfallFerry/scenes/03_TwoBells.json"
        ))
        .unwrap();
        let plan = preview(&app);
        confirm(&mut app, plan).unwrap();
        app.tabs.ui.active_scene = Some(scene.name.clone());
        app.tabs.ui.scenes.push(scene);
        app.tabs.ui.add_entity_to_selection(16);
        let grid = crate::editor_services::behavior::Grid {
            size: glam::UVec2::new(20, 15),
            tile: glam::UVec2::splat(16),
        };
        assert!(crate::ui::behavior::begin(&mut app.tabs.ui, grid, None));
        let p = app.core.project_manager.current_project.as_mut().unwrap();
        assert!(!commands::undo(&mut app.tabs.ui, Some(p)));
        assert_eq!(app.tabs.ui.command_history.undo_len(), 1);
        assert!(app
            .tabs
            .ui
            .project
            .error
            .as_deref()
            .unwrap()
            .contains("placement"));
        assert!(flags::preview(
            &app.tabs.ui,
            p,
            FlagOperation::Rename {
                from: "gate_open".into(),
                to: "other".into(),
            }
        )
        .is_err());
        app.tabs.ui.behavior = Default::default();
        assert!(commands::undo(&mut app.tabs.ui, Some(p)));
    });
}

#[test]
fn a_new_unreadable_scene_cannot_be_ignored_by_a_rename() {
    isolated(|| {
        let dir = fixture();
        let app = opened(dir.path());
        fs::write(dir.path().join("scenes/late.json"), "[").unwrap();
        let result = flags::preview(
            &app.tabs.ui,
            app.core.project_manager.current_project.as_ref().unwrap(),
            FlagOperation::Rename {
                from: "letter".into(),
                to: "other".into(),
            },
        );
        assert!(result.is_err_and(|e| format!("{e:#}").contains("late.json")));
    });
}

#[test]
fn flag_ids_defaults_and_divergent_edits_have_one_history_owner() {
    isolated(|| {
        let dir = fixture();
        let mut app = opened(dir.path());
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        let ui = &mut app.tabs.ui;
        for to in ["", " ", "gate+1", " gate", "letter", "quest.stage"] {
            assert!(
                flags::preview(
                    ui,
                    project,
                    FlagOperation::Rename {
                        from: "letter".into(),
                        to: to.into(),
                    }
                )
                .is_err(),
                "accepted {to:?}"
            );
        }
        assert!(!project.is_dirty);
        assert_eq!(ui.command_history.undo_len(), 0);
        let plan = flags::preview(
            ui,
            project,
            FlagOperation::Add(ProjectFlagDefinition {
                id: "gate".into(),
                default_value: FlagValue::Int(4),
            }),
        )
        .unwrap();
        flags::confirm(ui, project, plan).unwrap();
        assert_eq!(ui.command_history.undo_len(), 1);
        assert!(commands::undo(ui, Some(project)));
        assert_eq!(ui.command_history.redo_len(), 1);
        assert!(!project.is_dirty && !ui.project.linked.is_dirty());
        let plan = flags::preview(
            ui,
            project,
            FlagOperation::Default {
                id: "letter".into(),
                value: FlagValue::Int(9),
            },
        )
        .unwrap();
        flags::confirm(ui, project, plan).unwrap();
        assert_eq!(ui.command_history.redo_len(), 0);
        assert_eq!(ui.command_history.undo_len(), 1);
        app.save_working_project().unwrap();
        let other = opened(dir.path());
        check(&other, "letter");
        let p = other.core.project_manager.current_project.unwrap();
        assert_eq!(
            p.metadata.runtime.flags.declarations[0].default_value,
            FlagValue::Int(9)
        );
    });
}

#[test]
fn deletion_in_every_position_preserves_dialogs_rules_and_other_defaults_after_reload() {
    isolated(|| {
        for index in 0..3 {
            let dir = fixture();
            let original = fs::read(dir.path().join("dialogs/dialog_1.json")).unwrap();
            let mut app = opened(dir.path());
            let project = app.core.project_manager.current_project.as_mut().unwrap();
            let declarations = &mut project.metadata.runtime.flags.declarations;
            declarations.push(ProjectFlagDefinition {
                id: "C".into(),
                default_value: FlagValue::Int(3),
            });
            let expected = declarations.clone();
            declarations.insert(
                index,
                ProjectFlagDefinition {
                    id: "unused".into(),
                    default_value: FlagValue::Int(2),
                },
            );
            let plan = flags::preview(
                &app.tabs.ui,
                project,
                FlagOperation::Delete("unused".into()),
            )
            .unwrap();
            confirm(&mut app, plan).unwrap();
            app.save_working_project().unwrap();
            let other = opened(dir.path());
            check(&other, "letter");
            assert_eq!(
                fs::read(dir.path().join("dialogs/dialog_1.json")).unwrap(),
                original
            );
            assert_eq!(
                other
                    .core
                    .project_manager
                    .current_project
                    .unwrap()
                    .metadata
                    .runtime
                    .flags
                    .declarations,
                expected
            );
        }
    });
}

#[test]
fn deletion_cannot_publish_half_of_a_pending_flag_rename() {
    isolated(|| {
        let dir = fixture();
        let mut app = opened(dir.path());
        let plan = preview(&app);
        confirm(&mut app, plan).unwrap();
        let project = app.core.project_manager.current_project.as_ref().unwrap();
        let cmd = crate::ui::inspector::build_delete_scene_command(&app.tabs.ui, project, "main");
        assert!(cmd.is_err_and(|error| error.contains("Save")));
        assert!(dir.path().join("scenes/main.json").is_file());
        assert_eq!(app.tabs.ui.command_history.undo_len(), 1);
    });
}

#[test]
fn a_graph_first_opened_after_a_flag_rename_follows_undo_and_redo() {
    isolated(|| {
        use crate::ui::editor_ui::{rule_graph_for_scene, sync_rule_graph_with_rule_set};
        let dir = fixture();
        let mut app = opened(dir.path());
        let plan = preview(&app);
        confirm(&mut app, plan).unwrap();
        let ui = &mut app.tabs.ui;
        assert!(rule_graph_for_scene(ui, "pond").is_none());
        let rules = ui.get_scene("pond").unwrap().rules.clone();
        sync_rule_graph_with_rule_set(ui, "pond", &rules);
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        assert!(commands::undo(ui, Some(project)));
        assert_eq!(
            rule_graph_for_scene(ui, "pond")
                .unwrap()
                .to_rule_set()
                .unwrap(),
            ui.get_scene("pond").unwrap().rules
        );
        assert!(commands::redo(ui, Some(project)));
        assert_eq!(
            rule_graph_for_scene(ui, "pond")
                .unwrap()
                .to_rule_set()
                .unwrap(),
            rules
        );
    });
}

#[test]
fn a_late_reference_to_a_removed_flag_blocks_the_whole_save_until_corrected() {
    isolated(|| {
        let dir = fixture();
        let mut app = opened(dir.path());
        let plan = preview(&app);
        confirm(&mut app, plan).unwrap();
        let added = dir.path().join("ui/new_hud.json");
        let text = VITALS.replace("\"vitals\"", "\"new_hud\"");
        fs::write(&added, &text).unwrap();
        let before = crate::test_support::files_in(dir.path());
        let result = app.save_working_project();
        assert!(
            result.is_err(),
            "published with a broken reference to letter"
        );
        let message = format!("{:#}", result.unwrap_err());
        assert!(
            message.contains("new_hud") && message.contains("letter"),
            "{message}"
        );
        assert!(crate::test_support::files_in(dir.path()) == before);
        assert!(app.tabs.ui.project.linked.is_dirty());
        fs::write(&added, text.replace("flags.letter", "flags.gate_open")).unwrap();
        app.save_working_project().unwrap();
        check(&opened(dir.path()), "gate_open");
    });
}

fn try_rename(app: &EditorApp, from: &str, to: &str) -> anyhow::Result<flags::Preview> {
    flags::preview(
        &app.tabs.ui,
        app.core.project_manager.current_project.as_ref().unwrap(),
        FlagOperation::Rename {
            from: from.into(),
            to: to.into(),
        },
    )
}

#[test]
fn flag_preview_rejects_an_ambiguous_draft_before_it_shadows_an_existing_document() {
    isolated(|| {
        for layout in [true, false] {
            let dir = fixture();
            let mut app = opened(dir.path());
            let expected = if layout {
                change_title(&mut app);
                ui_editor_state_mut(&mut app.tabs.ui).ui.loaded_layout_id = None;
                "ui/vitals.json"
            } else {
                *context::dialog_state_mut(&mut app.tabs.ui) = DialogEditorState::new_dialog(&[]);
                "dialogs/dialog_1.json"
            };
            let before = crate::test_support::files_in(dir.path());
            let error =
                try_rename(&app, "letter", "gate_open").expect_err("ambiguous draft was accepted");
            assert!(
                format!("{error:#}").replace('\\', "/").contains(expected),
                "{error:#}"
            );
            check(&app, "letter");
            assert_eq!(app.tabs.ui.command_history.undo_len(), 0);
            assert!(before == crate::test_support::files_in(dir.path()));
        }
    });
}

fn save_a_new_title(app: &mut EditorApp, layout: bool) {
    use crate::{editor_services::documents, test_support::click_label, ui::panels};
    let (project, assets) = app.core.project_manager.current_project_and_assets_mut();
    let assets = assets.unwrap();
    let ui = &mut app.tabs.ui;
    let ctx = egui::Context::default();
    let mut project = project;
    if layout {
        documents::open_layout(ui, assets, "vitals").unwrap();
        let state = &mut ui_editor_state_mut(ui).ui;
        state.draft.as_mut().unwrap().title = "Vitals for today".into();
        state.dirty = true;
        click_label(&ctx, "Save UI Layout", |frame| {
            panels::ui_editor::render_ui_editor(frame, ui, Some(assets), project.as_deref_mut())
        });
        assert!(!ui_editor_state(ui).ui.dirty);
    } else {
        documents::open_dialog(ui, assets, "dialog_1").unwrap();
        let state = context::dialog_state_mut(ui);
        state.draft.as_mut().unwrap().title = "News for today".into();
        state.dirty = true;
        click_label(&ctx, "Save Dialog", |frame| {
            panels::dialog_editor::render_dialog_editor(
                frame,
                ui,
                Some(assets),
                project.as_deref_mut(),
            )
        });
        assert!(!context::dialog_state(ui).dirty);
    }
}

#[test]
fn independent_document_save_does_not_block_the_next_flag_edit_in_the_same_session() {
    isolated(|| {
        for layout in [false, true] {
            let dir = fixture();
            let mut app = opened(dir.path());
            let first = preview(&app);
            confirm(&mut app, first).unwrap();
            app.save_working_project().unwrap();
            save_a_new_title(&mut app, layout);
            let name = if layout {
                "ui/vitals.json"
            } else {
                "dialogs/dialog_1.json"
            };
            let path = dir.path().join(name);
            assert!(fs::read_to_string(&path).unwrap().contains("for today"));
            let second = try_rename(&app, "gate_open", "ready").unwrap();
            let result = confirm(&mut app, second);
            assert!(result.is_ok(), "{result:?} {:?}", app.tabs.ui.project.error);
            app.save_working_project().unwrap();
            let text = fs::read_to_string(&path).unwrap();
            assert!(text.contains("for today") && text.contains("ready"));
            check(&opened(dir.path()), "ready");
        }
    });
}

#[test]
fn replacing_a_saved_preset_allows_a_fresh_rename_and_rejects_stale_undo() {
    isolated(|| {
        use crate::editor_services::behavior::Blueprint;
        let dir = fixture();
        let (_, _, id, file) = preset_with_flag(dir.path());
        let mut app = opened(dir.path());
        let first = preview(&app);
        confirm(&mut app, first).unwrap();
        app.save_working_project().unwrap();

        let mut saved = Blueprint::open(&file).unwrap();
        saved.selected.insert(id.clone());
        saved.replace(dir.path()).unwrap();
        let current = fs::read(&file).unwrap();
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        assert!(!commands::undo(&mut app.tabs.ui, Some(project)));
        check(&app, "gate_open");
        assert_eq!(fs::read(&file).unwrap(), current);

        let next = try_rename(&app, "gate_open", "ready").unwrap();
        assert!(next.sites.iter().any(|site| site.contains("toolbox")));
        let result = confirm(&mut app, next);
        assert!(result.is_ok(), "{result:?} {:?}", app.tabs.ui.project.error);
        app.save_working_project().unwrap();
        let saved = Blueprint::open(&file).unwrap();
        assert!(saved.selected.contains(&id));
        assert!(saved.candidates[0]
            .actions
            .iter()
            .any(|a| matches!(a, toki_core::rules::RuleAction::ClearFlag {flag} if flag=="ready")));
    })
}

#[test]
fn unreadable_files_under_active_drafts_and_changed_pending_assets_block_a_fresh_preview() {
    isolated(|| {
        for pending in [false, true] {
            let dir = fixture();
            let mut app = opened(dir.path());
            let (id, name) = if pending {
                let plan = preview(&app);
                confirm(&mut app, plan).unwrap();
                ("gate_open", "dialogs/dialog_1.json")
            } else {
                change_title(&mut app);
                ("letter", "ui/vitals.json")
            };
            let file = dir.path().join(name);
            let external = if pending {
                format!("{}\n", fs::read_to_string(&file).unwrap())
            } else {
                "[".into()
            };
            fs::write(&file, &external).unwrap();
            let count = app.tabs.ui.command_history.undo_len();
            let err = try_rename(&app, id, "ready").expect_err("incompatible source was hidden");
            assert!(
                format!("{err:#}").replace('\\', "/").contains(name),
                "{err:#}"
            );
            check(&app, id);
            assert_eq!(app.tabs.ui.command_history.undo_len(), count);
            assert_eq!(fs::read_to_string(file).unwrap(), external);
        }
    })
}

#[test]
fn flag_preview_rejects_an_unopened_layout_that_the_runtime_cannot_load() {
    isolated(|| {
        let dir = fixture();
        let file = dir.path().join("ui/story.json");
        let story = serde_json::json!({
            "id": "story",
            "root": { "id": "seal", "kind": {
                "kind": "image", "atlas": "relics", "tile": "heart", "scale": 0,
                "index": {"kind":"value_path","path":"flags.letter"}
            }}
        });
        fs::write(&file, story.to_string()).unwrap();
        let invalid = toki_core::project_assets::load_ui_layout_from_path(&file).unwrap_err();
        assert!(invalid.to_string().contains("seal"), "{invalid}");
        let app = opened(dir.path());
        let err = try_rename(&app, "letter", "ready").expect_err("invalid HUD was accepted");
        let message = format!("{err:#}").replace('\\', "/");
        assert!(
            message.contains("story.json") && message.contains("seal"),
            "{message}"
        );
        check(&app, "letter");
        assert!(!app.tabs.ui.command_history.can_undo());
        assert_eq!(fs::read_to_string(file).unwrap(), story.to_string());
    })
}

#[test]
fn unchanged_cached_documents_keep_the_exact_bytes_used_for_load() {
    isolated(|| {
        let dir = fixture();
        let paths = [
            "scenes/main.json",
            "dialogs/dialog_1.json",
            "ui/vitals.json",
        ];
        let original = paths.map(|name| {
            let path = dir.path().join(name);
            let text = format!("\n{}\n", fs::read_to_string(&path).unwrap());
            fs::write(&path, &text).unwrap();
            text
        });
        let mut app = opened(dir.path());
        let assets = app.core.project_manager.project_assets.as_mut().unwrap();
        let scene = assets.load_scene("main").unwrap().unwrap();
        let mut dialog = assets.load_dialog("dialog_1").unwrap().unwrap();
        let mut layout = assets.load_ui_layout("vitals").unwrap().unwrap();
        for (path, text) in paths.into_iter().zip(&original) {
            fs::write(dir.path().join(path), text.trim()).unwrap();
        }
        assert_eq!(assets.load_scene("main").unwrap().unwrap().name, scene.name);
        assert_eq!(assets.load_dialog("dialog_1").unwrap().unwrap(), dialog);
        assert_eq!(assets.load_ui_layout("vitals").unwrap().unwrap(), layout);
        dialog.title = "Updated".into();
        layout.title = "Updated".into();
        assert!(assets.save_scene(&scene).is_err());
        assert!(assets.save_dialog(&dialog).is_err());
        assert!(assets.save_ui_layout(&layout).is_err());
        for (path, text) in paths.into_iter().zip(original) {
            assert_eq!(
                fs::read_to_string(dir.path().join(path)).unwrap(),
                text.trim()
            );
            fs::write(dir.path().join(path), text).unwrap();
        }
        assets.save_scene(&scene).unwrap();
        assets.save_dialog(&dialog).unwrap();
        assets.save_ui_layout(&layout).unwrap();
    });
}

#[path = "scene_workflow_tests.rs"]
mod scene_workflow;

#[test]
fn flag_preview_cannot_skip_a_noncanonical_file_indexed_by_the_asset_browser() {
    isolated(|| {
        for relative in ["ui/vitals.json", "dialogs/dialog_1.json"] {
            let dir = fixture();
            let original = dir.path().join(relative);
            let other = original.with_extension("JSON");
            let temp = original.with_extension("tmp");
            fs::rename(&original, &temp).unwrap();
            fs::rename(&temp, &other).unwrap();
            let before = fs::read(&other).unwrap();
            let app = opened(dir.path());
            let assets = app.core.project_manager.get_project_assets().unwrap();
            assert!(
                assets.ui_layouts.values().any(|a| a.path == other)
                    || assets.dialogs.values().any(|a| a.path == other)
            );
            let result = try_rename(&app, "letter", "gate_open");
            let error = result.expect_err("the editor would omit a runtime document");
            assert!(format!("{error:#}").contains(".JSON"), "{error:#}");
            check(&app, "letter");
            assert_eq!(fs::read(&other).unwrap(), before);
            assert!(!app.tabs.ui.can_undo());
        }
    });
}

fn save_reindexed_game(reverse: bool) {
    let root = std::env::current_dir().unwrap().join("game");
    let mut app = opened(&root);
    let project = app.core.project_manager.current_project.as_mut().unwrap();
    let scenes = &mut project.metadata.scenes;
    let mut entries: Vec<_> = scenes.drain().collect();
    assert!(entries.len() > 1);
    entries.sort();
    if reverse {
        entries.reverse();
    }
    scenes.extend(entries);
    let plan = preview(&app);
    confirm(&mut app, plan).unwrap();
    app.save_working_project().unwrap();
    let saved = fs::read_to_string(root.join("ui/vitals.json")).unwrap();
    assert_eq!(saved.matches("flags.gate_open").count(), 3);
}

#[test]
fn independent_processes_save_identical_renames_in_either_scene_index_order() {
    use crate::test_support::{example, files_in};
    if in_session_child() {
        save_reindexed_game(Path::new("reverse").exists());
        return;
    }
    let run = |reverse: bool| {
        let profile = tempdir().unwrap();
        let game = profile.path().join("game");
        fs::rename(example("Bellwake").path(), &game).unwrap();
        if reverse {
            fs::write(profile.path().join("reverse"), "").unwrap();
        }
        run_session_test(profile.path());
        files_in(&game)
    };
    let first = run(false);
    let second = run(true);
    assert_eq!(first.len(), second.len());
    for (path, data) in first {
        assert!(
            second.get(&path) == Some(&data),
            "different bytes at {}",
            path.display()
        );
    }
}
