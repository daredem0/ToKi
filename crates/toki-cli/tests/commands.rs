use serde_json::Value;
use std::{path::Path, process::Command};

fn run(root: &Path, args: &[&str], code: i32) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_toki"))
        .current_dir(root)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .args(args)
        .arg("--json")
        .output()
        .unwrap();
    let result: Value =
        serde_json::from_slice(&output.stdout).unwrap_or_else(|_| panic!("{output:?}"));
    assert_eq!(output.status.code(), Some(code), "{result}");
    static SCHEMA: std::sync::OnceLock<jsonschema::JSONSchema> = std::sync::OnceLock::new();
    let schema = SCHEMA.get_or_init(|| {
        jsonschema::JSONSchema::compile(&serde_json::from_str(toki_schemas::CLI_RESULT).unwrap())
            .unwrap()
    });
    assert!(schema.is_valid(&result), "{result}");
    result
}
fn workspace() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
}
#[test]
fn inspect_resolves_real_ids_without_simulating() {
    let args = [
        "inspect",
        "--project",
        "StarfallFerry",
        "--scene",
        "03_TwoBells",
        "--rule",
        "raise_sail",
    ];
    let report = run(workspace(), &args, 0);
    let rule = &report["result"]["rule"];
    assert_eq!(rule["id"], "raise_sail");
    assert_eq!(
        rule["conditions"][1]["EntityActive"]["target"]["Entity"],
        12
    );
    assert!(report["revision"].is_string());
    let mut bad = args;
    bad[6] = "unknown";
    assert_eq!(
        run(workspace(), &bad, 2)["diagnostics"][0]["code"],
        "unknown_rule"
    );
}
#[test]
fn validate_collects_findings() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::write(p.join("project.toml"), "[project]\nname='test'").unwrap();
    std::fs::create_dir(p.join("entities")).unwrap();
    for name in ["a", "b"] {
        std::fs::write(p.join(format!("entities/{name}.json")), "{").unwrap();
    }
    assert_eq!(
        run(p, &["validate"], 1)["diagnostics"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}
#[test]
fn play_replay_and_explain_two_bells() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let project = workspace().join("example_project/StarfallFerry");
    let root = project.to_str().unwrap();
    std::fs::write(p.join("steps.json"),r#"{"version":1,"steps":[{"wait":1},{"hold":"up","frames":96},{"hold":"left","frames":64},{"wait":1},{"checkpoint":true}]}"#).unwrap();
    let played = run(
        p,
        &[
            "play",
            "--project",
            root,
            "--scene",
            "03_TwoBells",
            "--inputs",
            "steps.json",
            "--record",
            "crossing.tokiroute",
        ],
        0,
    );
    assert_eq!(played["result"]["frame"], 162);
    let route = p.join("crossing.tokiroute");
    let original = std::fs::read(&route).unwrap();
    let observed = run(
        p,
        &[
            "inspect",
            "--project",
            root,
            "--route",
            "crossing.tokiroute",
            "--rule",
            "raise_sail",
            "--checkpoint",
            "1",
            "--trace-output",
            "gate.jsonl",
        ],
        0,
    );
    let tick = observed["result"]["history"]
        .as_array()
        .unwrap()
        .last()
        .unwrap();
    let lines = std::fs::read_to_string(p.join("gate.jsonl")).unwrap();
    assert_eq!(lines.lines().count(), 162);
    let last: Value = serde_json::from_str(lines.lines().last().unwrap()).unwrap();
    assert_eq!(last["frame"], 162);
    assert_eq!(&last["trace"], tick);
    let checks = &tick["rules"][0]["conditions"];
    assert_eq!(checks[0]["outcome"], "passed");
    assert_eq!(checks[1]["outcome"], "failed");
    assert_eq!(checks[2]["outcome"], "skipped");
    assert_eq!(tick["activity"]["14"], true);
    run(
        p,
        &[
            "replay",
            "crossing.tokiroute",
            "--project",
            root,
            "--headless",
        ],
        0,
    );
    assert_eq!(original, std::fs::read(&route).unwrap());
    let mut data: Value = serde_json::from_slice(&original).unwrap();
    data["frames"][3]["draws"] = serde_json::json!([99999]);
    std::fs::write(&route, data.to_string()).unwrap();
    let failed = run(p, &["replay", "crossing.tokiroute", "--project", root], 3);
    assert_eq!(failed["result"]["frame"], 4);
    assert_eq!(failed["result"]["outcome"], "random_mismatch");
}
#[test]
fn offscreen_capture_preserves_state_and_daylight_changes_pixels() {
    if std::env::var_os("TOKI_REQUIRE_GPU").is_none() {
        return;
    }
    let t = tempfile::tempdir().unwrap();
    let p = t.path();
    let root = workspace().join("example_project/Bellwake");
    let capture = |time: &str, out: &str| {
        run(
            p,
            &[
                "render",
                "--project",
                root.to_str().unwrap(),
                "--scene",
                "01_Hushport",
                "--tick",
                "1",
                "--daylight",
                time,
                "--output",
                out,
            ],
            0,
        )
    };
    let a = capture("lunchtime", "day.png");
    let b = capture("night", "night.png");
    assert_eq!(a["result"]["state"], b["result"]["state"]);
    let day = std::fs::read(p.join("day.png")).unwrap();
    assert_eq!(&day[..8], b"\x89PNG\r\n\x1a\n");
    assert_ne!(day, std::fs::read(p.join("night.png")).unwrap());
}
#[test]
fn benchmark_measures_requested_updates() {
    let v = run(
        workspace(),
        &[
            "benchmark",
            "--project",
            "OneFareShort",
            "--scene",
            "03_Nave",
            "--ticks",
            "12",
            "--warmup",
            "2",
        ],
        0,
    );
    assert_eq!(v["result"]["timing"]["samples"], 12);
    assert_eq!(v["result"]["tick"], 12);
}
#[test]
fn live_tools_are_opt_in_and_read_only() {
    use std::{io::Write, process::Stdio};
    let dir = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_toki"))
        .arg("mcp")
        .arg("--editor")
        .arg(dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = child.stdin.take().unwrap();
    for (i, method) in ["initialize", "tools/list", "tools/call"]
        .iter()
        .enumerate()
    {
        let request = serde_json::json!({"jsonrpc":"2.0","id":i,"method":method,"params":{"name":"write","arguments":{}}});
        writeln!(pipe, "{request}").unwrap();
    }
    drop(pipe);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let replies = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(replies[1]["result"]["tools"].as_array().unwrap().len(), 3);
    assert_eq!(replies[2]["error"]["code"], -32602);
}

#[test]
fn live_queries_read_unsaved_state_and_reject_stale_revisions() {
    use std::{sync::mpsc, thread, time::Duration};
    use toki_tools::live::{self, Bridge, Query, Snapshot};
    let dir = tempfile::tempdir().unwrap();
    let channel = dir.path().join("live");
    let query = |revision| Query {
        tool: "editor_inspect".into(),
        entity: Some(12),
        rule: None,
        revision,
    };
    assert!(live::request(dir.path(), query(None)).is_err());
    assert!(!dir.path().join("request.json").exists());
    let (tx, rx) = mpsc::channel();
    let bridge = Bridge::start(channel.clone(), move || tx.send(()).unwrap()).unwrap();
    let mut scene = toki_tools::inspect::scene(
        &workspace().join("example_project/StarfallFerry"),
        "03_TwoBells",
    )
    .unwrap();
    let observe = |scene, revision| {
        let path = channel.clone();
        let worker = thread::spawn(move || live::request(&path, query(revision)));
        rx.recv_timeout(Duration::from_secs(3)).unwrap();
        bridge.respond(|| Snapshot {
            scene: Some(scene),
            selection: vec![12],
            report: None,
        });
        worker.join().unwrap()
    };
    scene.name = "unsaved".into();
    let response = observe(scene.clone(), None).unwrap();
    assert_eq!(response["result"]["scene"], "unsaved");
    scene.name = "another edit".into();
    assert!(observe(
        scene,
        Some(response["working_revision"].as_str().unwrap().into())
    )
    .unwrap_err()
    .to_string()
    .contains("Stale"));
}
#[test]
fn extended_input_preserves_prefix_and_never_clobbers_artifacts() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let project = workspace().join("example_project/StarfallFerry");
    let root = project.to_str().unwrap();
    std::fs::write(p.join("next.json"), r#"{"version":1,"steps":[{"wait":2}]}"#).unwrap();
    let first = [
        "play",
        "--project",
        root,
        "--scene",
        "03_TwoBells",
        "--inputs",
        "next.json",
        "--record",
        "first.tokiroute",
    ];
    run(p, &first, 0);
    let original = std::fs::read(p.join("first.tokiroute")).unwrap();
    run(p, &first, 5);
    let more = run(
        p,
        &[
            "play",
            "--project",
            root,
            "--continue-from",
            "first.tokiroute",
            "--inputs",
            "next.json",
            "--record",
            "combined.tokiroute",
        ],
        0,
    );
    assert_eq!(more["result"]["frame"], 4);
    assert_eq!(std::fs::read(p.join("first.tokiroute")).unwrap(), original);
    run(
        p,
        &[
            "replay",
            "combined.tokiroute",
            "--project",
            root,
            "--require-revision",
        ],
        0,
    );
}

#[test]
fn changed_rules_diverge_then_restore_without_changing_the_reference() {
    fn copy(src: &Path, dst: &Path) {
        std::fs::create_dir(dst).unwrap();
        for entry in std::fs::read_dir(src).unwrap() {
            let entry = entry.unwrap();
            let dest = dst.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy(&entry.path(), &dest);
            } else {
                std::fs::copy(entry.path(), dest).unwrap();
            }
        }
    }
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    copy(
        &workspace().join("example_project/StarfallFerry"),
        &dir.join("project"),
    );
    let script = workspace().join("docs/cli/first-star.json");
    let schema =
        jsonschema::JSONSchema::compile(&serde_json::from_str(toki_schemas::CLI_INPUTS).unwrap())
            .unwrap();
    assert!(schema.is_valid(&serde_json::from_slice(&std::fs::read(&script).unwrap()).unwrap()));
    run(
        dir,
        &[
            "play",
            "--project",
            "project",
            "--inputs",
            script.to_str().unwrap(),
            "--scene",
            "03_TwoBells",
            "--record",
            "test.tokiroute",
        ],
        0,
    );
    let route = dir.join("test.tokiroute");
    let before = std::fs::read(&route).unwrap();
    let scene = dir.join("project/scenes/03_TwoBells.json");
    let old = std::fs::read(&scene).unwrap();
    let mut edited: Value = serde_json::from_slice(&old).unwrap();
    let star = edited["rules"]["rules"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["id"] == "star_1")
        .unwrap();
    star["actions"][0]["SetEntityActive"]["active"] = true.into();
    std::fs::write(&scene, edited.to_string()).unwrap();
    let replay = ["replay", "test.tokiroute", "--project", "project"];
    run(
        dir,
        &[
            "replay",
            "test.tokiroute",
            "--project",
            "project",
            "--require-revision",
        ],
        4,
    );
    let diff = run(dir, &replay, 3);
    assert_eq!(diff["result"]["outcome"], "state_mismatch");
    assert!(diff["result"]["writer"].is_null());
    assert_eq!(diff["result"]["difference"]["key"], "star #10");
    let star = edited["rules"]["rules"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["id"] == "star_1")
        .unwrap();
    let actions = star["actions"].as_array_mut().unwrap();
    actions.insert(
        0,
        serde_json::json!({"SetEntityActive":{"target":{"Entity":10},"active":false}}),
    );
    std::fs::write(&scene, edited.to_string()).unwrap();
    let overwritten = run(dir, &replay, 3);
    assert_eq!(overwritten["result"]["writer"]["rule"], "star_1");
    assert_eq!(overwritten["result"]["writer"]["action"], 1);
    assert!(diff["result"]["frame"].as_u64().unwrap() < 162);
    std::fs::write(&scene, old).unwrap();
    run(dir, &replay, 0);
    assert_eq!(before, std::fs::read(route).unwrap());
}

#[test]
fn validator_includes_malformed_sprite_documents() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    std::fs::write(p.join("project.toml"), "[project]\nname='test'").unwrap();
    std::fs::create_dir_all(p.join("assets/sprites")).unwrap();
    std::fs::write(p.join("assets/sprites/test.json"), "{").unwrap();
    let r = run(p, &["validate"], 1);
    assert_eq!(r["diagnostics"][0]["code"], "json");
}

