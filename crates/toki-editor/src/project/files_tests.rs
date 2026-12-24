use super::*;
use crate::project::{Project, ProjectManager};

fn change(name: &str, before: Option<&str>, after: Option<&str>) -> ProjectFileChange {
    ProjectFileChange {
        relative_path: name.into(),
        before_contents: before.map(str::to_owned),
        after_contents: after.map(str::to_owned),
    }
}

fn batch() -> Vec<ProjectFileChange> {
    vec![
        change("ui/old.json", Some("old"), Some("updated")),
        change("ui/new.json", None, Some("created")),
        change("ui/delete.json", Some("removed"), None),
        change("ui/last.json", None, Some("last")),
    ]
}

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    Project::new("pond".into(), dir.path().to_owned())
        .save_metadata()
        .unwrap();
    fs::create_dir(dir.path().join("ui")).unwrap();
    fs::write(dir.path().join("ui/old.json"), "old").unwrap();
    fs::write(dir.path().join("ui/delete.json"), "removed").unwrap();
    dir
}

fn assert_original(root: &Path) {
    for entry in batch() {
        assert_eq!(
            fs::read_to_string(root.join(&entry.relative_path)).ok(),
            entry.before_contents,
            "{:?}",
            entry.relative_path
        );
    }
}

#[test]
fn failure_at_each_replacement_restores_originals_and_allows_retry() {
    for fail in 0..batch().len() {
        let dir = fixture();
        let root = dir.path();
        let result = commit_with(root, &batch(), |index| {
            anyhow::ensure!(index != fail, "fault at {index}");
            Ok(())
        });
        assert!(result.unwrap_err().to_string().contains("fault"));
        assert_original(root);
        commit(root, &batch()).unwrap();
        for change in batch() {
            assert_eq!(
                fs::read_to_string(root.join(change.relative_path)).ok(),
                change.after_contents
            );
        }
    }
}

#[test]
fn opening_twice_recovers_an_interrupted_save_only_once() {
    let dir = fixture();
    let root = dir.path();
    let interrupted = std::panic::catch_unwind(|| {
        commit_with(root, &batch(), |index| {
            assert_ne!(index, 3, "interrupt between replacements");
            Ok(())
        })
        .unwrap();
    });
    assert!(interrupted.is_err());
    assert_eq!(
        fs::read_to_string(root.join("ui/old.json")).unwrap(),
        "updated"
    );
    let mut manager = ProjectManager::new();
    manager.open_project(root.to_owned()).unwrap();
    assert_original(root);
    manager.open_project(root.to_owned()).unwrap();
    assert_original(root);
}

#[cfg(unix)]
#[test]
fn an_inherited_descriptor_does_not_keep_an_interrupted_save_locked() {
    let dir = fixture();
    let root = dir.path();
    let changes = batch();
    let mut staged = changes
        .iter()
        .map(|change| Staged::prepare(root, change).unwrap())
        .collect::<Vec<_>>();
    let journal = start_journal(root, &changes, &staged).unwrap();
    // A concurrent fork can retain the same open file description until exec.
    let inherited = journal.file.try_clone().unwrap();
    staged.remove(0).publish().unwrap();
    let error = recover(root).unwrap_err();
    assert!(matches!(
        error.downcast_ref::<fs::TryLockError>(),
        Some(fs::TryLockError::WouldBlock)
    ));
    assert_eq!(
        fs::read_to_string(root.join("ui/old.json")).unwrap(),
        "updated"
    );
    drop(journal);

    recover(root).unwrap();
    assert_original(root);
    assert!(!root.join(JOURNAL).exists());
    drop(inherited);
}

#[test]
fn a_conflict_during_rollback_blocks_further_saves_until_recovery() {
    let dir = fixture();
    let root = dir.path();
    let old = root.join("ui/old.json");
    let failed = commit_with(root, &batch(), |index| {
        if index == 1 {
            fs::write(&old, "external")?;
            anyhow::bail!("conflict");
        }
        Ok(())
    });
    assert!(failed.is_err());
    assert_eq!(fs::read_to_string(&old).unwrap(), "external");
    let mut manager = ProjectManager::new();
    assert!(manager.open_project(root.to_owned()).is_err());
    assert!(commit(root, &[change("ui/other.json", None, Some("x"))]).is_err());
    fs::write(old, "updated").unwrap();
    manager.open_project(root.to_owned()).unwrap();
    assert_original(root);
}

#[test]
fn changed_last_file_is_detected_before_any_replacement() {
    let dir = fixture();
    let root = dir.path();
    fs::write(root.join("ui/last.json"), "changed").unwrap();
    let error = commit_with(root, &batch(), |_| panic!("unexpected write")).unwrap_err();
    assert!(error.to_string().contains("last.json"));
    assert_eq!(
        fs::read_to_string(root.join("ui/last.json")).unwrap(),
        "changed"
    );
}

#[test]
fn ambiguous_destinations_and_parent_components_are_rejected() {
    let dir = fixture();
    let root = dir.path();
    let mut changes = batch();
    changes.push(changes[0].clone());
    assert!(commit(root, &changes).is_err());
    assert!(commit(root, &[change("ui/../escape.json", None, Some("wrong"))]).is_err());
    assert!(!root.join("escape.json").exists());
    assert_original(root);
}

#[cfg(unix)]
#[test]
fn save_rejects_a_symlinked_destination_directory() {
    let dir = fixture();
    let outside = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("dialogs")).unwrap();
    assert!(commit(dir.path(), &[change("dialogs/story.json", None, Some("x"))]).is_err());
    assert!(!outside.path().join("story.json").exists());
}

