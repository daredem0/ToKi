use std::time::{Duration, Instant};

use toki_core::{TimingSystem, DEFAULT_TIMESTEP_MS};
use winit::event::WindowEvent;

/// Preserve the runtime's existing catch-up budget for ordinary frame jitter.
const MAX_FIXED_STEPS: u32 = 11;

#[derive(Debug, Default)]
pub(super) struct TickCoordinator {
    fixed: TimingSystem,
    last_delta: Option<Instant>,
    unfocused: bool,
    occluded: bool,
}

impl TickCoordinator {
    pub(super) fn paused(&self) -> bool {
        self.unfocused || self.occluded
    }

    pub(super) fn reset_clocks(&mut self) {
        self.fixed.reset();
        self.last_delta = None;
    }

    /// Return true only on entry to or exit from an automatic pause.
    pub(super) fn update_window_activity(
        &mut self,
        event: &WindowEvent,
        editor_controlled: bool,
    ) -> bool {
        // Inspect, Record and Replay poll editor commands from their fixed ticks.
        if editor_controlled {
            return false;
        }
        let was_paused = self.paused();
        match event {
            WindowEvent::Focused(focused) => self.unfocused = !focused,
            WindowEvent::Occluded(occluded) => self.occluded = *occluded,
            _ => return false,
        }
        if was_paused && !self.paused() {
            self.reset_clocks();
        }
        was_paused != self.paused()
    }

    fn max_gap(&self) -> Duration {
        self.fixed.timestep() * MAX_FIXED_STEPS
    }

    pub(super) fn fixed_steps(&mut self, now: Instant) -> usize {
        self.fixed.update_bounded(now, self.max_gap()).count()
    }

    pub(super) fn next_delta_ms(&mut self, now: Instant) -> f32 {
        self.last_delta
            .replace(now)
            .map(|last| now.duration_since(last))
            .filter(|&dt| dt <= self.max_gap())
            .map_or(DEFAULT_TIMESTEP_MS, |dt| dt.as_secs_f32() * 1000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use WindowEvent::{Focused, Occluded};

    #[test]
    fn fixed_steps_preserve_fractional_time_and_discard_stalls() {
        let mut clock = TickCoordinator::default();
        let step = clock.fixed.timestep();
        let start = Instant::now() + Duration::from_secs(3);
        assert_eq!(clock.fixed_steps(start), 1);
        assert_eq!(clock.fixed_steps(start + step / 2), 0);
        assert_eq!(clock.fixed_steps(start + step), 1);
        let last = start + step * 12;
        assert_eq!(clock.fixed_steps(last), 11);
        assert_eq!(clock.fixed_steps(last + step / 2), 0);

        let after = last + Duration::from_secs(3);
        assert_eq!(clock.fixed_steps(after), 1);
        assert_eq!(clock.fixed_steps(after), 0);
        assert_eq!(clock.fixed_steps(after + step - Duration::from_nanos(1)), 0);
        assert_eq!(clock.fixed_steps(after + step), 1);
    }

    #[test]
    fn delta_steps_discard_stalls_without_distorting_the_next_sample() {
        let mut clock = TickCoordinator::default();
        let mut now = Instant::now();
        for (elapsed, expected) in [
            (0, DEFAULT_TIMESTEP_MS),
            (8, 8.0),
            (90, 90.0),
            (3000, DEFAULT_TIMESTEP_MS),
            (8, 8.0),
        ] {
            now += Duration::from_millis(elapsed);
            assert!((clock.next_delta_ms(now) - expected).abs() < 0.001);
        }
    }

    #[test]
    fn resume_requires_focus_and_visibility_in_either_order() {
        for [first, second, third, last] in [
            [
                Focused(false),
                Occluded(true),
                Focused(true),
                Occluded(false),
            ],
            [
                Occluded(true),
                Focused(false),
                Occluded(false),
                Focused(true),
            ],
        ] {
            let mut clock = TickCoordinator::default();
            let start = Instant::now() + Duration::from_secs(1);
            clock.fixed_steps(start);
            clock.fixed_steps(start + Duration::from_millis(12));
            clock.next_delta_ms(start);
            assert!(clock.update_window_activity(&first, false));
            assert!(!clock.update_window_activity(&second, false));
            assert!(!clock.update_window_activity(&third, false));
            assert!(clock.paused());
            assert!(clock.update_window_activity(&last, false));
            assert!(!clock.paused());
            assert_eq!(clock.fixed.accumulator(), Duration::ZERO);
            assert_eq!(
                clock.next_delta_ms(start + Duration::from_millis(40)),
                DEFAULT_TIMESTEP_MS
            );
            assert!(!clock.update_window_activity(&last, false));
            assert!(clock.last_delta.is_some());
        }
    }

    #[test]
    fn editor_controlled_sessions_remain_responsive() {
        let mut clock = TickCoordinator::default();
        for event in [
            Focused(false),
            Occluded(true),
            Focused(true),
            Occluded(false),
        ] {
            assert!(!clock.update_window_activity(&event, true));
            assert!(!clock.paused());
        }
    }
}
