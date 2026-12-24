//! Analytically integrated Watchtower fronts. See LICENSE-DIFFICILE.
use super::smooth;
use std::collections::VecDeque;

// Cover the longest flight, the lee delay, and the cinder's airflow lookback.
const HISTORY: f32 = 22.0;
const MIN_LONG_GUST: f32 = 12.0;
const MAX_GUST: f32 = 18.0;
const MAX_SQUALL: f32 = 8.0;
const ORDINARY_PEAK: f32 = 13.5;
pub(super) const LEE_DELAY: f32 = 0.24;

#[derive(Debug, Clone)]
pub(super) struct Wind {
    gusts: VecDeque<Gust>,
    next_start: f32,
    seed: u64,
    next_squall: f32,
    interval_scale: f32,
    squall_seed: u64,
    squalls: [Option<Gust>; 2],
}

#[derive(Debug, Clone)]
struct Gust {
    start: f32,
    duration: f32,
    hold: f32,
    travel: f32,
    vx: f32,
    vy: f32,
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Air {
    pub(super) drift: f32,
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) vx: f32,
    pub(super) vy: f32,
}

impl Air {
    fn scaled(self, gain: f32) -> Self {
        Self {
            x: self.x * gain,
            y: self.y * gain,
            vx: self.vx * gain,
            vy: self.vy * gain,
            ..self
        }
    }

    pub(super) fn lerp(self, other: Self, weight: f32) -> Self {
        let mix = |from, to| from + (to - from) * weight;
        Self {
            drift: mix(self.drift, other.drift),
            x: mix(self.x, other.x),
            y: mix(self.y, other.y),
            vx: mix(self.vx, other.vx),
            vy: mix(self.vy, other.vy),
        }
    }
}

impl Wind {
    pub(super) fn prevailing_x(&self, time: f32) -> f32 {
        const WINDOW: f32 = 8.0;
        let since = time - WINDOW;
        let mut distance = 0.0;
        // Integrate ordinary wind over the window; ground-level squalls don't move cloud banks.
        for gust in &self.gusts {
            if gust.start >= time {
                break;
            }
            if gust.start + gust.duration <= since {
                continue;
            }
            let travel_at = |clock| {
                let age = clock - gust.start;
                if age <= 0.0 {
                    0.0
                } else if age >= gust.duration {
                    gust.travel
                } else {
                    burst(age, gust.duration, gust.hold).0
                }
            };
            distance += gust.vx * (travel_at(time) - travel_at(since));
        }
        distance / WINDOW
    }

    pub(super) fn seeded(seed: u64) -> Self {
        let squall_seed = next_weather(seed ^ 0xa076_1d64_78bd_642f);
        Self {
            gusts: VecDeque::with_capacity(112),
            next_start: -HISTORY - MAX_GUST,
            seed,
            interval_scale: 1.,
            next_squall: 7.0 + 4.0 * weather_roll(squall_seed, 48),
            squall_seed,
            squalls: [None, None],
        }
    }

    pub(super) fn with_frequency(seed: u32, frequency: u8) -> Self {
        let mut wind = Self::seeded(seed.into());
        wind.interval_scale = if frequency == 0 {
            f32::INFINITY
        } else {
            50. / f32::from(frequency)
        };
        wind.next_squall *= wind.interval_scale;
        wind
    }

    /// Keep sub-tick precision in long sessions without restarting the front sequence.
    pub(super) fn rebase(&mut self, seconds: f32) {
        self.next_start -= seconds;
        self.next_squall -= seconds;
        for g in self
            .gusts
            .iter_mut()
            .chain(self.squalls.iter_mut().flatten())
        {
            g.start -= seconds;
        }
    }

