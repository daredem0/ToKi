#[path = "linked_workflow_tests.rs"]
mod linked_workflow;
use super::EditorApp;
use crate::project::Project;
use crate::ui::editor_context::{ui_editor_state, ui_editor_state_mut};
use crate::ui::editor_ui::SwitchDecision;
use std::fs;
use std::path::Path;
use tempfile::{tempdir, TempDir};
use toki_core::Scene;

#[path = "example_workflow_tests.rs"]
mod examples;
#[path = "flag_workflow_tests.rs"]
mod flag_workflow;
#[path = "map_workflow_tests.rs"]
mod map_workflow;
#[path = "save_workflow_tests.rs"]
mod save_workflow;

const VITALS: &str = include_str!("../../../../example_project/Bellwake/ui/vitals.json");

// Project activation writes preferences. Give the real handler its own working
// directory and user profile without changing process globals in other tests.
const SESSION_CHILD: &str = "TOKI_EDITOR_SESSION_TEST";

fn in_session_child() -> bool {
    let thread = std::thread::current();
    std::env::var(SESSION_CHILD).as_deref() == Ok(thread.name().unwrap())
}

fn isolated(test: fn()) {
    if in_session_child() {
        test();
    } else {
        run_session_test(tempdir().unwrap().path());
    }
}

