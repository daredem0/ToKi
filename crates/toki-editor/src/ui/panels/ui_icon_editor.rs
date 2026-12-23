use super::{render_binding_editor, UiBinding, UiIconCache, UiImageSource, UiWidgetKind};
use egui::{ComboBox, DragValue, Ui};
use toki_core::project_runtime::ProjectFlagDefinition;

fn atlas_picker(ui: &mut Ui, atlas: &mut String, icons: &UiIconCache) {
    ComboBox::from_label("Atlas")
        .selected_text(if atlas.is_empty() {
            "Choose atlas"
        } else {
            atlas.as_str()
        })
        .show_ui(ui, |ui| {
            for name in icons.names() {
                ui.selectable_value(atlas, name.into(), name);
            }
        });
    if icons.atlas(atlas).is_none() {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            if icons.names().next().is_none() {
                "Add a sprite atlas to the project first."
            } else {
                "Choose a sprite atlas."
            },
        );
    }
}
fn tile_picker(
    ui: &mut Ui,
    label: &str,
    tile: &mut String,
    atlas: &str,
    icons: &UiIconCache,
    numbered: bool,
) {
    let Some(meta) = icons.atlas(atlas) else {
        return;
    };
    let mut keys = meta.tiles.keys().map(String::as_str).collect::<Vec<_>>();
    keys.sort_unstable();
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(egui::TextEdit::singleline(tile).desired_width(80.));
        ComboBox::from_id_salt(label)
            .width(40.)
            .selected_text("Pick")
            .show_ui(ui, |ui| {
                for name in keys {
                    let value = if numbered {
                        name.trim_end_matches(|c: char| c.is_ascii_digit())
                    } else {
                        name
                    };
                    ui.selectable_value(tile, value.into(), name);
                }
            });
    });
    if !numbered && !meta.tiles.contains_key(tile) {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            format!("Missing {label} tile ‘{tile}’ in {atlas}"),
        );
    }
}
fn optional_tile(
    ui: &mut Ui,
    label: &str,
    tile: &mut Option<String>,
    atlas: &str,
    icons: &UiIconCache,
) {
    let mut enabled = tile.is_some();
    if ui.checkbox(&mut enabled, format!("Draw {label}")).changed() {
        *tile = enabled.then(String::new);
    }
    if let Some(tile) = tile {
        tile_picker(ui, label, tile, atlas, icons, false);
    }
}
fn scale_control(ui: &mut Ui, scale: &mut u8) {
    ui.horizontal(|ui| {
        ui.label("Pixel scale");
        ui.add(DragValue::new(scale).range(1..=255).suffix("×"));
    });
}

pub(super) fn edit(
    ui: &mut Ui,
    kind: &mut UiWidgetKind,
    icons: &UiIconCache,
    flags: &[ProjectFlagDefinition],
) {
    match kind {
        UiWidgetKind::Image {
            source,
            scale,
            index,
        } => {
            let (atlas, tile) = source.parts();
            let (mut atlas, mut tile) = (atlas.to_owned(), tile.to_owned());
            let mut numbered = index.is_some();
            atlas_picker(ui, &mut atlas, icons);
            if ui
                .checkbox(&mut numbered, "Append a number from a binding")
                .changed()
            {
                *index = numbered.then(|| UiBinding::Expression {
                    expression: "0".into(),
                    key: None,
                });
            }
            tile_picker(
                ui,
                if numbered { "Prefix" } else { "Tile" },
                &mut tile,
                &atlas,
                icons,
                numbered,
            );
            if source.parts() != (atlas.as_str(), tile.as_str()) {
                *source = UiImageSource::Tile { atlas, tile };
            }
            if let Some(binding) = index {
                ui.small("A prefix of coin and a value of 4 display coin4.");
                render_binding_editor(ui, binding, "icon_index", flags);
            }
            scale_control(ui, scale);
        }
        UiWidgetKind::IconMeter {
            atlas,
            full,
            empty,
            partial,
            scale,
            count,
            units,
            stride,
            value,
        } => {
            atlas_picker(ui, atlas, icons);
            tile_picker(ui, "Full", full, atlas, icons, false);
            optional_tile(ui, "partial", partial, atlas, icons);
            optional_tile(ui, "empty", empty, atlas, icons);
            ui.horizontal(|ui| {
                ui.label("Icons");
                ui.add(DragValue::new(count).range(1..=255));
            });
            ui.horizontal(|ui| {
                ui.label("Units per icon");
                ui.add(DragValue::new(units).range(1..=65535));
            });
            ui.horizontal(|ui| {
                ui.label("Distance between starts");
                ui.add(DragValue::new(stride).range(1..=65535).suffix(" px"));
            });
            scale_control(ui, scale);
            ui.label("Meter value");
            render_binding_editor(ui, value, "icon_value", flags);
        }
        _ => {}
    }
}
