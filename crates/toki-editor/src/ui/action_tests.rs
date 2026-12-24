//! Exercise each actual widget adapter in a headless egui frame.
use egui::{Context, Pos2, Ui};
use std::collections::BTreeMap;
use toki_core::{
    atmosphere::{AtmosphereCommand, Channel},
    rules::{RuleAction, RuleFlagValueSource},
    scene::{SceneAnchor, SceneAnchorKind},
    FlagValue, Scene, SceneTransitionEffect,
};

type Editor = fn(&mut Ui, &mut RuleAction, &[Scene], &BTreeMap<String, Vec<String>>) -> bool;

fn destination(name: &str, spawn: &str) -> Scene {
    let mut scene = Scene::new(name.into());
    scene.add_anchor(SceneAnchor {
        id: spawn.into(),
        kind: SceneAnchorKind::SpawnPoint,
        position: glam::IVec2::ZERO,
        facing: None,
    });
    scene
}

struct Frame {
    ctx: Context,
    edit: Editor,
    labels: BTreeMap<String, Pos2>,
    actions: Vec<RuleAction>,
}

impl Frame {
    fn new(edit: Editor) -> Self {
        Self {
            ctx: Context::default(),
            edit,
            labels: Default::default(),
            actions: vec![],
        }
    }

    fn edit_action<'a>(&'a mut self, action: &'a mut RuleAction) -> impl FnMut(&mut Ui) + 'a {
        let scenes = [destination("Pond", "shore"), destination("Bay", "dock")];
        let dialogs = BTreeMap::from([("forge".into(), vec![]), ("post".into(), vec![])]);
        move |ui| {
            let before = action.clone();
            let changed = (self.edit)(ui, action, &scenes, &dialogs);
            assert_eq!(
                changed,
                before != *action,
                "reported a spurious edit to {before:?}"
            );
            if changed {
                self.actions.push(action.clone());
            }
        }
    }

    fn draw(&mut self, action: &mut RuleAction) {
        self.labels =
            crate::test_support::draw_panel(&self.ctx.clone(), vec![], self.edit_action(action));
    }

    fn click(&mut self, action: &mut RuleAction, label: &str) {
        self.labels =
            crate::test_support::click_label(&self.ctx.clone(), label, self.edit_action(action));
    }
}

fn switch(scene: &str, spawn: &str, fade: bool, duration_ms: Option<u32>) -> RuleAction {
    RuleAction::SwitchScene {
        scene_name: scene.into(),
        spawn_point_id: spawn.into(),
        transition: fade.then_some(SceneTransitionEffect::Fade),
        duration_ms,
    }
}

pub(super) fn exercise(edit: Editor) {
    for original in [
        switch("Pond", "shore", false, None),
        switch("Pond", "shore", true, Some(430)),
        switch("missing", "unknown", true, None),
        switch("Bay", "dock", false, Some(0)),
        RuleAction::SetFlag {
            flag: "won".into(),
            value: RuleFlagValueSource::Literal(FlagValue::Int(7)),
        },
        RuleAction::StartDialog {
            dialog_id: "missing".into(),
        },
    ] {
        let mut action = original.clone();
        let mut frame = Frame::new(edit);
        frame.draw(&mut action);
        assert_eq!(
            action, original,
            "opening a widget changed the saved action"
        );
        assert!(frame.actions.is_empty());
    }
    let mut music = RuleAction::PlayMusic {
        track_id: String::new(),
    };
    let mut frame = Frame::new(edit);
    frame.draw(&mut music);
    assert!(
        frame
            .labels
            .contains_key("PlayMusic requires a non-empty track id"),
        "missing field issue in {:?}",
        frame.labels.keys()
    );
    let flag = exercise_set_flag(edit);
    let (transition, dialog) = exercise_transition_and_dialog(edit);
    let mut actions = exercise_atmosphere(edit);
    let mut cue = RuleAction::PlayCue(toki_core::audio::PlayCue {
        cue: "reed".into(),
        ..Default::default()
    });
    let mut frame = Frame::new(edit);
    frame.draw(&mut cue);
    frame.click(&mut cue, "At entity");
    assert!(
        matches!(&cue,RuleAction::PlayCue(c) if c.target==Some(toki_core::rules::RuleTarget::Player))
    );
    actions.push(cue);
    let mut cancel = RuleAction::CancelCueGroup {
        group: "strike".into(),
    };
    frame.draw(&mut cancel);
    assert!(frame.labels.contains_key("Cancel group"));
    actions.push(cancel);
    actions.extend([flag, dialog, transition]);
    check_round_trip(actions);
}

