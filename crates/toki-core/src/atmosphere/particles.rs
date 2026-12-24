//! Flights have stable identities. Sampling fewer tracks never changes another track.
use super::{
    embers,
    flow::{Flow, PIXELS_PER_UNIT},
    frame::percent,
    leaves,
    response::Grain,
    wake::Wake,
    wind::{Air, LEE_DELAY},
    AtmosphereState, Channel, Depth, Direction, LeafPalette, Region,
};
use crate::lighting::{Layer, LightingFrame, LightingPreferences, Material, Paint};
use glam::{UVec2, Vec2};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub position: Vec2,
    pub alpha: f32,
    pub depth: Depth,
    pub kind: ParticleKind,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParticleKind {
    Spark {
        heat: f32,
        cinder: bool,
        turn: u8,
    },
    Leaf {
        palette: LeafPalette,
        variant: u8,
        turn: u8,
    },
    Trail {
        head: Vec2,
    },
    Glint {
        head: Vec2,
    },
}

pub(super) struct Field<'a> {
    pub state: &'a AtmosphereState,
    pub size: Vec2,
    pub reduce_flashes: bool,
    paint: &'a [Paint],
    flow: Option<&'a Flow>,
    now: [[Air; 2]; 3],
    time: f64,
}

pub(super) struct Track {
    pub index: usize,
    pub phase: f32,
    pub age: f32,
    pub cycle: u32,
    pub lifetime: f32,
    pub seed: u32,
    pub alpha: f32,
}

impl Track {
    pub fn depth(&self, setting: Depth) -> Depth {
        if setting != Depth::Mixed {
            return setting;
        }
        match (self.index as u32 + self.cycle) % 8 {
            0 => Depth::Front,
            1 | 2 => Depth::Middle,
            _ => Depth::Behind,
        }
    }

    pub fn source(&self, sources: &[Region]) -> Option<Vec2> {
        if sources.is_empty() {
            return None;
        }
        let r = sources[self.index % sources.len()];
        let offset = Vec2::new(noise(self.seed, 7), noise(self.seed, 9));
        Some(
            Vec2::from(r.position.map(|v| v as f32))
                + offset * Vec2::from(r.size.map(|v| v as f32)),
        )
    }

    pub fn turn(&self, rate: f32) -> u8 {
        (((self.age * rate) as usize + self.index) % 3) as u8
    }
}

pub(super) struct Airflow<'a> {
    pub track: &'a Track,
    pub current: Air,
    pub birth: Air,
    pub scale: f32,
    flow: Option<&'a Flow>,
    delay: f32,
    grain: Grain,
    windbreaks: &'a [Region],
}

impl Airflow<'_> {
    pub fn response(&self) -> f32 {
        self.scale / PIXELS_PER_UNIT
    }

    pub fn earlier(&self, delta: f32) -> Air {
        self.flow
            .map_or(Air::default(), |f| f.sample(self.grain, self.delay + delta))
    }

    pub fn bend(&self, point: Vec2, air: Air, age: f32, coupling: f32) -> Vec2 {
        let split = if self.track.index.is_multiple_of(2) {
            -1.
        } else {
            1.
        };
        let curl = (self.track.index / 2 + self.track.cycle as usize).is_multiple_of(3);
        let phase = curl.then_some(2. * age + self.track.phase);
        let strength = coupling * self.response();
        let mut pos = point.into();
        for r in self.windbreaks {
            pos = Wake::new(r.position, r.size).bend(pos, air.vx, strength, split, phase);
        }
        Vec2::from(pos)
    }
}

pub(super) fn noise(seed: u32, stream: u32) -> f32 {
    let n = seed ^ stream.wrapping_mul(0x9e3779b9);
    let n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    let n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    ((n ^ (n >> 16)) >> 8) as f32 / 16_777_216.
}

