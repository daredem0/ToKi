use crate::rule_links::Links;
use serde_json::{json, Value};
use std::path::Path;
use toki_core::{game::trace::Tick, Scene};

pub fn overview(root: &Path) -> anyhow::Result<Value> {
    let paths = crate::paths::discover(root)?;
    let mut details = std::collections::BTreeMap::new();
    for (name, path) in &paths {
        let scene = toki_core::project_assets::load_scene_from_path(&root.join(path))?;
        details.insert(name, json!({"maps":scene.maps,"anchors":scene.anchors}));
    }
    use toki_core::playtest::Button::*;
    let buttons = [
        Up, Down, Left, Right, Interact, Primary, Secondary, Dodge, Confirm, Back, Focus, Save,
        Load,
    ];
    Ok(json!({"scenes":paths.keys().collect::<Vec<_>>(),"details":details,"buttons":buttons}))
}
pub fn scene(root: &Path, name: &str) -> anyhow::Result<Scene> {
    let choices = crate::paths::discover(root)?;
    let path = choices.get(name).ok_or_else(|| {
        anyhow::anyhow!(
            "Unknown scene {name}. Available: {:?}",
            choices.keys().collect::<Vec<_>>()
        )
    })?;
    Ok(toki_core::project_assets::load_scene_from_path(
        &root.join(path),
    )?)
}

pub fn authored(
    scene: &Scene,
    entity: Option<u32>,
    rule: Option<&str>,
) -> Result<Value, &'static str> {
    let mut info = json!({"scene":scene.name,"maps":scene.maps,"anchors":scene.anchors,"player_entry":scene.player_entry,"daylight":scene.daylight,"rule_revision":toki_core::playtest::revision(&scene.rules)});
    let rules = &scene.rules.rules;
    if let Some(id) = entity {
        info["entity"] = serde_json::to_value(scene.stored_entity(id).ok_or("unknown_entity")?)
            .map_err(|_| "invalid_entity")?;
        info["references"] = json!(rules
            .iter()
            .filter(|r| Links::inspect(r).mentions(id))
            .map(|r| &r.id)
            .collect::<Vec<_>>());
    } else if let Some(id) = rule {
        let source = rules.iter().find(|r| r.id == id).ok_or("unknown_rule")?;
        info["rule"] = json!(source);
        info["links"] = json!(Links::inspect(source));
    } else {
        info["entities"] = json!(scene
            .entities()
            .iter()
            .map(|e| json!({"id":e.id,"category":e.category,"position":e.position}))
            .collect::<Vec<_>>());
        info["rules"] = json!(rules.iter().map(|r| &r.id).collect::<Vec<_>>());
        info["lighting"] = json!(scene.lighting);
        info["atmosphere"] = json!(scene.atmosphere);
    }
    Ok(info)
}

pub fn observed(tick: &Tick, rule: Option<&str>) -> Value {
    let mut result = json!(tick);
    result["rules"] = json!(tick
        .rules
        .iter()
        .filter(|r| rule.is_none_or(|id| r.id == id))
        .map(|r| {
            let mut row = json!(r);
            row["fired"] = json!(r.fired());
            for (i, c) in r.conditions.iter().enumerate() {
                row["conditions"][i]["outcome"] = json!(match c.passed {
                    Some(true) => "passed",
                    Some(false) => "failed",
                    None => "skipped",
                });
            }
            row
        })
        .collect::<Vec<_>>());
    result
}
