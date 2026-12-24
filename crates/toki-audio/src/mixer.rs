use crate::{
    variation::{Take, Variations},
    AudioUpdate, CueCatalog, VoiceEvent,
};
use glam::IVec2;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use toki_core::audio::{Bus, ClipId, Cue, CueId, CueKind, CueRequest, LoopLayer, Overflow, Scope};

const MAX_VOICES: usize = 64;
pub type VoiceId = u64;

#[derive(Debug, Clone)]
pub struct Voice {
    pub id: VoiceId,
    pub source: Option<u32>,
    pub clip: ClipId,
    pub rate: f32,
    pub gain: f32,
    pub pan: f32,
    pub looping: bool,
    pub fade_ms: u16,
}

#[derive(Debug, Clone)]
pub enum VoiceCommand {
    Start(Voice),
    Adjust {
        id: VoiceId,
        gain: f32,
        pan: f32,
        ms: u16,
    },
    Pause(VoiceId, bool),
    Stop(VoiceId, u16),
}

struct Active {
    cue: CueId,
    slot: Option<String>,
    group: Option<String>,
    priority: u8,
    bus: Bus,
    position: Option<IVec2>,
    radius: Option<u32>,
    trim: f32,
    strength: f32,
    voice: Voice,
    fading: Option<u32>,
}

impl Active {
    fn new(cue: &Cue, request: &CueRequest, take: Take, slot: Option<String>) -> Self {
        let looping = slot.is_some();
        let voice = Voice {
            id: 0,
            source: request.source,
            clip: take.clip,
            rate: take.rate,
            gain: 0.,
            pan: 0.,
            looping,
            fade_ms: if looping { cue.fade_ms } else { 0 },
        };
        Self {
            cue: cue.id.clone(),
            slot,
            group: cue.limit.group.clone(),
            priority: cue.priority,
            bus: cue.bus,
            position: request.position,
            radius: cue.radius_px,
            trim: take.gain,
            strength: request.gain as f32 / 100.,
            voice,
            fading: None,
        }
    }

    fn describe(&self, action: &str) -> String {
        let source = self
            .slot
            .clone()
            .unwrap_or_else(|| super::source_name(self.voice.source));
        format!(
            "{} {source} {action} {} ({})",
            self.cue,
            self.voice.clip,
            self.bus.name()
        )
    }

    fn same_group(&self, cue: &Cue, source: Option<u32>, slot: Option<&str>) -> bool {
        let matches = if let Some(group) = &cue.limit.group {
            self.group.as_ref() == Some(group)
        } else {
            self.cue == cue.id
        };
        matches
            && (cue.limit.scope == Scope::Cue
                || (self.voice.source == source && self.slot.as_deref() == slot))
    }

    fn mix(&mut self, master: u8, bus: u8, listener: Option<IVec2>) {
        let (distance, pan) = spatial(listener, self.position, self.radius);
        self.voice.gain =
            distance * self.trim * self.strength * f32::from(master) * f32::from(bus) / 10000.;
        self.voice.pan = pan;
    }
}

fn spatial(listener: Option<IVec2>, source: Option<IVec2>, radius: Option<u32>) -> (f32, f32) {
    let (Some(ear), Some(pos), Some(radius)) = (listener, source, radius) else {
        return (1., 0.);
    };
    let delta = (pos.as_vec2() - ear.as_vec2()) / radius.max(1) as f32;
    let d = delta.length().min(1.);
    (1. - d * d * (3. - 2. * d), delta.x.clamp(-1., 1.))
}

pub(super) struct Mixer {
    pub master: u8,
    buses: HashMap<Bus, u8>,
    active: BTreeMap<VoiceId, Active>,
    failed: BTreeSet<(String, CueId)>,
    loops: Variations,
    listener: Option<IVec2>,
    tick: u32,
    next: VoiceId,
    paused: bool,
    pub commands: Vec<VoiceCommand>,
    pub trace: VecDeque<String>,
}

