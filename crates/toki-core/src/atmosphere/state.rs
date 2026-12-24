//! Independent scene controls. Commands are resolved on the visual tick clock.
use super::{flow::Flow, wind::burst, Atmosphere, AtmosphereCommand, Channel};
use crate::lighting::Weather;

#[derive(Debug, Clone, Copy)]
struct Level {
    authored: (bool, u8),
    enabled: bool,
    intensity: u8,
    from: f32,
    duration: u16,
    elapsed: u16,
}

impl Level {
    fn new(enabled: bool, intensity: u8) -> Self {
        Self {
            authored: (enabled, intensity),
            enabled,
            intensity,
            from: 0.,
            duration: 0,
            elapsed: 0,
        }
    }

    fn current(self) -> f32 {
        let target = if self.enabled {
            f32::from(self.intensity) / 100.
        } else {
            0.
        };
        if self.elapsed >= self.duration {
            return target;
        }
        self.from + (target - self.from) * f32::from(self.elapsed) / f32::from(self.duration)
    }

    fn set(&mut self, enabled: Option<bool>, intensity: Option<u8>, duration: u16) {
        let enabled = enabled.unwrap_or(self.enabled);
        let intensity = intensity.unwrap_or(self.intensity);
        if (enabled, intensity) == (self.enabled, self.intensity)
            && (duration != 0 || self.duration == 0)
        {
            return;
        }
        self.from = self.current();
        self.enabled = enabled;
        self.intensity = intensity;
        self.elapsed = 0;
        self.duration = duration;
    }
}

#[derive(Debug, Clone, Copy)]
struct Pulse {
    elapsed: u16,
    ticks: u16,
    strength: u8,
}

impl Pulse {
    fn sample(self) -> (f32, f32) {
        let (distance, speed) = burst(f32::from(self.elapsed), f32::from(self.ticks), 0.);
        let gain = f32::from(self.strength) / 100.;
        (distance * gain, speed * gain)
    }
}

#[derive(Debug, Clone)]
pub struct AtmosphereState {
    pub(super) flow: Flow,
    pub(super) settings: Atmosphere,
    levels: [Level; Channel::ALL.len()],
    pulse: Option<Pulse>,
    wind_muted: bool,
}

impl AtmosphereState {
    pub fn new(mut settings: Atmosphere) -> Self {
        let levels = Channel::ALL.map(|ch| {
            let (enabled, intensity) = settings.controls(ch);
            Level::new(*enabled, *intensity)
        });
        let flow = Flow::new(
            settings.seed,
            &settings.wind,
            levels[Channel::Wind as usize].current(),
        );
        Self {
            settings,
            levels,
            flow,
            pulse: None,
            wind_muted: false,
        }
    }

    // On a live F2 change keep the integrated displacement, even while the
    // new wind contribution is zero. A fresh visit starts with still air.
    pub(crate) fn mute_wind(&mut self, muted: bool, entering: bool) {
        if muted && !self.wind_muted && entering {
            self.flow = Flow::new(self.settings.seed, &self.settings.wind, 0.);
        }
        self.wind_muted = muted;
    }

    pub(super) fn sampled_flow(
        &self,
        prefs: &crate::lighting::LightingPreferences,
    ) -> Option<&Flow> {
        // A preview-only mute samples a calm scene at any requested tick.
        (self.wind_muted || !prefs.suppressed[Channel::Wind as usize]).then_some(&self.flow)
    }

    pub(super) fn overridden(&self, channel: Channel) -> bool {
        let level = self.levels[channel as usize];
        level.authored != (level.enabled, level.intensity)
    }

    pub fn level(&self, channel: Channel) -> f32 {
        self.levels[channel as usize].current()
    }

    pub(super) fn track_alpha(&self, channel: Channel, index: usize, age: f32, count: f32) -> f32 {
        let level = self.levels[channel as usize];
        if level.enabled {
            return (level.current() * count - index as f32).clamp(0., 1.);
        }
        // During a fade out no newly born flight may enter the layer.
        if age * 60. < f32::from(level.elapsed) || level.from == 0. {
            return 0.;
        }
        (level.from * count - index as f32).clamp(0., 1.) * level.current() / level.from
    }

    /// A legacy weather change owns just these three channels.
    pub(crate) fn preset(&mut self, weather: Weather) {
        let mut preset = Atmosphere::from_weather(weather);
        for ch in [Channel::Rain, Channel::Fog, Channel::Lightning] {
            let (enabled, intensity) = preset.controls(ch);
            self.levels[ch as usize].set(Some(*enabled), enabled.then_some(*intensity), 0);
        }
    }

