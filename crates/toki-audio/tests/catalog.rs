use std::fs;
use toki_audio::CueCatalog;
use toki_core::audio::CueKind;
#[test]
fn partial_libraries_diagnose_broken_references_and_keep_usable_variations() {
    let dir = tempfile::tempdir().unwrap();
    let clips = dir.path().join("assets/audio/sfx");
    let cues = dir.path().join("assets/audio/cues");
    fs::create_dir_all(&clips).unwrap();
    fs::create_dir_all(&cues).unwrap();
    for file in ["note.ogg", "hit.wav", "hit.ogg"] {
        fs::write(clips.join(file), []).unwrap();
    }
    let recipe = r#"{"id":"swish","kind":"one_shot","version":1,"clips":["note","hit","missing"]}"#;
    fs::write(cues.join("one.json"), recipe).unwrap();
    let lib = CueCatalog::load(dir.path()).unwrap();
    assert_eq!(lib.get("swish").unwrap().clips.len(), 1);
    assert!(lib.check("swish", CueKind::Loop).is_err());
    assert!(lib
        .diagnostics()
        .iter()
        .any(|d| d.contains("ambiguous") && d.contains("hit")));
    assert!(lib.diagnostics().iter().any(|d| d.contains("missing")));
    fs::write(cues.join("two.json"), recipe).unwrap();
    let lib = CueCatalog::load(dir.path()).unwrap();
    assert!(lib.get("swish").is_none());
    assert!(lib.diagnostics().iter().any(|d| d.contains("duplicate")));
}

#[test]
fn clip_bank_reports_decode_failure_separately_from_missing_clip() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().join("assets/audio");
    fs::create_dir_all(base.join("sfx")).unwrap();
    fs::create_dir_all(base.join("cues")).unwrap();
    fs::write(base.join("sfx/bad.ogg"), b"this file is not audio").unwrap();
    fs::write(
        base.join("cues/attack.json"),
        r#"{"id":"attack","kind":"one_shot","version":1,"clips":["bad","absent"]}"#,
    )
    .unwrap();
    let mut lib = CueCatalog::load(dir.path()).unwrap();
    let clips = toki_audio::ClipBank::prepare(&mut lib);
    assert!(lib
        .diagnostics()
        .iter()
        .any(|d| d.contains("missing clip absent")));
    assert!(clips
        .errors()
        .iter()
        .any(|d| d.contains("decode") && d.contains("bad")));
}

#[test]
fn decoding_keeps_a_working_alternative_and_removes_unplayable_cues() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().join("assets/audio");
    fs::create_dir_all(base.join("sfx")).unwrap();
    fs::create_dir_all(base.join("cues")).unwrap();
    fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../scripts/demo_audio/sfx/bw_swing_a.ogg"
        ),
        base.join("sfx/good.ogg"),
    )
    .unwrap();
    fs::write(base.join("sfx/bad.ogg"), b"invalid bitstream").unwrap();
    fs::write(
        base.join("cues/attack.json"),
        r#"{"id":"attack","kind":"one_shot","version":1,"clips":["bad","good"]}"#,
    )
    .unwrap();
    fs::write(
        base.join("cues/rain.json"),
        r#"{"id":"rain","kind":"loop","version":1,"clips":["bad"]}"#,
    )
    .unwrap();
    let mut lib = CueCatalog::load(dir.path()).unwrap();
    let bank = toki_audio::ClipBank::prepare(&mut lib);
    assert_eq!(lib.get("attack").unwrap().clips.len(), 1);
    assert_eq!(lib.get("attack").unwrap().clips[0].as_str(), "good");
    assert!(lib.get("rain").is_none());
    assert_eq!(bank.errors().len(), 1);
}
