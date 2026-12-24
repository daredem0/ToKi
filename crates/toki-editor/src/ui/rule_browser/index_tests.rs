use super::*;
use toki_core::project_assets::load_scene_from_path;

fn room(name: &str) -> Scene {
    load_scene_from_path(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../example_project")
            .join(name),
    )
    .unwrap()
}

fn ferry(name: &str) -> Scene {
    room(&format!("StarfallFerry/scenes/{name}.json"))
}

fn index(scenes: &[Scene]) -> Index {
    let mut index = Index::default();
    index.refresh(ActionChoices {
        scenes,
        dialogs: &Default::default(),
        flags: &[],
    });
    index
}

fn result_ids(index: &Index, scene: &str, query: &str) -> Vec<String> {
    let filter = Filter::new(query);
    index
        .rows(scene)
        .iter()
        .filter(|row| row.find(&filter).is_some())
        .map(|r| r.id.clone())
        .collect()
}

#[test]
fn pad_references_are_local_to_a_room_and_distinct_from_nearby_tiles() {
    let mut pond = ferry("03_TwoBells");
    let mut nearby = pond
        .rules
        .rules
        .iter()
        .find(|r| r.id == "sink_16")
        .unwrap()
        .clone();
    nearby.id = "another_rule".into();
    nearby.actions.clear();
    pond.rules.rules.push(nearby);
    let rooms = [pond, ferry("06_Rebloom"), ferry("10_LastCrossing")];
    let catalog = index(&rooms);
    let pond = &rooms[0].name;
    assert_eq!(result_ids(&catalog, pond, "#16"), ["sink_16", "splash_16"]);
    assert_eq!(
        result_ids(&catalog, pond, "tile:2,2"),
        ["sink_16", "splash_16", "another_rule"]
    );
    assert_eq!(
        result_ids(&catalog, &rooms[1].name, "#16"),
        ["sink_16", "splash_16", "bloom_33"]
    );
    assert_eq!(
        result_ids(&catalog, &rooms[2].name, "#16"),
        ["star_4", "raise_sail"]
    );
    let rows = catalog.rows(pond);
    let relation = |id: &str| {
        rows.iter()
            .find(|r| r.id == id)
            .unwrap()
            .relation(16, Some((2, 2)))
    };
    assert_eq!(relation("sink_16"), Some(Relation::Writes));
    assert_eq!(relation("splash_16"), Some(Relation::Reads));
    assert_eq!(relation("another_rule"), Some(Relation::SameTile));
}

#[test]
fn a_flag_search_returns_the_exact_step_and_distinguishes_reads_and_writes() {
    let scenes = [
        ferry("10_LastCrossing"),
        room("Bellwake/scenes/07_Belfry.json"),
    ];
    let catalog = index(&scenes);
    let crossing = &scenes[0].name;
    assert_eq!(result_ids(&catalog, crossing, "write:retries").len(), 36);
    assert_eq!(
        result_ids(&catalog, crossing, "retries trigger:tileenter").len(),
        35
    );
    assert_eq!(
        result_ids(&catalog, crossing, "to:10_LastCrossing action:switchscene").len(),
        36
    );
    let rose = &scenes[1].name;
    assert_eq!(
        result_ids(&catalog, rose, "write:won"),
        ["enter_battle", "whale_54_reward"]
    );
    assert_eq!(result_ids(&catalog, rose, "read:won"), ["resume_song"]);
    let row = catalog
        .rows(crossing)
        .iter()
        .find(|r| r.id == "splash_22")
        .unwrap();
    assert_eq!(
        row.find(&Filter::new("write:retries")),
        Some(RulePart::Action(0))
    );
    assert_eq!(
        row.find(&Filter::new("action:playsound")),
        Some(RulePart::Action(1))
    );
    assert_eq!(row.find(&Filter::new("#22")), Some(RulePart::Condition(0)));
}

#[test]
fn unsaved_edits_refresh_results_without_reindexing_unchanged_rooms() {
    let mut scenes = [ferry("03_TwoBells"), ferry("06_Rebloom")];
    let mut index = index(&scenes);
    let changed = |index: &mut Index, scenes: &[Scene]| {
        index.refresh(ActionChoices {
            scenes,
            dialogs: &Default::default(),
            flags: &[],
        })
    };
    assert_eq!(changed(&mut index, &scenes), 0);
    let rule = &mut scenes[1].rules.rules[0];
    rule.id = "Unsaved".into();
    rule.enabled = false;
    assert_eq!(changed(&mut index, &scenes), 1);
    assert_eq!(
        result_ids(&index, &scenes[1].name, "disabled id:unsaved"),
        ["Unsaved"]
    );
    scenes[1].rules.rules[0].id = "star_1".into();
    changed(&mut index, &scenes);
    assert_eq!(
        result_ids(&index, &scenes[1].name, "issue id:star_1"),
        ["star_1", "star_1"]
    );
    changed(&mut index, &scenes[..1]);
    assert!(index.rows(&scenes[1].name).is_empty());
}

#[test]
fn typed_filters_do_not_match_text_inside_a_literal_or_a_longer_id() {
    let mut scene = Scene::new("pond".into());
    scene.rules=serde_json::from_str(r#"{"rules":[
        {"id":"fake_16","trigger":"OnUpdate","conditions":[{"Expression":{"expression":"flags.n == \"entity.16.health\" && entity.160.active"}}]},
        {"id":"literal","trigger":"OnUpdate","actions":[{"PlaySound":{"sound_id":"won","channel":"Movement"}}]},
        {"id":"victim","trigger":{"OnDamaged":{"entity":null}},"actions":[{"SetEntityActive":{"target":"TriggerSelf","active":false}}]}
    ]}"#).unwrap();
    let catalog = index(&[scene]);
    assert!(result_ids(&catalog, "pond", "#16").is_empty());
    assert!(result_ids(&catalog, "pond", "flag:won").is_empty());
    assert_eq!(result_ids(&catalog, "pond", "#160 read:n"), ["fake_16"]);
    assert_eq!(result_ids(&catalog, "pond", "dynamic"), ["victim"]);
}

#[test]
fn anchor_changes_update_warnings_in_other_scenes() {
    let mut rooms = [ferry("10_LastCrossing"), ferry("11_Dawn")];
    let mut catalog = index(&rooms);
    let room = rooms[0].name.clone();
    assert!(result_ids(&catalog, &room, "id:all_aboard issue").is_empty());
    rooms[1].anchors.clear();
    catalog.refresh(ActionChoices {
        scenes: &rooms,
        dialogs: &Default::default(),
        flags: &[],
    });
    assert_eq!(
        result_ids(&catalog, &room, "id:all_aboard issue"),
        ["all_aboard"]
    );
}
