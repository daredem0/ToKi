//! Mouse, keyboard and drawing share this ordered set of controls.
use super::{presentation::RuntimeOverlayPresentation, RuntimeOverlayEntry};
use toki_core::menu::{MenuAppearance, MenuLayout};
use toki_core::ui::UiRect;
use toki_core::{audio::Bus, project_runtime::RuntimeAudioMixSettings};

pub(super) const BACK: usize = 4 + Bus::ALL.len();

fn controls(mix: &mut RuntimeAudioMixSettings) -> [(&'static str, &mut u8); BACK] {
    [
        ("Master", &mut mix.master_percent),
        ("Music", &mut mix.music_percent),
        ("Movement", &mut mix.movement_percent),
        ("Collision", &mut mix.collision_percent),
        (Bus::Effects.label(), &mut mix.cues.effects),
        (Bus::Combat.label(), &mut mix.cues.combat),
        (Bus::Environment.label(), &mut mix.cues.environment),
        (Bus::Ui.label(), &mut mix.cues.ui),
    ]
}

pub(super) fn level(mix: &mut RuntimeAudioMixSettings, index: usize) -> Option<&mut u8> {
    controls(mix).into_iter().nth(index).map(|(_, value)| value)
}

fn entries(mix: &RuntimeAudioMixSettings, index: usize) -> Vec<RuntimeOverlayEntry> {
    let mut copy = mix.clone();
    let mut entries: Vec<_> = controls(&mut copy)
        .into_iter()
        .enumerate()
        .map(|(i, (label, value))| {
            let percent = (*value).min(100);
            RuntimeOverlayEntry {
                label: label.to_owned(),
                value_text: format!("{percent}%"),
                slider_percent: Some(percent),
                selected: i == index,
            }
        })
        .collect();
    entries.push(RuntimeOverlayEntry {
        label: "Back".into(),
        value_text: "Close".into(),
        slider_percent: None,
        selected: index == BACK,
    });
    entries
}

pub(super) fn presentation(
    mix: &RuntimeAudioMixSettings,
    selected: usize,
    appearance: &MenuAppearance,
    viewport: glam::Vec2,
) -> RuntimeOverlayPresentation {
    let mut menu = RuntimeOverlayPresentation::new(
        "Audio Settings".into(),
        entries(mix, selected),
        appearance,
        viewport,
    );
    fit_panel(
        &mut menu.layout,
        f32::from(appearance.font_size_px),
        viewport,
    );
    menu
}

/// Keep all eight sliders and Back reachable even at native handheld resolution.
/// The settings overlay renders a title and rows, without the menu footer.
fn fit_panel(layout: &mut MenuLayout, font: f32, viewport: glam::Vec2) {
    // Reserve about eight em for Environment in the 42% label column.
    let min_content = 20. * font;
    if layout.panel.y + layout.panel.height <= viewport.y && layout.title.rect.width >= min_content
    {
        return;
    }
    let edge = (viewport.y / 36.).clamp(2., 8.);
    let width = layout
        .panel
        .width
        .max(min_content + 2. * edge)
        .min(viewport.x - 2. * edge);
    layout.panel = UiRect {
        x: (viewport.x - width) / 2.,
        y: edge,
        width,
        height: viewport.y - 2. * edge,
    };
    let content = UiRect {
        x: layout.panel.x + edge,
        y: 2. * edge,
        width: width - 2. * edge,
        height: font + 10.,
    };
    layout.title.rect = content;
    let first = content.y + content.height + edge;
    let height = (viewport.y - 2. * edge - first) / layout.entries.len() as f32;
    for (index, row) in layout.entries.iter_mut().enumerate() {
        row.rect = UiRect {
            y: first + index as f32 * height,
            height,
            ..content
        };
    }
}

#[test]
fn sound_mix_sliders_share_the_same_order_and_keep_back_separate() {
    let mut mix = RuntimeAudioMixSettings::default();
    for (i, bus) in Bus::ALL.into_iter().enumerate() {
        *level(&mut mix, i + 4).unwrap() = 25 + i as u8;
        let display = entries(&mix, i + 4);
        let row = display.iter().find(|r| r.selected).unwrap();
        assert_eq!(row.label, bus.label());
        assert_eq!(row.slider_percent, Some(mix.cues.get(bus)));
    }
    assert!(level(&mut mix, BACK).is_none());
    assert!(entries(&mix, BACK).last().unwrap().selected);
}

#[test]
fn sound_mix_keeps_all_sliders_and_back_clickable_at_native_resolution() {
    for (width, height, font) in [
        (160., 144., 40),
        (160., 144., 48),
        (320., 192., 40),
        (320., 240., 40),
        (640., 384., 40),
        (640., 480., 40),
    ] {
        let viewport = glam::vec2(width, height);
        let logical = if width > 320. {
            viewport / 2.
        } else {
            viewport
        };
        let appearance = MenuAppearance {
            font_size_px: font,
            menu_width_percent: 56,
            ..Default::default()
        }
        .scaled(toki_core::ui::runtime_ui_text_scale(logical, viewport));
        let menu = presentation(&Default::default(), BACK, &appearance, viewport);
        verify_clicks(&menu, &appearance, viewport);
    }
}

#[cfg(test)]
fn verify_clicks(
    menu: &RuntimeOverlayPresentation,
    appearance: &MenuAppearance,
    viewport: glam::Vec2,
) {
    let layout = &menu.layout;
    use super::presentation::{
        runtime_overlay_hit_target_at_position, runtime_overlay_slider_rect,
        RuntimeOverlayHitTarget,
    };
    use glam::vec2;
    let mut bottom = layout.title.rect.y + layout.title.rect.height;
    for (index, row) in layout.entries.iter().enumerate() {
        let slider = runtime_overlay_slider_rect(row, &menu.entries[index]);
        let rect = slider.unwrap_or(row.rect);
        assert!(
            rect.y >= bottom && rect.y + rect.height <= viewport.y,
            "{viewport}: row {index} at {rect:?}, previous bottom {bottom}"
        );
        bottom = rect.y + rect.height;
        let center = vec2(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
        let hit = runtime_overlay_hit_target_at_position(
            &layout.entries,
            &menu.entries,
            layout,
            appearance,
            center,
        );
        let expected = if index == BACK {
            RuntimeOverlayHitTarget::Entry(BACK)
        } else {
            RuntimeOverlayHitTarget::Slider {
                entry_index: index,
                percent: 50,
            }
        };
        assert_eq!(hit, Some(expected), "{viewport} row {index}");
    }
}
