use super::*;

#[test]
fn failed_project_save_preserves_the_dirty_layout_and_all_destinations() {
    isolated(|| {
        let a = project("A");
        let mut app = opened(a.path());
        change_title(&mut app);
        let first = a.path().join("scenes/room1.json");
        let second = a.path().join("scenes/room2.json");
        app.tabs.ui.scenes = vec![Scene::new("room1".into()), Scene::new("room2".into())];
        fs::create_dir(&second).unwrap();
        let err = app.save_working_project().unwrap_err();
        let dirty = ui_editor_state(&app.tabs.ui).ui.dirty;
        let path = a.path().join("ui/vitals.json");
        let layout_changed = fs::read_to_string(&path).unwrap() != VITALS;
        assert_eq!(
            (dirty, first.exists(), layout_changed),
            (true, false, false),
            "{err}"
        );
        fs::remove_dir(&second).unwrap();
        app.save_working_project().unwrap();
        assert!(first.is_file() && second.is_file());
        assert!(!ui_editor_state(&app.tabs.ui).ui.dirty);
        let layout: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(layout["title"], "unsaved owner A");
    });
}

pub(super) fn add_scene(dir: &Path) -> std::path::PathBuf {
    let path = dir.join("scenes/main.json");
    let scene = Scene::new("main".into());
    fs::write(
        &path,
        format!("{}\n", serde_json::to_string(&scene).unwrap()),
    )
    .unwrap();
    path
}

#[test]
fn inspecting_and_saving_without_edits_leave_original_bytes_and_restore_personal_views() {
    isolated(|| {
        use crate::ui::editor_ui;
        let a = project("A");
        let path = add_scene(a.path());
        let meta = a.path().join("project.toml");
        let scene = fs::read(&path).unwrap();
        let data = fs::read(&meta).unwrap();
        let mut app = opened(a.path());
        let graph = crate::rule_graph::RuleGraph::from_rule_set(&app.tabs.ui.scenes[0].rules);
        editor_ui::set_rule_graph_for_scene(&mut app.tabs.ui, "main".into(), graph);
        editor_ui::set_graph_view_for_scene(&mut app.tabs.ui, "main", 1.5, [50., 32.]);
        crate::editor_services::graph_metadata::persist_if_dirty(
            &mut app.tabs.ui,
            app.core.project_manager.current_project.as_mut(),
            &egui::Context::default(),
        );
        assert!(
            fs::read(&meta).unwrap() == data,
            "panning rewrote project metadata"
        );
        app.save_working_project().unwrap();
        assert!(
            fs::read(&path).unwrap() == scene,
            "rewrote an unchanged scene"
        );
        assert!(fs::read(&meta).unwrap() == data, "saved a generated graph");
        let mut reopened = opened(a.path());
        assert_eq!(
            editor_ui::graph_view_for_scene(&reopened.tabs.ui, "main"),
            (1.5, [50., 32.])
        );
        reopened.tabs.ui.scenes[0].description = Some("edited".into());
        reopened.save_working_project().unwrap();
        assert!(fs::read(&meta).unwrap() == data);
        let saved = fs::read(&path).unwrap();
        let loaded = toki_core::project_assets::load_scene_from_path(&path).unwrap();
        assert_eq!(loaded.description.as_deref(), Some("edited"));
        reopened.save_working_project().unwrap();
        assert_eq!(fs::read(&path).unwrap(), saved);
    });
}

#[test]
fn changed_scene_on_disk_blocks_the_entire_edit_group() {
    isolated(|| {
        let a = project("A");
        let path = add_scene(a.path());
        let mut app = opened(a.path());
        change_title(&mut app);
        app.tabs.ui.scenes[0].description = Some("mine".into());
        let mut external = Scene::new("main".into());
        external.description = Some("theirs".into());
        let bytes = serde_json::to_vec(&external).unwrap();
        fs::write(&path, &bytes).unwrap();
        let error = app.save_working_project().unwrap_err();
        assert!(format!("{error:#}").contains("main.json"));
        assert_eq!(fs::read(path).unwrap(), bytes);
        assert!(ui_editor_state(&app.tabs.ui).ui.dirty);
        assert_eq!(
            fs::read_to_string(a.path().join("ui/vitals.json")).unwrap(),
            VITALS
        );
    });
}

