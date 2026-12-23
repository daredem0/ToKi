//! A scene's logical ID, current file and previous file can differ.
use super::super::save_workflow::add_scene;
use super::*;
use crate::ui::inspector::build_delete_scene_command;

fn mapped_scene_fixture() -> (TempDir, std::path::PathBuf, std::path::PathBuf) {
    let dir = fixture();
    let mut project = Project::new("flags".into(), dir.path().to_owned());
    project.load_metadata().unwrap();
    let relative = "scenes/nested/entry.json";
    project
        .metadata
        .scenes
        .insert("main".into(), relative.into());
    project.save_metadata().unwrap();
    let mapped = dir.path().join(relative);
    let fallback = dir.path().join("scenes/main.json");
    fs::create_dir(mapped.parent().unwrap()).unwrap();
    (dir, mapped, fallback)
}

#[test]
fn flag_rename_edits_the_runtime_scene_and_preserves_a_shadowed_file() {
    isolated(|| {
        use toki_core::project_assets::{load_scene_from_path, resolve_project_scene_path};
        let (dir, mapped, fallback) = mapped_scene_fixture();
        let original = fs::read(&fallback).unwrap();
        let mut scene = load_scene_from_path(&fallback).unwrap();
        scene.rules.rules[0].priority = 7;
        fs::write(&mapped, serde_json::to_string(&scene).unwrap()).unwrap();
        let mut app = opened(dir.path());
        let plan = preview(&app);
        let sites = plan.sites.clone();
        confirm(&mut app, plan).unwrap();
        app.save_working_project().unwrap();

        let path = resolve_project_scene_path(dir.path(), "main").unwrap();
        let played = load_scene_from_path(&path).unwrap();
        assert_eq!(path, mapped);
        assert!(matches!(&played.rules.rules[0].actions[0],
            toki_core::rules::RuleAction::ClearFlag {flag} if flag=="gate_open"));
        assert_eq!(played.rules.rules[0].priority, 7);
        assert_eq!(fs::read(&fallback).unwrap(), original);
        assert_eq!(sites.iter().filter(|s| s.contains("entry.json")).count(), 2);
        let reopened = opened(dir.path());
        check(&reopened, "gate_open");
        assert_eq!(
            reopened.tabs.ui.get_scene("main").unwrap().rules,
            played.rules
        );
    });
}

#[test]
fn a_newly_available_mapping_invalidates_a_preview_of_the_fallback() {
    isolated(|| {
        let (dir, mapped, fallback) = mapped_scene_fixture();
        let mut app = opened(dir.path());
        let plan = preview(&app);
        fs::copy(&fallback, &mapped).unwrap();
        let error = confirm(&mut app, plan).unwrap_err();
        assert!(format!("{error:#}").contains("entry.json"), "{error:#}");
        check(&app, "letter");
        assert!(!app.tabs.ui.can_undo());

        fs::remove_file(&mapped).unwrap();
        let plan = preview(&app);
        confirm(&mut app, plan).unwrap();
        app.save_working_project().unwrap();
        assert!(!mapped.exists());
        check(&opened(dir.path()), "gate_open");
    });
}

#[test]
fn replacing_a_fallback_with_a_mapping_after_confirmation_stops_publication() {
    isolated(|| {
        let (dir, mapped, fallback) = mapped_scene_fixture();
        let mut app = opened(dir.path());
        let plan = preview(&app);
        confirm(&mut app, plan).unwrap();
        let saved = fs::read(&fallback).unwrap();
        let manifest = fs::read(dir.path().join("project.toml")).unwrap();
        fs::copy(&fallback, &mapped).unwrap();

        let error = app.save_working_project().unwrap_err();
        assert!(format!("{error:#}").contains("entry.json"), "{error:#}");
        assert_eq!(fs::read(&fallback).unwrap(), saved);
        assert_eq!(fs::read(&mapped).unwrap(), saved);
        assert_eq!(fs::read(dir.path().join("project.toml")).unwrap(), manifest);
        assert!(app.has_pending_work());

        fs::remove_file(&mapped).unwrap();
        app.save_working_project().unwrap();
        check(&opened(dir.path()), "gate_open");
    });
}

#[test]
fn deletion_cannot_expose_another_scene_with_the_same_id_on_reopen() {
    isolated(|| {
        let (dir, mapped, fallback) = mapped_scene_fixture();
        fs::copy(&fallback, &mapped).unwrap();
        let mut app = opened(dir.path());
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        if let Ok(cmd) = build_delete_scene_command(&app.tabs.ui, project, "main") {
            assert!(!commands::execute_with_project(
                &mut app.tabs.ui,
                project,
                cmd
            ));
        }
        assert!(mapped.is_file() && fallback.is_file());
        assert!(!app.tabs.ui.can_undo());
        assert!(app.tabs.ui.get_scene("main").is_some());
    });
}