    pub(super) fn advance(&mut self, time: f32) {
        let cutoff = time - HISTORY;
        if self.next_start < cutoff - MAX_GUST {
            // After a long suspension, nothing still visible needs the skipped weather.
            self.gusts.clear();
            self.next_start = cutoff - MAX_GUST;
        }
        if self.next_squall + MAX_SQUALL < cutoff {
            self.schedule_squall_after(time);
            self.squalls = [None, None];
        }
        let deadline = time + LEE_DELAY;
        // Generate enough ordinary wind to align any due squall at its peak.
        let horizon = if self.next_squall <= deadline {
            deadline + MAX_SQUALL / 2.0
        } else {
            deadline
        };
        while self
            .gusts
            .front()
            .is_some_and(|g| g.start + g.duration <= cutoff)
        {
            self.gusts.pop_front();
        }
        while self.next_start <= horizon {
            self.schedule_front();
        }
        while self.next_squall <= deadline {
            self.start_squall();
        }
    }

    fn schedule_front(&mut self) {
        self.seed = next_weather(self.seed);
        let roll = |shift| weather_roll(self.seed, shift);
        let length = roll(0);
        let duration = if length < 0.75 {
            0.95 + 3.2 * (length / 0.75).powi(2)
        } else {
            MIN_LONG_GUST + (MAX_GUST - MIN_LONG_GUST) * ((length - 0.75) / 0.25)
        };
        // A long push can be gentle; a short squall can still hit hard.
        let peak = 1.9 + (ORDINARY_PEAK - 1.9) * roll(12);
        let direction = if roll(24) < 0.17 { -0.85 } else { 1.0 };
        let crosswind = 3.4 * (roll(36) - 0.5);
        let spacing = if duration >= MIN_LONG_GUST {
            // Leave room for the long push to develop before the next front.
            0.58 + 0.25 * roll(48)
        } else {
            0.42 + 0.43 * roll(48)
        };
        let hold = 0.76 * smooth((duration - 3.0) / 3.0);
        self.gusts.push_back(Gust {
            start: self.next_start,
            duration,
            hold,
            travel: burst(duration, duration, hold).0,
            vx: direction * peak,
            vy: crosswind,
        });
        // The next front arrives before the previous one has completely eased out.
        self.next_start += duration * spacing;
    }

    fn schedule_squall_after(&mut self, time: f32) {
        self.squall_seed = next_weather(self.squall_seed);
        self.next_squall =
            time + (25.0 + 19.0 * weather_roll(self.squall_seed, 48)) * self.interval_scale;
    }

    fn start_squall(&mut self) {
        let start = self.next_squall;
        let duration = 1.0 + (MAX_SQUALL - 1.0) * weather_roll(self.squall_seed, 0);
        let prevailing = self.sample_ordinary(start + duration / 2.0);
        // Reinforce the prevailing direction so an ordinary front cannot cancel the burst.
        let direction = (prevailing.vx + 1.8).signum();
        let peak = 58.0 + 8.0 * weather_roll(self.squall_seed, 12);
        let hold = 0.76 * smooth((duration - 3.0) / 3.0);
        // A long squall can still contribute to old embers when the next one starts.
        self.squalls[1] = self.squalls[0].take();
        self.squalls[0] = Some(Gust {
            start,
            duration,
            hold,
            travel: burst(duration, duration, hold).0,
            vx: direction * peak,
            vy: 5.0 * (weather_roll(self.squall_seed, 24) - 0.5),
        });
        self.schedule_squall_after(start);
    }

    #[cfg(test)]
    pub(super) fn sample(&self, time: f32) -> Air {
        self.scaled(time, 1., 1.)
    }

    pub(super) fn scaled(&self, time: f32, ordinary: f32, squall: f32) -> Air {
        let mut air = self.sample_ordinary(time).scaled(ordinary);
        let mut extra = Air::default();
        for gust in self.squalls.iter().flatten() {
            if gust.start < time {
                gust.add_at(time, &mut extra);
            }
        }
        air.x += extra.x * squall;
        air.y += extra.y * squall;
        air.vx += extra.vx * squall;
        air.vy += extra.vy * squall;
        air
    }

