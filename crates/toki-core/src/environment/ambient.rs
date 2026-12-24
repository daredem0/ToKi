use super::{daylight::blend, daylight_at, DayPart, Daylight};
use crate::lighting::{SceneLighting, Style};

type Rgb = [f32; 3];

#[derive(Debug, Clone)]
struct Transition {
    start: u32,
    duration: u16,
    lit: [Rgb; Style::ALL.len()],
    unlit: Rgb,
}

impl Transition {
    fn active(&self, tick: u32) -> bool {
        tick.wrapping_sub(self.start) < u32::from(self.duration)
    }
}

#[derive(Default, Debug, Clone)]
pub(crate) struct AmbientState {
    authored: Option<Daylight>,
    time: Option<DayPart>,
    direct: Option<Rgb>,
    transition: Option<Transition>,
    style_override: bool,
}

impl AmbientState {
    pub fn new(authored: Option<Daylight>) -> Self {
        Self {
            authored,
            time: authored.map(|d| d.time),
            ..Default::default()
        }
    }
    pub fn source(&self) -> String {
        if self.direct.is_some() {
            return "Ambient override".into();
        }
        self.time
            .map_or_else(|| "Scene lighting".into(), |part| format!("{part:?}"))
    }
    pub fn daylight_active(&self, tick: u32) -> bool {
        self.time.is_some()
            || self
                .transition
                .as_ref()
                .is_some_and(|t| t.active(tick) && self.direct.is_none())
    }
    fn begin(&mut self, scene: &SceneLighting, tick: u32, duration: u16) {
        self.transition = (duration > 0).then(|| Transition {
            start: tick,
            duration,
            lit: std::array::from_fn(|i| self.sample(scene, Style::ALL[i], tick, true)),
            unlit: self.sample(scene, Style::Original, tick, false),
        });
    }
    pub fn set_time(
        &mut self,
        time: Option<DayPart>,
        fade: Option<u16>,
        scene: &SceneLighting,
        tick: u32,
    ) {
        let time = time.or(self.authored.map(|d| d.time));
        if self.direct.is_none() && self.time == time && fade != Some(0) {
            return;
        }
        self.begin(
            scene,
            tick,
            fade.unwrap_or_else(|| self.authored.map_or(120, |d| d.fade_ticks)),
        );
        self.direct = None;
        self.time = time;
    }
    pub fn set_direct(&mut self, scene: &SceneLighting, tick: u32, duration: u16, to: Rgb) {
        self.begin(scene, tick, duration);
        self.direct = Some(to);
    }
    pub fn change_style(&mut self) {
        self.style_override = true;
        if self.direct.take().is_some() {
            self.transition = None;
        }
    }
    pub fn sample(&self, scene: &SceneLighting, style: Style, tick: u32, lit: bool) -> Rgb {
        let target = self.target(scene, style, tick, lit);
        let Some(f) = self.transition.as_ref().filter(|t| t.active(tick)) else {
            return target;
        };
        let from = if lit { f.lit[style as usize] } else { f.unlit };
        blend(
            from,
            target,
            tick.wrapping_sub(f.start) as f32 / f32::from(f.duration),
        )
    }
    fn target(&self, scene: &SceneLighting, style: Style, tick: u32, lit: bool) -> Rgb {
        if !lit && self.time.is_none() {
            return [1.; 3];
        }
        if let Some(rgb) = self.direct {
            return rgb;
        }
        let base = if !lit {
            [1.; 3]
        } else if self.style_override {
            style.ambient().linear()
        } else {
            scene.ambient.unwrap_or_else(|| style.ambient()).linear()
        };
        if let Some(time) = self.time {
            let tint = daylight_at(time.minute());
            return std::array::from_fn(|i| base[i] * tint[i]);
        }
        if scene.day_ticks == 0 {
            return base;
        }
        let phase = (tick % scene.day_ticks) as f32 / scene.day_ticks as f32;
        base.map(|v| v * (0.62 + 0.38 * (phase * std::f32::consts::TAU).cos()))
    }
}
