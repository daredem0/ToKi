//! Integrate *increments* from the same retained fronts. Absolute Watchtower
//! travel resets as old gusts expire and must never be used as a texture offset.
use super::{
    response::Grain,
    wind::{Air, Wind, LEE_DELAY},
    WindSettings,
};
use glam::{DVec2, Vec2};
use std::collections::VecDeque;

const HZ: i32 = 60;
// Longest flight 20.75 s, plus grain, front and trail delays.
const HISTORY: usize = 23 * HZ as usize;
pub(super) const PIXELS_PER_UNIT: f32 = 3.2;

#[derive(Clone, Copy, Default, Debug)]
struct Point {
    travel: DVec2,
    drift: f64,
    velocity: Vec2,
}

#[derive(Clone, Debug)]
pub(super) struct Flow {
    wind: Wind,
    tick: i32,
    history: VecDeque<Point>,
    current: Point,
    origin: f64,
    clouds: super::clouds::Drift,
    fog_velocity: Vec2,
    fog: DVec2,
}

impl Flow {
    pub fn new(seed: u32, settings: &WindSettings, gain: f32) -> Self {
        let mut flow = Self {
            wind: Wind::with_frequency(seed, settings.squall_frequency),
            tick: 0,
            history: VecDeque::new(),
            current: Point::default(),
            origin: 0.,
            clouds: Default::default(),
            fog_velocity: Vec2::ZERO,
            fog: DVec2::ZERO,
        };
        if gain > 0. {
            flow.history.reserve(HISTORY);
            flow.tick = -(HISTORY as i32);
            for _ in 0..HISTORY {
                flow.advance(settings, gain, 0.);
            }
            flow.origin = flow.rain_x();
            flow.fog = DVec2::ZERO;
            flow.clouds.travel = 0.;
        } else {
            // Start the same seeded schedule, without prewarming any motion.
            flow.wind.advance(0.);
        }
        flow
    }

    pub fn advance(&mut self, settings: &WindSettings, gain: f32, pulse: f32) {
        if self.tick == 128 * HZ {
            self.wind.rebase(128.);
            self.tick = 0;
        }
        let before = self.tick as f32 / HZ as f32;
        self.tick += 1;
        let time = self.tick as f32 / HZ as f32;
        self.wind.advance(time);
        if gain <= 0. && self.history.is_empty() {
            return;
        }
        let sign = settings.direction.sign();
        let fronts = f32::from(settings.gustiness) / 100.;
        let squalls = f32::from(settings.squall_strength) / 100.;
        // The leading band sees the front 240 ms before the centre.
        let prev = self.wind.scaled(before + LEE_DELAY, fronts, squalls);
        let now = self.wind.scaled(time + LEE_DELAY, fronts, squalls);
        let push = pulse * 65.;
        let delta = Vec2::new(sign * (now.x - prev.x + push / HZ as f32), now.y - prev.y);
        self.current.travel += (delta * gain).as_dvec2();
        self.current.velocity = Vec2::new(sign * (1.8 + now.vx + push), now.vy) * gain;
        self.current.drift += f64::from(sign * gain) * 1.8 / f64::from(HZ);
        if self.history.len() >= HISTORY {
            self.history.pop_front();
        }
        self.history.push_back(self.current);
        let prevailing = sign * (1.8 + fronts * self.wind.prevailing_x(time));
        self.clouds.advance(prevailing * gain * PIXELS_PER_UNIT);
        self.advance_fog(prevailing, gain);
    }

    fn advance_fog(&mut self, prevailing: f32, gain: f32) {
        // Broad haze takes three seconds to turn. Ground mist reacts sooner.
        let ease = Vec2::new(1. - (-1_f32 / 180.).exp(), 1. - (-1_f32 / 75.).exp());
        self.fog_velocity += (Vec2::splat(prevailing) - self.fog_velocity) * ease;
        self.fog += (self.fog_velocity * Vec2::new(0.32, 0.7) * gain / HZ as f32).as_dvec2();
    }

    /// Integrate twelve ticks (200 ms) of the same velocities that move the rain.
    pub(super) fn mean_speed(&self) -> f32 {
        let count = self.history.len().min(12);
        self.history
            .iter()
            .rev()
            .take(count)
            .map(|p| p.velocity.length())
            .sum::<f32>()
            / count.max(1) as f32
    }

    pub fn cloud_x(&self) -> f64 {
        self.clouds.travel
    }
    pub fn history(&self) -> Vec<f32> {
        self.history
            .iter()
            .rev()
            .take(8 * HZ as usize)
            .rev()
            .map(|p| p.velocity.x * PIXELS_PER_UNIT)
            .collect()
    }
    pub fn fog_x(&self) -> Vec2 {
        self.fog.as_vec2()
    }