#[test]
fn dirty_dialog_layout_and_metadata_are_acknowledged_together() {
    isolated(|| {
        use crate::ui::{editor_context, editor_ui::DialogEditorState};
        let a = project("A");
        let mut app = opened(a.path());
        change_title(&mut app);
        let draft = DialogEditorState::new_dialog(&[]);
        let id = draft.selected_dialog_id.clone().unwrap();
        *editor_context::dialog_state_mut(&mut app.tabs.ui) = draft;
        let path = a.path().join(format!("dialogs/{id}.json"));
        let metadata = a.path().join("project.toml");
        let contents = fs::read(&metadata).unwrap();
        fs::write(&metadata, "external").unwrap();
        assert!(app.save_working_project().is_err());
        assert!(!path.exists());
        assert!(editor_context::dialog_state(&app.tabs.ui).dirty);
        assert!(ui_editor_state(&app.tabs.ui).ui.dirty);
        fs::write(metadata, contents).unwrap();
        app.save_working_project().unwrap();
        assert!(!editor_context::dialog_state(&app.tabs.ui).dirty);
        assert!(!ui_editor_state(&app.tabs.ui).ui.dirty);
        assert!(toki_core::project_assets::load_dialog_from_path(&path).is_ok());
    });
}

#[test]
fn refreshing_assets_preserves_unsaved_scene_content_and_graphs() {
    isolated(|| {
        use crate::ui::editor_ui;
        let a = project("A");
        add_scene(a.path());
        let mut app = opened(a.path());
        app.tabs.ui.scenes[0].name = "working".into();
        let graph = crate::rule_graph::RuleGraph::from_rule_set(&app.tabs.ui.scenes[0].rules);
        editor_ui::set_rule_graph_for_scene(&mut app.tabs.ui, "working".into(), graph);
        app.handle_reload_project_assets_request();
        assert_eq!(app.tabs.ui.scenes[0].name, "working");
        assert!(editor_ui::rule_graph_for_scene(&app.tabs.ui, "working").is_some());
    });
}

#[test]
fn play_inspect_record_replay_and_export_stop_on_save_conflict() {
    isolated(|| {
        use crate::ui::editor_ui::ProjectRequest;
        use toki_core::playtest::{Launch, Recording, Start};
        let a = project("A");
        let path = add_scene(a.path());
        let mut app = opened(a.path());
        change_title(&mut app);
        fs::write(&path, "external edit").unwrap();
        let start = Start {
            scene: "main".into(),
            ..Default::default()
        };
        let recording = Recording {
            start: start.clone(),
            frames: vec![Default::default()],
        };
        let reference = a.path().join("route.json");
        fs::write(&reference, serde_json::to_vec(&recording).unwrap()).unwrap();
        let bytes = fs::read(&reference).unwrap();
        let mut failures = Vec::new();
        app.tabs.ui.project.request(ProjectRequest::PlayScene);
        app.handle_project_requests();
        failures.push(app.tabs.ui.project.error.take().unwrap_or_default());
        for launch in [
            Launch {
                start: start.clone(),
                paused: true,
                recording: None,
            },
            Launch {
                start,
                paused: false,
                recording: None,
            },
            Launch::replay(recording),
        ] {
            app.tabs.ui.playtest.queue(launch);
            app.tabs.ui.project.request(ProjectRequest::InspectScene);
            app.handle_project_requests();
            failures.push(app.tabs.ui.playtest.error.clone());
            assert!(
                app.tabs.ui.playtest.requested_scene().is_some(),
                "lost the failed launch"
            );
        }
        app.tabs.ui.project.request(ProjectRequest::ExportProject);
        app.handle_project_requests();
        failures.push(app.tabs.ui.project.error.take().unwrap_or_default());
        assert!(
            failures.iter().all(|message| message.contains("main.json")),
            "{failures:?}"
        );
        assert!(!app.command_coordinator.background_tasks.is_running());
        assert_eq!(fs::read(reference).unwrap(), bytes);
        assert!(ui_editor_state(&app.tabs.ui).ui.dirty);
        assert_eq!(
            fs::read_to_string(a.path().join("ui/vitals.json")).unwrap(),
            VITALS
        );
    });
}