    fn sample_ordinary(&self, time: f32) -> Air {
        let mut air = Air::default();
        for gust in &self.gusts {
            if gust.start >= time {
                break;
            }
            gust.add_at(time, &mut air);
        }
        air
    }
}

impl Gust {
    fn add_at(&self, time: f32, air: &mut Air) {
        let elapsed = time - self.start;
        let (offset, speed) = if elapsed >= self.duration {
            (self.travel, 0.0)
        } else {
            burst(elapsed, self.duration, self.hold)
        };
        air.x += self.vx * offset;
        air.y += self.vy * offset;
        air.vx += self.vx * speed;
        air.vy += self.vy * speed;
    }
}

fn next_weather(seed: u64) -> u64 {
    seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1)
}

fn weather_roll(seed: u64, shift: u32) -> f32 {
    ((seed >> shift) & 0xfff) as f32 / 4095.0
}

// Integrate an eased pulse; its velocity and acceleration reach zero at both ends.
pub(super) fn burst(time: f32, duration: f32, hold: f32) -> (f32, f32) {
    let time = time.clamp(0.0, duration);
    let phase = time / duration;
    let phase_sq = phase * phase;
    let remaining = 1.0 - phase;
    let bell_travel = duration / 1.875 * phase_sq * phase * (10.0 + phase * (6.0 * phase - 15.0));
    let bell_speed = 16.0 * phase_sq * remaining * remaining;
    if hold == 0.0 {
        return (bell_travel, bell_speed);
    }

    // Feather a sustained push into the bell. It swells instead of flatlining at its peak.
    let attack = 0.21 * duration;
    let release = 0.31 * duration;
    let tail = duration - time;
    let ramp_travel = |phase| phase * phase * phase * (1.0 - 0.5 * phase);
    let (travel, speed) = if time < attack {
        let phase = time / attack;
        (attack * ramp_travel(phase), smooth(phase))
    } else if tail < release {
        let phase = tail / release;
        (
            duration - 0.5 * (attack + release) - release * ramp_travel(phase),
            smooth(phase),
        )
    } else {
        (time - 0.5 * attack, 1.0)
    };
    (
        bell_travel + hold * (travel - bell_travel),
        bell_speed + hold * (speed - bell_speed),
    )
}

#[cfg(test)]
mod tests {
    use super::super::response::Grain;
    use super::*;

    #[test]
    fn cloud_wind_responds_to_an_ordinary_front_not_a_squall() {
        let mut wind = Wind::seeded(17);
        let gust = |duration, vx| Gust {
            start: 2.0,
            duration,
            hold: 0.0,
            travel: burst(duration, duration, 0.0).0,
            vx,
            vy: 0.0,
        };
        wind.squalls[0] = Some(gust(4.0, 65.0));
        assert!(wind.sample(4.0).vx > 40.0);
        assert!(wind.prevailing_x(4.0).abs() < f32::EPSILON);
        wind.gusts.push_back(gust(14.0, -10.0));
        assert!(wind.prevailing_x(12.0) < -4.0);
        assert!(wind.prevailing_x(26.0).abs() < f32::EPSILON);
    }

    #[test]
    fn cinders_accelerate_later_and_keep_moving_after_fine_sparks_slow() {
        let mut wind = Wind::seeded(17);
        let duration = 1.4;
        wind.gusts.push_back(Gust {
            start: 2.0,
            duration,
            hold: 0.0,
            travel: burst(duration, duration, 0.0).0,
            vx: 20.0,
            vy: 0.0,
        });
        let early = 2.45;
        let fine = Grain::Fine.sample(&wind, early);
        let cinder = Grain::Cinder.sample(&wind, early);
        assert!(cinder.x < 0.6 * fine.x && cinder.vx < 0.6 * fine.vx);

        let after = 3.52;
        let fine = Grain::Fine.sample(&wind, after);
        let cinder = Grain::Cinder.sample(&wind, after);
        let coast = Grain::Cinder.sample(&wind, after + 0.1);
        assert_eq!(fine.vx, 0.0);
        assert!(coast.x > cinder.x && coast.vx > 0.0);
        assert!((Grain::Cinder.sample(&wind, 4.3).x - fine.x).abs() < 0.001);
    }