fn exercise_atmosphere(edit: Editor) -> Vec<RuleAction> {
    let mut frame = Frame::new(edit);
    let mut action = RuleAction::Atmosphere(super::atmosphere::default_command());
    let mut selected = Channel::Rain;
    let mut actions = vec![];
    for channel in Channel::ALL {
        frame.click(&mut action, &format!("{selected:?}"));
        frame.click(&mut action, &format!("{channel:?}"));
        assert_eq!(
            action,
            RuleAction::Atmosphere(AtmosphereCommand::Set {
                channel,
                enabled: Some(true),
                intensity: None,
                fade_ticks: 0,
            })
        );
        actions.push(action.clone());
        selected = channel;
    }
    for label in ["Set atmosphere", "Reset channel"] {
        frame.click(&mut action, label);
    }
    assert_eq!(
        action,
        RuleAction::Atmosphere(AtmosphereCommand::Reset {
            channel: Channel::Lightning,
            fade_ticks: 0,
        })
    );
    actions.push(action.clone());
    for label in ["Reset channel", "Gust"] {
        frame.click(&mut action, label);
    }
    assert_eq!(
        action,
        RuleAction::Atmosphere(AtmosphereCommand::Gust {
            strength: 65,
            ticks: 84
        })
    );
    actions.push(action.clone());
    for (from, to) in [
        ("Gust", "Set time of day"),
        ("Set time of day", "Reset time of day"),
        ("Reset time of day", "Weather switch"),
        ("Weather switch", "Trigger strike"),
    ] {
        frame.click(&mut action, from);
        frame.click(&mut action, to);
        actions.push(action.clone());
    }
    assert_eq!(
        action,
        RuleAction::Atmosphere(AtmosphereCommand::TriggerStrike)
    );
    actions
}

fn exercise_set_flag(edit: Editor) -> RuleAction {
    let mut action = RuleAction::SetFlag {
        flag: "won".into(),
        value: RuleFlagValueSource::Literal(FlagValue::Int(7)),
    };
    let mut frame = Frame::new(edit);
    for label in ["Int", "Bool", "Enabled"] {
        frame.click(&mut action, label);
    }
    assert_eq!(
        action,
        RuleAction::SetFlag {
            flag: "won".into(),
            value: RuleFlagValueSource::Literal(FlagValue::Bool(true)),
        }
    );
    assert_eq!(frame.actions.len(), 2);
    action
}

fn exercise_transition_and_dialog(edit: Editor) -> (RuleAction, RuleAction) {
    let mut frame = Frame::new(edit);
    let mut action = switch("Pond", "shore", false, None);
    frame.click(&mut action, "Pond");
    frame.click(&mut action, "Bay");
    let issue = "SwitchScene target spawn point 'shore' does not exist in scene 'Bay'";
    assert!(
        frame.labels.contains_key(issue),
        "missing warning in {:?}",
        frame.labels.keys()
    );
    for label in ["shore", "dock", "Override Fade"] {
        frame.click(&mut action, label);
    }
    assert!(!frame.labels.contains_key(issue));
    assert_eq!(action, switch("Bay", "dock", true, Some(250)));
    assert_eq!(frame.actions.len(), 3);
    frame.click(&mut action, "Override Fade");
    assert_eq!(action, switch("Bay", "dock", false, None));
    let mut dialog = RuleAction::StartDialog {
        dialog_id: "missing".into(),
    };
    frame.draw(&mut dialog);
    assert!(frame
        .labels
        .contains_key("StartDialog target 'missing' does not exist"));
    dialog = RuleAction::StartDialog {
        dialog_id: "forge".into(),
    };
    frame.click(&mut dialog, "forge");
    frame.click(&mut dialog, "post");
    assert_eq!(
        dialog,
        RuleAction::StartDialog {
            dialog_id: "post".into()
        }
    );
    (action, dialog)
}

