use glam::IVec2;
use toki_audio::*;
use toki_core::{atmosphere::ThunderEvent, audio::*, game::AudioEvent};

fn library() -> CueCatalog {
    let mut swing = Cue::new(
        "swing".into(),
        CueKind::OneShot,
        vec!["a".into(), "b".into(), "c".into()],
    );
    swing.limit.scope = Scope::Source;
    swing.limit.voices = 2;
    swing.cooldown_ticks = 3;
    swing.bus = Bus::Combat;
    swing.radius_px = Some(100);
    swing.pitch_cents = [-50, 50];
    let mut rain = Cue::new("rain".into(), CueKind::Loop, vec!["shower".into()]);
    rain.bus = Bus::Environment;
    CueCatalog::from_cues([swing, rain]).unwrap()
}

fn swing(id: u32) -> AudioEvent {
    AudioEvent::PlayCue(CueRequest::global("swing").at(id, IVec2::new(50, 0)))
}

fn update<'a>(tick: u32, events: &'a [AudioEvent], layers: &'a [LoopLayer]) -> AudioUpdate<'a> {
    AudioUpdate {
        visit: 1,
        tick,
        listener: Some(IVec2::ZERO),
        events,
        layers: Some(layers),
        thunder: true,
        paused: false,
    }
}

fn starts(o: &RecordingOutput) -> Vec<&Voice> {
    o.commands
        .iter()
        .filter_map(|c| match c {
            VoiceCommand::Start(v) => Some(v),
            _ => None,
        })
        .collect()
}

#[test]
fn shuffle_bag_and_cooldowns_are_local_and_device_independent() {
    fn run(extra: bool) -> Vec<(ClipId, f32)> {
        let mut s = AudioSession::new(library());
        let mut o = RecordingOutput::default();
        for tick in 0..18 {
            let mut events = vec![swing(1)];
            if extra {
                events.insert(0, swing(2));
            }
            s.update(update(tick, &events, &[]), &mut o);
        }
        let choices: Vec<_> = starts(&o)
            .into_iter()
            .filter(|v| v.source == Some(1))
            .map(|v| (v.clip.clone(), v.rate))
            .collect();
        assert_eq!(choices.len(), 6);
        for bag in choices.chunks(3) {
            assert_eq!(
                bag.iter()
                    .map(|(c, _)| c)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                3
            );
        }
        assert!(choices.windows(2).all(|w| w[0].0 != w[1].0));
        assert_eq!(s.active_count(), if extra { 4 } else { 2 });
        choices
    }
    assert_eq!(run(true), run(false));
}

#[test]
fn listener_and_live_bus_controls_change_gain_exactly_once() {
    let mut s = AudioSession::new(library());
    let mut o = RecordingOutput::default();
    s.set_master(80);
    s.set_bus(Bus::Combat, 50);
    s.update(update(1, &[swing(1)], &[]), &mut o);
    let voice = starts(&o)[0];
    assert!((voice.gain - 0.2).abs() < 0.001 && voice.pan > 0.);
    s.set_master(50);
    s.update(update(2, &[], &[]), &mut o);
    assert!(
        matches!(o.commands.last(), Some(VoiceCommand::Adjust{gain,..}) if (*gain-0.125).abs()<0.001)
    );
}

#[test]
fn a_continuing_loop_survives_pause_and_reversing_fades_but_not_scene_exit() {
    let mut s = AudioSession::new(library());
    let mut o = RecordingOutput::default();
    let mut rain = LoopLayer {
        slot: "rain".into(),
        cue: "rain".into(),
        gain: 0.65,
        position: None,
    };
    for tick in 0..400 {
        rain.gain = 0.1 + tick as f32 / 500.;
        s.update(update(tick, &[], std::slice::from_ref(&rain)), &mut o);
    }
    let first = starts(&o)[0].id;
    s.update(
        AudioUpdate {
            layers: None,
            paused: true,
            ..update(399, &[], &[])
        },
        &mut o,
    );
    assert!(matches!(
        o.commands.last(),
        Some(VoiceCommand::Pause(_, true))
    ));
    s.update(update(400, &[], &[]), &mut o);
    s.update(update(401, &[], std::slice::from_ref(&rain)), &mut o);
    assert_eq!(starts(&o).len(), 1);
    s.update(
        AudioUpdate {
            visit: 2,
            ..update(0, &[], &[rain])
        },
        &mut o,
    );
    assert_eq!(starts(&o).len(), 2);
    o.events.push(VoiceEvent::Ended(first));
    s.update(
        AudioUpdate {
            visit: 2,
            layers: None,
            ..update(1, &[], &[])
        },
        &mut o,
    );
    assert_eq!(s.active_count(), 1);
}

