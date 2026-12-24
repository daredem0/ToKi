use super::{collect_source_files, export_hybrid_bundle};
use crate::project::Project;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use toki_core::pack::{PackAssetType, PackCompression, PakManifest, PAK_MAGIC, PAK_VERSION};
use toki_core::project_runtime::RuntimeConfigFile;

struct TestProjectBuilder {
    root: std::path::PathBuf,
}

impl TestProjectBuilder {
    fn new(parent: &std::path::Path, name: &str) -> Self {
        let root = parent.join(name);
        Self { root }
    }

    fn root(&self) -> &std::path::Path {
        &self.root
    }

    fn create_dir(&self, relative: &str) {
        fs::create_dir_all(self.root.join(relative)).expect("test project dir");
    }

    fn write(&self, relative: &str, contents: impl AsRef<[u8]>) {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("test project parent dir");
        }
        fs::write(path, contents).expect("test project file");
    }

    fn runtime_binary(parent: &std::path::Path) -> std::path::PathBuf {
        let runtime_bin = parent.join(if cfg!(target_os = "windows") {
            "toki-runtime.exe"
        } else {
            "toki-runtime"
        });
        fs::write(&runtime_bin, "runtime-binary").expect("runtime");
        runtime_bin
    }
}

fn read_pak_manifest(pak_path: &std::path::Path) -> PakManifest {
    let mut pak_file = fs::File::open(pak_path).expect("open pak");
    let mut magic = [0u8; 8];
    pak_file.read_exact(&mut magic).expect("read magic");
    assert_eq!(&magic, PAK_MAGIC);

    let mut index_offset_buf = [0u8; 8];
    let mut index_size_buf = [0u8; 8];
    pak_file
        .read_exact(&mut index_offset_buf)
        .expect("read offset");
    pak_file.read_exact(&mut index_size_buf).expect("read size");
    let index_offset = u64::from_le_bytes(index_offset_buf);
    let index_size = u64::from_le_bytes(index_size_buf);
    assert!(index_offset > 0);
    assert!(index_size > 0);

    pak_file
        .seek(SeekFrom::Start(index_offset))
        .expect("seek index");
    let mut index_bytes = vec![0u8; index_size as usize];
    pak_file.read_exact(&mut index_bytes).expect("read index");
    serde_json::from_slice(&index_bytes).expect("manifest")
}

#[test]
fn collect_source_files_returns_sorted_relative_paths() {
    let temp = tempfile::tempdir().expect("temp dir");
    let project = TestProjectBuilder::new(temp.path(), "MyGame");
    project.create_dir("assets/sprites");
    project.create_dir("scenes");
    project.write("project.toml", "name = 'MyGame'");
    project.write("scenes/main.json", "{}");
    project.write("assets/sprites/a.png", "a");

    let files = collect_source_files(project.root(), None).expect("collect files");
    let relative = files
        .iter()
        .map(|f| f.relative_path.to_string_lossy().replace('\\', "/"))
        .collect::<Vec<_>>();
    assert_eq!(
        relative,
        vec![
            "assets/sprites/a.png".to_string(),
            "project.toml".to_string(),
            "scenes/main.json".to_string(),
        ]
    );
}

