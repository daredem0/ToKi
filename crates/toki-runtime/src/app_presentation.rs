//! Native controls for timed scenes. Filters physical auto-repeat before
//! recording so live playback and recorded key edges have the same meaning.
use std::collections::HashMap;
use toki_core::{
    presentation::PresentationFrame,
    text::{TextAnchor, TextStyle},
    ui::{UiBlock, UiComposition, UiRect, UiTextBlock},
};
use winit::keyboard::KeyCode;

#[derive(Default, Debug)]
pub(super) struct PresentationKeys {
    held: HashMap<KeyCode, bool>,
}

impl PresentationKeys {
    pub fn shield_held_keys(&mut self) {
        for protected in self.held.values_mut() {
            *protected = true;
        }
    }

    pub fn ignore(&mut self, key: KeyCode, pressed: bool, repeat: bool, presenting: bool) -> bool {
        if !pressed {
            self.held.remove(&key);
            return false;
        }
        let was_protected = self.held.insert(key, presenting).unwrap_or_default();
        if repeat && (presenting || was_protected) {
            self.held.insert(key, true);
            return true;
        }
        false
    }
}

fn panel(rect: UiRect, color: [f32; 4]) -> UiBlock {
    UiBlock {
        rect,
        image: None,
        fill_color: Some(color),
        border_color: None,
        border_thickness: 0.,
        text: None,
    }
}

pub(super) fn skip_hint(viewport: glam::Vec2, frame: PresentationFrame) -> UiComposition {
    let width = 86.0_f32.min((viewport.x - 8.).max(1.));
    let rect = UiRect {
        x: (viewport.x - width - 4.).max(0.),
        y: 4.,
        width,
        height: 14.,
    };
    let mut surface = UiComposition::default();
    let mut hint = panel(rect, [0.025, 0.045, 0.070, 0.72]);
    hint.text = Some(UiTextBlock {
        content: "Hold Enter to skip".into(),
        anchor: TextAnchor::Center,
        position: glam::vec2(rect.center_x(), rect.center_y() - 1.),
        layer: 1,
        style: TextStyle {
            size_px: 49.,
            color: [0.91, 0.93, 0.92, 1.],
            ..Default::default()
        },
        max_width: Some(width),
    });
    surface.push(hint);
    let bar = UiRect {
        y: rect.y + rect.height - 2.,
        height: 2.,
        ..rect
    };
    surface.push(panel(bar, [0.20, 0.27, 0.30, 0.8]));
    if frame.held_ticks > 0 {
        let progress = frame.held_ticks as f32 / frame.skip_hold_ticks as f32;
        let fill = UiRect {
            width: (progress * width).ceil().min(width),
            ..bar
        };
        surface.push(panel(fill, [0.95, 0.77, 0.42, 1.0]));
    }
    surface
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presentation_shields_held_keys_until_released_including_a_menu_confirm() {
        let mut keys = PresentationKeys::default();
        for key in [
            KeyCode::Enter,
            KeyCode::KeyD,
            KeyCode::KeyE,
            KeyCode::Space,
            KeyCode::Digit1,
        ] {
            assert!(!keys.ignore(key, true, false, false));
            keys.shield_held_keys();
            assert!(keys.ignore(key, true, true, true));
            assert!(keys.ignore(key, true, true, false));
            assert!(keys.ignore(key, true, true, false));
            assert!(!keys.ignore(key, false, false, false));
            assert!(!keys.ignore(key, true, false, false));
            assert!(!keys.ignore(key, true, true, false));
        }
    }

    #[test]
    fn presentation_prompt_displays_hold_fraction_in_the_upper_corner() {
        let frame = PresentationFrame {
            camera_origin: glam::IVec2::ZERO,
            held_ticks: 15,
            skip_hold_ticks: 30,
        };
        let hint = skip_hint(glam::vec2(320., 192.), frame);
        let label = &hint.blocks[0];
        assert_eq!(label.text.as_ref().unwrap().content, "Hold Enter to skip");
        assert!(label.rect.x >= 228.);
        assert_eq!(hint.blocks[2].rect.width, hint.blocks[1].rect.width / 2.);
    }
}