#[test]
fn thunder_cancellation_wins_on_due_tick_even_after_wrap() {
    let mut s = AudioSession::new(library());
    let mut o = RecordingOutput::default();
    let strike = AudioEvent::Thunder(ThunderEvent::Cue {
        strike_id: 5,
        request: CueRequest {
            delay_ticks: 3,
            ..CueRequest::global("swing")
        },
    });
    s.update(
        update(u32::MAX - 1, std::slice::from_ref(&strike), &[]),
        &mut o,
    );
    s.update(
        update(1, &[AudioEvent::Thunder(ThunderEvent::Cancel), strike], &[]),
        &mut o,
    );
    assert!(starts(&o).is_empty());
    s.update(update(4, &[], &[]), &mut o);
    assert_eq!(starts(&o).len(), 1);
}

#[test]
fn excess_emitters_never_restart_each_other_every_tick() {
    let mut s = AudioSession::new(library());
    let mut o = RecordingOutput::default();
    let layers: Vec<_> = (0..10)
        .map(|i| LoopLayer {
            slot: format!("lamp{i}"),
            cue: "rain".into(),
            gain: 0.5,
            position: None,
        })
        .collect();
    for tick in 0..8 {
        s.update(update(tick, &[], &layers), &mut o);
    }
    assert_eq!(starts(&o).len(), 8);
    s.update(update(8, &[], &layers[2..]), &mut o);
    s.update(update(19, &[], &layers[2..]), &mut o);
    assert_eq!(starts(&o).len(), 10);
}

#[test]
fn a_failed_loop_is_not_retried_until_reactivated() {
    let mut s = AudioSession::new(library());
    let mut o = RecordingOutput::default();
    let layers = [LoopLayer {
        slot: "rain".into(),
        cue: "rain".into(),
        gain: 1.,
        position: None,
    }];
    s.update(update(2, &[], &layers), &mut o);
    o.events
        .push(VoiceEvent::Failed(starts(&o)[0].id, "decode error".into()));
    s.update(update(3, &[], &layers), &mut o);
    assert_eq!(s.active_count(), 0);
    assert!(s.trace().any(|d| d.contains("decode error")));
    s.update(update(4, &[], &[]), &mut o);
    s.update(update(5, &[], &layers), &mut o);
    assert_eq!(starts(&o).len(), 2);
}

#[test]
fn legacy_rumble_and_cue_share_lifecycle_and_do_not_survive_reset() {
    let mut s = AudioSession::new(library());
    let mut o = RecordingOutput::default();
    let strike = AudioEvent::Thunder(ThunderEvent::Rumble {
        strike_id: 5,
        delay_ticks: 9,
        sound_id: "roll".into(),
        gain: 32,
    });
    s.update(update(0, std::slice::from_ref(&strike), &[]), &mut o);
    s.update(update(9, &[], &[]), &mut o);
    assert_eq!(
        s.take_legacy_thunder().collect::<Vec<_>>(),
        [("roll".into(), 32)]
    );
    s.update(update(12, &[strike], &[]), &mut o);
    s.reset(&mut o);
    s.update(update(21, &[], &[]), &mut o);
    assert_eq!(s.take_legacy_thunder().count(), 0);
}

#[test]
fn paused_world_delays_do_not_block_ui_or_survive_thunder_cancellation() {
    let mut button = Cue::new("button".into(), CueKind::OneShot, vec!["click".into()]);
    button.bus = Bus::Ui;
    let thunder = Cue::new("thunder".into(), CueKind::OneShot, vec!["roll".into()]);
    let mut session = AudioSession::new(CueCatalog::from_cues([button, thunder]).unwrap());
    let mut out = RecordingOutput::default();
    let strike = AudioEvent::Thunder(ThunderEvent::Cue {
        strike_id: 3,
        request: CueRequest {
            delay_ticks: 2,
            ..CueRequest::global("thunder")
        },
    });
    session.update(update(0, &[strike], &[]), &mut out);
    session.update(
        AudioUpdate {
            paused: true,
            ..update(
                1,
                &[
                    AudioEvent::PlayCue(CueRequest::global("button")),
                    AudioEvent::Thunder(ThunderEvent::Cancel),
                ],
                &[],
            )
        },
        &mut out,
    );
    assert_eq!(starts(&out).len(), 1);
    assert_eq!(starts(&out)[0].clip.as_str(), "click");
    session.update(update(2, &[], &[]), &mut out);
    assert_eq!(starts(&out).len(), 1);
    assert!(session.trace().any(|line| line.contains("cancel")));
}

