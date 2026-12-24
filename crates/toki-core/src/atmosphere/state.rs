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
    pub(super) storm: Option<super::storm::Schedule>,
    lightning_explicit: bool,
    pub(crate) thunder: Vec<super::ThunderEvent>,
    master: Level,
    levels: [Level; Channel::ALL.len()],
    pulse: Option<Pulse>,
    wind_muted: bool,
}

impl AtmosphereState {
    pub fn new(mut settings: Atmosphere) -> Self {
        let levels = Channel::ALL.map(|ch| {
            if settings.storm.is_none() {
                match ch {
                    Channel::Thunder => {
                        return Level::new(false, super::Storm::default().frequency)
                    }
                    Channel::Rumble => return Level::new(false, super::Storm::default().gain),
                    _ => {}
                }
            }
            let (enabled, intensity) = settings.controls(ch);
            Level::new(*enabled, *intensity)
        });
        let flow = Flow::new(
            settings.seed,
            &settings.wind,
            if settings.disabled {
                0.
            } else {
                levels[Channel::Wind as usize].current()
            },
        );
        Self {
            storm: settings
                .storm
                .as_ref()
                .map(|_| super::storm::Schedule::new(settings.seed)),
            lightning_explicit: false,
            thunder: vec![],
            master: Level::new(!settings.disabled, 100),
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
        self.master.authored.0 != self.master.enabled
            || level.authored != (level.enabled, level.intensity)
    }

    pub fn level(&self, channel: Channel) -> f32 {
        self.levels[channel as usize].current() * self.master.current()
    }

    /// Frequency controls automatic strikes. A scripted strike needs only the switch.
    pub(super) fn thunder_enabled(&self) -> bool {
        self.master.enabled && self.levels[Channel::Thunder as usize].enabled
    }

    pub(super) fn track_alpha(&self, channel: Channel, index: usize, age: f32, count: f32) -> f32 {
        let level = self.levels[channel as usize];
        if level.enabled {
            return (level.current() * count - index as f32).clamp(0., 1.) * self.master.current();
        }
        // During a fade out no newly born flight may enter the layer.
        if age * 60. < f32::from(level.elapsed) || level.from == 0. {
            return 0.;
        }
        (level.from * count - index as f32).clamp(0., 1.) * self.level(channel) / level.from
    }

    /// A legacy weather change owns just these three channels.
    pub(crate) fn preset(&mut self, weather: Weather) {
        self.lightning_explicit = true;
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
        use AtmosphereCommand::*;
        match command {
            SetWeather {
                enabled,
                fade_ticks,
            } => {
                if !enabled && self.master.enabled {
                    self.cancel_storm();
                }
                self.master.set(Some(enabled), None, fade_ticks);
            }
            Set {
                channel,
                enabled,
                intensity,
                fade_ticks,
            } => {
                if channel == Channel::Thunder && enabled == Some(true) && self.storm.is_none() {
                    self.storm = Some(super::storm::Schedule::new(self.settings.seed));
                    if !self.lightning_explicit {
                        self.levels[Channel::Lightning as usize].set(Some(true), None, 0);
                    }
                }
                if channel == Channel::Lightning && enabled.is_some() {
                    self.lightning_explicit = true;
                }
                self.change(channel, enabled, intensity, fade_ticks);
            }
            Reset {
                channel,
                fade_ticks,
            } => {
                let (on, amount) = self.levels[channel as usize].authored;
                self.change(channel, Some(on), Some(amount), fade_ticks);
                if channel == Channel::Lightning {
                    self.lightning_explicit = false;
                }
                if channel == Channel::Thunder && self.settings.storm.is_none() {
                    self.storm = None;
                    if !self.lightning_explicit {
                        self.levels[Channel::Lightning as usize].set(
                            Some(self.settings.lightning.enabled),
                            None,
                            0,
                        );
                    }
                }
            }
            Gust { strength, ticks } => return self.gust(strength, ticks),
            TriggerStrike => return self.trigger_strike(),
            SetTime { .. } | ResetTime { .. } => return false,
        }
        true
    }

    fn change(
        &mut self,
        channel: Channel,
        enabled: Option<bool>,
        intensity: Option<u8>,
        duration: u16,
    ) {
        let level = &mut self.levels[channel as usize];
        let active =
            |level: &Level| level.enabled && (channel == Channel::Thunder || level.intensity > 0);
        let was_enabled = active(level);
        level.set(enabled, intensity, duration);
        if was_enabled && !active(level) {
            match channel {
                Channel::Wind => self.pulse = None,
                Channel::Thunder => self.cancel_storm(),
                Channel::Rumble => self.thunder.push(super::ThunderEvent::Cancel),
                _ => {}
            }
        }
    }

    fn gust(&mut self, strength: u8, ticks: u16) -> bool {
        let level = self.levels[Channel::Wind as usize];
        if !self.master.enabled || !level.enabled || level.intensity == 0 {
            return false;
        }
        if let Some(p) = self
            .pulse
            .as_mut()
            .filter(|p| (p.strength, p.ticks) == (strength, ticks))
        {
            // Move a fading pulse to the same speed on its rising side.
            p.elapsed = p.elapsed.min(p.ticks - p.elapsed);
        } else {
            self.pulse = Some(Pulse {
                elapsed: 0,
                ticks,
                strength,
            });
        }
        true
    }

    fn cancel_storm(&mut self) {
        if let Some(schedule) = &mut self.storm {
            schedule.reset();
            self.thunder.push(super::ThunderEvent::Cancel);
        }
    }

    fn trigger_strike(&mut self) -> bool {
        if !self.thunder_enabled() {
            return false;
        }
        let gain = if self.levels[Channel::Rumble as usize].enabled {
            self.level(Channel::Rumble)
        } else {
            0.
        };
        let Some(schedule) = self.storm.as_mut() else {
            return false;
        };
        let sounds = self
            .settings
            .storm
            .as_ref()
            .map_or(&[][..], |s| s.sounds.as_slice());
        if let Some(cue) = schedule.strike(sounds, self.settings.audio.thunder.as_ref(), gain) {
            self.thunder.push(cue);
        }
        true
    }

    pub(crate) fn wind_history(&self) -> Vec<f32> {
        self.flow.history()
    }
    #[cfg(test)]
    fn pulse_speed(&self) -> f32 {
        self.pulse.map_or(0., |p| p.sample().1)
    }

    pub fn advance(&mut self) {
        for level in self.levels.iter_mut().chain([&mut self.master]) {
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
        let frequency = self.level(Channel::Thunder);
        if self.master.enabled && self.storm.as_mut().is_some_and(|s| s.advance(frequency)) {
            self.trigger_strike();
        }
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
        for mask in 0..(1 << Channel::ALL.len()) {
            let mut state = AtmosphereState::new(Atmosphere {
                storm: Some(crate::atmosphere::Storm {
                    rumble: false,
                    ..Default::default()
                }),
                ..Default::default()
            });
            for ch in Channel::ALL {
                state.apply(set(ch, Some(mask & (1 << ch as u8) != 0), Some(80), 0));
            }
            for ch in Channel::ALL {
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
