//! Playtest protocol shared between the editor and its runtime child.
//! Artifacts belong to a session directory, never to the project or a player slot.
pub use crate::game::trace::revision;
use crate::{
    game::trace::{entity_key, Tick},
    FlagValue, GameState,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    collections::{BTreeMap, VecDeque},
    fs, io,
    path::{Path, PathBuf},
};

pub type Snapshot = BTreeMap<String, String>;
pub fn snapshot(state: &GameState, dialog: Option<String>) -> Snapshot {
    let mut values = Snapshot::new();
    values.insert(
        "scene".into(),
        state
            .scene()
            .scene_manager()
            .active_scene_name()
            .unwrap_or_default()
            .into(),
    );
    if let Some(dialog) = dialog {
        values.insert("dialog".into(), dialog);
    }
    if let Some(frame) = state.presentation_frame() {
        values.insert(
            "presentation".into(),
            format!(
                "tick {} at {} • skip {}/{}",
                state.visual_tick(),
                frame.camera_origin,
                frame.held_ticks,
                frame.skip_hold_ticks
            ),
        );
    }
    if let Some(hop) = state.saved_dodge() {
        values.insert("player.dodge".into(), hop.trace_description());
    }
    for (name, value) in state.game_flags().iter() {
        values.insert(format!("flags.{name}"), format!("{value:?}"));
    }
    for item in state.player_inventory_entries() {
        values.insert(format!("bag.{}", item.item_id), item.count.to_string());
    }
    let entities = state.world().entity_manager();
    for id in entities.entity_ids_iter() {
        if let Some(e) = entities.get_entity(id) {
            let label = entity_key(e, state.world().player_id());
            let hp = entities
                .combat(id)
                .and_then(|c| c.current_stat("health"))
                .map_or(String::new(), |v| format!(" • {v} HP"));
            values.insert(
                label,
                format!(
                    "{} {}{hp}",
                    if e.active { "active" } else { "inactive" },
                    e.position
                ),
            );
        }
    }
    values
}

/// Keep editor recordings out of both the project fingerprint and the export.
pub fn is_route(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("tokiroute"))
}

/// Fingerprint authored content, independently of its location and editor save time.
pub fn project_revision(root: &Path) -> io::Result<String> {
    fn add(path: &Path, hash: &mut blake3::Hasher) -> io::Result<()> {
        let metadata = match fs::symlink_metadata(path) {
            Ok(meta) => meta,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        if metadata.is_symlink() || is_route(path) {
            return Ok(());
        }
        if let Some(name) = path.file_name() {
            hash.update(name.to_string_lossy().as_bytes()).update(&[0]);
        }
        if metadata.is_dir() {
            let mut paths = fs::read_dir(path)?
                .map(|e| e.map(|e| e.path()))
                .collect::<io::Result<Vec<_>>>()?;
            paths.sort();
            for entry in paths {
                add(&entry, hash)?;
            }
            hash.update(&[0]);
        } else if metadata.is_file() {
            if path.ends_with("project.toml") {
                let text = fs::read_to_string(path)?;
                let mut metadata = toml::from_str::<toml::Table>(&text).map_err(|error| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("{}: {error}", path.display()),
                    )
                })?;
                metadata.remove("editor");
                if let Some(project) = metadata
                    .get_mut("project")
                    .and_then(toml::Value::as_table_mut)
                {
                    project.remove("modified");
                }
                hash.update(&serde_json::to_vec(&metadata)?);
            } else {
                hash.update(&metadata.len().to_le_bytes())
                    .update_reader(fs::File::open(path)?)?;
            }
        }
        Ok(())
    }
    let mut hash = blake3::Hasher::new();
    for folder in PROJECT_CONTENT {
        add(&root.join(folder), &mut hash)?;
    }
    Ok(hash.finalize().to_hex().to_string())
}