#[test]
fn deleting_a_scene_preserves_unrelated_changes_across_save_undo_and_redo() {
    isolated(|| {
        use crate::editor_services::commands;
        use crate::ui::inspector::build_delete_scene_command;
        let a = project("A");
        let path = add_scene(a.path());
        let mut app = opened(a.path());
        let ui = &mut app.tabs.ui;
        let p = app.core.project_manager.current_project.as_mut().unwrap();
        p.metadata.project.description = "unsaved".into();
        p.is_dirty = true;
        let cmd = build_delete_scene_command(ui, p, "main").unwrap();
        assert!(commands::execute_with_project(ui, p, cmd));
        assert!(!path.exists());
        let fresh = opened(a.path());
        let saved = fresh.core.project_manager.current_project.unwrap();
        assert_eq!(
            saved.metadata.project.description, "",
            "published unrelated metadata"
        );
        assert_eq!(p.metadata.project.description, "unsaved");
        app.save_working_project().unwrap();
        let p = app.core.project_manager.current_project.as_mut().unwrap();
        assert!(commands::undo(&mut app.tabs.ui, Some(p)));
        assert!(path.exists());
        assert_eq!(p.metadata.project.description, "unsaved");
        assert!(p.metadata.scenes.contains_key("main"));
        p.metadata.project.description = "newer".into();
        assert!(commands::redo(&mut app.tabs.ui, Some(p)));
        assert_eq!(p.metadata.project.description, "newer");
        assert!(!path.exists());
        let fresh = opened(a.path());
        let saved = fresh.core.project_manager.current_project.unwrap();
        assert_eq!(saved.metadata.project.description, "unsaved");
        assert!(!saved.metadata.scenes.contains_key("main"));
    });
}

#[test]
fn a_delete_command_is_bound_to_its_original_project_opening() {
    isolated(|| {
        use crate::editor_services::commands;
        use crate::ui::inspector::build_delete_scene_command;
        let a = project("A");
        let path = add_scene(a.path());
        let app = opened(a.path());
        let p = app.core.project_manager.current_project.as_ref().unwrap();
        let command = build_delete_scene_command(&app.tabs.ui, p, "main").unwrap();
        let mut second = opened(a.path());
        let current = second
            .core
            .project_manager
            .current_project
            .as_mut()
            .unwrap();
        assert!(!commands::execute_with_project(
            &mut second.tabs.ui,
            current,
            command
        ));
        assert!(path.exists() && second.tabs.ui.get_scene("main").is_some());
        assert!(!second.tabs.ui.can_undo());
    });
}

#[test]
fn newer_project_node_positions_survive_an_older_personal_view() {
    isolated(|| {
        use crate::ui::{editor_context as context, editor_ui};
        let a = project("A");
        add_scene(a.path());
        let mut app = opened(a.path());
        let state = context::graph_state_mut(&mut app.tabs.ui);
        let layout = state.layouts_by_scene.entry("main".into()).or_default();
        layout.node_positions.insert("door".into(), [1., 2.]);
        editor_ui::set_graph_view_for_scene(&mut app.tabs.ui, "main", 1.5, [50., 32.]);
        app.save_working_project().unwrap();
        let p = app.core.project_manager.current_project.as_mut().unwrap();
        let authored = p
            .metadata
            .editor
            .graph_layouts
            .entry("main".into())
            .or_default();
        authored.node_positions.insert("door".into(), [77., 88.]);
        p.save_metadata().unwrap();
        let reopened = opened(a.path());
        let ui = &reopened.tabs.ui;
        assert_eq!(
            editor_ui::graph_view_for_scene(ui, "main"),
            (1.5, [50., 32.])
        );
        assert_eq!(
            editor_ui::graph_layout_position(ui, "main", "door"),
            Some([77., 88.])
        );
    });
}

#[test]
fn undoing_to_an_unedited_generated_graph_keeps_the_original_project_bytes() {
    isolated(|| {
        use crate::editor_services::commands;
        use crate::rule_graph::RuleGraph;
        use crate::ui::editor_ui::{self, SceneRulesGraphCommandData};
        let a = project("A");
        add_scene(a.path());
        let mut app = opened(a.path());
        let ui = &mut app.tabs.ui;
        let meta = a.path().join("project.toml");
        let before = fs::read(&meta).unwrap();
        let rules = ui.scenes[0].rules.clone();
        let graph = RuleGraph::from_rule_set(&rules);
        let mut after_graph = graph.clone();
        after_graph
            .add_condition_node(toki_core::rules::RuleCondition::Always)
            .unwrap();
        assert!(editor_ui::execute_scene_rules_graph_command(
            ui,
            "main",
            SceneRulesGraphCommandData {
                before_graph: Some(graph),
                after_graph,
                before_rule_set: rules.clone(),
                after_rule_set: rules,
                before_layout: None,
                zoom: 1.0,
                pan: [50., 32.],
            }
        ));
        assert!(commands::undo(ui, None));
        app.save_working_project().unwrap();
        assert!(
            fs::read(&meta).unwrap() == before,
            "saved a generated graph after undo"
        );
    });
}

