use super::bursts::{noise, Burst};
use super::*;
use crate::atmosphere::{Atmosphere, AtmosphereCommand, AtmosphereState};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum LightCommand {
    SetAmbientLight {
        color: Color,
        percent: u16,
        ticks: u16,
    },
    SetLightGroup {
        group: String,
        percent: u16,
        ticks: u16,
    },
    SetEntityLight {
        preset: Preset,
        enabled: bool,
    },
    SetEnvironment {
        style: Style,
        weather: Weather,
    },
    PlayEffect {
        effect: Effect,
        channel: String,
        follow: bool,
        stack: bool,
    },
    PlayTimeline {
        timeline: String,
        channel: String,
        follow: bool,
        stack: bool,
    },
    StopEffect {
        channel: String,
    },
}

#[derive(Debug, Clone)]
struct Fade {
    start: u32,
    duration: u16,
    from: [f32; 3],
    to: [f32; 3],
}
impl Fade {
    fn at(&self, tick: u32) -> [f32; 3] {
        let age = tick.wrapping_sub(self.start);
        if age >= u32::from(self.duration) {
            return self.to;
        }
        let t = age as f32 / f32::from(self.duration);
        std::array::from_fn(|i| self.from[i] + (self.to[i] - self.from[i]) * t)
    }
}