#[test]
fn export_hybrid_bundle_writes_runtime_and_pak_manifest() {
    let temp = tempfile::tempdir().expect("temp dir");
    let parent = temp.path();
    let project_builder = TestProjectBuilder::new(parent, "MyGame");
    project_builder.create_dir("assets/audio");
    project_builder.create_dir("scenes");
    project_builder.write("project.toml", "name = 'MyGame'");
    project_builder.write("scenes/main.json", "{\"name\":\"main\"}");
    project_builder.write("assets/audio/test.ogg", "audio");

    let runtime_bin = TestProjectBuilder::runtime_binary(parent);

    let project = Project::new("MyGame".to_string(), project_builder.root().to_path_buf());
    let mut project = project;
    project.metadata.runtime.audio.master_percent = 80;
    project.metadata.runtime.audio.music_percent = 65;
    project.metadata.runtime.audio.movement_percent = 40;
    project.metadata.runtime.audio.collision_percent = 25;
    project.metadata.runtime.audio.cues.combat = 62;
    project.metadata.runtime.display.show_entity_health_bars = true;
    project.metadata.runtime.display.show_ground_shadows = false;
    let export_root = parent.join("exports");
    fs::create_dir_all(&export_root).expect("exports dir");

    let bundle_dir = export_hybrid_bundle(
        &project,
        &runtime_bin,
        &export_root,
        Some("Main Scene"),
        3000,
    )
    .expect("bundle export");
    assert!(bundle_dir.join(runtime_bin.file_name().unwrap()).exists());
    assert!(!bundle_dir.join("project.toml").exists());
    assert!(!bundle_dir.join("scenes/main.json").exists());
    assert!(!bundle_dir.join("assets/audio/test.ogg").exists());
    let pak_path = bundle_dir.join("game.toki.pak");
    assert!(pak_path.exists());
    let config_path = bundle_dir.join("runtime_config.json");
    assert!(config_path.exists());
    let toki_license_path = bundle_dir.join("LICENSE-TOKI.md");
    assert!(toki_license_path.exists());
    let third_party_licenses_path = bundle_dir.join("THIRD_PARTY_LICENSES.md");
    assert!(third_party_licenses_path.exists());

    let root_entries = fs::read_dir(&bundle_dir)
        .expect("read bundle root")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect::<Vec<_>>();
    assert_eq!(root_entries.len(), 5);
    assert!(root_entries.contains(
        &runtime_bin
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string()
    ));
    assert!(root_entries.contains(&"game.toki.pak".to_string()));
    assert!(root_entries.contains(&"runtime_config.json".to_string()));
    assert!(root_entries.contains(&"LICENSE-TOKI.md".to_string()));
    assert!(root_entries.contains(&"THIRD_PARTY_LICENSES.md".to_string()));

    let manifest = read_pak_manifest(&pak_path);
    assert_eq!(manifest.version, PAK_VERSION);
    assert!(manifest
        .entries
        .iter()
        .any(|entry| entry.path == "project.toml"
            && entry.asset_type == PackAssetType::ProjectConfig
            && entry.hash.is_some()
            && entry.stored_size > 0));
    assert!(manifest
        .entries
        .iter()
        .any(|entry| entry.path == "scenes/main.json"
            && entry.asset_type == PackAssetType::Scene
            && entry.hash.is_some()
            && entry.stored_size > 0));
    assert!(manifest
        .entries
        .iter()
        .any(|entry| entry.path == "assets/audio/test.ogg"
            && entry.compression == PackCompression::Store
            && entry.asset_type == PackAssetType::Audio
            && entry.hash.is_some()
            && entry.stored_size == entry.size));

    let runtime_config: RuntimeConfigFile =
        serde_json::from_str(&fs::read_to_string(config_path).expect("read config"))
            .expect("parse config");
    assert_eq!(runtime_config.version, 1);
    assert_eq!(
        runtime_config.audio.as_ref().unwrap().cues.unwrap().combat,
        62
    );
    assert_eq!(
        runtime_config.pack.as_ref().map(|pack| pack.path.as_str()),
        Some("game.toki.pak")
    );
    assert_eq!(
        runtime_config.pack.as_ref().map(|pack| pack.enabled),
        Some(true)
    );
    assert_eq!(
        runtime_config
            .startup
            .as_ref()
            .and_then(|startup| startup.scene.as_deref()),
        Some("Main Scene")
    );
    assert_eq!(
        runtime_config
            .splash
            .as_ref()
            .and_then(|splash| splash.duration_ms),
        Some(3000)
    );
    assert_eq!(
        runtime_config
            .audio
            .as_ref()
            .and_then(|audio| audio.master_percent),
        Some(80)
    );
    assert_eq!(
        runtime_config
            .audio
            .as_ref()
            .and_then(|audio| audio.music_percent),
        Some(65)
    );
    assert_eq!(
        runtime_config
            .audio
            .as_ref()
            .and_then(|audio| audio.movement_percent),
        Some(40)
    );
    assert_eq!(
        runtime_config
            .audio
            .as_ref()
            .and_then(|audio| audio.collision_percent),
        Some(25)
    );
    assert_eq!(
        runtime_config
            .display
            .as_ref()
            .and_then(|display| display.show_entity_health_bars),
        Some(true)
    );
    assert_eq!(
        runtime_config
            .display
            .as_ref()
            .and_then(|display| display.show_ground_shadows),
        Some(false)
    );
    assert_eq!(
        runtime_config
            .menu
            .as_ref()
            .map(|menu| menu.pause_root_screen_id.as_str()),
        Some("pause_menu")
    );
    assert_eq!(
        runtime_config
            .menu
            .as_ref()
            .map(|menu| menu.gate_gameplay_when_open),
        Some(true)
    );
    assert_eq!(
        runtime_config.menu.as_ref().map(|menu| menu.screens.len()),
        Some(2)
    );
}