#[test]
fn a_deleted_mapping_does_not_redirect_a_new_scene_with_the_old_name() {
    isolated(|| {
        let (dir, mapped, fallback) = mapped_scene_fixture();
        fs::rename(&fallback, &mapped).unwrap();
        let mut app = opened(dir.path());
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        let cmd = build_delete_scene_command(&app.tabs.ui, project, "main").unwrap();
        assert!(commands::execute_with_project(
            &mut app.tabs.ui,
            project,
            cmd
        ));
        app.tabs.ui.add_scene("main".into()).description = Some("new".into());
        app.save_working_project().unwrap();
        assert!(fallback.is_file() && !mapped.exists());
        assert_eq!(
            opened(dir.path())
                .tabs
                .ui
                .get_scene("main")
                .unwrap()
                .description
                .as_deref(),
            Some("new")
        );
    });
}

#[test]
fn undo_after_deleting_and_saving_a_mapped_scene_restores_its_original_destination() {
    isolated(|| {
        let (dir, mapped, fallback) = mapped_scene_fixture();
        fs::rename(&fallback, &mapped).unwrap();
        let bytes = fs::read(&mapped).unwrap();
        let mut app = opened(dir.path());
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        let cmd = build_delete_scene_command(&app.tabs.ui, project, "main").unwrap();
        assert!(commands::execute_with_project(
            &mut app.tabs.ui,
            project,
            cmd
        ));
        app.save_working_project().unwrap();
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        assert!(commands::undo(&mut app.tabs.ui, Some(project)));
        assert_eq!(fs::read(&mapped).unwrap(), bytes);
        app.tabs
            .ui
            .scenes
            .iter_mut()
            .find(|scene| scene.name == "main")
            .unwrap()
            .description = Some("restored".into());
        app.save_working_project().unwrap();
        assert!(!fallback.exists());
        assert_eq!(
            opened(dir.path())
                .tabs
                .ui
                .get_scene("main")
                .unwrap()
                .description
                .as_deref(),
            Some("restored")
        );
    });
}

#[test]
fn deleting_a_scene_checks_the_version_loaded_before_the_action() {
    isolated(|| {
        let a = project("A");
        let path = add_scene(a.path());
        let mut app = opened(a.path());
        let p = app.core.project_manager.current_project.as_mut().unwrap();
        let saved = fs::read(&path).unwrap();
        let mut external = saved.clone();
        external.push(b' ');
        fs::write(&path, &external).unwrap();
        if let Ok(cmd) = build_delete_scene_command(&app.tabs.ui, p, "main") {
            assert!(!commands::execute_with_project(&mut app.tabs.ui, p, cmd));
        }
        assert_eq!(fs::read(&path).unwrap(), external);
        assert!(!app.tabs.ui.can_undo());
        assert!(app.tabs.ui.get_scene("main").is_some());

        fs::write(&path, &saved).unwrap();
        let cmd = build_delete_scene_command(&app.tabs.ui, p, "main").unwrap();
        assert!(commands::execute_with_project(&mut app.tabs.ui, p, cmd));
        assert!(commands::undo(&mut app.tabs.ui, Some(p)));
        assert_eq!(fs::read(&path).unwrap(), saved);
    });
}

#[test]
fn a_new_scene_cannot_overwrite_a_file_created_after_opening() {
    isolated(|| {
        let a = project("A");
        let mut app = opened(a.path());
        app.tabs.ui.add_scene("pond".into()).description = Some("mine".into());
        let path = a.path().join("scenes/pond.json");
        let external = serde_json::to_string(&Scene::new("pond".into())).unwrap();
        fs::write(&path, &external).unwrap();
        let error = app.save_working_project().unwrap_err();
        assert!(format!("{error:#}").contains("pond.json"));
        assert_eq!(fs::read_to_string(&path).unwrap(), external);
        assert!(app.has_pending_work());
        fs::remove_file(&path).unwrap();
        app.save_working_project().unwrap();
        let next = opened(a.path());
        assert_eq!(
            next.tabs
                .ui
                .get_scene("pond")
                .unwrap()
                .description
                .as_deref(),
            Some("mine")
        );
    });
}