#[test]
fn cancel_pending_group_is_ordered_on_due_tick_and_ignores_other_groups() {
    let mut session = AudioSession::new(library());
    let mut output = RecordingOutput::default();
    let launch = |id: u32, group: &str, delay_ticks| {
        AudioEvent::PlayCue(CueRequest {
            cancel_group: Some(group.into()),
            delay_ticks,
            ..CueRequest::global("swing").at(id, IVec2::ZERO)
        })
    };
    session.update(
        update(1, &[launch(1, "smash", 2), launch(2, "beam", 2)], &[]),
        &mut output,
    );
    session.update(
        update(
            3,
            &[
                launch(3, "smash", 0),
                AudioEvent::CancelCueGroup("smash".into()),
                launch(4, "smash", 0),
            ],
            &[],
        ),
        &mut output,
    );
    assert_eq!(
        starts(&output)
            .iter()
            .map(|v| v.source.unwrap())
            .collect::<Vec<_>>(),
        [2, 4]
    );
    assert!(session
        .trace()
        .any(|line| line.contains("smash") && line.contains("cancel")));
}

#[test]
fn out_of_range_loops_do_not_occupy_the_only_voice_when_the_listener_moves() {
    let mut cue = Cue::new("fire".into(), CueKind::Loop, vec!["flame".into()]);
    cue.radius_px = Some(100);
    cue.limit.voices = 1;
    let mut session = AudioSession::new(CueCatalog::from_cues([cue]).unwrap());
    let layers = [300, 0].map(|x| LoopLayer {
        slot: format!("fire{x}"),
        cue: "fire".into(),
        gain: 1.,
        position: Some(IVec2::new(x, 0)),
    });
    let mut out = RecordingOutput::default();
    session.update(update(0, &[], &layers), &mut out);
    assert_eq!(starts(&out).len(), 1);
    assert_eq!(starts(&out)[0].gain, 1.);
    for tick in 1..=15 {
        session.update(
            AudioUpdate {
                listener: Some(IVec2::new(300, 0)),
                ..update(tick, &[], &layers)
            },
            &mut out,
        );
    }
    assert_eq!(starts(&out).len(), 2);
    assert_eq!(starts(&out)[1].gain, 1.);
    assert_eq!(session.active_count(), 1);
}

#[test]
fn source_scoped_loop_limit_and_cooldown_are_independent_for_each_emitter() {
    let mut cue = Cue::new("fire".into(), CueKind::Loop, vec!["flame".into()]);
    cue.limit.scope = Scope::Source;
    cue.limit.voices = 1;
    cue.cooldown_ticks = 50;
    let mut session = AudioSession::new(CueCatalog::from_cues([cue]).unwrap());
    let layers = ["altar", "forge"].map(|slot| LoopLayer {
        slot: slot.into(),
        cue: "fire".into(),
        gain: 1.,
        position: None,
    });
    let mut out = RecordingOutput::default();
    for tick in 1..10 {
        session.update(update(tick, &[], &layers), &mut out);
    }
    assert_eq!(starts(&out).len(), 2);
}