#[test]
fn export_hybrid_bundle_uses_safe_bundle_directory_suffix() {
    let temp = tempfile::tempdir().expect("temp dir");
    let parent = temp.path();
    let project_builder = TestProjectBuilder::new(parent, "MyGame");
    project_builder.create_dir("assets");
    project_builder.write("project.toml", "name='MyGame'");
    project_builder.write("assets/file.txt", "payload");

    let runtime_bin = TestProjectBuilder::runtime_binary(parent);

    let project = Project::new("MyGame".to_string(), project_builder.root().to_path_buf());
    let bundle_dir = export_hybrid_bundle(&project, &runtime_bin, parent, Some("Main Scene"), 3000)
        .expect("bundle export");

    assert_eq!(bundle_dir, parent.join("MyGame-bundle"));
    assert!(project_builder.root().join("project.toml").exists());
    assert!(project_builder.root().join("assets/file.txt").exists());
}

#[test]
fn export_hybrid_bundle_compresses_text_assets_and_stores_already_compressed_assets() {
    let temp = tempfile::tempdir().expect("temp dir");
    let parent = temp.path();
    let project_builder = TestProjectBuilder::new(parent, "MyGame");
    project_builder.create_dir("assets/sprites");
    project_builder.create_dir("scenes");
    project_builder.write("project.toml", "name='MyGame'\nversion='1'");
    let repeated_entities = (0..128)
        .map(|index| format!("{{\"id\":{index},\"type\":\"npc\",\"x\":0,\"y\":0}}"))
        .collect::<Vec<_>>()
        .join(",");
    project_builder.write(
        "scenes/main.json",
        format!("{{\"name\":\"main\",\"maps\":[],\"entities\":[{repeated_entities}]}}"),
    );
    project_builder.write("assets/sprites/a.png", [137u8, 80, 78, 71, 13, 10, 26, 10]);

    let runtime_bin = TestProjectBuilder::runtime_binary(parent);

    let project = Project::new("MyGame".to_string(), project_builder.root().to_path_buf());
    let bundle_dir = export_hybrid_bundle(&project, &runtime_bin, parent, Some("Main Scene"), 3000)
        .expect("bundle export");

    let pak_path = bundle_dir.join("game.toki.pak");
    let manifest = read_pak_manifest(&pak_path);

    let scene_entry = manifest
        .entries
        .iter()
        .find(|entry| entry.path == "scenes/main.json")
        .expect("scene entry");
    assert_eq!(scene_entry.compression, PackCompression::Zstd);
    assert!(scene_entry.stored_size <= scene_entry.size);

    let image_entry = manifest
        .entries
        .iter()
        .find(|entry| entry.path == "assets/sprites/a.png")
        .expect("image entry");
    assert_eq!(image_entry.compression, PackCompression::Store);
    assert_eq!(image_entry.stored_size, image_entry.size);
}