#[test]
fn a_new_scene_reusing_a_deleted_name_is_an_unsaved_document() {
    isolated(|| {
        let dir = project("rooms");
        let path = add_scene(dir.path());
        let mut app = opened(dir.path());
        let p = app.core.project_manager.current_project.as_mut().unwrap();
        let cmd = build_delete_scene_command(&app.tabs.ui, p, "main").unwrap();
        assert!(commands::execute_with_project(&mut app.tabs.ui, p, cmd));
        app.tabs.ui.add_scene("main".into());
        assert!(
            app.has_pending_work(),
            "a deleted file is not a saved draft"
        );
        app.save_working_project().unwrap();
        assert!(path.exists());
        assert!(!app.has_pending_work());
        let reopened = opened(dir.path());
        assert_eq!(reopened.tabs.ui.scenes.len(), 1);
    });
}

#[test]
fn the_scene_id_in_a_file_must_agree_with_the_project_index() {
    isolated(|| {
        let good = project("good");
        add_scene(good.path());
        let other = project("other");
        let path = other.path().join("scenes/main.json");
        fs::write(
            &path,
            serde_json::to_string(&Scene::new("pond".into())).unwrap(),
        )
        .unwrap();
        let mut app = opened(good.path());
        app.open_project_at_path(other.path().into());
        assert!(app
            .tabs
            .ui
            .project
            .error
            .as_ref()
            .is_some_and(|s| s.contains("main.json") && s.contains("pond")));
        assert!(app.tabs.ui.get_scene("main").is_some());
        assert_eq!(
            app.core
                .project_manager
                .current_project
                .as_ref()
                .unwrap()
                .path,
            good.path()
        );
        assert!(!other.path().join("scenes/pond.json").exists());
    });
}

#[test]
fn the_add_scene_button_skips_an_occupied_number_after_deletion() {
    isolated(|| {
        let dir = project("rooms");
        add_scene(dir.path());
        let mut app = opened(dir.path());
        app.tabs.ui.add_scene("Scene 3".into()).description = Some("already here".into());
        app.save_working_project().unwrap();
        let path = dir.path().join("scenes/Scene 3.json");
        let original = fs::read(&path).unwrap();
        crate::test_support::click_label(&egui::Context::default(), "+ Add Scene", |ui| {
            app.tabs
                .ui
                .render_hierarchy_and_maps_combined_panel(ui.ctx(), None, None, None);
        });
        let names = app
            .tabs
            .ui
            .scenes
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, ["main", "Scene 3", "Scene 4"]);
        app.save_working_project().unwrap();
        assert_eq!(fs::read(&path).unwrap(), original);
        assert!(opened(dir.path()).tabs.ui.get_scene("Scene 4").is_some());
    });
}

#[test]
fn duplicate_scene_ids_and_unmapped_nested_names_stop_save_before_any_write() {
    isolated(|| {
        let dir = project("rooms");
        let path = add_scene(dir.path());
        let original = fs::read(&path).unwrap();
        for name in ["main", "rooms/stair"] {
            let mut app = opened(dir.path());
            app.tabs.ui.add_scene(name.into()).description = Some("new".into());
            assert!(app.save_working_project().is_err(), "accepted {name}");
            assert_eq!(fs::read(&path).unwrap(), original);
            assert!(!dir.path().join("scenes/rooms/stair.json").exists());
        }
    });
}

#[test]
fn scene_index_keeps_unlisted_files_in_order_and_rejects_ambiguous_mappings() {
    isolated(|| {
        let (dir, mapped, fallback) = mapped_scene_fixture();
        fs::copy(&fallback, &mapped).unwrap();
        let other = dir.path().join("scenes/attic.json");
        fs::write(
            &other,
            serde_json::to_string(&Scene::new("attic".into())).unwrap(),
        )
        .unwrap();
        let mut app = opened(dir.path());
        let index = app.core.project_manager.get_project_assets().unwrap();
        assert_eq!(index.get_scene_names(), ["attic", "main", "pond"]);
        assert_eq!(index.scenes["main"].path, mapped);
        assert!(index.scenes.values().all(|asset| asset.path != fallback));
        let current = app.tabs.ui.project.session;

        let mut another = Project::new("flags".into(), dir.path().to_owned());
        another.load_metadata().unwrap();
        another
            .metadata
            .scenes
            .insert("alias".into(), "scenes/nested/entry.json".into());
        another.save_metadata().unwrap();
        app.open_project_at_path(dir.path().into());
        let error = app.tabs.ui.project.error.as_ref().unwrap();
        assert!(
            error.contains("Multiple scene IDs") && error.contains("entry.json"),
            "{error}"
        );
        assert_eq!(app.tabs.ui.project.session, current);
    });
}
