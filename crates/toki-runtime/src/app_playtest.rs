//! Driver for opt-in fixed-step sessions. The editor owns the temporary directory.
use std::path::{Path, PathBuf};
use toki_core::{
    game::{RuleSystem, SceneSystem},
    playtest::{self, Control, Controls, Launch, Report, Session},
    random::RandomCapture,
    GameState,
};

#[derive(Debug)]
pub(super) struct Playtest {
    dir: PathBuf,
    local: bool,
    pub(super) ticks: u64,
    pub(super) update_time: std::time::Duration,
    pub(super) prepare_time: std::time::Duration,
    pub(super) queued: Vec<(Button, bool)>,
    commands: Controls,
    pub(super) session: Session,
    random: RandomCapture,
    sound_cues: Vec<String>,
    lighting: toki_core::lighting::LightingSettings,
    preferences: toki_core::lighting::LightingPreferences,
    paused: bool,
    step: bool,
    title: &'static str,
    pub(super) exit: bool,
}

impl Playtest {
    pub(super) fn open(dir: &Path) -> anyhow::Result<Self> {
        let launch: Launch = playtest::read(&dir.join("launch.json"))?;
        Ok(Self::new(dir, launch, false))
    }

    pub(super) fn new(dir: &Path, launch: Launch, local: bool) -> Self {
        let paused = launch.paused;
        let session = Session::new(launch);
        let random = RandomCapture::start(session.recording().start.seed);
        Self {
            local,
            ticks: 0,
            update_time: Default::default(),
            prepare_time: Default::default(),
            queued: vec![],
            dir: dir.into(),
            commands: Controls::new(dir),
            random,
            sound_cues: Vec::new(),
            lighting: Default::default(),
            preferences: Default::default(),
            paused,
            session,
            step: false,
            title: "",
            exit: false,
        }
    }