#[test]
fn editor_only_toolbox_and_saved_routes_never_enter_a_pack() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join(".toki/toolbox")).unwrap();
    fs::write(root.join(".toki/toolbox/pad.json"), "{}").unwrap();
    fs::write(root.join("route.tokiroute"), "{}").unwrap();
    fs::create_dir_all(root.join("captures")).unwrap();
    fs::write(root.join("captures/failed.TOKIROUTE"), "{}").unwrap();
    fs::write(root.join(".toki/pending-save-v1.json"), "[]").unwrap();
    fs::write(root.join(".toki/staging"), "old dialogue").unwrap();
    fs::write(root.join("project.toml"), "").unwrap();
    assert_eq!(collect_source_files(root, None).unwrap().len(), 1);
}

#[test]
fn moved_bundles_preserve_example_rules_visuals_and_route_revisions() {
    for (name, scene) in [
        ("StarfallFerry", "04_Undertow"),
        ("Bellwake", "01_Hushport"),
        ("OneFareShort", "00_Opening"),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../example_project")
            .join(name);
        let mut project = Project::new(name.into(), root.clone());
        project.load_metadata().unwrap();
        let binary = TestProjectBuilder::runtime_binary(temp.path());
        let bundle =
            export_hybrid_bundle(&project, &binary, temp.path(), Some(scene), 3000).unwrap();
        let relocated = temp.path().join("moved game");
        fs::rename(bundle, &relocated).unwrap();
        let path = relocated.join("game.toki.pak");
        let unpack = temp.path().join("mount");
        unpack_for_test(&path, &unpack);
        let revision = toki_core::playtest::project_revision;
        assert_eq!(revision(&root).unwrap(), revision(&unpack).unwrap());
        if matches!(name, "Bellwake" | "OneFareShort") {
            let layout =
                toki_core::project_assets::load_ui_layout_from_path(&unpack.join("ui/vitals.json"))
                    .unwrap();
            assert_eq!(layout.id.as_str(), "vitals");
            let icons = toki_core::ui_icons::UiIconCache::from_project(&unpack, None).unwrap();
            assert!(icons.atlas("relics").unwrap().tiles.contains_key("heart"));
        }
    }
}

#[test]
fn export_refuses_an_interrupted_save_before_touching_the_previous_bundle() {
    let dir = tempfile::tempdir().unwrap();
    let source = TestProjectBuilder::new(dir.path(), "pond");
    source.write("project.toml", "");
    source.write(".toki/pending-save-v1.json", "[]");
    let project = Project::new("pond".into(), source.root().to_owned());
    let binary = TestProjectBuilder::runtime_binary(dir.path());
    let old = dir.path().join("pond-bundle");
    fs::create_dir(&old).unwrap();
    fs::write(old.join("game.toki.pak"), "last good export").unwrap();

    let result = export_hybrid_bundle(&project, &binary, dir.path(), None, 0);
    assert_eq!(
        fs::read(old.join("game.toki.pak")).unwrap(),
        b"last good export"
    );
    assert!(result.unwrap_err().to_string().contains("incomplete save"));
    assert!(source.root().join(".toki/pending-save-v1.json").is_file());
}

