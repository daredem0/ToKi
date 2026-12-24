use toki_core::menu::{theme_from_menu_appearance, MenuAppearance, MenuEntryLayout, MenuLayout};
use toki_core::ui::{UiComposition, UiRect};
use toki_core::ui_layout::{
    UiAnchor, UiBinding, UiBindingContext, UiLayoutAsset, UiLayoutEngine, UiLayoutOutput,
    UiLayoutSpec, UiProgressBinding, UiSpacing, UiSurfaceState, UiTextSegment, UiTextTemplate,
    UiTypography, UiWidgetKind, UiWidgetNode, UiWidgetStyle,
};

use super::{App, RuntimeMenuOverlay, RuntimeOverlayEntry};

#[derive(Debug, Clone, PartialEq)]
pub(super) struct RuntimeOverlayPresentation {
    pub(super) layout: MenuLayout,
    pub(super) entries: Vec<RuntimeOverlayEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RuntimeOverlayHitTarget {
    Entry(usize),
    Slider { entry_index: usize, percent: u8 },
}

impl App {
    pub(super) fn runtime_overlay_presentation(
        &self,
        appearance: &MenuAppearance,
        viewport: glam::Vec2,
    ) -> Option<RuntimeOverlayPresentation> {
        let overlay = self.menu_coordinator.runtime_overlay.clone()?;
        let (title, entries): (String, Vec<RuntimeOverlayEntry>) = match overlay {
            RuntimeMenuOverlay::Audio { selected_index } => {
                return Some(super::audio::presentation(
                    &self.launch_options.audio_mix,
                    selected_index,
                    appearance,
                    viewport,
                ));
            }
            RuntimeMenuOverlay::Display { selected_index } => (
                "Display Settings".to_string(),
                self.display_overlay_entries(selected_index),
            ),
            RuntimeMenuOverlay::Atmosphere { selected_index, .. } => (
                "Atmosphere".to_string(),
                super::overlay::atmosphere_entries(
                    &self.launch_options.effective_lighting(),
                    selected_index,
                ),
            ),
            RuntimeMenuOverlay::Graphics { selected_index } => (
                "Graphics Settings".to_string(),
                self.graphics_overlay_entries(selected_index),
            ),
        };

        Some(RuntimeOverlayPresentation::new(
            title, entries, appearance, viewport,
        ))
    }
}

impl RuntimeOverlayPresentation {
    pub(super) fn new(
        title: String,
        entries: Vec<RuntimeOverlayEntry>,
        appearance: &MenuAppearance,
        viewport: glam::Vec2,
    ) -> Self {
        let view = toki_core::menu::MenuView {
            screen_id: "__runtime_settings__".to_string(),
            title,
            title_border_style_override: None,
            entries: entries
                .iter()
                .map(|entry| toki_core::menu::MenuViewEntry {
                    text: format!("{}: {}", entry.label, entry.value_text),
                    selected: entry.selected,
                    selectable: true,
                    border_style_override: None,
                })
                .collect(),
        };

        Self {
            layout: toki_core::menu::build_menu_layout(&view, appearance, viewport),
            entries,
        }
    }
}

pub(super) fn compose_runtime_settings_ui(
    layout_entries: &[MenuEntryLayout],
    overlay_entries: &[RuntimeOverlayEntry],
    layout: &MenuLayout,
    appearance: &MenuAppearance,
) -> UiComposition {
    compose_runtime_settings_output(layout_entries, overlay_entries, layout, appearance).composition
}

pub(super) fn compose_runtime_settings_output(
    layout_entries: &[MenuEntryLayout],
    overlay_entries: &[RuntimeOverlayEntry],
    layout: &MenuLayout,
    appearance: &MenuAppearance,
) -> UiLayoutOutput {
    let asset =
        build_runtime_overlay_widget_tree(layout_entries, overlay_entries, layout, appearance);
    let focused_widget_id = overlay_entries
        .iter()
        .enumerate()
        .find_map(|(index, entry)| {
            if !entry.selected {
                return None;
            }
            Some(
                if entry.slider_percent.is_some() {
                    format!("overlay_slider_{index}")
                } else {
                    format!("overlay_entry_{index}")
                }
                .into(),
            )
        });
    UiLayoutEngine::compose(
        &asset,
        &theme_from_menu_appearance(appearance),
        glam::Vec2::new(
            (layout.panel.x + layout.panel.width + 8.0).max(1.0),
            (layout.panel.y + layout.panel.height + 8.0).max(1.0),
        ),
        empty_binding_context(),
        Some(&UiSurfaceState {
            visible: true,
            z_order: 0,
            startup_visible: true,
            binding_overrides: std::collections::HashMap::new(),
            focused_widget_id,
            scroll_offsets: std::collections::HashMap::new(),
        }),
    )
}

pub(super) fn runtime_overlay_hit_target_at_position(
    layout_entries: &[MenuEntryLayout],
    overlay_entries: &[RuntimeOverlayEntry],
    layout: &MenuLayout,
    appearance: &MenuAppearance,
    position: glam::Vec2,
) -> Option<RuntimeOverlayHitTarget> {
    compose_runtime_settings_output(layout_entries, overlay_entries, layout, appearance)
        .hitboxes
        .iter()
        .find(|hitbox| rect_contains(hitbox.rect, position))
        .and_then(|hitbox| {
            let widget_id = hitbox.widget_id.as_str();
            if let Some(index) = widget_id
                .strip_prefix("overlay_slider_")
                .and_then(|value| value.parse().ok())
            {
                Some(RuntimeOverlayHitTarget::Slider {
                    entry_index: index,
                    percent: slider_percent_from_position(hitbox.rect, position.x),
                })
            } else {
                widget_id
                    .strip_prefix("overlay_entry_")
                    .and_then(|value| value.parse().ok())
                    .map(RuntimeOverlayHitTarget::Entry)
            }
        })
}

pub(super) fn runtime_overlay_slider_rect(
    layout_entry: &MenuEntryLayout,
    overlay_entry: &RuntimeOverlayEntry,
) -> Option<UiRect> {
    overlay_entry.slider_percent?;
    let row = layout_entry.rect;
    let height = (row.height - 8.0).max(8.0).min(row.height);
    Some(UiRect {
        x: row.x + row.width * 0.48,
        y: row.y + (row.height - height) * 0.5,
        width: row.width * 0.34,
        height,
    })
}

pub(super) fn rect_contains(rect: UiRect, position: glam::Vec2) -> bool {
    position.x >= rect.x
        && position.x <= rect.x + rect.width
        && position.y >= rect.y
        && position.y <= rect.y + rect.height
}

pub(super) fn slider_percent_from_position(rect: UiRect, x: f32) -> u8 {
    (((x - rect.x) / rect.width.max(1.0)).clamp(0.0, 1.0) * 100.0).round() as u8
}

fn build_runtime_overlay_widget_tree(
    layout_entries: &[MenuEntryLayout],
    overlay_entries: &[RuntimeOverlayEntry],
    layout: &MenuLayout,
    appearance: &MenuAppearance,
) -> UiLayoutAsset {
    let mut root = UiWidgetNode {
        layout: UiLayoutSpec {
            anchor: UiAnchor::Stretch,
            offset: [0.0, 0.0],
            size: [160.0, 144.0],
            margin: UiSpacing {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            padding: UiSpacing {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
        },
        ..UiWidgetNode::default()
    };
    root.children.push(UiWidgetNode {
        id: "overlay_panel".into(),
        title: "Overlay Panel".to_string(),
        layout: absolute_layout(layout.panel),
        style: panel_style(appearance),
        event_id: None,
        focusable: false,
        visible_if: None,
        enabled_if: None,
        kind: UiWidgetKind::Label {
            content: literal_text(""),
        },
        children: Vec::new(),
    });
    root.children.push(UiWidgetNode {
        id: "overlay_title".into(),
        title: "Overlay Title".to_string(),
        layout: absolute_layout(layout.title.rect),
        style: title_style(appearance),
        event_id: None,
        focusable: false,
        visible_if: None,
        enabled_if: None,
        kind: UiWidgetKind::Label {
            content: literal_text(&layout.title.text),
        },
        children: Vec::new(),
    });

    for (index, (layout_entry, overlay_entry)) in layout_entries
        .iter()
        .zip(overlay_entries.iter())
        .enumerate()
    {
        if let Some(slider_percent) = overlay_entry.slider_percent {
            let slider_rect =
                runtime_overlay_slider_rect(layout_entry, overlay_entry).expect("checked above");
            let label_rect = UiRect {
                x: layout_entry.rect.x,
                y: layout_entry.rect.y,
                width: layout_entry.rect.width * 0.42,
                height: layout_entry.rect.height,
            };
            let value_rect = UiRect {
                x: slider_rect.x + slider_rect.width + 4.0,
                y: layout_entry.rect.y,
                width: (layout_entry.rect.x + layout_entry.rect.width)
                    - (slider_rect.x + slider_rect.width + 4.0),
                height: layout_entry.rect.height,
            };
            root.children.push(UiWidgetNode {
                id: format!("overlay_label_{index}").into(),
                title: format!("Overlay Label {index}"),
                layout: absolute_layout(label_rect),
                style: overlay_label_style(appearance, toki_core::text::TextAnchor::CenterLeft),
                event_id: None,
                focusable: false,
                visible_if: None,
                enabled_if: None,
                kind: UiWidgetKind::Label {
                    content: literal_text(&overlay_entry.label),
                },
                children: Vec::new(),
            });
            root.children.push(UiWidgetNode {
                id: format!("overlay_slider_{index}").into(),
                title: format!("Overlay Slider {index}"),
                layout: absolute_layout(slider_rect),
                style: slider_style(appearance),
                event_id: None,
                focusable: true,
                visible_if: None,
                enabled_if: None,
                kind: UiWidgetKind::Slider {
                    value: UiProgressBinding::Percent {
                        percent: UiBinding::Expression {
                            expression: slider_percent.to_string(),
                            key: None,
                        },
                    },
                    step_percent: 5,
                    show_value: false,
                },
                children: Vec::new(),
            });
            root.children.push(UiWidgetNode {
                id: format!("overlay_value_{index}").into(),
                title: format!("Overlay Value {index}"),
                layout: absolute_layout(value_rect),
                style: overlay_label_style(appearance, toki_core::text::TextAnchor::CenterRight),
                event_id: None,
                focusable: false,
                visible_if: None,
                enabled_if: None,
                kind: UiWidgetKind::Label {
                    content: literal_text(&overlay_entry.value_text),
                },
                children: Vec::new(),
            });
        } else {
            root.children.push(UiWidgetNode {
                id: format!("overlay_entry_{index}").into(),
                title: format!("Overlay Entry {index}"),
                layout: absolute_layout(layout_entry.rect),
                style: entry_button_style(appearance),
                event_id: None,
                focusable: true,
                visible_if: None,
                enabled_if: None,
                kind: UiWidgetKind::Button {
                    label: literal_text(&format!(
                        "{}: {}",
                        overlay_entry.label, overlay_entry.value_text
                    )),
                },
                children: Vec::new(),
            });
        }
    }

    UiLayoutAsset {
        id: "__runtime_overlay__".into(),
        title: "Runtime Overlay".to_string(),
        startup_visible: true,
        z_order: 0,
        root,
    }
}

fn literal_text(text: &str) -> UiTextTemplate {
    UiTextTemplate {
        segments: vec![UiTextSegment::Literal {
            text: text.to_string(),
        }],
    }
}

fn absolute_layout(rect: UiRect) -> UiLayoutSpec {
    UiLayoutSpec {
        anchor: UiAnchor::TopLeft,
        offset: [rect.x, rect.y],
        size: [rect.width, rect.height],
        margin: UiSpacing {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        padding: UiSpacing {
            left: 4,
            top: 4,
            right: 4,
            bottom: 4,
        },
    }
}

fn panel_style(appearance: &MenuAppearance) -> UiWidgetStyle {
    UiWidgetStyle {
        fill_color: toki_core::menu::menu_fill_color_rgba(
            &appearance.menu_background_color_hex,
            appearance.menu_background_transparent,
            appearance.opacity_percent,
        )
        .map(rgba_to_u8),
        border_color: toki_core::menu::menu_border_color(
            appearance.border_style,
            toki_core::menu::menu_hex_color_rgba(&appearance.border_color_hex)
                .unwrap_or([0.49, 1.0, 0.49, 1.0]),
            appearance.opacity_percent.clamp(0, 100) as f32 / 100.0,
        )
        .map(rgba_to_u8),
        text_color: None,
        accent_color: None,
        text_wrap: false,
        typography: UiTypography::default(),
    }
}

fn title_style(appearance: &MenuAppearance) -> UiWidgetStyle {
    UiWidgetStyle {
        fill_color: toki_core::menu::menu_fill_color_rgba(
            &appearance.title_background_color_hex,
            appearance.title_background_transparent,
            appearance.opacity_percent,
        )
        .map(rgba_to_u8),
        border_color: panel_style(appearance).border_color,
        text_color: Some(theme_from_menu_appearance(appearance).foreground_color),
        accent_color: None,
        text_wrap: false,
        typography: UiTypography {
            font_family: Some(appearance.font_family.clone()),
            font_size_px: Some(appearance.font_size_px.saturating_add(4)),
            weight: Some(toki_core::text::TextWeight::Bold),
            slant: Some(toki_core::text::TextSlant::Normal),
            anchor: Some(toki_core::text::TextAnchor::TopCenter),
        },
    }
}

fn entry_button_style(appearance: &MenuAppearance) -> UiWidgetStyle {
    UiWidgetStyle {
        fill_color: toki_core::menu::menu_fill_color_rgba(
            &appearance.entry_background_color_hex,
            appearance.entry_background_transparent,
            appearance.opacity_percent,
        )
        .map(rgba_to_u8),
        border_color: panel_style(appearance).border_color,
        text_color: Some(theme_from_menu_appearance(appearance).foreground_color),
        accent_color: Some(theme_from_menu_appearance(appearance).accent_color),
        text_wrap: false,
        typography: UiTypography {
            font_family: Some(appearance.font_family.clone()),
            font_size_px: Some(appearance.font_size_px),
            weight: Some(toki_core::text::TextWeight::Normal),
            slant: Some(toki_core::text::TextSlant::Normal),
            anchor: Some(toki_core::text::TextAnchor::CenterLeft),
        },
    }
}

fn overlay_label_style(
    appearance: &MenuAppearance,
    anchor: toki_core::text::TextAnchor,
) -> UiWidgetStyle {
    UiWidgetStyle {
        fill_color: None,
        border_color: None,
        text_color: Some(theme_from_menu_appearance(appearance).foreground_color),
        accent_color: None,
        text_wrap: false,
        typography: UiTypography {
            font_family: Some(appearance.font_family.clone()),
            font_size_px: Some(appearance.font_size_px),
            weight: Some(toki_core::text::TextWeight::Normal),
            slant: Some(toki_core::text::TextSlant::Normal),
            anchor: Some(anchor),
        },
    }
}

fn slider_style(appearance: &MenuAppearance) -> UiWidgetStyle {
    UiWidgetStyle {
        fill_color: Some(theme_from_menu_appearance(appearance).background_color),
        border_color: Some(theme_from_menu_appearance(appearance).border_color),
        text_color: Some(theme_from_menu_appearance(appearance).foreground_color),
        accent_color: Some(theme_from_menu_appearance(appearance).accent_color),
        text_wrap: false,
        typography: UiTypography {
            font_family: Some(appearance.font_family.clone()),
            font_size_px: Some(appearance.font_size_px),
            weight: Some(toki_core::text::TextWeight::Normal),
            slant: Some(toki_core::text::TextSlant::Normal),
            anchor: Some(toki_core::text::TextAnchor::Center),
        },
    }
}

fn rgba_to_u8(rgba: [f32; 4]) -> [u8; 4] {
    [
        (rgba[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba[3].clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

fn empty_binding_context() -> UiBindingContext<'static, 'static, 'static> {
    use std::sync::OnceLock;
    static ENTITY_MANAGER: OnceLock<toki_core::entity::EntityManager> = OnceLock::new();
    static FLAGS: OnceLock<toki_core::flags::GameFlags> = OnceLock::new();
    static OVERRIDES: OnceLock<std::collections::HashMap<String, toki_core::FlagValue>> =
        OnceLock::new();
    static DECLARED_FLAGS: OnceLock<Vec<toki_core::project_runtime::ProjectFlagDefinition>> =
        OnceLock::new();
    static EMPTY_TRIGGER_CONTEXT: toki_core::rules::TriggerContext =
        toki_core::rules::TriggerContext {
            trigger_self: None,
            trigger_other: None,
        };

    UiBindingContext {
        value_paths: toki_core::value_path::ValuePathContext {
            entity_manager: ENTITY_MANAGER.get_or_init(toki_core::entity::EntityManager::default),
            game_flags: FLAGS.get_or_init(toki_core::flags::GameFlags::default),
            player_id: None,
            trigger_context: &EMPTY_TRIGGER_CONTEXT,
        },
        binding_overrides: OVERRIDES.get_or_init(std::collections::HashMap::new),
        declared_flags: DECLARED_FLAGS.get_or_init(Vec::new),
    }
}