    pub(super) fn inspect_cues<'a>(&mut self, trace: impl Iterator<Item = &'a str>) {
        self.sound_cues.clear();
        self.sound_cues.extend(trace.map(str::to_owned));
    }

    pub(super) fn set_graphics(&mut self, options: &super::RuntimeLaunchOptions) {
        self.lighting.clone_from(&options.lighting);
        self.preferences = options.effective_lighting();
    }

    /// A replay may start in a different scene from the bundle's default.
    pub(super) fn select_scene(&self, options: &mut super::RuntimeLaunchOptions) {
        let scene = &self.session.recording().start.scene;
        if !scene.is_empty() && options.scene_name.as_ref() != Some(scene) {
            options.scene_name = Some(scene.clone());
            options.map_name = None;
        }
    }

    pub(super) fn attach(&mut self, state: &mut GameState) -> anyhow::Result<()> {
        let start = &self.session.recording().start;
        let active = SceneSystem::active_scene(state);
        let actual = active.map_or("no scene", |s| s.name.as_str());
        anyhow::ensure!(
            start.scene.is_empty() || start.scene == actual,
            "Expected starting scene '{}', loaded '{}'. Check the scene and map.",
            start.scene,
            actual
        );
        if let Some(anchor) = &start.anchor {
            anyhow::ensure!(active.is_some_and(|s|s.player_entry.is_some() && s.get_anchor(anchor).is_some()),
                "Cannot start in {actual} at '{anchor}'. Choose a valid spawn point and a player entry.");
            let scene = actual.to_owned();
            SceneSystem::load_at(state, &scene, Some(anchor))?;
        }
        for (key, value) in &start.flags {
            state.set_flag(key.clone(), value.clone());
        }
        if !start.inventory.is_empty() {
            let id = state
                .world()
                .player_id()
                .ok_or_else(|| anyhow::anyhow!("No player for the initial inventory"))?;
            let inventory = state
                .world_mut()
                .entity_manager_mut()
                .storage_mut()
                .components_mut()
                .ensure_inventory(id);
            for (item, count) in &start.inventory {
                inventory.items.insert(item.clone(), *count);
            }
        }
        RuleSystem::start_trace(state, 32);
        self.report(state, self.paused);
        Ok(())
    }

    pub(super) fn control(&mut self, control: Control, state: &GameState) {
        match control {
            Control::Pause => {
                self.paused = true;
                self.step = false;
            }
            Control::Step => {
                self.step = true;
                self.paused = true;
            }
            Control::Resume => {
                self.paused = false;
                self.step = false;
            }
            Control::Checkpoint => self.session.checkpoint(),
            Control::Stop => {
                self.paused = true;
                self.exit = true;
            }
        }
        if control != Control::Step {
            self.report(state, control != Control::Resume);
        }
    }
    pub(super) fn paused(&self) -> bool {
        self.paused || self.session.finished()
    }
    pub(super) fn advance(&mut self, state: &GameState) -> bool {
        if self.local {
            return !self.paused();
        }
        if !self.dir.is_dir() {
            self.exit = true;
            return false;
        }
        if !self.step {
            match self.commands.receive() {
                Ok(Some(c)) => self.control(c, state),
                Ok(None) => {}
                Err(e) => self.fail(state, format!("Playtest control error: {e}")),
            }
        }
        !self.exit && !self.session.finished() && (!self.paused || self.step)
    }
    pub(super) fn finish(
        &mut self,
        state: &GameState,
        dialog: Option<String>,
        reached_boundary: bool,
    ) {
        let waiting_for_input = dialog.is_some() && !self.session.replaying();
        self.session
            .finish_tick(playtest::snapshot(state, dialog), self.random.take_draws());
        if self.step && (reached_boundary || waiting_for_input) {
            self.step = false;
        }
        if self.session.finished() || (self.paused && !self.step) {
            self.report(state, true);
        } else if self.session.index().is_multiple_of(30) {
            self.report(state, false);
        }
    }
    pub(super) fn fail(&mut self, state: &GameState, reason: String) {
        self.session.stop(reason);
        self.report(state, true);
    }
    pub(super) fn report(&self, state: &GameState, details: bool) {
        if self.local {
            return;
        }
        let mut report = self.observation(state, details);
        if details && !self.session.replaying() {
            if let Err(e) =
                playtest::publish(&self.dir.join("recording.json"), self.session.recording())
            {
                report.message = format!("Could not store recording: {e}");
            }
        }
        if let Err(e) = playtest::publish(&self.dir.join("status.json"), &report) {
            tracing::warn!("Could not publish playtest: {e}");
        }
    }
    pub(super) fn observation(&self, state: &GameState, details: bool) -> Report {
        let history = if details {
            RuleSystem::trace(state).cloned().unwrap_or_default()
        } else {
            Default::default()
        };
        Report {
            sound_cues: self.sound_cues.clone(),
            daylight_source: state.daylight_source(),
            atmosphere: state.inspect_atmosphere(&self.lighting, &self.preferences),
            difference: self.session.difference().cloned(),
            scene: state
                .scene()
                .scene_manager()
                .active_scene_name()
                .unwrap_or_default()
                .into(),
            history,
            frame: self.session.index(),
            paused: self.paused(),
            replay: self.session.replaying(),
            message: self.session.message().into(),
            revision: playtest::revision(state.scene().active_rules()),
            state: if self.session.index() == 0 {
                playtest::snapshot(state, None)
            } else {
                self.session.state().clone()
            },
            checkpoints: self
                .session
                .recording()
                .frames
                .iter()
                .enumerate()
                .filter_map(|(i, f)| f.checkpoint.then_some(i + 1))
                .collect(),
        }
    }
}

use super::App;
use toki_core::playtest::{Button, Press};
use winit::keyboard::KeyCode;

const BINDINGS: &[(Button, KeyCode)] = &[
    (Button::Up, KeyCode::KeyW),
    (Button::Left, KeyCode::KeyA),
    (Button::Down, KeyCode::KeyS),
    (Button::Right, KeyCode::KeyD),
    (Button::Interact, KeyCode::KeyE),
    (Button::Confirm, KeyCode::Enter),
    (Button::Back, KeyCode::Escape),
    (Button::Focus, KeyCode::Tab),
    (Button::Save, KeyCode::F5),
    (Button::Load, KeyCode::F6),
];

