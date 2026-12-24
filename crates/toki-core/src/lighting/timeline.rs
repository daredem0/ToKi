use super::bursts::Burst;
use super::*;

/// A named stack of non-recursive, independently delayed visual tracks.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timeline {
    pub id: String,
    pub tracks: Vec<Track>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Track {
    pub start: u16,
    pub muted: bool,
    pub offset: [i32; 2],
    pub preset: Preset,
    pub shape: Shape,
    pub smooth: bool,
    pub glow: u8,
    pub effect: Option<Effect>,
    pub keys: Vec<Key>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub tick: u16,
    pub radius: f32,
    pub percent: u16,
}
impl Default for Track {
    fn default() -> Self {
        Self {
            start: 0,
            muted: false,
            offset: [0; 2],
            preset: Preset::Jade,
            shape: Shape::Ring,
            smooth: false,
            glow: 35,
            effect: None,
            keys: vec![
                Key {
                    tick: 0,
                    radius: 4.,
                    percent: 100,
                },
                Key {
                    tick: 16,
                    radius: 37.,
                    percent: 0,
                },
            ],
        }
    }
}
impl Track {
    fn duration(&self) -> u32 {
        self.effect.map_or_else(
            || self.keys.last().map_or(0, |k| u32::from(k.tick) + 1),
            Effect::duration,
        )
    }
    fn valid(&self) -> bool {
        if self.effect.is_some() {
            return true;
        }
        (1..=64).contains(&self.keys.len())
            && self.keys[0].tick == 0
            && self.keys.windows(2).all(|p| p[0].tick < p[1].tick)
            && self
                .keys
                .iter()
                .all(|k| k.percent <= 800 && (0.1..=8192.).contains(&k.radius))
    }
    fn sample(&self, tick: u32, pos: [i32; 2]) -> Option<Sample> {
        let n = self.keys.partition_point(|k| u32::from(k.tick) <= tick);
        let a = self.keys.get(n.checked_sub(1)?)?;
        let b = self.keys.get(n).unwrap_or(a);
        let mut t = (tick - u32::from(a.tick)) as f32 / f32::from((b.tick - a.tick).max(1));
        if self.smooth {
            t = t * t * (3. - 2. * t);
        }
        let intensity = (f32::from(a.percent) * (1. - t) + f32::from(b.percent) * t) / 100.;
        let l = Light {
            preset: self.preset,
            shape: self.shape,
            radius: a.radius + (b.radius - a.radius) * t,
            intensity,
            extent: [4., 0.],
            priority: 150,
            ..Default::default()
        };
        let mut sample = Sample::from_light(&l, pos, 1.);
        sample.glow = f32::from(self.glow) / 100.;
        Some(sample)
    }
}
impl Timeline {
    pub fn duration(&self) -> u32 {
        self.tracks
            .iter()
            .map(|t| u32::from(t.start) + t.duration())
            .max()
            .unwrap_or_default()
    }
    pub(super) fn validate(&self) -> Result<(), InvalidLighting> {
        if !(1..=32).contains(&self.tracks.len())
            || self.duration() > 3600
            || self.tracks.iter().any(|t| !t.valid() || t.glow > 100)
        {
            return Err(InvalidLighting(format!("timeline '{}' tracks", self.id)));
        }
        Ok(())
    }
    fn current(&self, age: u32, pos: [i32; 2]) -> impl Iterator<Item = (&Track, u32, [i32; 2])> {
        self.tracks.iter().filter_map(move |t| {
            let tick = age.checked_sub(u32::from(t.start))?;
            if t.muted || tick >= t.duration() {
                return None;
            }
            Some((
                t,
                tick,
                std::array::from_fn(|i| pos[i].saturating_add(t.offset[i])),
            ))
        })
    }
    /// Samples the light curves without generating any particle or weather events.
    pub fn sample(&self, age: u32, pos: [i32; 2]) -> Vec<Sample> {
        self.current(age, pos)
            .filter(|(t, _, _)| t.effect.is_none())
            .filter_map(|(t, k, p)| t.sample(k, p))
            .collect()
    }
    pub(super) fn draw(
        &self,
        frame: &mut LightingFrame,
        age: u32,
        pos: [i32; 2],
        seed: u32,
        limits: Limits,
    ) {
        for (t, k, p) in self.current(age, pos) {
            if let Some(effect) = t.effect {
                Burst {
                    effect,
                    seed: seed ^ u32::from(t.start),
                }
                .draw(frame, limits, k, p);
            } else if let Some(mut sample) = t.sample(k, p) {
                sample.energy = sample.energy.map(|c| c * limits.effects);
                if limits.reduce_flashes {
                    sample.glow = sample.glow.min(0.12);
                }
                frame.lights.push(sample);
            }
        }
    }
}
