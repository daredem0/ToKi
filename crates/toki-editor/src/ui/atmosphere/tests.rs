use super::*;
use toki_core::lighting::{LightingSettings, SceneLighting, VisualState, Weather};

fn editor() -> EditorUI {
    let mut ui = EditorUI::new();
    ui.active_scene = Some(ui.scenes[0].name.clone());
    ui.atmosphere.open = true;
    ui.atmosphere.room = ui.scenes[0].name.clone();
    ui
}

#[test]
fn legacy_conversion_is_atomic_and_undo_restores_weather() {
    let mut ui = editor();
    ui.scenes[0].lighting = Some(SceneLighting {
        weather: Weather::Storm,
        ..Default::default()
    });
    let data = Atmosphere::from_weather(Weather::Storm);
    commit(&mut ui, Some(data.clone()), true);
    assert_eq!(
        ui.scenes[0].lighting.as_ref().unwrap().weather,
        Weather::Clear
    );
    assert_eq!(ui.scenes[0].atmosphere, Some(data.clone()));
    assert!(commands::undo(&mut ui, None));
    assert_eq!(
        ui.scenes[0].lighting.as_ref().unwrap().weather,
        Weather::Storm
    );
    assert!(ui.scenes[0].atmosphere.is_none());
    assert!(commands::redo(&mut ui, None));
    assert_eq!(ui.scenes[0].atmosphere, Some(data));
}

#[test]
fn scrub_and_test_gust_match_runtime_without_modifying_scene() {
    let mut ui = editor();
    let mut data = Atmosphere::default();
    data.embers.enabled = true;
    data.wind.enabled = true;
    data.rain.enabled = true;
    ui.scenes[0].atmosphere = Some(data.clone());
    let saved = serde_json::to_value(&ui.scenes[0]).unwrap();
    let settings = LightingSettings::default();
    let mut runtime = VisualState::default();
    runtime.set_atmosphere(data);
    let at = |ui: &EditorUI| crate::ui::lighting::frame(ui, &settings).unwrap();
    ui.atmosphere.gust = Some(700);
    let mut expected = Vec::new();
    for tick in 0..=1700 {
        if tick == 700 {
            runtime.apply_atmosphere(preview::GUST, Weather::Clear);
        }
        if [0, 680, 745, 1700].contains(&tick) {
            expected.push((
                tick,
                runtime
                    .frame(&settings, &Default::default(), None, |_| None)
                    .unwrap(),
            ));
        }
        runtime.advance(|_| true);
    }
    for i in [3, 0, 2, 1, 2] {
        ui.atmosphere.tick = expected[i].0;
        assert_eq!(at(&ui), expected[i].1);
    }
    ui.atmosphere.solo = Some(Channel::Rain);
    assert!(at(&ui).atmosphere.particles.is_empty());
    assert!(at(&ui).atmosphere.rain.is_some());
    ui.atmosphere.open = false;
    assert_eq!(at(&ui), expected[0].1);
    assert_eq!(saved, serde_json::to_value(&ui.scenes[0]).unwrap());
}

#[test]
fn reverse_drag_makes_a_positive_region_and_moving_preserves_extent() {
    let r = drag::draw_region([84, 103], [28, 80]);
    assert_eq!(
        r,
        Region {
            position: [28, 80],
            size: [56, 23]
        }
    );
    let moved = drag::Drag::move_region(r, [29, 82]);
    assert_eq!(
        moved.update([65, 67]),
        Region {
            position: [64, 65],
            size: r.size
        }
    );
    assert_eq!(drag::draw_region([7, 7], [7, 7]).size, [1, 1]);
}

#[test]
fn controls_do_not_mutate_settings_while_opening_panels() {
    let ctx = egui::Context::default();
    let mut p = Panel::default();
    let mut data = Atmosphere::default();
    data.fog.height = 8500;
    data.embers.sources.push(Region {
        position: [-10, 52],
        size: [23, 7],
    });
    let before = data.clone();
    for ch in Channel::ALL {
        p.selected = ch;
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                p.controls(ui, &mut data);
            });
        });
        assert_eq!(data, before);
    }
}

#[test]
fn legacy_preview_lets_creators_draw_a_source_before_applying() {
    use egui::{pos2, Event, PointerButton, Rect};
    let mut editor = editor();
    let scene = &mut editor.scenes[0];
    scene.lighting = Some(SceneLighting {
        weather: Weather::Rain,
        ..Default::default()
    });
    let panel = &mut editor.atmosphere;
    panel.playing = false;
    panel.converting = true;
    panel.selected = Channel::Leaves;
    panel.drawing = true;
    panel.draft = Some(Atmosphere::from_weather(Weather::Rain));
    let ctx = egui::Context::default();
    let area = Rect::from_min_max(pos2(0., 0.), pos2(1000., 800.));
    let viewport = EditorViewportContext::new(area, (1000, 800), false, glam::IVec2::ZERO, 1.);
    let start = pos2(100., 110.);
    let end = pos2(164., 138.);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    for events in [
        vec![],
        vec![Event::PointerMoved(start), button(start, true)],
        vec![Event::PointerMoved(end)],
        vec![button(end, false)],
    ] {
        let input = egui::RawInput {
            events,
            screen_rect: Some(area),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let r = ui.interact(area, egui::Id::new("canvas"), egui::Sense::click_and_drag());
                assert!(matches!(panel.window(ui, &r, &viewport, scene), Edit::None));
            });
        });
    }
    let draft = panel.preview_data(scene).unwrap();
    assert_eq!(draft.leaves.sources.len(), 1);
    assert_eq!(draft.leaves.sources[0].size, [64, 28]);
    assert!(scene.atmosphere.is_none());
    assert_eq!(scene.lighting.as_ref().unwrap().weather, Weather::Rain);
}