fn check_round_trip(actions: Vec<RuleAction>) {
    use crate::{editor_services::documents, project::ProjectManager, test_support};
    const ROOM: &str = "02_Mosswalk";
    let project = test_support::example("Bellwake");
    let root = project.path();
    let mut manager = ProjectManager::new();
    manager.open_project(root.to_owned()).unwrap();
    let mut ui = super::EditorUI::new();
    ui.scenes = manager.load_scenes().unwrap();
    let scene = ui.scenes.iter_mut().find(|s| s.name == ROOM).unwrap();
    scene.rules =
        serde_json::from_str(r#"{"rules":[{"id":"visit","trigger":"OnStart"}]}"#).unwrap();
    let rules = exercise_action_history(&mut ui, ROOM, actions);
    let docs = documents::working(&ui, manager.current_project.as_ref().unwrap()).unwrap();
    let changes = manager.save_current_project(docs).unwrap();
    for change in changes {
        assert!(
            change.relative_path == std::path::Path::new("project.toml")
                || change.relative_path == std::path::Path::new("scenes/02_Mosswalk.json"),
            "{:?}",
            change.relative_path
        );
    }
    drop(manager);

    let mut reopened = ProjectManager::new();
    reopened.open_project(root.to_owned()).unwrap();
    let loaded = reopened
        .load_scenes()
        .unwrap()
        .into_iter()
        .find(|s| s.name == ROOM)
        .unwrap();
    assert_eq!(loaded.rules, rules);
    let mut state = test_support::run_scene(root, ROOM, "kip.json");
    let result = test_support::tick(root, ROOM, &mut state);
    let channels = state.inspect_atmosphere(&Default::default(), &Default::default());
    assert_eq!(channels.len(), Channel::ALL.len());
    for layer in channels {
        assert_eq!(layer.percent > 0, layer.channel != Channel::Lightning);
    }
    assert_eq!(state.flag("won"), Some(&FlagValue::Bool(true)));
    assert_eq!(result.dialog_start_request.unwrap().dialog_id, "post");
    let switch = result.scene_switch_request.unwrap();
    assert_eq!(switch.scene_name, "Bay");
    assert_eq!(switch.spawn_point_id, "dock");
    assert_eq!((switch.transition, switch.duration_ms), (None, None));
}

fn exercise_action_history(
    ui: &mut super::EditorUI,
    room: &str,
    actions: Vec<RuleAction>,
) -> toki_core::rules::RuleSet {
    use crate::{editor_services::commands, ui::editor_ui};
    let read = |ui: &super::EditorUI| {
        ui.scenes
            .iter()
            .find(|s| s.name == room)
            .unwrap()
            .rules
            .clone()
    };
    for (index, action) in actions.into_iter().enumerate() {
        let before = read(ui);
        let mut after = before.clone();
        after.rules[0].actions.push(action);
        assert!(
            editor_ui::edit_scene_rules(ui, room, before.clone(), after.clone()),
            "{:?}",
            ui.project.error
        );
        assert_eq!(ui.command_history.undo_len(), index + 1);
        assert!(commands::undo(ui, None));
        assert_eq!(read(ui), before);
        assert!(commands::redo(ui, None));
        assert_eq!(read(ui), after);
        assert_eq!(
            editor_ui::rule_graph_for_scene(ui, room)
                .unwrap()
                .to_rule_set()
                .unwrap(),
            after
        );
    }
    read(ui)
}

#[test]
fn sound_library_saves_reversible_recipes_and_refuses_to_overwrite_outside_edits() {
    use crate::ui::audio::Library;
    use toki_core::audio::{Cue, CueKind};
    let project = tempfile::tempdir().unwrap();
    let path = project.path();
    let mut lib = Library::open(path);
    let cue = Cue::new("swish".into(), CueKind::OneShot, vec!["blade".into()]);
    let file = path.join("assets/audio/cues/swish.json");
    lib.save(&cue).unwrap();
    assert_eq!(toki_audio::read_cue(&file).unwrap(), cue);
    lib.undo().unwrap();
    assert!(!file.exists());
    lib.redo().unwrap();
    let mut change = cue.clone();
    change.gain_db = -3;
    lib.save(&change).unwrap();
    lib.undo().unwrap();
    assert_eq!(toki_audio::read_cue(&file).unwrap(), cue);
    let mut external = cue.clone();
    external.gain_db = -9;
    std::fs::write(&file, serde_json::to_string(&external).unwrap()).unwrap();
    // Clip discovery must not rebase an open draft onto a newer document.
    let source = path.join("more.ogg");
    std::fs::write(&source, b"recording").unwrap();
    lib.import(&source).unwrap();
    assert!(lib.save(&change).is_err());
    assert_eq!(toki_audio::read_cue(&file).unwrap(), external);
}

#[test]
fn sound_library_import_preserves_existing_files_and_rejects_stale_stem_conflicts() {
    use crate::ui::audio::Library;
    use std::fs;
    let project = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    let mut lib = Library::open(project.path());
    let sfx = project.path().join("assets/audio/sfx");
    let source = files.path().join("bell.ogg");
    fs::write(&source, b"original").unwrap();
    lib.import(&source).unwrap();
    assert_eq!(lib.clips, ["bell"]);
    assert_eq!(fs::read(sfx.join("bell.ogg")).unwrap(), b"original");
    fs::write(&source, b"replacement").unwrap();
    assert!(lib.import(&source).is_err());
    assert_eq!(fs::read(sfx.join("bell.ogg")).unwrap(), b"original");

    // A collaborator adds a different format after the last refresh.
    fs::write(sfx.join("crackle.wav"), b"keep").unwrap();
    let incoming = files.path().join("crackle.ogg");
    fs::write(&incoming, b"duplicate stem").unwrap();
    assert!(lib.import(&incoming).is_err());
    assert!(!sfx.join("crackle.ogg").exists());
    assert_eq!(fs::read(sfx.join("crackle.wav")).unwrap(), b"keep");
}