#[test]
fn gated_frames_do_not_count_as_world_ticks() {
    let v = run(
        workspace(),
        &[
            "benchmark",
            "--project",
            "OneFareShort",
            "--scene",
            "00_Menu",
            "--ticks",
            "2",
        ],
        4,
    );
    assert_eq!(v["result"]["tick"], 0);
    assert_eq!(v["result"]["menu"]["entries"][0]["text"], "New Game");
    assert_eq!(v["diagnostics"][0]["code"], "blocked");
}
#[test]
fn validation_checks_tilesets_and_palettes() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path();
    std::fs::write(p.join("project.toml"), "[project]\nname='test'").unwrap();
    for name in ["assets/tilesets", "palettes"] {
        let dir = p.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("bad.json"), "{").unwrap();
    }
    let r = run(p, &["validate"], 1);
    assert_eq!(r["diagnostics"].as_array().unwrap().len(), 2);
}
#[test]
fn invalid_arguments_preserve_json_contract() {
    let r = run(
        workspace(),
        &["inspect", "--entity", "4", "--rule", "bogus"],
        2,
    );
    assert_eq!(r["diagnostics"][0]["code"], "arguments");
}

#[test]
fn save_load_and_ticks_replay_inside_a_disposable_profile() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    let root = workspace().join("example_project/StarfallFerry");
    let project = root.to_str().unwrap();
    std::fs::write(
        p.join("save.json"),
        r#"{"version":1,"steps":[
        {"wait":1},{"events":[{"key":"Save","pressed":true},{"key":"Save","pressed":false}]},
        {"hold":"up","frames":16},{"wait":1},{"checkpoint":true},
        {"events":[{"key":"Load","pressed":true},{"key":"Load","pressed":false}]},{"wait":1}
    ]}"#,
    )
    .unwrap();
    let saved = run(
        p,
        &[
            "play",
            "--project",
            project,
            "--scene",
            "03_TwoBells",
            "--record",
            "save.tokiroute",
            "--inputs",
            "save.json",
        ],
        0,
    );
    let at = |n: &str| {
        run(
            p,
            &[
                "inspect",
                "--project",
                project,
                "--route",
                "save.tokiroute",
                "--frame",
                n,
            ],
            0,
        )
    };
    let start = at("2");
    let moved = at("19");
    assert_ne!(
        start["result"]["state"]["player"],
        moved["result"]["state"]["player"]
    );
    assert_eq!(
        start["result"]["state"]["player"],
        saved["result"]["state"]["player"]
    );
    let replay = run(p, &["replay", "save.tokiroute", "--project", project], 0);
    assert_eq!(saved["recording_digest"], replay["route_digest"]);
}