impl Default for Mixer {
    fn default() -> Self {
        Self {
            master: 100,
            buses: HashMap::new(),
            active: BTreeMap::new(),
            failed: BTreeSet::new(),
            loops: Variations::default(),
            listener: None,
            tick: 0,
            next: 0,
            paused: false,
            commands: Vec::new(),
            trace: VecDeque::new(),
        }
    }
}

impl Mixer {
    pub fn log(&mut self, msg: String) {
        if self.trace.len() == 24 {
            self.trace.pop_front();
        }
        tracing::debug!(tick = self.tick, "{msg}");
        self.trace.push_back(format!("{}  {msg}", self.tick));
    }
    pub fn active_count(&self) -> usize {
        self.active.len()
    }
    pub fn set_bus(&mut self, bus: Bus, gain: u8) {
        self.buses.insert(bus, gain);
    }
    pub fn reset(&mut self) {
        for id in self.active.keys() {
            self.commands.push(VoiceCommand::Stop(*id, 20));
        }
        self.active.clear();
        self.failed.clear();
        self.loops = Variations::default();
        self.trace.clear();
        self.paused = false;
    }

    pub fn begin(&mut self, input: &AudioUpdate<'_>, events: impl Iterator<Item = VoiceEvent>) {
        self.tick = input.tick;
        self.listener = input.listener;
        for event in events {
            match event {
                VoiceEvent::Ended(id) => {
                    self.active.remove(&id);
                }
                VoiceEvent::Failed(id, reason) => self.failure(id, reason),
            }
        }
        self.pause(input.paused);
    }

    pub fn pause(&mut self, paused: bool) {
        if self.paused != paused {
            self.paused = paused;
            for (id, v) in &self.active {
                if v.bus != Bus::Ui {
                    self.commands.push(VoiceCommand::Pause(*id, paused));
                }
            }
        }
    }

    fn failure(&mut self, id: VoiceId, reason: String) {
        if let Some(v) = self.active.remove(&id) {
            self.log(format!("{} · {reason}", v.describe("failed")));
            if let Some(slot) = v.slot {
                self.failed.insert((slot, v.cue));
            }
        }
    }

    pub fn start(&mut self, lib: &CueCatalog, q: &CueRequest, take: Take) {
        let Some(cue) = lib.get(&q.cue) else { return };
        let active = Active::new(cue, q, take, None);
        self.allocate(cue, active);
    }