    #[test]
    fn rare_squalls_drive_embers_at_least_three_times_faster_and_ease_off() {
        let mut shortest = f32::INFINITY;
        let mut longest = 0.0_f32;
        for seed in 0..24 {
            let mut wind = Wind::seeded(seed);
            let start = wind.next_squall;
            wind.advance(start - 1.0);
            let ordinary = wind.sample_ordinary(start - 1.0);
            assert_eq!(wind.sample(start - 1.0).vx, ordinary.vx);
            assert!(wind.squalls[0].is_none());

            wind.advance(start);
            let duration = wind.squalls[0].as_ref().expect("first squall").duration;
            assert!((1.0..=8.0).contains(&duration));
            shortest = shortest.min(duration);
            longest = longest.max(duration);
            assert!((25.0..=44.0).contains(&(wind.next_squall - start)));
            let peak = start + duration / 2.0;
            assert!((wind.sample(peak).vx + 1.8).abs() >= 3.0 * (ORDINARY_PEAK + 1.8));
            let onset = start + 0.015 * duration;
            let squall_speed = |time| (wind.sample(time).vx - wind.sample_ordinary(time).vx).abs();
            assert!(squall_speed(onset) < 0.018 * squall_speed(peak));

            let after = start + duration + 0.1;
            wind.advance(after);
            let ordinary = wind.sample_ordinary(after);
            assert_eq!(wind.sample(after).vx, ordinary.vx);
            assert_eq!(wind.sample(after).vy, ordinary.vy);
        }
        assert!(shortest < 2.0 && longest > 7.0, "{shortest} to {longest}");
    }

    #[test]
    fn a_new_squall_preserves_motion_from_its_predecessor() {
        let mut wind = Wind::seeded(17);
        wind.squalls[0] = Some(Gust {
            start: 0.0,
            duration: 8.0,
            hold: 0.76,
            travel: burst(8.0, 8.0, 0.76).0,
            vx: 62.0,
            vy: 0.0,
        });
        wind.next_squall = 27.0;
        // This ember was born near the end of the long squall and is still in flight.
        let displacement = |wind: &Wind| wind.sample(26.7).x - wind.sample(6.1).x;
        wind.advance(26.7);
        let before = displacement(&wind);
        wind.advance(26.8);
        assert!(wind.next_squall > 27.0);
        assert!((displacement(&wind) - before).abs() < 0.001);
    }

    #[test]
    fn strong_gusts_overtake_the_breeze_and_change_angle() {
        let mut wind = Wind::seeded(17);
        let mut headings = [false; 4];
        for tick in 0..700 {
            let time = tick as f32 * 0.1;
            wind.advance(time + 0.1);
            let (before, after) = (wind.sample(time), wind.sample(time + 0.1));
            let (dx, dy) = (after.x - before.x, after.y - before.y);
            headings[0] |= dx > 0.65;
            headings[1] |= dx < -0.28;
            headings[2] |= dy < -0.07;
            headings[3] |= dy > 0.07;
        }
        assert!(headings.into_iter().all(|seen| seen), "{headings:?}");
    }

    #[test]
    fn gust_eases_into_and_out_of_the_lull() {
        let speed = |time| burst(time, 1.65, 0.0).1;
        assert!(speed(0.03) < speed(0.825) * 0.01);
        assert!(speed(1.62) < speed(0.825) * 0.01);
        assert!(speed(0.5) > speed(0.25));
        assert!(speed(1.4) < speed(1.15));
    }

