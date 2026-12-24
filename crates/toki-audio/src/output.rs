//! The only shared playback code that depends on Kira.
use crate::{AudioOutput, CueCatalog, Voice, VoiceCommand, VoiceEvent, VoiceId};
use kira::{
    sound::{
        static_sound::{StaticSoundData, StaticSoundHandle},
        streaming::{StreamingSoundData, StreamingSoundHandle},
        FromFileError, PlaybackState,
    },
    AudioManager, AudioManagerSettings, Decibels, Tween,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Duration,
};
use toki_core::audio::{ClipId, CueKind};

enum Sample {
    Static(Box<StaticSoundData>),
    Stream(PathBuf),
}

#[derive(Default)]
pub struct ClipBank {
    samples: BTreeMap<ClipId, Sample>,
    errors: Vec<String>,
}

impl ClipBank {
    /// Prepare a playback catalog once. Never send a known failed clip to the
    /// variation picker, and only inspect each recording once across all recipes.
    pub fn prepare(lib: &mut CueCatalog) -> Self {
        let mut bank = Self::default();
        let mut clips = BTreeMap::new();
        for cue in lib.iter() {
            for id in &cue.clips {
                let kind = clips.entry(id).or_insert(cue.kind);
                if cue.kind == CueKind::OneShot {
                    *kind = CueKind::OneShot;
                }
            }
        }
        for (id, kind) in clips {
            let Some(path) = lib.path(id) else {
                bank.errors.push(format!("missing clip {id}"));
                continue;
            };
            match Self::decode(path, kind) {
                Ok(sample) => {
                    bank.samples.insert(id.clone(), sample);
                }
                Err(e) => bank.errors.push(format!("could not decode {id}: {e}")),
            }
        }
        lib.retain_clips(|id| bank.samples.contains_key(id));
        bank
    }

    fn decode(path: &Path, kind: CueKind) -> Result<Sample, FromFileError> {
        if kind == CueKind::Loop
            && StreamingSoundData::from_file(path)?.duration() > Duration::from_secs(20)
        {
            return Ok(Sample::Stream(path.to_owned()));
        }
        StaticSoundData::from_file(path)
            .map(Box::new)
            .map(Sample::Static)
    }

    pub fn errors(&self) -> &[String] {
        &self.errors
    }
}

enum Handle {
    Static(StaticSoundHandle),
    Stream(StreamingSoundHandle<FromFileError>),
}

fn tween(ms: u16) -> Tween {
    Tween {
        duration: Duration::from_millis(u64::from(ms)),
        ..Default::default()
    }
}

fn volume(gain: f32) -> Decibels {
    if gain <= 0. {
        return Decibels::SILENCE;
    }
    Decibels((20. * gain.log10()).max(Decibels::SILENCE.0))
}

impl Handle {
    fn ended(&self) -> bool {
        (match self {
            Self::Static(h) => h.state(),
            Self::Stream(h) => h.state(),
        }) == PlaybackState::Stopped
    }
    fn adjust(&mut self, gain: f32, pan: f32, ms: u16) {
        match self {
            Self::Static(h) => {
                h.set_volume(volume(gain), tween(ms));
                h.set_panning(pan, tween(ms));
            }
            Self::Stream(h) => {
                h.set_volume(volume(gain), tween(ms));
                h.set_panning(pan, tween(ms));
            }
        }
    }
    fn pause(&mut self, paused: bool) {
        match self {
            Self::Static(h) if paused => h.pause(tween(20)),
            Self::Stream(h) if paused => h.pause(tween(20)),
            Self::Static(h) => h.resume(tween(20)),
            Self::Stream(h) => h.resume(tween(20)),
        }
    }
    fn stop(&mut self, ms: u16) {
        match self {
            Self::Static(h) => h.stop(tween(ms)),
            Self::Stream(h) => h.stop(tween(ms)),
        }
    }
}

pub struct KiraOutput<B: kira::backend::Backend = kira::backend::DefaultBackend> {
    manager: AudioManager<B>,
    bank: ClipBank,
    handles: BTreeMap<VoiceId, Handle>,
    failures: Vec<VoiceEvent>,
}

impl KiraOutput {
    pub fn open(bank: ClipBank) -> Result<Self, String> {
        let manager =
            AudioManager::<kira::backend::DefaultBackend>::new(AudioManagerSettings::default())
                .map_err(|e| e.to_string())?;
        Ok(Self::from_manager(manager, bank))
    }
}

impl<B: kira::backend::Backend> KiraOutput<B> {
    /// Use a supplied Kira device, including a capture backend for headless tests.
    pub fn from_manager(manager: AudioManager<B>, bank: ClipBank) -> Self {
        Self {
            manager,
            bank,
            handles: BTreeMap::new(),
            failures: Vec::new(),
        }
    }
    /// The runtime's legacy sample channels and scene music use this same device.
    pub fn manager(&mut self) -> &mut AudioManager<B> {
        &mut self.manager
    }

    pub fn replace_bank(&mut self, bank: ClipBank) {
        self.bank = bank;
    }

    fn play(&mut self, v: &Voice) -> Result<Handle, String> {
        let fade = (v.fade_ms > 0).then(|| tween(v.fade_ms));
        match self.bank.samples.get(&v.clip) {
            Some(Sample::Static(data)) => {
                let mut sound = data
                    .volume(volume(v.gain))
                    .panning(v.pan)
                    .playback_rate(f64::from(v.rate))
                    .fade_in_tween(fade);
                if v.looping {
                    sound = sound.loop_region(..);
                }
                self.manager
                    .play(sound)
                    .map(Handle::Static)
                    .map_err(|e| e.to_string())
            }
            Some(Sample::Stream(path)) => {
                let mut sound = StreamingSoundData::from_file(path)
                    .map_err(|e| e.to_string())?
                    .volume(volume(v.gain))
                    .panning(v.pan)
                    .playback_rate(f64::from(v.rate))
                    .fade_in_tween(fade);
                if v.looping {
                    sound = sound.loop_region(..);
                }
                self.manager
                    .play(sound)
                    .map(Handle::Stream)
                    .map_err(|e| e.to_string())
            }
            None => Err(format!("unavailable clip {}", v.clip)),
        }
    }
}

impl<B: kira::backend::Backend> AudioOutput for KiraOutput<B> {
    fn submit(&mut self, commands: &[VoiceCommand]) {
        for c in commands {
            match c {
                VoiceCommand::Start(v) => match self.play(v) {
                    Ok(handle) => {
                        self.handles.insert(v.id, handle);
                    }
                    Err(e) => {
                        tracing::warn!("Failed to start {}: {}", v.clip, e);
                        self.failures.push(VoiceEvent::Failed(v.id, e));
                    }
                },
                VoiceCommand::Adjust { id, gain, pan, ms } => {
                    if let Some(h) = self.handles.get_mut(id) {
                        h.adjust(*gain, *pan, *ms);
                    }
                }
                VoiceCommand::Pause(id, paused) => {
                    if let Some(h) = self.handles.get_mut(id) {
                        h.pause(*paused);
                    }
                }
                VoiceCommand::Stop(id, ms) => {
                    if let Some(mut h) = self.handles.remove(id) {
                        h.stop(*ms);
                    }
                }
            }
        }
    }
    fn drain_events(&mut self, events: &mut Vec<VoiceEvent>) {
        events.append(&mut self.failures);
        self.handles.retain(|id, h| {
            if !h.ended() {
                return true;
            }
            events.push(VoiceEvent::Ended(*id));
            false
        });
    }
}
