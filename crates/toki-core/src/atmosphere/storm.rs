//! Watchtower lightning timing and envelope, adapted from Difficile ff5f6e6.
//! See LICENSE-DIFFICILE. Each strike has its own deterministic rolls.
use super::{smooth, Region};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThunderEvent {
    Cue {
        strike_id: u32,
        request: crate::audio::CueRequest,
    },
    Rumble {
        strike_id: u32,
        sound_id: String,
        delay_ticks: u16,
        gain: u8,
    },
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flash {
    pub world_x: f32,
    pub energy: f32,
    pub fork: Option<u8>,
}

#[derive(Debug, Clone, Copy)]
struct Strike {
    age: u8,
    across: f32,
    fork: Option<u8>,
}

#[derive(Debug, Clone)]
pub(super) struct Schedule {
    seed: u32,
    id: u32,
    remaining: f32,
    active: Option<Strike>,
}

impl Schedule {
    pub fn new(seed: u32) -> Self {
        let mut s = Self {
            seed,
            id: 0,
            remaining: 0.,
            active: None,
        };
        s.reset();
        s
    }
    fn rolls(&self) -> [u8; 8] {
        let mut x = (u64::from(self.seed) << 32 | u64::from(self.id)) ^ 0x73c2_8a70_0049_5bec;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (x ^ (x >> 31)).to_le_bytes()
    }
    pub fn reset(&mut self) {
        self.remaining = (270. + 180. * fraction(self.rolls()[0])).round();
        self.active = None;
    }
    pub fn advance(&mut self, frequency: f32) -> bool {
        if let Some(strike) = &mut self.active {
            strike.age += 1;
            if strike.age >= 33 {
                self.active = None;
            }
            return false;
        }
        self.remaining -= frequency * 2.;
        self.remaining <= 0.
    }
    pub fn strike(
        &mut self,
        sounds: &[String],
        cue: Option<&crate::audio::CueId>,
        gain: f32,
    ) -> Option<ThunderEvent> {
        let [_, side, place, kind, shape, depth, sound, _] = self.rolls();
        let spread = 0.16 + 0.18 * fraction(place);
        self.active = Some(Strike {
            age: 0,
            across: if side & 1 == 0 { spread } else { 1. - spread },
            fork: (kind < 86).then_some(shape),
        });
        self.id = self.id.wrapping_add(1);
        self.remaining = (750. + 1020. * fraction(self.rolls()[0])).round();
        if gain <= 0. || (sounds.is_empty() && cue.is_none()) {
            return None;
        }
        let distance = fraction(depth);
        let delay_ticks = (12. + 132. * distance).round() as u16;
        let gain = (gain * 100. * (1. - 0.68 * distance)).round() as u8;
        if let Some(cue) = cue {
            let request = crate::audio::CueRequest {
                delay_ticks,
                gain,
                ..crate::audio::CueRequest::global(cue.clone())
            };
            return Some(ThunderEvent::Cue {
                strike_id: self.id,
                request,
            });
        }
        Some(ThunderEvent::Rumble {
            strike_id: self.id,
            sound_id: sounds[usize::from(sound) % sounds.len()].clone(),
            delay_ticks,
            gain,
        })
    }
    pub fn sample(&self, strength: f32, width: u32, sky: Option<Region>) -> Option<Flash> {
        let strike = self.active?;
        let t = f32::from(strike.age) / 60.;
        let energy = strength * smooth(t / 0.036) * (1. - smooth((t - 0.068) / (0.54 - 0.068)));
        let (left, span) = sky.map_or((0, width), |r| (r.position[0], r.size[0]));
        (energy > 0.).then_some(Flash {
            world_x: left as f32 + (strike.across * span as f32).floor(),
            energy,
            fork: strike.fork.filter(|_| sky.is_some() && t < 0.15),
        })
    }
}
fn fraction(n: u8) -> f32 {
    f32::from(n) / 255.
}