    fn victim(&self, cue: &Cue, candidate: &Active) -> Result<Option<VoiceId>, &'static str> {
        let group = self
            .active
            .values()
            .filter(|v| v.same_group(cue, candidate.voice.source, candidate.slot.as_deref()));
        if group.clone().count() >= usize::from(cue.limit.voices) {
            return match cue.limit.overflow {
                Overflow::Ignore => Err("voice limit"),
                Overflow::ReplaceOldest => Ok(group.into_iter().next().map(|v| v.voice.id)),
            };
        }
        if self.active.len() < MAX_VOICES {
            return Ok(None);
        }
        self.active
            .values()
            .min_by_key(|v| (v.priority, v.voice.id))
            .filter(|v| v.priority <= cue.priority)
            .map(|v| Some(v.voice.id))
            .ok_or("priority")
    }

    fn stop(&mut self, id: VoiceId, ms: u16) {
        self.active.remove(&id);
        self.commands.push(VoiceCommand::Stop(id, ms));
    }

    fn allocate(&mut self, cue: &Cue, mut v: Active) {
        v.mix(
            self.master,
            *self.buses.get(&v.bus).unwrap_or(&100),
            self.listener,
        );
        if !v.voice.looping && spatial(self.listener, v.position, v.radius).0 <= 0. {
            self.log(format!("{} · outside radius", v.describe("skipped")));
            return;
        }
        match self.victim(cue, &v) {
            Ok(Some(id)) => self.stop(id, 10),
            Ok(None) => {}
            Err(reason) => {
                self.log(format!("{} · {reason}", v.describe("skipped")));
                return;
            }
        }
        self.next += 1;
        v.voice.id = self.next;
        self.log(v.describe("→"));
        self.commands.push(VoiceCommand::Start(v.voice.clone()));
        self.active.insert(self.next, v);
    }

    pub fn reconcile(&mut self, lib: &CueCatalog, layers: &[LoopLayer]) {
        self.failed.retain(|(slot, id)| {
            layers
                .iter()
                .any(|l| &l.slot == slot && &l.cue == id && l.gain > 0.001)
        });
        let mut expired = Vec::new();
        for (id, v) in &mut self.active {
            let Some(slot) = &v.slot else { continue };
            if let Some(layer) = layers.iter().find(|l| {
                l.slot == *slot
                    && l.cue == v.cue
                    && l.gain * spatial(self.listener, l.position, v.radius).0 > 0.001
            }) {
                v.strength = layer.gain;
                v.position = layer.position;
                v.fading = None;
                continue;
            }
            if v.fading.is_none() {
                let ms = v.voice.fade_ms;
                v.fading = Some(self.tick.wrapping_add((u32::from(ms) * 60).div_ceil(1000)));
                v.voice.gain = 0.;
                self.commands.push(VoiceCommand::Adjust {
                    id: *id,
                    gain: 0.,
                    pan: v.voice.pan,
                    ms,
                });
            }
            if v.fading
                .is_some_and(|at| self.tick.wrapping_sub(at) <= i32::MAX as u32)
            {
                expired.push(*id);
            }
        }
        for id in expired {
            self.stop(id, 5);
        }
        for layer in layers {
            self.ensure_loop(lib, layer);
        }
    }

    fn ensure_loop(&mut self, lib: &CueCatalog, layer: &LoopLayer) {
        if layer.gain <= 0.005
            || self
                .active
                .values()
                .any(|v| v.slot.as_ref() == Some(&layer.slot) && v.cue == layer.cue)
        {
            return;
        }
        let key = (layer.slot.clone(), layer.cue.clone());
        if self.failed.contains(&key) {
            return;
        }
        let cue = match lib.check(&layer.cue, CueKind::Loop) {
            Ok(c) => c,
            Err(e) => {
                self.log(e);
                self.failed.insert(key);
                return;
            }
        };
        if layer.gain * spatial(self.listener, layer.position, cue.radius_px).0 <= 0.005 {
            return;
        }
        // A persistent layer must wait for a vacancy instead of repeatedly
        // stealing another layer's voice at the same priority.
        if self
            .active
            .values()
            .filter(|v| v.same_group(cue, None, Some(&layer.slot)))
            .count()
            >= usize::from(cue.limit.voices)
            || (self.active.len() >= MAX_VOICES
                && self.active.values().all(|v| v.priority >= cue.priority))
        {
            return;
        }
        let request = CueRequest {
            position: layer.position,
            ..CueRequest::global(layer.cue.clone())
        };
        let Some(take) = self.loops.layer(cue, &layer.slot, self.tick) else {
            return;
        };
        let mut active = Active::new(cue, &request, take, Some(layer.slot.clone()));
        active.strength = layer.gain;
        self.allocate(cue, active);
    }

    pub fn refresh(&mut self) {
        for (id, v) in &mut self.active {
            if v.fading.is_some() {
                continue;
            }
            let (old_gain, old_pan) = (v.voice.gain, v.voice.pan);
            v.mix(
                self.master,
                *self.buses.get(&v.bus).unwrap_or(&100),
                self.listener,
            );
            if old_gain != v.voice.gain || old_pan != v.voice.pan {
                self.commands.push(VoiceCommand::Adjust {
                    id: *id,
                    gain: v.voice.gain,
                    pan: v.voice.pan,
                    ms: 35,
                });
            }
        }
    }
}