    #[test]
    fn gusts_overlap_with_irregular_spacing_and_length() {
        let mut wind = Wind::seeded(17);
        wind.advance(0.0);
        let mut shortest = f32::INFINITY;
        let mut longest = 0.0_f32;
        let mut smallest_gap = f32::INFINITY;
        let mut largest_gap = 0.0_f32;
        let mut previous: Option<(f32, f32)> = None;
        for gust in &wind.gusts {
            if let Some((start, duration)) = previous {
                let gap = gust.start - start;
                assert!(gap < duration, "a gust ended before the next front arrived");
                smallest_gap = smallest_gap.min(gap);
                largest_gap = largest_gap.max(gap);
            }
            shortest = shortest.min(gust.duration);
            longest = longest.max(gust.duration);
            previous = Some((gust.start, gust.duration));
        }
        assert!(longest > 2.0 * shortest);
        assert!(largest_gap > 1.8 * smallest_gap);
    }

    #[test]
    fn long_gusts_sustain_speed_and_short_gusts_can_hit_harder() {
        let mut wind = Wind::seeded(17);
        let mut gentle_long = f32::INFINITY;
        let mut strong_long = 0.0_f32;
        let mut fast_short = 0.0_f32;
        for second in 0..140 {
            wind.advance(second as f32);
            for gust in &wind.gusts {
                let peak = gust.vx.abs();
                if gust.duration >= 14.0 {
                    gentle_long = gentle_long.min(peak);
                    strong_long = strong_long.max(peak);
                } else if gust.duration < 2.0 {
                    fast_short = fast_short.max(peak);
                }
            }
        }
        assert!(strong_long > 11.0 && fast_short > gentle_long + 2.0);
        for tick in 35..=125 {
            let (_, speed) = burst(tick as f32 * 0.1, 16.0, 0.76);
            assert!(speed > 0.65, "long gust dropped at tick {tick}");
        }
    }

    // Recorded against the original sampler, before conversion to world pixels.
    #[test]
    fn watchtower_reference_sequence_includes_squall_reversal_and_history_expiry() {
        let mut wind = Wind::seeded(17);
        let mut tick = 0;
        for (end, vx, vy, dx, prevailing) in [
            (0, 1.93848, -1.38423, 0.48380, 1.76719),
            (480, 60.47369, -1.31562, 14.41876, 2.43675),
            (600, -7.64652, -0.46661, -1.80576, 1.05738),
            (1440, -5.01179, 1.37717, -1.24814, -8.63389),
            (2520, 11.85865, 0.15600, 2.98013, 11.22735),
            (7200, -0.20278, 1.24314, 0.05957, 5.56461),
        ] {
            while tick <= end {
                wind.advance(tick as f32 / 60.);
                tick += 1;
            }
            let t = end as f32 / 60.;
            let now = wind.sample(t);
            assert!((now.vx - vx).abs() < 0.001 && (now.vy - vy).abs() < 0.001);
            assert!((now.x - wind.sample(t - 0.25).x - dx).abs() < 0.001);
            assert!((wind.prevailing_x(t) - prevailing).abs() < 0.001);
        }
    }

    #[test]
    fn single_front_reproduces_measured_response_curve() {
        let mut wind = Wind::seeded(17);
        wind.gusts.push_back(Gust {
            start: 2.,
            duration: 1.4,
            hold: 0.,
            travel: burst(1.4, 1.4, 0.).0,
            vx: 20.,
            vy: 0.,
        });
        for (age, fine, heavy) in [
            (0.45, 15.2233, 5.9436),
            (0.7, 20., 11.5278),
            (1., 13.3278, 14.0282),
            (1.4, 0., 9.346),
            (2.18, 0., 0.),
        ] {
            assert!((Grain::Fine.sample(&wind, 2. + age).vx - fine).abs() < 0.001);
            assert!((Grain::Cinder.sample(&wind, 2. + age).vx - heavy).abs() < 0.001);
        }
        assert!((Grain::Cinder.sample(&wind, 4.18).x - 14.9333).abs() < 0.001);
    }
}