impl Field<'_> {
    pub fn track(
        &self,
        channel: Channel,
        index: usize,
        period: f32,
        density: f32,
    ) -> Option<Track> {
        let seed = self
            .state
            .settings
            .seed
            .wrapping_add((channel as u32 + 1) * 473);
        let phase = index as f32;
        let clock = self.time + f64::from(0.79 * phase + noise(seed, 3) * period);
        let age = clock.rem_euclid(f64::from(period)) as f32;
        let lifetime = period - 0.6;
        if age >= lifetime {
            return None;
        }
        let alpha = self.state.track_alpha(channel, index, age, density);
        if alpha <= 0. {
            return None;
        }
        let cycle = (clock / f64::from(period)) as u32;
        let seed = seed ^ (index as u32).wrapping_mul(0x85ebca6b) ^ cycle.wrapping_mul(0x7feb352d);
        Some(Track {
            index,
            phase,
            age,
            lifetime,
            cycle,
            seed,
            alpha,
        })
    }

    pub fn air<'a>(&'a self, track: &'a Track, x: f32, grain: Grain, response: u8) -> Airflow<'a> {
        let wind = &self.state.settings.wind;
        let band = (3. * x / self.size.x).clamp(0., 2.) as usize;
        let band = if wind.direction == Direction::Left {
            2 - band
        } else {
            band
        };
        let delay = band as f32 * LEE_DELAY;
        let birth = self
            .flow
            .map_or(Air::default(), |f| f.sample(grain, delay + track.age));
        Airflow {
            current: self.now[band][grain as usize],
            birth,
            grain,
            track,
            delay,
            flow: self.flow,
            scale: PIXELS_PER_UNIT * percent(response),
            windbreaks: &wind.windbreaks,
        }
    }

    /// Project onto the nearest wet ground. Keep the shader's last-paint-wins
    /// order so painted lettering cannot cast glints on the road beneath it.
    pub fn glint(&self, head: Vec2) -> Option<(Vec2, f32)> {
        const REACH: f32 = 28.;
        let pixel = head.floor() + 0.5;
        let terrain = |p: Vec2| {
            self.paint
                .iter()
                .rev()
                .filter(|r| r.layer != Layer::Sprites)
                .find(|r| {
                    let top = Vec2::from(r.position.map(|x| x as f32));
                    let end = top + Vec2::from(r.size.map(|x| x as f32));
                    p.cmpge(top).all() && p.cmplt(end).all()
                })
                .map(|r| r.material)
        };
        if terrain(pixel) == Some(Material::Unlit) {
            return None;
        }
        let reflective = |m| matches!(m, Material::Metal | Material::Water);
        let y = self
            .paint
            .iter()
            .filter(|r| r.layer != Layer::Sprites && reflective(r.material))
            .filter_map(|r| {
                let [x, y] = r.position.map(|i| i as f32);
                let [w, h] = r.size.map(|i| i as f32);
                (pixel.x >= x && pixel.x < x + w && pixel.y < y + h && y - pixel.y < REACH)
                    .then_some(pixel.y.max(y + 0.5))
            })
            .min_by(f32::total_cmp)?;
        let point = Vec2::new(pixel.x, y);
        let opacity = 1. - super::smooth((y - pixel.y) / REACH);
        (self.visible(point) && terrain(point).is_some_and(reflective)).then_some((point, opacity))
    }

    pub fn visible(&self, point: Vec2) -> bool {
        point.cmpge(Vec2::ZERO).all() && point.cmplt(self.size).all()
    }
}

impl AtmosphereState {
    pub(crate) fn particles(
        &self,
        frame: &mut LightingFrame,
        prefs: &LightingPreferences,
        bounds: UVec2,
        reserved: usize,
    ) {
        let budget = frame.particles.saturating_sub(reserved);
        let amount = |channel| {
            if prefs.suppressed[channel as usize] || self.level(channel) == 0. {
                0.
            } else {
                percent(prefs.particles.min(100)) * frame.effects
            }
        };
        let leaves = amount(Channel::Leaves) * 84.;
        let embers = amount(Channel::Embers) * 168.;
        if budget == 0 || leaves + embers == 0. {
            return;
        }
        let flow = self.sampled_flow(prefs);
        let now = std::array::from_fn(|i| {
            [Grain::Fine, Grain::Cinder]
                .map(|g| flow.map_or(Air::default(), |f| f.sample(g, i as f32 * LEE_DELAY)))
        });
        let field = Field {
            state: self,
            size: bounds.max(UVec2::ONE).as_vec2(),
            flow,
            now,
            time: f64::from(frame.tick) / 60.,
            reduce_flashes: prefs.reduce_flashes,
            paint: &frame.paint,
        };
        let particles = &mut frame.atmosphere.particles;
        // Interleave channels so a busy emitter cannot starve the other layer.
        for i in 0..(leaves.max(embers)).ceil() as usize {
            if particles.len() >= budget {
                break;
            }
            if i < (leaves.ceil() as usize) {
                if let Some(p) = leaves::sample(&field, i, leaves) {
                    particles.push(p);
                }
            }
            if i < (embers.ceil() as usize) && particles.len() < budget {
                embers::sample(&field, i, embers, particles);
            }
        }
        particles.truncate(budget);
    }
}