#[test]
fn an_unfinished_graph_survives_a_personal_view_autosave_and_project_switch() {
    isolated(|| {
        use crate::ui::editor_ui;
        let a = project("A");
        let b = project("B");
        add_scene(a.path());
        let mut app = opened(a.path());
        let ui = &mut app.tabs.ui;
        let mut graph = crate::rule_graph::RuleGraph::from_rule_set(&ui.scenes[0].rules);
        let id = graph
            .add_condition_node(toki_core::rules::RuleCondition::Always)
            .unwrap();
        graph.set_node_position(id, [77., 98.]).unwrap();
        editor_ui::set_rule_graph_for_scene(ui, "main".into(), graph.clone());
        editor_ui::set_graph_view_for_scene(ui, "main", 1.5, [50., 32.]);
        crate::editor_services::graph_metadata::persist_views(
            ui,
            app.core.project_manager.current_project.as_ref(),
        );
        app.open_project_at_path(b.path().to_owned());
        assert!(
            app.tabs.ui.project.pending_switch.is_some(),
            "lost unsaved graph on switch"
        );
        choose(&mut app, SwitchDecision::Save);
        let reopened = opened(a.path());
        assert_eq!(
            editor_ui::rule_graph_for_scene(&reopened.tabs.ui, "main"),
            Some(&graph)
        );
        assert!(reopened.tabs.ui.scenes[0].rules.rules.is_empty());
    });
}

#[test]
fn save_project_rejects_an_invalid_layout_before_writing_other_documents() {
    isolated(|| {
        let a = project("A");
        let path = add_scene(a.path());
        let before = fs::read(&path).unwrap();
        let mut app = opened(a.path());
        app.tabs.ui.scenes[0].maps.push("pond".into());
        change_title(&mut app);
        let state = &mut ui_editor_state_mut(&mut app.tabs.ui).ui;
        let root = &mut state.draft.as_mut().unwrap().root;
        root.children.push(root.children[0].clone());
        let result = app.save_working_project();
        assert_eq!(fs::read(path).unwrap(), before);
        assert!(result.unwrap_err().to_string().contains("Duplicate widget"));
        let state = &mut ui_editor_state_mut(&mut app.tabs.ui).ui;
        assert!(state.dirty);
        state.draft.as_mut().unwrap().root.children.pop();
        app.save_working_project().unwrap();
        assert!(!ui_editor_state(&app.tabs.ui).ui.dirty);
    });
}

#[test]
fn a_new_document_cannot_overwrite_another_layout_or_dialog() {
    isolated(|| {
        use crate::ui::{
            editor_context::dialog_state_mut,
            editor_ui::{DialogEditorState, UiEditorState},
        };
        for is_layout in [true, false] {
            let a = project("A");
            let mut app = opened(a.path());
            let path = if is_layout {
                let mut new = UiEditorState::new_layout(&[]);
                new.draft.as_mut().unwrap().id = "vitals".into();
                ui_editor_state_mut(&mut app.tabs.ui).ui = new;
                a.path().join("ui/vitals.json")
            } else {
                let mut new = DialogEditorState::new_dialog(&[]);
                new.draft.as_mut().unwrap().id = "smith".into();
                *dialog_state_mut(&mut app.tabs.ui) = new;
                let path = a.path().join("dialogs/smith.json");
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(
                    &path,
                    include_bytes!("../../../../example_project/Bellwake/dialogs/smith.json"),
                )
                .unwrap();
                path
            };
            let original = fs::read(&path).unwrap();
            let result = app.save_working_project();
            assert!(result.is_err(), "replaced {}", path.display());
            assert!(original == fs::read(&path).unwrap());
            assert!(app.has_pending_work());
        }
    });
}