#[test]
fn lighting_survives_relocated_pack_and_runtime_reader() {
    use toki_core::lighting::*;
    use toki_core::project_assets::{load_runtime_settings, load_scene_from_path};
    let temp = tempfile::tempdir().unwrap();
    let source = TestProjectBuilder::new(temp.path(), "glow");
    let mut project = Project::new("glow".into(), source.root().to_owned());
    project.metadata.runtime.lighting.enabled = true;
    source.write("project.toml", toml::to_string(&project.metadata).unwrap());
    let mut scene = toki_core::Scene::new("pier".into());
    scene.lighting = Some(SceneLighting {
        lights: vec![Light {
            id: "pier_lamp".into(),
            ..Default::default()
        }],
        timelines: vec![Timeline {
            id: "wave".into(),
            tracks: vec![Track::default()],
        }],
        ..Default::default()
    });
    scene.daylight = Some(toki_core::environment::Daylight {
        time: toki_core::environment::DayPart::Night,
        fade_ticks: 180,
    });
    scene.atmosphere = Some(
        serde_json::from_str(
            r#"{
        "seed":17, "wind":{"enabled":true}, "embers":{"enabled":true,
        "sources":[{"position":[20,80],"size":[8,4]}]}
    }"#,
        )
        .unwrap(),
    );
    scene.rules = serde_json::from_str(
        r#"{"rules":[{
        "id":"wind","trigger":{"OnKey":{"key":"Interact"}},
        "actions":[{"Atmosphere":{"Gust":{"strength":65,"ticks":84}}}]
    }]}"#,
    )
    .unwrap();
    source.write("scenes/pier.json", serde_json::to_string(&scene).unwrap());
    let binary = TestProjectBuilder::runtime_binary(temp.path());
    let bundle = export_hybrid_bundle(&project, &binary, temp.path(), Some("pier"), 0).unwrap();
    let moved = temp.path().join("moved");
    fs::rename(bundle, &moved).unwrap();
    let path = moved.join("game.toki.pak");
    let unpack = temp.path().join("mount");
    unpack_for_test(&path, &unpack);
    assert!(
        load_runtime_settings(&unpack)
            .unwrap()
            .unwrap()
            .lighting
            .enabled
    );
    let loaded = load_scene_from_path(&unpack.join("scenes/pier.json")).unwrap();
    assert_eq!(loaded.lighting, scene.lighting);
    assert_eq!(loaded.daylight, scene.daylight);
    assert_eq!(loaded.atmosphere, scene.atmosphere);
    assert_eq!(loaded.rules, scene.rules);
}

fn unpack_for_test(path: &std::path::Path, unpack: &std::path::Path) {
    let mut pak = fs::File::open(path).unwrap();
    for entry in read_pak_manifest(path).entries {
        let target = unpack.join(entry.path);
        pak.seek(SeekFrom::Start(entry.offset)).unwrap();
        let mut stored = vec![0; entry.stored_size as usize];
        pak.read_exact(&mut stored).unwrap();
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, entry.compression.decompress(&stored).unwrap()).unwrap();
    }
}

#[test]
fn the_same_linked_penalty_runs_in_the_loose_game_and_a_relocated_pack_without_editor_files() {
    use crate::{
        editor_services::{
            behavior::Blueprint,
            behaviors::{self, Edit, Value},
            documents,
        },
        project::ProjectManager,
        ui::EditorUI,
    };
    let temp = tempfile::tempdir().unwrap();
    let dir = crate::test_support::example("StarfallFerry");
    let mut manager = ProjectManager::new();
    manager.open_project(dir.path().to_owned()).unwrap();
    let mut ui = EditorUI::new();
    ui.load_scenes_from_project(manager.load_scenes().unwrap());
    let p = manager.current_project.as_ref().unwrap();
    ui.project.session = Some(p.session);
    let room = ui.get_scene("03_TwoBells").unwrap();
    let recipe = Blueprint::capture(room, &[16], behaviors::grid(p, room).unwrap()).unwrap();
    behaviors::preview(&ui, p, Edit::Extract(Box::new(recipe)))
        .unwrap()
        .apply(&mut ui, p)
        .unwrap();
    let (&definition, d) = ui
        .project
        .behaviors
        .library()
        .definitions
        .first_key_value()
        .unwrap();
    let field = d
        .parameters()
        .into_iter()
        .find(|p| p.value == Value::Integer(1))
        .unwrap()
        .id;
    let edit = Edit::Default {
        definition,
        field,
        value: Value::Integer(7),
    };
    behaviors::preview(&ui, p, edit)
        .unwrap()
        .apply(&mut ui, p)
        .unwrap();
    let docs = documents::working(&ui, p).unwrap();
    let changes = manager.save_current_project(docs).unwrap();
    documents::acknowledge(&mut ui, &changes);
    assert!(dir.path().join(behaviors::FILE).is_file());

    let runtime = TestProjectBuilder::runtime_binary(temp.path());
    let bundle = export_hybrid_bundle(
        manager.current_project.as_ref().unwrap(),
        &runtime,
        temp.path(),
        Some("03_TwoBells"),
        0,
    )
    .unwrap();
    let moved = temp.path().join("moved");
    fs::rename(bundle, &moved).unwrap();
    let mount = temp.path().join("game");
    unpack_for_test(&moved.join("game.toki.pak"), &mount);
    assert!(!mount.join(".toki").exists());
    for path in [dir.path(), mount.as_path()] {
        play_linked_penalty(path);
    }
}

