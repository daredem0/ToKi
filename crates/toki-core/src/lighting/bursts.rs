use super::*;
pub(super) fn noise(mut x: u32) -> f32 {
    x = x.wrapping_mul(0x9e3779b9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x85ebca6b);
    (x >> 8) as f32 / 16777216.
}
#[derive(Debug)]
pub(super) struct Burst {
    pub effect: Effect,
    pub seed: u32,
}
impl Effect {
    pub fn duration(self) -> u32 {
        match self {
            Self::Lightning => 9,
            Self::Charge => 51,
            Self::Bell => 48,
            Self::Sparkle => 24,
            Self::Beam => 16,
            Self::Explosion => 20,
        }
    }
}
impl Burst {
    pub fn draw(&self, frame: &mut LightingFrame, limits: Limits, age: u32, pos: [i32; 2]) {
        if age >= self.effect.duration() {
            return;
        }
        let t = age as f32 / self.effect.duration() as f32;
        let mut s = Sample::from_light(
            &Light {
                preset: Preset::Moonlight,
                priority: 200,
                ..Default::default()
            },
            pos,
            limits.effects,
        );
        s.glow = if limits.reduce_flashes { 0.12 } else { 0.65 };
        let mut fade = 1. - t;
        match self.effect {
            Effect::Lightning => {
                if !limits.reduce_flashes {
                    fade = if age < 2 {
                        1. - age as f32 * 0.3
                    } else {
                        0.4 * ((8. - age as f32) / 6.).max(0.)
                    };
                }
                s.energy = s.energy.map(|c| c * fade);
                self.bolt(frame, &s, limits);
                s.shape = Shape::Ring;
                s.radius = 4. + 33. * (age as f32 / 8.).min(1.);
                s.extent[0] = 4.;
            }
            Effect::Charge => {
                s.radius = 14. + t * 12.;
                s.glow *= 0.35;
                fade = 0.3 + 0.7 * t;
            }
            Effect::Bell => {
                s.radius = 4. + t * 156.;
                s.shape = Shape::Ring;
                s.extent[0] = 6.;
                s.energy = Preset::Jade.color().linear().map(|x| x * limits.effects);
            }
            Effect::Beam => {
                s.shape = Shape::Line;
                s.radius = 5.;
                s.extent = [90., 0.];
            }
            Effect::Explosion | Effect::Sparkle => {
                s.energy = Preset::WarmLantern
                    .color()
                    .linear()
                    .map(|x| x * limits.effects);
                s.radius = if self.effect == Effect::Sparkle {
                    14.
                } else {
                    18. + t * 50.
                };
                self.sparks(frame, &s, t, limits);
            }
        }
        if self.effect != Effect::Lightning {
            s.energy = s.energy.map(|c| c * fade);
        }
        frame.lights.push(s);
    }
    fn sparks(&self, frame: &mut LightingFrame, base: &Sample, t: f32, limits: Limits) {
        for i in 0..(limits.particles / 32).min(12) {
            let angle = noise(self.seed ^ i as u32) * std::f32::consts::TAU;
            let mut spark = base.clone();
            spark.center[0] += angle.cos() * t * 26.;
            spark.center[1] += angle.sin() * t * 26. - t * 8.;
            spark.radius = 2.5 - t;
            spark.energy = spark.energy.map(|x| x * (1. - t));
            spark.priority = 2;
            frame.lights.push(spark);
        }
    }
    fn bolt(&self, frame: &mut LightingFrame, s: &Sample, limits: Limits) {
        let mut root = s.clone();
        if !limits.reduce_flashes {
            root.energy = root.energy.map(|x| x * 2.);
            root.glow = 0.4;
            frame.lights.push(root);
            frame.shake = [
                (noise(self.seed ^ frame.tick) - 0.5) * 5. * limits.shake * limits.effects,
                0.,
            ];
        }
        let mut stroke = s.clone();
        stroke.shape = Shape::Line;
        stroke.radius = 3.;
        stroke.priority = 245;
        let count = if limits.quality == Quality::Low {
            6
        } else {
            12
        };
        for i in 0..count {
            let x = s.center[0] + (noise(self.seed ^ i) - 0.5) * 15.;
            stroke.extent = [x - stroke.center[0], -144. / count as f32];
            frame.lights.push(stroke.clone());
            if i % 4 == 2 && limits.quality != Quality::Low {
                let mut branch = stroke.clone();
                branch.radius = 1.5;
                branch.extent = [if i == 6 { 17. } else { -18. }, -14.];
                frame.lights.push(branch);
            }
            stroke.center = [x, stroke.center[1] + stroke.extent[1]];
        }
    }
}

impl LightingFrame {
    /// Scheduled weather illuminates surfaces from above. Legacy effects
    /// keep their original local stroke and timing.
    pub(super) fn storm(&mut self, limits: Limits, bounds: glam::UVec2) {
        if let Some(flash) = self.atmosphere.flash {
            self.illuminate_storm(flash, bounds, limits);
            return;
        }
        let age = self.tick % 300;
        let intensity = if self.weather == Weather::Storm {
            1.
        } else {
            self.atmosphere.lightning
        };
        if intensity == 0. || limits.reduce_flashes || age >= Effect::Lightning.duration() {
            return;
        }
        let seed = self.tick / 300 + 1;
        let x = 32 + (noise(seed) * 256.) as i32;
        Burst {
            effect: Effect::Lightning,
            seed,
        }
        .draw(
            self,
            Limits {
                effects: limits.effects * intensity,
                ..limits
            },
            age,
            [x, 144],
        );
    }

    /// Bound the sum of overlapping effects independently of steady illumination.
    pub(super) fn limit_flashes(&mut self, start: usize) {
        let effects = &mut self.lights[start..];
        let energy: f32 = effects
            .iter()
            .map(|l| l.energy.into_iter().fold(0., f32::max) * (1. + l.glow))
            .sum();
        let scale = 0.5 / energy.max(0.5);
        for l in effects {
            l.energy = l.energy.map(|c| c * scale);
        }
        self.shake = [0.; 2];
    }
}
