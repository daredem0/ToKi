//! Shared playback for the editor and game runtime.
mod catalog;
mod output;
pub use output::{ClipBank, KiraOutput};
mod mixer;
mod planner;
mod variation;
pub use catalog::{read_cue, CueCatalog};
use glam::IVec2;
use mixer::Mixer;
pub use mixer::{Voice, VoiceCommand, VoiceId};
use planner::{Decision, Planner};
use toki_core::{
    audio::{Bus, LoopLayer},
    game::AudioEvent,
};

pub struct AudioUpdate<'a> {
    pub visit: u64,
    pub tick: u32,
    pub listener: Option<IVec2>,
    pub events: &'a [AudioEvent],
    /// None means no snapshot, Some(&[]) requests a fade to silence.
    pub layers: Option<&'a [LoopLayer]>,
    pub thunder: bool,
    pub paused: bool,
}

#[derive(Debug, Clone)]
pub enum VoiceEvent {
    Ended(VoiceId),
    Failed(VoiceId, String),
}

pub trait AudioOutput {
    fn submit(&mut self, commands: &[VoiceCommand]);
    fn drain_events(&mut self, events: &mut Vec<VoiceEvent>);
}

#[derive(Default)]
pub struct RecordingOutput {
    pub commands: Vec<VoiceCommand>,
    pub events: Vec<VoiceEvent>,
}
impl AudioOutput for RecordingOutput {
    fn submit(&mut self, commands: &[VoiceCommand]) {
        self.commands.extend_from_slice(commands);
    }
    fn drain_events(&mut self, events: &mut Vec<VoiceEvent>) {
        events.append(&mut self.events);
    }
}

#[derive(Default)]
pub struct SilentOutput(Vec<VoiceEvent>);
impl AudioOutput for SilentOutput {
    fn submit(&mut self, commands: &[VoiceCommand]) {
        for command in commands {
            match command {
                VoiceCommand::Start(v) if !v.looping => self.0.push(VoiceEvent::Ended(v.id)),
                VoiceCommand::Stop(id, _) => self.0.push(VoiceEvent::Ended(*id)),
                _ => {}
            }
        }
    }
    fn drain_events(&mut self, events: &mut Vec<VoiceEvent>) {
        events.append(&mut self.0);
    }
}

/// All the mutable history belongs to a single preview or game, never the project.
pub struct AudioSession {
    catalog: CueCatalog,
    clock: Option<(u64, u32)>,
    planner: Planner,
    mixer: Mixer,
    events: Vec<VoiceEvent>,
    legacy: Vec<(String, u8)>,
}

impl AudioSession {
    pub fn new(catalog: CueCatalog) -> Self {
        Self {
            catalog,
            clock: None,
            planner: Planner::default(),
            mixer: Mixer::default(),
            events: Vec::new(),
            legacy: Vec::new(),
        }
    }
    pub fn set_master(&mut self, percent: u8) {
        self.mixer.master = percent.min(100);
    }
    pub fn set_bus(&mut self, bus: Bus, percent: u8) {
        self.mixer.set_bus(bus, percent);
    }
    pub fn active_count(&self) -> usize {
        self.mixer.active_count()
    }
    pub fn trace(&self) -> impl Iterator<Item = &str> {
        self.mixer.trace.iter().map(String::as_str)
    }
    pub fn take_legacy_thunder(&mut self) -> impl Iterator<Item = (String, u8)> + '_ {
        self.legacy.drain(..)
    }
    pub fn reset(&mut self, output: &mut impl AudioOutput) {
        self.clock = None;
        self.planner = Planner::default();
        self.legacy.clear();
        self.mixer.reset();
        self.flush(output);
    }
    /// Inspect can gate a frame before any world update runs.
    pub fn pause_world(&mut self, output: &mut impl AudioOutput) {
        self.mixer.pause(true);
        self.flush(output);
    }
    fn flush(&mut self, output: &mut impl AudioOutput) {
        output.submit(&self.mixer.commands);
        self.mixer.commands.clear();
    }
    pub fn update(&mut self, input: AudioUpdate<'_>, output: &mut impl AudioOutput) {
        if self.clock.is_some_and(|(visit, tick)| {
            visit != input.visit || input.tick.wrapping_sub(tick) > i32::MAX as u32
        }) {
            self.reset(output);
        }
        self.clock = Some((input.visit, input.tick));
        self.legacy.clear();
        output.drain_events(&mut self.events);
        self.mixer.begin(&input, self.events.drain(..));
        for decision in self.planner.plan(&self.catalog, &input) {
            match decision {
                Decision::Start(q, take) => self.mixer.start(&self.catalog, &q, take),
                Decision::Skipped(q, why) => {
                    self.mixer
                        .log(format!("{} {} · {why}", q.cue, source_name(q.source)))
                }
                Decision::Notice(message) => self.mixer.log(message),
                Decision::Legacy(id, gain) => self.legacy.push((id, gain)),
            }
        }
        if let Some(layers) = input.layers.filter(|_| !input.paused) {
            self.mixer.reconcile(&self.catalog, layers);
        }
        self.mixer.refresh();
        self.flush(output);
    }
}

fn source_name(source: Option<u32>) -> String {
    source.map_or_else(|| "global".to_owned(), |id| format!("#{id}"))
}
