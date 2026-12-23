use crate::playtest::*;
use std::collections::BTreeMap;

#[test]
fn route_keeps_ordered_dialog_inputs_and_stops_at_the_first_inventory_difference() {
    let mut run = Session::new(Launch::default());
    let keys = vec![
        Press {
            key: Button::Down,
            pressed: true,
            dialog: Some("smith/offer/0".into()),
        },
        Press {
            key: Button::Confirm,
            pressed: true,
            dialog: Some("smith/offer/1".into()),
        },
    ];
    for key in &keys {
        run.push_input(key.clone())
    }
    run.checkpoint();
    let state = BTreeMap::from([("bag.Shell".into(), "4".to_owned())]);
    run.finish_tick(state.clone(), vec![]);
    run.finish_tick(BTreeMap::new(), vec![]);
    assert_eq!(run.recording().frames[0].inputs, keys);
    assert!(run.recording().frames[0].checkpoint);
    let mut replay = Session::new(Launch::replay(run.recording().clone()));
    assert_eq!(replay.inputs(), keys);
    replay.finish_tick(state.clone(), vec![]);
    assert!(!replay.finished());
    replay.finish_tick(state, vec![]);
    assert!(replay.finished());
    assert!(replay.message().contains("bag.Shell"));
    assert!(replay.message().contains('2'));
    assert_eq!(run.recording(), replay.recording());
}

#[test]
fn replay_detects_changed_random_consumption_and_ends_on_exact_last_tick() {
    let mut run = Session::new(Launch::default());
    run.finish_tick(BTreeMap::new(), vec![7]);
    for draw in [7, 9] {
        let mut replay = Session::new(Launch::replay(run.recording().clone()));
        replay.finish_tick(BTreeMap::new(), vec![draw]);
        assert!(replay.finished());
        assert_eq!(replay.message().contains("matched"), draw == 7);
    }
}

#[test]
fn playtest_channel_keeps_multiple_steps_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let mut from = Controls::new(dir.path());
    let mut to = Controls::new(dir.path());
    for command in [
        Control::Pause,
        Control::Step,
        Control::Step,
        Control::Resume,
    ] {
        from.send(command).unwrap();
    }
    for command in [
        Control::Pause,
        Control::Step,
        Control::Step,
        Control::Resume,
    ] {
        assert_eq!(to.receive().unwrap(), Some(command));
    }
    assert!(to.receive().unwrap().is_none());
}

#[test]
fn project_revision_tracks_game_edits_but_ignores_session_files_and_checkout_location() {
    let roots = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
    for dir in &roots {
        std::fs::create_dir(dir.path().join("dialogs")).unwrap();
        std::fs::write(dir.path().join("dialogs/smith.json"), b"offer").unwrap();
    }
    let before = project_revision(roots[0].path()).unwrap();
    std::fs::write(roots[1].path().join("recording.json"), b"temporary route").unwrap();
    std::fs::write(roots[1].path().join("dialogs/purchase.tokiroute"), b"route").unwrap();
    assert_eq!(before, project_revision(roots[1].path()).unwrap());
    std::fs::write(roots[1].path().join("dialogs/smith.json"), b"changed offer").unwrap();
    assert_ne!(before, project_revision(roots[1].path()).unwrap());
}

#[test]
fn revision_ignores_editor_views_and_timestamps_but_detects_startup_flag_edits() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("project.toml");
    let write = |modified: u32, zoom: u32, default: i32| {
        std::fs::write(
            &file,
            format!(
                r#"
[project]
name = "Pond"
modified = "{modified}"
[editor.graph_layouts.pond]
zoom = {zoom}
[[runtime.flags.declarations]]
id = "keys"
default_value = {{type="int",value={default}}}
"#
            ),
        )
        .unwrap();
        project_revision(dir.path()).unwrap()
    };
    let before = write(1, 1, 7);
    assert_eq!(before, write(2, 2, 7));
    assert_ne!(before, write(2, 2, 3));
}

#[test]
fn publishing_a_route_does_not_replace_an_existing_sibling() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("ascend.tokiroute");
    let other = dir.path().join("ascend.pending");
    std::fs::write(&other, "in progress").unwrap();
    publish(&target, &Launch::default()).unwrap();
    publish(
        &target,
        &Launch {
            paused: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(read::<Launch>(&target).unwrap().paused);
    assert_eq!(std::fs::read_to_string(other).unwrap(), "in progress");
}