fn play_linked_penalty(path: &std::path::Path) {
    use crate::test_support::{run_scene, simulation_tick};
    let mut game = run_scene(path, "03_TwoBells", "skipper.json");
    let tick = simulation_tick(path, "03_TwoBells");
    let id = game.world().player_id().unwrap();
    for x in [2, 3, 2] {
        let player = game
            .world_mut()
            .entity_manager_mut()
            .get_entity_mut(id)
            .unwrap();
        player.position = glam::IVec2::new(16 * x + 8, 40) - player.size.as_ivec2() / 2;
        tick(&mut game);
    }
    assert_eq!(game.flag("retries"), Some(&toki_core::FlagValue::Int(7)));
}

#[test]
fn the_atmosphere_showcases_match_after_export_and_relocation() {
    use crate::project::ProjectManager;
    let temp = tempfile::tempdir().unwrap();
    let demos = temp.path().join("demos");
    let script =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/lighting_demo.py");
    let python = if cfg!(windows) { "python" } else { "python3" };
    assert!(std::process::Command::new(python)
        .arg("-B")
        .arg(script)
        .arg("--weather")
        .arg(&demos)
        .status()
        .unwrap()
        .success());
    let runtime = TestProjectBuilder::runtime_binary(temp.path());
    for (game, scene) in [("Ashfall", "Ashfall"), ("Bellwake", "01_Hushport")] {
        let root = demos.join(game);
        let mut manager = ProjectManager::new();
        manager.open_project(root.clone()).unwrap();
        let project = manager.current_project.as_ref().unwrap();
        let bundle = export_hybrid_bundle(project, &runtime, temp.path(), Some(scene), 0).unwrap();
        let moved = temp.path().join(format!("relocated {game}"));
        fs::rename(bundle, &moved).unwrap();
        let mount = temp.path().join(game);
        unpack_for_test(&moved.join("game.toki.pak"), &mount);
        let mut catalog = toki_audio::CueCatalog::load(&mount).unwrap();
        assert!(
            catalog.diagnostics().is_empty(),
            "{:?}",
            catalog.diagnostics()
        );
        assert_eq!(catalog.get("thunder").unwrap().clips.len(), 2);
        let bank = toki_audio::ClipBank::prepare(&mut catalog);
        assert!(bank.errors().is_empty(), "{:?}", bank.errors());
        let original = sample_gust(&root, scene);
        let exported = sample_gust(&mount, scene);
        assert!(exported.atmosphere.clouds.is_some());
        assert!(!exported.atmosphere.particles.is_empty());
        assert_eq!(original, exported, "{game}");
    }
}

fn sample_gust(root: &std::path::Path, scene: &str) -> toki_core::lighting::LightingFrame {
    use crate::test_support::{run_scene, simulation_tick};
    use toki_core::{game::InputSystem, InputKey};
    let mut game = run_scene(root, scene, "kip.json");
    let tick = simulation_tick(root, scene);
    let settings = toki_core::project_assets::load_runtime_settings(root)
        .unwrap()
        .unwrap()
        .lighting;
    InputSystem::handle_key_press(game.runtime_mut(), InputKey::Interact);
    tick(&mut game);
    InputSystem::handle_key_release(game.runtime_mut(), InputKey::Interact);
    for _ in 0..42 {
        tick(&mut game);
    }
    game.lighting_frame(&settings, &Default::default()).unwrap()
}