    pub fn apply(&mut self, command: AtmosphereCommand) -> bool {
        if command.validate().is_err() {
            return false;
        }
        let channel = command.channel();
        let level = &mut self.levels[channel as usize];
        match command {
            AtmosphereCommand::Set {
                enabled,
                intensity,
                fade_ticks,
                ..
            } => level.set(enabled, intensity, fade_ticks),
            AtmosphereCommand::Reset { fade_ticks, .. } => {
                let (enabled, intensity) = level.authored;
                level.set(Some(enabled), Some(intensity), fade_ticks);
            }
            AtmosphereCommand::Gust { strength, ticks } => {
                if !level.enabled || level.intensity == 0 {
                    return false;
                }
                if let Some(p) = self
                    .pulse
                    .as_mut()
                    .filter(|p| (p.strength, p.ticks) == (strength, ticks))
                {
                    // The speed curve is symmetric. Refresh a fading pulse on
                    // its rising side at exactly the same speed.
                    p.elapsed = p.elapsed.min(p.ticks - p.elapsed);
                } else {
                    self.pulse = Some(Pulse {
                        elapsed: 0,
                        ticks,
                        strength,
                    });
                }
            }
        }
        if channel == Channel::Wind && (!level.enabled || level.intensity == 0) {
            self.pulse = None;
        }
        true
    }

    #[cfg(test)]
    fn pulse_speed(&self) -> f32 {
        self.pulse.map_or(0., |p| p.sample().1)
    }

    pub fn advance(&mut self) {
        for level in &mut self.levels {
            level.elapsed = level.elapsed.saturating_add(1);
        }
        let mut push = 0.;
        if let Some(p) = &mut self.pulse {
            let before = p.sample().0;
            p.elapsed += 1;
            push = p.sample().0 - before;
            if p.elapsed == p.ticks {
                self.pulse = None;
            }
        }
        let strength = if self.wind_muted {
            0.
        } else {
            self.level(Channel::Wind)
        };
        self.flow.advance(&self.settings.wind, strength, push);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atmosphere::Channel::*;

    fn set(
        channel: Channel,
        enabled: Option<bool>,
        intensity: Option<u8>,
        fade_ticks: u16,
    ) -> AtmosphereCommand {
        AtmosphereCommand::Set {
            channel,
            enabled,
            intensity,
            fade_ticks,
        }
    }

    #[test]
    fn channels_are_independent_for_every_combination_and_reset() {
        for mask in 0..32 {
            let mut state = AtmosphereState::new(Atmosphere::default());
            for ch in [Wind, Rain, Fog, Leaves, Embers] {
                state.apply(set(ch, Some(mask & (1 << ch as u8) != 0), Some(80), 0));
            }
            for ch in [Wind, Rain, Fog, Leaves, Embers] {
                assert_eq!(state.level(ch) > 0., mask & (1 << ch as u8) != 0);
                state.apply(AtmosphereCommand::Reset {
                    channel: ch,
                    fade_ticks: 0,
                });
                assert_eq!(state.level(ch), 0.);
            }
        }
    }

    #[test]
    fn repeated_fade_reaches_target_interrupt_starts_here_and_off_remembers() {
        let mut state = AtmosphereState::new(Atmosphere::default());
        let target = set(Rain, Some(true), Some(80), 10);
        for _ in 0..5 {
            state.apply(target);
            state.advance();
        }
        assert!((state.level(Rain) - 0.4).abs() < 0.001);
        state.apply(set(Rain, None, Some(60), 4));
        for _ in 0..2 {
            state.advance();
        }
        assert!((state.level(Rain) - 0.5).abs() < 0.001);
        state.apply(set(Rain, Some(false), None, 2));
        state.advance();
        assert_eq!(state.level(Rain), 0.25);
        state.advance();
        assert_eq!(state.level(Rain), 0.);
        state.apply(set(Rain, Some(true), None, 0));
        assert_eq!(state.level(Rain), 0.6);
    }

    #[test]
    fn old_environment_presets_leave_wind_and_particles_untouched() {
        let mut state = AtmosphereState::new(Atmosphere::default());
        for ch in [Wind, Leaves, Embers] {
            state.apply(set(ch, Some(true), Some(42), 0));
        }
        state.preset(Weather::Storm);
        for ch in [Rain, Fog, Lightning] {
            assert!(state.level(ch) > 0.);
        }
        state.preset(Weather::Clear);
        for ch in [Rain, Fog, Lightning] {
            assert_eq!(state.level(ch), 0.);
        }
        for ch in [Wind, Leaves, Embers] {
            assert_eq!(state.level(ch), 0.42);
        }
    }

    #[test]
    fn a_gust_is_bounded_and_cancelled_when_wind_is_disabled() {
        let mut state = AtmosphereState::new(Atmosphere::default());
        let cmd = AtmosphereCommand::Gust {
            strength: 100,
            ticks: 84,
        };
        assert!(!state.apply(cmd));
        state.apply(set(Wind, Some(true), None, 0));
        for _ in 0..42 {
            assert!(state.apply(cmd));
            state.advance();
        }
        assert!(state.pulse_speed() > 0.99);
        for _ in 0..23 {
            state.advance();
        }
        let falling = state.pulse_speed();
        state.apply(cmd);
        assert!((state.pulse_speed() - falling).abs() < 0.001);
        for _ in 0..23 {
            state.advance();
        }
        assert!(
            state.pulse_speed() > 0.99,
            "renew the gust without a discontinuity"
        );
        state.apply(set(Wind, Some(false), None, 0));
        assert_eq!(state.pulse_speed(), 0.);
        state.apply(set(Wind, Some(true), None, 0));
        assert_eq!(state.pulse_speed(), 0.);
    }
}