    pub fn rain_x(&self) -> f64 {
        self.current.travel.x + self.current.drift - self.origin
    }

    /// Average lateral motion over the longest drop's two trailing pixels.
    pub fn rain_speed(&self) -> f32 {
        let past = self.relative(2);
        -(past.x + past.drift) * (HZ as f32 / 2.)
    }

    pub fn sample(&self, grain: Grain, delay: f32) -> Air {
        grain.respond(|lag| {
            let at = (delay + lag) * HZ as f32;
            let tick = at.floor() as usize;
            self.relative(tick)
                .lerp(self.relative(tick + 1), at.fract())
        })
    }

    fn relative(&self, ticks: usize) -> Air {
        let point = self
            .history
            .iter()
            .rev()
            .nth(ticks)
            .copied()
            .unwrap_or_default();
        let d = point.travel - self.current.travel;
        Air {
            x: d.x as f32,
            y: d.y as f32,
            drift: (point.drift - self.current.drift) as f32,
            vx: point.velocity.x,
            vy: point.velocity.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atmosphere::{response::Grain, Direction};

    #[test]
    fn a_still_start_does_not_restart_the_seeded_front_schedule() {
        let w = WindSettings::default();
        let mut reference = Flow::new(17, &w, 1.);
        let mut still = Flow::new(17, &w, 0.);
        for _ in 0..(129 * HZ) {
            reference.advance(&w, 1., 0.);
            still.advance(&w, 0., 0.);
        }
        assert_eq!(still.rain_x(), 0.);
        assert!(still.history.is_empty());
        for _ in 0..300 {
            reference.advance(&w, 1., 0.);
            still.advance(&w, 1., 0.);
            assert_eq!(reference.current.velocity, still.current.velocity);
        }
    }

    #[test]
    fn wind_history_is_bounded_and_rain_never_jumps_even_at_wrap() {
        let w = WindSettings {
            enabled: true,
            gustiness: 100,
            squall_strength: 100,
            ..Default::default()
        };
        let mut flow = Flow::new(17, &w, 1.);
        let mut prev = flow.rain_x();
        for tick in 1..=65540 {
            flow.advance(&w, 1., 0.);
            let step = flow.rain_x() - prev;
            assert!(step.abs() < 2., "jump at tick {tick}: {step}");
            prev = flow.rain_x();
        }
        assert!(flow.history.len() <= 1500);
        for _ in 0..60 {
            flow.advance(&w, 0., 0.);
            assert_eq!(prev, flow.rain_x());
        }
    }

    #[test]
    fn pulses_arrive_in_order_and_have_no_effect_on_prevailing_fog() {
        let w = WindSettings {
            enabled: true,
            gustiness: 0,
            squall_frequency: 0,
            ..Default::default()
        };
        let mut flow = Flow::new(11, &w, 0.);
        for _ in 0..10 {
            flow.advance(&w, 1., 1.);
        }
        let near = flow.sample(Grain::Fine, 0.);
        assert!(near.vx > 0.);
        assert_eq!(flow.sample(Grain::Fine, 0.24).vx, 0.);
        assert!((flow.sample(Grain::Cinder, 0.).vx - near.vx * 0.36).abs() < 0.00001);
        let mut regular = Flow::new(11, &w, 0.);
        for _ in 0..10 {
            regular.advance(&w, 1., 0.);
        }
        assert_eq!(flow.fog_x(), regular.fog_x());
        assert!(flow.rain_x() > regular.rain_x());
    }

    #[test]
    fn leftward_front_mirrors_right_and_squalls_leave_fog_alone() {
        let mut w = WindSettings {
            enabled: true,
            ..Default::default()
        };
        let mut flow = Flow::new(17, &w, 1.);
        let mut calm = flow.clone();
        let other = WindSettings {
            direction: Direction::Left,
            ..w.clone()
        };
        let mut left = Flow::new(17, &other, 1.);
        let mut saw_squall = false;
        for _ in 0..2400 {
            flow.advance(&w, 1., 0.);
            left.advance(&other, 1., 0.);
            w.squall_strength = 0;
            calm.advance(&w, 1., 0.);
            w.squall_strength = other.squall_strength;
            assert_eq!(flow.rain_x(), -left.rain_x());
            assert_eq!(flow.fog_x(), calm.fog_x());
            saw_squall |= (flow.rain_x() - calm.rain_x()).abs() > 1.;
        }
        assert!(saw_squall);
    }
}