/// Directories and files included in a route revision.
pub const PROJECT_CONTENT: [&str; 7] = [
    "project.toml",
    "scenes",
    "entities",
    "dialogs",
    "ui",
    "assets",
    "palettes",
];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Start {
    pub scene: String,
    pub anchor: Option<String>,
    pub revision: String,
    pub flags: BTreeMap<String, FlagValue>,
    pub inventory: BTreeMap<String, u32>,
    pub seed: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Launch {
    pub start: Start,
    pub paused: bool,
    pub recording: Option<Recording>,
}
impl Launch {
    pub fn replay(recording: Recording) -> Self {
        Self {
            start: recording.start.clone(),
            paused: false,
            recording: Some(recording),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    Interact,
    Primary,
    Secondary,
    Dodge,
    Confirm,
    Back,
    Focus,
    Save,
    Load,
    Choice(usize),
    Highlight(usize),
    MenuEntry {
        index: usize,
        confirm: bool,
        dialog: bool,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Press {
    pub key: Button,
    pub pressed: bool,
    pub dialog: Option<String>,
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Serialize, Deserialize)]
pub struct Recording {
    pub start: Start,
    pub frames: Vec<Frame>,
}
#[derive(Debug, Default, PartialEq, Eq, Clone, Serialize, Deserialize)]
pub struct Frame {
    pub inputs: Vec<Press>,
    pub checkpoint: bool,
    changes: BTreeMap<String, Option<String>>,
    draws: Vec<i64>,
}

pub const MAX_FRAMES: usize = 18_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Running,
    Matched,
    StateMismatch,
    RandomMismatch,
    CursorMismatch,
    Interrupted,
    Limit,
}

#[derive(Debug)]
pub struct Session {
    outcome: Outcome,
    route: Recording,
    replay: bool,
    index: usize,
    current: Snapshot,
    pending: Frame,
    message: String,
    difference: Option<Difference>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Difference {
    pub key: String,
    pub expected: String,
    pub actual: String,
}

impl Difference {
    fn new(key: &str, expected: Option<&String>, actual: Option<&String>) -> Self {
        let absent = if key.starts_with("bag.") {
            "0"
        } else {
            "absent"
        };
        Self {
            key: key.into(),
            expected: expected.map_or(absent, String::as_str).into(),
            actual: actual.map_or(absent, String::as_str).into(),
        }
    }
}
impl Session {
    pub fn new(launch: Launch) -> Self {
        let replay = launch.recording.is_some();
        let route = launch.recording.unwrap_or_else(|| Recording {
            start: launch.start,
            frames: vec![],
        });
        Self {
            route,
            replay,
            outcome: Outcome::Running,
            index: 0,
            current: Snapshot::new(),
            pending: Frame::default(),
            message: String::new(),
            difference: None,
        }
    }
    pub fn recording(&self) -> &Recording {
        &self.route
    }
    pub fn replaying(&self) -> bool {
        self.replay
    }
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn state(&self) -> &Snapshot {
        &self.current
    }
    pub fn message(&self) -> &str {
        &self.message
    }
    pub fn difference(&self) -> Option<&Difference> {
        self.difference.as_ref()
    }
    pub fn finished(&self) -> bool {
        self.outcome != Outcome::Running
    }
    pub fn outcome(&self) -> Outcome {
        self.outcome
    }
    /// Resume recording only after every input and observed outcome matched.
    pub fn extend_verified(&mut self, revision: String) -> bool {
        if self.outcome != Outcome::Matched || self.index >= MAX_FRAMES {
            return false;
        }
        self.replay = false;
        self.route.start.revision = revision;
        self.message.clear();
        self.outcome = Outcome::Running;
        true
    }
    pub fn cursor_mismatch(&mut self, message: String) {
        self.message = message;
        self.outcome = Outcome::CursorMismatch;
    }
    pub fn stop(&mut self, reason: impl Into<String>) {
        self.outcome = Outcome::Interrupted;
        self.message = reason.into();
    }
    pub fn push_input(&mut self, input: Press) {
        if !self.finished() && !self.replay {
            self.pending.inputs.push(input);
        }
    }
    pub fn inputs(&self) -> &[Press] {
        self.route.frames.get(self.index).map_or(&[], |f| &f.inputs)
    }
    pub fn checkpoint(&mut self) {
        if self.replay {
            return;
        }
        if let Some(frame) = self.route.frames.last_mut() {
            frame.checkpoint = true
        } else {
            self.pending.checkpoint = true;
        }
    }
    pub fn finish_tick(&mut self, next: Snapshot, draws: Vec<i64>) {
        if self.finished() {
            return;
        }
        let mut frame = std::mem::take(&mut self.pending);
        frame.draws = draws;
        for (k, v) in &next {
            if self.current.get(k) != Some(v) {
                frame.changes.insert(k.clone(), Some(v.clone()));
            }
        }
        for k in self.current.keys().filter(|k| !next.contains_key(*k)) {
            frame.changes.insert(k.clone(), None);
        }
        let number = self.index + 1;
        if self.replay {
            let Some(expected) = self.route.frames.get(self.index) else {
                self.stop("Empty route");
                return;
            };
            if expected.changes != frame.changes {
                let key = expected
                    .changes
                    .keys()
                    .chain(frame.changes.keys())
                    .find(|k| expected.changes.get(*k) != frame.changes.get(*k))
                    .unwrap();
                let wanted = expected
                    .changes
                    .get(key)
                    .map(|v| v.as_ref())
                    .unwrap_or_else(|| self.current.get(key));
                let delta = Difference::new(key, wanted, next.get(key));
                self.message = format!(
                    "Frame {number} • {key} • expected {}, found {}",
                    delta.expected, delta.actual
                );
                self.outcome = Outcome::StateMismatch;
                self.difference = Some(delta);
            } else if frame.draws != expected.draws {
                self.outcome = Outcome::RandomMismatch;
                self.message = format!("Frame {number} • random draws differ");
            } else if number == self.route.frames.len() {
                self.outcome = Outcome::Matched;
                self.message = format!("Replay matched all {number} frames");
            }
        } else {
            self.route.frames.push(frame);
            if number >= MAX_FRAMES {
                self.stop("Recording reached five minutes");
                self.outcome = Outcome::Limit;
            }
        }
        self.current = next;
        self.index = number;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Control {
    Pause,
    Resume,
    Step,
    Checkpoint,
    Stop,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Report {
    /// Diagnostics belong to the inspector only. Physical voice lifetimes can vary by device.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sound_cues: Vec<String>,
    #[serde(default)]
    pub daylight_source: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub atmosphere: Vec<crate::atmosphere::ChannelStatus>,
    #[serde(default)]
    pub difference: Option<Difference>,
    pub frame: usize,
    pub paused: bool,
    pub replay: bool,
    pub message: String,
    pub scene: String,
    pub revision: String,
    pub state: Snapshot,
    pub history: VecDeque<Tick>,
    pub checkpoints: Vec<usize>,
}
/// Each producer publishes complete files. Sequence numbers keep fast Step presses distinct.
#[derive(Debug)]
pub struct Controls {
    dir: PathBuf,
    next: u64,
}
impl Controls {
    pub fn new(dir: &Path) -> Self {
        Self {
            dir: dir.into(),
            next: 0,
        }
    }
    fn path(&self) -> PathBuf {
        self.dir.join(format!("command-{}.json", self.next))
    }
    pub fn send(&mut self, cmd: Control) -> io::Result<()> {
        publish(&self.path(), &cmd)?;
        self.next += 1;
        Ok(())
    }
    pub fn receive(&mut self) -> io::Result<Option<Control>> {
        let path = self.path();
        if !path.try_exists()? {
            return Ok(None);
        }
        let cmd = read(&path)?;
        fs::remove_file(path)?;
        self.next += 1;
        Ok(Some(cmd))
    }
}
pub fn publish(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut pending = tempfile::NamedTempFile::new_in(parent)?;
    {
        use io::Write;
        let mut writer = io::BufWriter::new(&mut pending);
        serde_json::to_writer(&mut writer, value)?;
        writer.flush()?;
    }
    pending.persist(path).map_err(|error| error.error)?;
    Ok(())
}
pub fn read<T: DeserializeOwned>(path: &Path) -> io::Result<T> {
    if fs::metadata(path)?.len() > 64 * 1024 * 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Playtest file is too large",
        ));
    }
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