fn run_session_test(dir: &Path) {
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .current_dir(dir)
        .env(SESSION_CHILD, name)
        .env("XDG_CONFIG_HOME", dir)
        .env("TMPDIR", dir)
        .env("APPDATA", dir)
        .env("HOME", dir)
        .output()
        .unwrap();
    assert!(
        output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn project(name: &str) -> TempDir {
    let dir = tempdir().unwrap();
    Project::new(name.into(), dir.path().to_owned())
        .save_metadata()
        .unwrap();
    fs::create_dir(dir.path().join("ui")).unwrap();
    fs::create_dir(dir.path().join("scenes")).unwrap();
    fs::write(dir.path().join("ui/vitals.json"), VITALS).unwrap();
    dir
}

fn opened(path: &Path) -> EditorApp {
    let mut app = EditorApp::new(None);
    app.open_project_at_path(path.to_owned());
    assert!(
        app.tabs.ui.project.error.is_none(),
        "{:?}",
        app.tabs.ui.project.error
    );
    assert!(app.tabs.ui.project.pending_switch.is_none());
    assert_eq!(
        app.core
            .project_manager
            .current_project
            .as_ref()
            .unwrap()
            .path,
        path
    );
    app
}

fn change_title(app: &mut EditorApp) {
    let mut layout: toki_core::ui_layout::UiLayoutAsset = serde_json::from_str(VITALS).unwrap();
    layout.title = "unsaved owner A".into();
    let state = &mut ui_editor_state_mut(&mut app.tabs.ui).ui;
    state.loaded_layout_id = Some("vitals".into());
    state.selected_layout_id = Some("vitals".into());
    state.draft = Some(layout);
    state.dirty = true;
}

#[test]
fn switching_projects_never_writes_a_layout_to_the_next_owner() {
    isolated(|| {
        let a = project("A");
        let b = project("B");
        let mut app = opened(a.path());
        change_title(&mut app);
        app.open_project_at_path(b.path().to_owned());
        app.save_working_project().unwrap();
        let data = fs::read_to_string(b.path().join("ui/vitals.json")).unwrap();
        let actual: serde_json::Value = serde_json::from_str(&data).unwrap();
        assert_ne!(actual["title"], "unsaved owner A");
        assert_eq!(data, VITALS);
    });
}

#[test]
fn preferences_import_the_legacy_file_once_and_leave_the_checkout_untouched() {
    isolated(|| {
        let path = Path::new("toki_editor_config.json");
        let mut legacy = crate::config::EditorConfig::default();
        legacy.set_project_path("legacy".into());
        fs::write(path, serde_json::to_vec(&legacy).unwrap()).unwrap();
        let original = fs::read(path).unwrap();
        let mut config = crate::config::EditorConfig::load().unwrap();
        assert_eq!(config.project_path.as_deref(), Some(Path::new("legacy")));
        config.set_project_path("new".into());
        config.save().unwrap();
        assert!(
            fs::read(path).unwrap() == original,
            "wrote into the checkout"
        );
        fs::remove_file(path).unwrap();
        let config = crate::config::EditorConfig::load().unwrap();
        assert_eq!(config.project_path.as_deref(), Some(Path::new("new")));
        assert!(!path.exists());
    });
}

#[test]
fn failed_open_preserves_the_active_edit_and_its_owner() {
    isolated(|| {
        let a = project("A");
        let b = project("B");
        let mut app = opened(a.path());
        change_title(&mut app);
        fs::write(b.path().join("scenes/missing.json"), "[").unwrap();
        app.open_project_at_path(b.path().to_owned());
        choose(&mut app, SwitchDecision::Discard);
        assert!(app
            .tabs
            .ui
            .project
            .pending_switch
            .as_ref()
            .unwrap()
            .error
            .is_some());
        assert_eq!(
            app.core
                .project_manager
                .current_project
                .as_ref()
                .unwrap()
                .path,
            a.path()
        );
        assert!(ui_editor_state(&app.tabs.ui).ui.dirty);
        app.save_working_project().unwrap();
        assert_eq!(
            fs::read_to_string(b.path().join("ui/vitals.json")).unwrap(),
            VITALS
        );
    });
}

#[test]
fn a_reopened_project_rejects_work_from_the_first_session_at_the_same_path() {
    isolated(|| {
        let a = project("A");
        let mut app = opened(a.path());
        change_title(&mut app);
        // Deliver new manager state to the original tabs, simulating a late
        // save request in an editor reopening the same project.
        app.core
            .project_manager
            .open_project(a.path().to_owned())
            .unwrap();
        assert!(app.save_working_project().is_err());
        assert!(ui_editor_state(&app.tabs.ui).ui.dirty);
        assert_eq!(
            fs::read_to_string(a.path().join("ui/vitals.json")).unwrap(),
            VITALS
        );
    });
}

fn choose(app: &mut EditorApp, decision: SwitchDecision) {
    app.tabs
        .ui
        .project
        .pending_switch
        .as_mut()
        .unwrap()
        .decision = Some(decision);
    app.resolve_switch();
}

#[test]
fn cancel_keeps_edits_and_discard_retires_them_only_after_a_successful_open() {
    isolated(|| {
        let a = project("A");
        let b = project("B");
        let mut app = opened(a.path());
        let first = app.tabs.ui.project.session;
        change_title(&mut app);
        app.open_project_at_path(b.path().to_owned());
        choose(&mut app, SwitchDecision::Cancel);
        assert_eq!(app.tabs.ui.project.session, first);
        assert!(ui_editor_state(&app.tabs.ui).ui.dirty);
        app.open_project_at_path(b.path().to_owned());
        choose(&mut app, SwitchDecision::Discard);
        assert_ne!(app.tabs.ui.project.session, first);
        assert_eq!(app.core.config.project_path.as_deref(), Some(b.path()));
        assert!(ui_editor_state(&app.tabs.ui).ui.draft.is_none());
        assert!(!app.tabs.ui.command_history.can_undo());
        app.save_working_project().unwrap();
        for dir in [a, b] {
            assert_eq!(
                fs::read_to_string(dir.path().join("ui/vitals.json")).unwrap(),
                VITALS
            );
        }
    });
}

#[test]
fn saving_during_project_switch_writes_the_original_draft_once() {
    isolated(|| {
        let a = project("A");
        let b = project("B");
        let mut app = opened(a.path());
        change_title(&mut app);
        app.open_project_at_path(b.path().to_owned());
        choose(&mut app, SwitchDecision::Save);
        assert_eq!(app.core.config.project_path.as_deref(), Some(b.path()));
        assert!(!ui_editor_state(&app.tabs.ui).ui.dirty);
        assert!(fs::read_to_string(a.path().join("ui/vitals.json"))
            .unwrap()
            .contains("unsaved owner A"));
        assert_eq!(
            fs::read_to_string(b.path().join("ui/vitals.json")).unwrap(),
            VITALS
        );
    });
}

#[cfg(unix)]
fn attach_slow_inspector(app: &mut EditorApp, project: &Path) -> std::path::PathBuf {
    use toki_core::playtest::{Launch, Start};
    let panel = &mut app.tabs.ui.playtest;
    panel.queue(Launch {
        start: Start::default(),
        paused: true,
        recording: None,
    });
    let dir = panel.prepare(project).unwrap().to_owned();
    let child = std::process::Command::new("sh")
        .args([
            "-c",
            r#"sleep 0.2; test -f "$1/command-0.json" && touch "$1.stopped""#,
            "child",
        ])
        .arg(&dir)
        .spawn()
        .unwrap();
    panel.attach(child);
    dir
}

#[test]
#[cfg(unix)]
fn editor_exit_waits_for_current_and_retiring_inspectors_to_release_their_scratch_files() {
    isolated(|| {
        let a = project("A");
        let b = project("B");
        let mut app = opened(a.path());
        let first = attach_slow_inspector(&mut app, a.path());
        app.open_project_at_path(b.path().to_owned());
        let second = attach_slow_inspector(&mut app, b.path());
        let active = attach_slow_inspector(&mut app, b.path());
        drop(app);
        for dir in [first, second, active] {
            assert!(
                dir.with_extension("stopped").is_file(),
                "Inspector did not see Stop in {dir:?}"
            );
            assert!(!dir.exists(), "Leaked a runtime directory at {dir:?}");
        }
    });
}

fn dirty_tool(app: &mut EditorApp, tool: &str) {
    use crate::ui::{editor_context as context, entity_editor};
    let ui = &mut app.tabs.ui;
    match tool {
        "sprite" => context::sprite_state_mut(ui).new_canvas(12, 14),
        "animation" => context::animation_state_mut(ui).authoring.dirty = true,
        "sound cue" => {
            use toki_core::audio::{Cue, CueKind};
            ui.audio.edit_draft(Cue::new(
                "foot".into(),
                CueKind::OneShot,
                vec!["step".into()],
            ));
        }
        "entity definition" => {
            let def = entity_editor::create_default_definition("pear", "Pear", "item");
            let path = app
                .core
                .config
                .project_path
                .as_ref()
                .unwrap()
                .join("entities/pear.json");
            let mut edit = entity_editor::EntityEditState::from_definition(def, path);
            edit.mark_dirty();
            context::entity_editor_state_mut(ui).edit_state = Some(edit);
        }
        _ => unreachable!(),
    }
}

#[test]
fn specialized_tools_stay_with_their_owner_until_cancel_or_discard() {
    isolated(|| {
        use crate::test_support::files_in;
        let a = project("A");
        let b = project("B");
        let before = (files_in(a.path()), files_in(b.path()));
        for tool in ["sprite", "animation", "entity definition", "sound cue"] {
            let mut app = opened(a.path());
            let owner = app.tabs.ui.project.session;
            dirty_tool(&mut app, tool);
            app.open_project_at_path(b.path().to_owned());
            choose(&mut app, SwitchDecision::Save);
            let error = app
                .tabs
                .ui
                .project
                .pending_switch
                .as_ref()
                .unwrap()
                .error
                .as_deref()
                .unwrap();
            assert!(error.contains(tool), "{error}");
            choose(&mut app, SwitchDecision::Cancel);
            assert_eq!(app.tabs.ui.project.session, owner);
            assert!(app.has_pending_work(), "{tool}");
            app.open_project_at_path(b.path().to_owned());
            choose(&mut app, SwitchDecision::Discard);
            assert!(!app.has_pending_work(), "{tool}");
            assert_eq!(app.core.config.project_path.as_deref(), Some(b.path()));
            assert!(before == (files_in(a.path()), files_in(b.path())));
        }
    });
}

#[test]
fn a_settings_edit_and_an_unsaved_dialog_are_saved_only_in_their_original_project() {
    isolated(|| {
        use crate::ui::editor_context::dialog_state_mut;
        use crate::ui::editor_ui::DialogEditorState;
        let a = project("A");
        let b = project("B");
        let before = crate::test_support::files_in(b.path());
        let mut app = opened(a.path());
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        let draft = app.tabs.ui.project_settings_draft_for(project);
        draft.description = "Only in A".to_owned();
        assert!(crate::project::apply_project_settings_draft(project, draft));
        *dialog_state_mut(&mut app.tabs.ui) = DialogEditorState::new_dialog(&[]);
        app.open_project_at_path(b.path().to_owned());
        choose(&mut app, SwitchDecision::Save);
        assert!(dialog_state_mut(&mut app.tabs.ui).draft.is_none());
        let current = app.core.project_manager.current_project.as_ref().unwrap();
        assert_ne!(
            app.tabs.ui.project_settings_draft_for(current).description,
            "Only in A"
        );
        app.save_working_project().unwrap();
        assert!(before == crate::test_support::files_in(b.path()));
        assert!(a.path().join("dialogs/dialog_1.json").is_file());
        assert!(fs::read_to_string(a.path().join("project.toml"))
            .unwrap()
            .contains("Only in A"));
    });
}

#[test]
fn previous_validation_cannot_report_into_a_new_opening_of_the_same_path() {
    isolated(|| {
        use crate::background_tasks::ValidateAssetsJob;
        let a = project("A");
        let mut app = opened(a.path());
        let original = app.tabs.ui.project.session;
        app.command_coordinator
            .background_tasks
            .start_validate_assets(ValidateAssetsJob {
                project_path: a.path().into(),
            })
            .unwrap();
        // Leave the worker's Started event and all progress in its old receiver.
        app.open_project_at_path(a.path().to_owned());
        assert_ne!(app.tabs.ui.project.session, original);
        app.poll_background_task_updates();
        assert!(!app.command_coordinator.background_tasks.is_running());
        assert!(!app.tabs.ui.project.background_task_running);
        assert!(app.tabs.ui.project.background_task_status.is_none());
    });
}

#[test]
fn cancel_does_not_run_a_save_queued_behind_the_switch_prompt() {
    isolated(|| {
        use crate::ui::editor_ui::ProjectRequest;
        let a = project("A");
        let b = project("B");
        let mut app = opened(a.path());
        change_title(&mut app);
        app.open_project_at_path(b.path().to_owned());
        let project = &mut app.tabs.ui.project;
        project.request(ProjectRequest::SaveProject);
        project.pending_switch.as_mut().unwrap().decision = Some(SwitchDecision::Cancel);
        app.handle_post_render_requests();
        app.handle_post_render_requests();
        assert!(
            app.has_pending_work(),
            "a hidden Save cleared the active edit"
        );
        for dir in [a.path(), b.path()] {
            assert_eq!(
                fs::read_to_string(dir.join("ui/vitals.json")).unwrap(),
                VITALS
            );
        }
        app.tabs.ui.project.request(ProjectRequest::SaveProject);
        app.handle_post_render_requests();
        assert!(
            !app.has_pending_work(),
            "explicit Save after Cancel must work"
        );
    });
}

#[test]
fn a_play_request_cannot_bypass_an_unresolved_switch_decision() {
    isolated(|| {
        use crate::ui::editor_ui::ProjectRequest;
        let a = project("A");
        let b = project("B");
        let scene = save_workflow::add_scene(a.path());
        let mut app = opened(a.path());
        change_title(&mut app);
        app.open_project_at_path(b.path().to_owned());
        // A save attempt would hit this conflict before launching any process.
        fs::write(&scene, "conflict").unwrap();
        app.tabs.ui.project.request(ProjectRequest::PlayScene);
        app.handle_post_render_requests();
        let project = &app.tabs.ui.project;
        assert!(project.pending_switch.is_some());
        assert!(
            project.error.is_none(),
            "play bypassed the prompt: {:?}",
            project.error
        );
        assert_eq!(app.tabs.ui.project.take_request(), None);
        assert!(app.has_pending_work());
    });
}

#[test]
fn both_new_project_requests_choose_the_template_and_a_free_name_once() {
    isolated(|| {
        use crate::project::ProjectTemplateKind;
        use crate::ui::editor_ui::ProjectRequest;
        let dir = tempdir().unwrap();
        fs::create_dir(dir.path().join("NewProject")).unwrap();
        let mut app = EditorApp::new(None);
        app.core.config.set_project_path(dir.path().join("current"));
        for (request, template) in [
            (ProjectRequest::NewProject, ProjectTemplateKind::Empty),
            (
                ProjectRequest::NewTopDownProject,
                ProjectTemplateKind::TopDownStarter,
            ),
        ] {
            app.tabs.ui.project.request(request);
            app.handle_project_requests();
            let state = &mut app.tabs.ui.project;
            assert_eq!(
                state.new_project_parent_directory.as_deref(),
                Some(dir.path())
            );
            assert_eq!(state.new_project_name, "NewProject1");
            assert_eq!(state.new_project_template, template);
            assert!(state.show_new_project_dialog);
            state.show_new_project_dialog = false;
            app.handle_project_requests();
            assert!(!app.tabs.ui.project.show_new_project_dialog);
        }
    });
}