#[test]
fn at_capacity_the_oldest_lowest_priority_effect_yields_to_a_warning() {
    let mut debris = Cue::new("debris".into(), CueKind::OneShot, vec!["clink".into()]);
    debris.limit.voices = 64;
    let mut warning = Cue::new("warning".into(), CueKind::OneShot, vec!["alarm".into()]);
    warning.priority = 90;
    let mut quiet = Cue::new("leaves".into(), CueKind::OneShot, vec!["rustle".into()]);
    quiet.priority = 10;
    let mut session = AudioSession::new(CueCatalog::from_cues([debris, warning, quiet]).unwrap());
    let mut out = RecordingOutput::default();
    let events = (0..64)
        .map(|id| AudioEvent::PlayCue(CueRequest::global("debris").at(id, IVec2::ZERO)))
        .collect::<Vec<_>>();
    session.update(update(1, &events, &[]), &mut out);
    assert_eq!(session.active_count(), 64);
    let oldest = starts(&out)[0].id;
    out.commands.clear();
    let next = ["leaves", "warning"].map(|id| AudioEvent::PlayCue(CueRequest::global(id)));
    session.update(update(2, &next, &[]), &mut out);
    assert_eq!(session.active_count(), 64);
    assert!(matches!(&out.commands[..],
        [VoiceCommand::Stop(id, _), VoiceCommand::Start(v)]
            if *id == oldest && v.clip.as_str() == "alarm"));
    assert!(session
        .trace()
        .any(|t| t.contains("leaves") && t.contains("priority")));
}

#[test]
fn a_shared_voice_group_can_limit_each_creature_independently() {
    let actors = ["howl", "growl"].map(|id| {
        let mut cue = Cue::new(id.into(), CueKind::OneShot, vec![id.into()]);
        cue.limit = Limit {
            group: Some("voice".to_owned()),
            scope: Scope::Source,
            voices: 1,
            overflow: Overflow::Ignore,
        };
        cue
    });
    let mut session = AudioSession::new(CueCatalog::from_cues(actors).unwrap());
    let mut out = RecordingOutput::default();
    let events = [("howl", 1), ("growl", 1), ("growl", 2)]
        .map(|(id, actor)| AudioEvent::PlayCue(CueRequest::global(id).at(actor, IVec2::ZERO)));
    session.update(update(1, &events, &[]), &mut out);
    assert_eq!(
        starts(&out)
            .iter()
            .map(|v| (v.clip.as_str(), v.source))
            .collect::<Vec<_>>(),
        [("howl", Some(1)), ("growl", Some(2))]
    );
    assert!(session.trace().any(|t| t.contains("voice limit")));
}

#[test]
fn sequential_playback_follows_the_authored_order_and_wraps() {
    let order = ["metal", "bark", "growl"];
    let mut cue = Cue::new(
        "order".into(),
        CueKind::OneShot,
        order.map(ClipId::from).to_vec(),
    );
    cue.selection = Selection::Sequential;
    let mut session = AudioSession::new(CueCatalog::from_cues([cue]).unwrap());
    let mut out = RecordingOutput::default();
    for tick in 1..=4 {
        let q = AudioEvent::PlayCue(CueRequest::global("order"));
        session.update(update(tick, &[q], &[]), &mut out);
    }
    assert_eq!(
        starts(&out)
            .into_iter()
            .map(|v| v.clip.as_str())
            .collect::<Vec<_>>(),
        ["metal", "bark", "growl", "metal"]
    );
}

#[test]
fn inspect_identifies_the_actor_and_bus_when_a_voice_is_out_of_range() {
    let mut session = AudioSession::new(library());
    let mut out = RecordingOutput::default();
    let far = AudioEvent::PlayCue(CueRequest::global("swing").at(54, IVec2::new(120, 0)));
    session.update(update(17, &[far], &[]), &mut out);
    assert!(starts(&out).is_empty());
    let line = session.trace().last().unwrap();
    for field in ["17", "swing #54", "(combat)", "outside radius"] {
        assert!(line.contains(field), "missing {field} in {line}");
    }
}

#[test]
fn presentation_exit_stops_live_one_shots_and_discards_delayed_ones() {
    let mut session = AudioSession::new(library());
    let mut output = RecordingOutput::default();
    let delayed = AudioEvent::PlayCue(CueRequest {
        delay_ticks: 12,
        ..CueRequest::global("swing").at(2, IVec2::ZERO)
    });
    session.update(update(1, &[swing(1), delayed], &[]), &mut output);
    let voice = starts(&output)[0].id;
    assert_eq!(session.active_count(), 1);
    output.commands.clear();
    for tick in 1..=16 {
        session.update(
            AudioUpdate {
                visit: 2,
                ..update(tick, &[], &[])
            },
            &mut output,
        );
    }
    assert!(matches!(output.commands.first(), Some(VoiceCommand::Stop(id, 20)) if *id == voice));
    assert!(starts(&output).is_empty());
    assert_eq!(session.active_count(), 0);
}