#[test]
fn the_readers_size_limit_also_applies_before_publishing_a_document() {
    let dir = fixture();
    let content = "x".repeat(crate::io::DEFAULT_TEXT_FILE_SIZE_LIMIT as usize + 1);
    let mut changes = batch();
    changes.push(change("scenes/oversized.json", None, Some(&content)));
    assert!(commit(dir.path(), &changes).is_err());
    assert_original(dir.path());
    assert!(!dir.path().join("scenes/oversized.json").exists());
    fs::write(dir.path().join("ui/old.json"), &content).unwrap();
    assert!(read(dir.path(), Path::new("ui/old.json")).is_err());
}

#[test]
fn a_standalone_scene_write_cannot_bypass_an_unresolved_save() {
    let dir = fixture();
    fs::write(dir.path().join(JOURNAL), "corrupt journal").unwrap();
    let mut assets = crate::project::ProjectAssets::new(dir.path().to_owned());
    let scene = toki_core::Scene::new("pond".into());
    assert!(assets.save_scene(&scene).is_err());
    assert!(!dir.path().join("scenes/pond.json").exists());
    assert!(assets.scenes.is_empty());
}

fn stop_after_first_replacement() -> ! {
    let root = std::env::current_dir().unwrap();
    commit_with(&root, &batch(), |index| {
        if index == 1 {
            assert!(recover(&root).is_err(), "rolled back a live writer");
            std::process::exit(76);
        }
        Ok(())
    })
    .unwrap();
    panic!("no file was replaced");
}

#[test]
fn process_exit_during_publication_recovers_only_this_saves_files() {
    const CHILD: &str = "TOKI_EDITOR_CRASH_TEST";
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    if std::env::var(CHILD).as_deref() == Ok(name) {
        stop_after_first_replacement();
    }
    let dir = fixture();
    let root = dir.path();
    fs::write(root.join(".toki/.tmpNotes"), "unrelated draft").unwrap();
    let before = crate::test_support::files_in(root);
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(CHILD, name)
        .current_dir(root)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(76));
    assert_eq!(
        fs::read_to_string(root.join("ui/old.json")).unwrap(),
        "updated"
    );
    assert!(root.join(JOURNAL).exists());
    for _ in 0..2 {
        ProjectManager::new().open_project(root.to_owned()).unwrap();
        let recovered = crate::test_support::files_in(root);
        assert_eq!(
            recovered.keys().collect::<Vec<_>>(),
            before.keys().collect::<Vec<_>>()
        );
        assert_eq!(recovered, before);
    }
}

#[test]
fn recovery_preserves_replaced_staging_files_and_unrelated_paths() {
    let dir = fixture();
    let root = dir.path();
    let external = root.join(".toki/user.txt");
    fs::write(&external, "updated").unwrap();
    let interrupted = std::panic::catch_unwind(|| {
        commit_with(root, &batch(), |_| panic!("power lost")).unwrap();
    });
    assert!(interrupted.is_err());
    let path = root.join(JOURNAL);
    let mut entries: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let legacy: Vec<ProjectFileChange> = serde_json::from_value(entries.clone()).unwrap();
    assert_eq!(legacy, batch());
    let staged = entries[1]["staged"].as_str().unwrap();
    let replaced = root.join(".toki").join(staged);
    fs::write(&replaced, "unrelated text").unwrap();
    entries[0]["staged"] = "user.txt".into();
    entries[3].as_object_mut().unwrap().remove("staged");
    fs::write(path, serde_json::to_vec(&entries).unwrap()).unwrap();
    recover(root).unwrap();
    assert_original(root);
    assert_eq!(fs::read_to_string(replaced).unwrap(), "unrelated text");
    assert_eq!(fs::read_to_string(external).unwrap(), "updated");
}

#[test]
fn behaviour_document_and_scene_share_rollback_and_recovery() {
    let dir = fixture();
    let root = dir.path();
    fs::create_dir_all(root.join("scenes")).unwrap();
    fs::write(root.join("scenes/room.json"), "old scene").unwrap();
    let changes = [
        change(BEHAVIORS_FILE, None, Some("new links")),
        change("scenes/room.json", Some("old scene"), Some("new scene")),
    ];
    let failed = commit_with(root, &changes, |i| {
        anyhow::ensure!(i != 1, "failed publish");
        Ok(())
    });
    assert!(failed.is_err());
    assert!(!root.join(BEHAVIORS_FILE).exists());
    let interrupted = std::panic::catch_unwind(|| {
        let _ = commit_with(root, &changes, |i| {
            assert_ne!(i, 1, "interrupted publish");
            Ok(())
        });
    });
    assert!(interrupted.is_err());
    assert_eq!(
        fs::read_to_string(root.join(BEHAVIORS_FILE)).unwrap(),
        "new links"
    );
    recover(root).unwrap();
    recover(root).unwrap();
    assert!(!root.join(BEHAVIORS_FILE).exists());
    assert_eq!(
        fs::read_to_string(root.join("scenes/room.json")).unwrap(),
        "old scene"
    );
    commit(root, &changes).unwrap();
    for change in changes {
        assert_eq!(
            read(root, &change.relative_path).unwrap(),
            change.after_contents
        );
    }
    assert!(commit(root, &[change(".toki/other.json", None, Some("{}"))]).is_err());
}
