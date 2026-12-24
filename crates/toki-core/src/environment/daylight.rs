use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DayPart {
    Morning,
    Lunchtime,
    Afternoon,
    Night,
}

impl DayPart {
    pub const ALL: [Self; 4] = [Self::Morning, Self::Lunchtime, Self::Afternoon, Self::Night];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Daylight {
    pub time: DayPart,
    #[serde(default = "default_fade")]
    pub fade_ticks: u16,
}
fn default_fade() -> u16 {
    120
}

impl DayPart {
    pub fn minute(self) -> u16 {
        match self {
            Self::Morning => 480,
            Self::Lunchtime => 720,
            Self::Afternoon => 960,
            Self::Night => 1320,
        }
    }

    fn tint(self) -> [f32; 3] {
        match self {
            // Linear-light exposures. Keep the warm dawn distinct from both
            // neutral noon and the brighter amber light of the afternoon.
            Self::Morning => [0.56, 0.38, 0.36],
            Self::Lunchtime => [1.; 3],
            Self::Afternoon => [1.05, 0.69, 0.47],
            Self::Night => [0.015, 0.028, 0.085],
        }
    }
}

/// A cyclic, linear-light curve. Clock progression belongs to the caller.
pub fn daylight_at(minute: u16) -> [f32; 3] {
    let mut time = minute % 1440;
    let parts = DayPart::ALL;
    if time < parts[0].minute() {
        time += 1440;
    }
    let i = parts.partition_point(|part| part.minute() <= time) - 1;
    let a = parts[i];
    let b = parts[(i + 1) % parts.len()];
    let span = (b.minute() + 1440 - a.minute()) % 1440;
    let t = f32::from(time - a.minute()) / f32::from(span);
    blend(a.tint(), b.tint(), t)
}

pub(super) fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