use toki_core::project_runtime::Controls as ActionLayout;
fn bindings(controls: ActionLayout) -> impl Iterator<Item = (Button, KeyCode)> {
    use toki_core::game::InputAction;
    BINDINGS
        .iter()
        .copied()
        .chain(
            crate::systems::game_manager::action_keys(controls).map(|(action, key)| {
                (
                    match action {
                        InputAction::Primary => Button::Primary,
                        InputAction::Secondary => Button::Secondary,
                        InputAction::Dodge => Button::Dodge,
                    },
                    key,
                )
            }),
        )
}
pub(super) fn button_for_key(key: KeyCode, menu: bool, controls: ActionLayout) -> Option<Button> {
    match key {
        KeyCode::Space if menu => Some(Button::Confirm),
        KeyCode::ArrowUp if menu => Some(Button::Up),
        KeyCode::ArrowDown if menu => Some(Button::Down),
        KeyCode::ArrowLeft if menu => Some(Button::Left),
        KeyCode::ArrowRight if menu => Some(Button::Right),
        _ => bindings(controls)
            .find(|(_, code)| *code == key)
            .map(|p| p.0),
    }
}
pub(super) fn key_for_button(button: Button, controls: ActionLayout) -> Option<KeyCode> {
    bindings(controls).find(|(b, _)| *b == button).map(|p| p.1)
}
pub(super) fn verify_cursor(
    frame: usize,
    input: &Press,
    cursor: Option<&str>,
) -> Result<(), String> {
    if input.dialog.as_deref() == cursor {
        return Ok(());
    }
    Err(format!(
        "Frame {frame} • {:?} expected {}, found {}",
        input.key,
        input.dialog.as_deref().unwrap_or("no dialogue"),
        cursor.unwrap_or("no dialogue")
    ))
}

impl App {
    pub(super) fn record_button(&mut self, key: Button, pressed: bool) {
        if let Some(play) = &mut self.playtest {
            play.session.push_input(Press {
                key,
                pressed,
                dialog: self.dialog_system.playtest_cursor(),
            });
        }
    }

    pub(super) fn intercept_playtest_key(
        &mut self,
        key: KeyCode,
        pressed: bool,
        repeat: bool,
    ) -> bool {
        let Some(play) = self.playtest.as_mut() else {
            return false;
        };
        let control = match key {
            KeyCode::F8 if play.paused() => Some(Control::Resume),
            KeyCode::F8 => Some(Control::Pause),
            KeyCode::F9 => Some(Control::Step),
            KeyCode::F10 => Some(Control::Checkpoint),
            _ => None,
        };
        if let Some(control) = control {
            if pressed && !repeat {
                play.control(control, &self.game_system.game_state);
            }
            return true;
        }
        if play.session.replaying() || play.session.finished() {
            return key != KeyCode::F4;
        }
        if let Some(button) = button_for_key(
            key,
            self.is_menu_open() || self.is_dialog_open(),
            self.launch_options.controls,
        ) {
            self.record_button(button, pressed);
        }
        false
    }

    pub(super) fn unsupported_pointer(&mut self) {
        if let Some(play) = &mut self.playtest {
            let frame = play.session.index() + 1;
            play.fail(&self.game_system.game_state,format!("Frame {frame} • custom UI or settings pointer input cannot be replayed. Use the keyboard."));
        }
    }

    pub(super) fn prepare_playtest_frame(&mut self) -> bool {
        let Some(play) = self.playtest.as_mut() else {
            return true;
        };
        play.preferences = self.launch_options.effective_lighting();
        let advance = play.advance(&self.game_system.game_state);
        if let Some(window) = self.platform.window_for_gpu() {
            let status = if play.paused() {
                "Paused"
            } else if play.session.replaying() {
                "Replay"
            } else {
                "Recording"
            };
            if play.title != status {
                window.set_title(&format!(
                    "ToKi · {status}   F8 Pause / Resume   F9 Step   F10 Checkpoint"
                ));
                play.title = status;
            }
        }
        if !advance {
            return false;
        }
        let frame = play.session.index() + 1;
        if !play.session.replaying() {
            for (key, pressed) in std::mem::take(&mut play.queued) {
                self.record_button(key, pressed);
                self.dispatch_button(key, pressed);
            }
            return true;
        }
        for input in play.session.inputs().to_vec() {
            let cursor = self.dialog_system.playtest_cursor();
            if let Err(message) = verify_cursor(frame, &input, cursor.as_deref()) {
                if let Some(play) = &mut self.playtest {
                    play.session.cursor_mismatch(message);
                    play.report(&self.game_system.game_state, true);
                }
                return false;
            }
            self.dispatch_button(input.key, input.pressed);
        }
        true
    }

    fn dispatch_button(&mut self, button: Button, pressed: bool) {
        match button {
            Button::Highlight(index) => {
                self.dialog_system.select_entry(index);
            }
            Button::Choice(index) => {
                let result = self
                    .dialog_system
                    .activate_entry(index, &self.game_system.game_state);
                self.apply_dialog_advance_result(result);
            }
            Button::MenuEntry {
                index,
                confirm,
                dialog,
            } => {
                self.dispatch_menu_entry(index, confirm, dialog);
            }
            button => {
                if let Some(key) = key_for_button(button, self.launch_options.controls) {
                    self.dispatch_runtime_key(key, pressed);
                }
            }
        }
    }
}
