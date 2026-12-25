//! Resolve icon references against the same atlas names and integer suffixes
//! used by the runtime. An index binding can change on each simulation frame.
use super::Finding;
use std::collections::HashMap;
use toki_core::{
    assets::atlas::AtlasMeta,
    project_assets::normalize_asset_name,
    ui_layout::{UiImageSource, UiWidgetKind, UiWidgetNode},
};

type Atlases<'a> = HashMap<&'a str, AtlasMeta>;

pub(super) fn check(atlases: &Atlases<'_>, root: &UiWidgetNode, issues: &mut Vec<Finding>) {
    if let Err(reason) = root.validate_icons() {
        issues.push(Finding::Decode("/root".into(), reason));
        return;
    }
    visit(atlases, root, "/root", issues);
}

fn visit(atlases: &Atlases<'_>, node: &UiWidgetNode, path: &str, issues: &mut Vec<Finding>) {
    let mut check_tile = |field: &str, atlas: &str, tile: &str, indexed| {
        if let Some(reason) = unresolved(atlases, atlas, tile, indexed) {
            issues.push(Finding::Reference(
                format!("{path}/kind/{field}"),
                format!("widget '{}' — {reason}", node.id),
            ));
        }
    };
    match &node.kind {
        UiWidgetKind::Image { source, index, .. } => {
            let (atlas, tile) = source.parts();
            let field = match source {
                UiImageSource::Tile { .. } => "tile",
                UiImageSource::Legacy { .. } => "image_id",
            };
            check_tile(field, atlas, tile, index.is_some());
        }
        UiWidgetKind::IconMeter {
            atlas,
            full,
            partial,
            empty,
            ..
        } => {
            for (field, tile) in [
                ("full", Some(full)),
                ("partial", partial.as_ref()),
                ("empty", empty.as_ref()),
            ] {
                if let Some(tile) = tile {
                    check_tile(field, atlas, tile, false);
                }
            }
        }
        _ => {}
    }
    for (index, child) in node.children.iter().enumerate() {
        visit(atlases, child, &format!("{path}/children/{index}"), issues);
    }
}

fn unresolved(atlases: &Atlases<'_>, atlas: &str, tile: &str, indexed: bool) -> Option<String> {
    let matches = |sheet: &AtlasMeta| {
        if !indexed {
            return sheet.tiles.contains_key(tile);
        }
        // A dynamic binding can only be checked for a usable tile family here.
        sheet.tiles.keys().any(|key| {
            key.strip_prefix(tile)
                .is_some_and(|s| s.parse::<i32>().is_ok_and(|value| s == value.to_string()))
        })
    };
    if atlas.is_empty() {
        return match atlases
            .values()
            .filter(|sheet| matches(sheet))
            .take(2)
            .count()
        {
            0 => Some(format!("missing tile '{tile}'")),
            1 => None,
            _ => Some(format!(
                "tile '{tile}' appears in multiple atlases. Select an atlas."
            )),
        };
    }
    match atlases.get(normalize_asset_name(atlas)) {
        Some(sheet) if matches(sheet) => None,
        Some(_) if indexed => Some(format!(
            "no numbered tiles starting with '{tile}' in atlas '{atlas}'"
        )),
        Some(_) => Some(format!("missing tile '{tile}' in atlas '{atlas}'")),
        None => Some(format!("missing atlas '{atlas}' for tile '{tile}'")),
    }
}