#[derive(Debug, Clone)]
enum Source {
    Builtin(Effect),
    Timeline(String),
}
#[derive(Debug, Clone)]
struct Instance {
    source: Source,
    owner: Option<u32>,
    position: [i32; 2],
    follow: bool,
    start: u32,
    duration: u32,
    channel: String,
    seed: u32,
}
impl Instance {
    fn draw(
        &self,
        frame: &mut LightingFrame,
        limits: Limits,
        scene: &SceneLighting,
        lookup: &impl Fn(u32) -> Option<[i32; 2]>,
    ) {
        let pos = match self.owner.filter(|_| self.follow) {
            Some(id) => {
                let Some(pos) = lookup(id) else { return };
                pos
            }
            None => self.position,
        };
        let age = frame.tick.wrapping_sub(self.start);
        match &self.source {
            Source::Builtin(effect) => Burst {
                effect: *effect,
                seed: self.seed,
            }
            .draw(frame, limits, age, pos),
            Source::Timeline(name) => {
                if let Some(t) = scene.timelines.iter().find(|t| t.id == *name) {
                    t.draw(frame, age, pos, self.seed, limits)
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
enum VisualEvent {
    Started([i32; 2], u32),
    Stopped(usize),
    Suppressed(&'static str),
}

#[derive(Debug, Default, Clone)]
pub struct VisualState {
    pub tick: u32,
    atmosphere: Option<Box<AtmosphereState>>,
    ambient: Option<[Fade; Style::ALL.len()]>,
    last: Option<VisualEvent>,
    groups: BTreeMap<String, Fade>,
    entities: BTreeMap<u32, Option<Preset>>,
    environment: Option<(Style, Weather)>,
    active: Vec<Instance>,
    sequence: u32,
    missing_timelines: BTreeSet<String>,
}
impl VisualState {
    pub(crate) fn inspection(&self) -> String {
        let tick = self.tick;
        match &self.last {
            Some(VisualEvent::Started(position, seed)) => {
                format!("Started at {position:?} on tick {tick} • seed {seed}")
            }
            Some(VisualEvent::Stopped(count)) => format!("Stopped {count} by rule on tick {tick}"),
            Some(VisualEvent::Suppressed(reason)) => format!("Skipped • {reason}"),
            None => format!("Applied on tick {tick}"),
        }
    }
    /// Apply a live wind preference before advancing visuals. Rendering
    /// itself remains read-only, including when seeking in the editor.
    pub fn sync_wind_limit(&mut self, prefs: &LightingPreferences) {
        if let Some(state) = &mut self.atmosphere {
            state.mute_wind(
                prefs.suppressed[crate::atmosphere::Channel::Wind as usize],
                self.tick == 0,
            );
        }
    }

    pub fn inspect_atmosphere(
        &self,
        settings: &LightingSettings,
        prefs: &LightingPreferences,
    ) -> Vec<crate::atmosphere::ChannelStatus> {
        self.atmosphere
            .as_ref()
            .map(|a| a.inspect(prefs, settings.visual_limits(prefs)))
            .unwrap_or_default()
    }

    pub fn set_atmosphere(&mut self, data: Atmosphere) {
        self.atmosphere = Some(Box::new(AtmosphereState::new(data)));
    }
    pub fn apply_atmosphere(&mut self, command: AtmosphereCommand, weather: Weather) {
        let weather = self.environment.map(|(_, w)| w).unwrap_or(weather);
        let state = self.atmosphere.get_or_insert_with(|| {
            Box::new(AtmosphereState::new(Atmosphere::from_weather(weather)))
        });
        self.last = (!state.apply(command)).then_some(VisualEvent::Suppressed("wind is off"));
    }
    pub fn advance(&mut self, exists: impl Fn(u32) -> bool) {
        self.tick = self.tick.wrapping_add(1);
        if let Some(state) = &mut self.atmosphere {
            state.advance();
        }
        self.active.retain(|b| {
            self.tick.wrapping_sub(b.start) < b.duration
                && (!b.follow || b.owner.is_none_or(&exists))
        });
        self.entities.retain(|&id, _| exists(id));
    }
    pub fn apply(
        &mut self,
        command: &LightCommand,
        owner: Option<u32>,
        position: [i32; 2],
        scene: &SceneLighting,
    ) {
        self.last = None;
        use LightCommand::*;
        let start = self.tick;
        match command {
            SetAmbientLight {
                color,
                percent,
                ticks,
            } => {
                let to = color
                    .linear()
                    .map(|v| v * f32::from((*percent).min(800)) / 100.);
                // The project style is a presentation input. Capture the starting
                // daylight for each style without pulling settings into gameplay.
                self.ambient = Some(std::array::from_fn(|i| Fade {
                    start,
                    duration: *ticks,
                    from: self.ambient(scene, Style::ALL[i]),
                    to,
                }));
            }
            SetLightGroup {
                group,
                percent,
                ticks,
            } => {
                let from = self.groups.get(group).map_or([1.; 3], |f| f.at(start));
                self.groups.insert(
                    group.clone(),
                    Fade {
                        start,
                        duration: *ticks,
                        from,
                        to: [f32::from((*percent).min(800)) / 100.; 3],
                    },
                );
            }
            SetEntityLight { enabled, preset } => {
                if let Some(id) = owner {
                    self.entities.insert(id, enabled.then_some(*preset));
                }
            }
            SetEnvironment { style, weather } => {
                self.environment = Some((*style, *weather));
                if let Some(state) = &mut self.atmosphere {
                    state.preset(*weather);
                }
                self.ambient = None;
            }
            StopEffect { channel } => self.stop(owner, channel),
            PlayEffect {
                effect,
                channel,
                follow,
                stack,
            } => self.play(
                Instance {
                    source: Source::Builtin(*effect),
                    duration: effect.duration(),
                    owner,
                    position,
                    follow: *follow,
                    start,
                    channel: channel.clone(),
                    seed: 0,
                },
                *stack,
            ),
            PlayTimeline {
                timeline,
                channel,
                follow,
                stack,
            } => {
                let Some(t) = scene.timelines.iter().find(|t| t.id == *timeline) else {
                    self.last = Some(VisualEvent::Suppressed("unknown timeline"));
                    if self.missing_timelines.insert(timeline.clone()) {
                        tracing::warn!(timeline, "Unknown lighting timeline");
                    }
                    return;
                };
                self.play(
                    Instance {
                        source: Source::Timeline(timeline.clone()),
                        duration: t.duration(),
                        owner,
                        position,
                        follow: *follow,
                        start,
                        channel: channel.clone(),
                        seed: 0,
                    },
                    *stack,
                );
            }
        }
    }
    fn play(&mut self, mut effect: Instance, stack: bool) {
        if !stack {
            self.stop(effect.owner, &effect.channel)
        }
        if self.active.len() >= 64 {
            self.last = Some(VisualEvent::Suppressed("effect limit"));
            return;
        }
        self.sequence = self.sequence.wrapping_add(1);
        effect.seed = self.sequence ^ self.tick.rotate_left(9);
        self.last = Some(VisualEvent::Started(effect.position, effect.seed));
        self.active.push(effect);
    }
    fn stop(&mut self, owner: Option<u32>, channel: &str) {
        let before = self.active.len();
        self.active
            .retain(|b| b.channel != channel || b.owner != owner);
        self.last = Some(VisualEvent::Stopped(before - self.active.len()));
    }
    fn ambient(&self, scene: &SceneLighting, style: Style) -> [f32; 3] {
        if let Some(f) = &self.ambient {
            return f[style as usize].at(self.tick);
        }
        let daylight = if scene.day_ticks > 0 {
            let phase = (self.tick % scene.day_ticks) as f32 / scene.day_ticks as f32;
            0.62 + 0.38 * (phase * std::f32::consts::TAU).cos()
        } else {
            1.
        };
        let base = if self.environment.is_some() {
            style.ambient()
        } else {
            scene.ambient.unwrap_or_else(|| style.ambient())
        };
        base.linear().map(|v| v * daylight)
    }
    pub fn frame(
        &self,
        settings: &LightingSettings,
        prefs: &LightingPreferences,
        scene: Option<&SceneLighting>,
        lookup: impl Fn(u32) -> Option<[i32; 2]>,
    ) -> Option<LightingFrame> {
        self.frame_for_world(settings, prefs, scene, glam::UVec2::new(320, 240), lookup)
    }

    pub fn frame_for_world(
        &self,
        settings: &LightingSettings,
        prefs: &LightingPreferences,
        scene: Option<&SceneLighting>,
        bounds: glam::UVec2,
        lookup: impl Fn(u32) -> Option<[i32; 2]>,
    ) -> Option<LightingFrame> {
        let default = SceneLighting::default();
        let scene = scene.unwrap_or(&default);
        let lit = settings.enabled && !scene.disabled;
        if !lit && self.atmosphere.is_none() {
            return None;
        }
        let limits = settings.visual_limits(prefs)?;
        let mut frame = self.base_frame(settings, scene, limits, lit);
        if lit {
            self.add_lamps(&mut frame, scene, limits, &lookup);
        }
        if limits.effects > 0. {
            if let Some(state) = &self.atmosphere {
                frame.atmosphere = state.frame(prefs, limits);
            }
            let steady = frame.lights.len();
            frame.storm(limits);
            if lit {
                let start = frame.lights.len();
                for b in &self.active {
                    b.draw(&mut frame, limits, scene, &lookup)
                }
                if limits.reduce_flashes {
                    frame.limit_flashes(start);
                }
            }
            if let Some(state) = &self.atmosphere {
                let reserved = frame.lights.len().saturating_sub(steady);
                state.particles(&mut frame, prefs, bounds, reserved);
            }
        }
        (lit || !frame.lights.is_empty() || frame.atmosphere.has_overlay()).then_some(frame)
    }

    fn base_frame(
        &self,
        settings: &LightingSettings,
        scene: &SceneLighting,
        limits: Limits,
        lit: bool,
    ) -> LightingFrame {
        let (style, weather) = self
            .environment
            .unwrap_or((scene.style.unwrap_or(settings.style), scene.weather));
        let palette = match settings.color_mode {
            _ if !lit => vec![],
            ColorMode::Truecolor => vec![],
            ColorMode::Palette if matches!(settings.palette.len(), 4 | 8 | 16 | 32 | 64 | 256) => {
                settings.palette.clone()
            }
            ColorMode::Palette => style.palette(),
        };
        LightingFrame {
            atmosphere: Default::default(),
            surface_lighting: lit,
            ambient: if lit {
                self.ambient(scene, style)
            } else {
                [1.; 3]
            },
            lights: vec![],
            paint: scene.paint.clone(),
            palette,
            ramps: settings.ramps.clone(),
            dither: settings.dither,
            weather: if limits.effects == 0. || self.atmosphere.is_some() {
                Weather::Clear
            } else {
                weather
            },
            tick: self.tick,
            quality: limits.quality,
            debug: DebugView::Final,
            particles: limits.particles,
            shake: [0.; 2],
            effects: limits.effects,
        }
    }

    fn add_lamps(
        &self,
        frame: &mut LightingFrame,
        scene: &SceneLighting,
        limits: Limits,
        lookup: &impl Fn(u32) -> Option<[i32; 2]>,
    ) {
        for l in &scene.lights {
            if l.attachment
                .is_some_and(|id| self.entities.contains_key(&id))
            {
                continue;
            }
            self.add_light(frame, l, lookup, limits);
        }
        for (&id, preset) in &self.entities {
            if let Some(&preset) = preset.as_ref() {
                self.add_light(
                    frame,
                    &Light {
                        preset,
                        attachment: Some(id),
                        ..Default::default()
                    },
                    lookup,
                    limits,
                );
            }
        }
    }
    fn add_light(
        &self,
        frame: &mut LightingFrame,
        l: &Light,
        lookup: &impl Fn(u32) -> Option<[i32; 2]>,
        limits: Limits,
    ) {
        if !l.enabled {
            return;
        }
        let mut center = l.position;
        if let Some(id) = l.attachment {
            let Some(origin) = lookup(id) else { return };
            center = std::array::from_fn(|i| center[i].saturating_add(origin[i]));
        }
        let phase = self.tick as f32 / f32::from(l.period.max(1));
        let seed =
            l.id.bytes()
                .fold(0u32, |s, b| s.wrapping_mul(31) ^ u32::from(b));
        let motion = if limits.reduce_flashes {
            1.
        } else {
            match l.motion {
                Motion::Steady => 1.,
                Motion::Pulse => 0.75 + 0.25 * (phase * std::f32::consts::TAU).cos(),
                Motion::Flicker => 0.8 + 0.2 * noise(seed ^ ((phase * 16.).floor() as u32)),
            }
        };
        let strength = motion * self.groups.get(&l.group).map_or(1., |f| f.at(self.tick)[0]);
        if strength * l.intensity > 0. {
            frame.lights.push(Sample::from_light(l, center, strength))
        }
    }
}
