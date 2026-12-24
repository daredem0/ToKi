use crate::lighting::{Color, Weather};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum Channel {
    Wind,
    Rain,
    Fog,
    Leaves,
    Embers,
    Clouds,
    Thunder,
    Rumble,
    Lightning,
}

impl Channel {
    pub const ALL: [Self; 9] = [
        Self::Wind,
        Self::Rain,
        Self::Fog,
        Self::Leaves,
        Self::Embers,
        Self::Clouds,
        Self::Thunder,
        Self::Rumble,
        Self::Lightning,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Left,
    Right,
}

impl Direction {
    pub(super) fn sign(self) -> f32 {
        match self {
            Self::Left => -1.,
            Self::Right => 1.,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeafPalette {
    Autumn,
    Green,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Depth {
    Mixed,
    Behind,
    Middle,
    Front,
}

/// A source or windbreak in native world pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub position: [i32; 2],
    pub size: [u32; 2],
}

// Each channel has one master level. The remaining fields describe its look.
macro_rules! channel {
    ($name:ident { $($field:ident: $ty:ty = $value:expr),+ $(,)? }) => {
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(default, deny_unknown_fields)]
        pub struct $name {
            pub enabled: bool,
            $(pub $field: $ty,)+
        }
        impl Default for $name {
            fn default() -> Self {
                Self {enabled:false, $($field:$value,)+}
            }
        }
    }
}

channel!(WindSettings {
    strength: u8 = 45,
    direction: Direction = Direction::Right,
    gustiness: u8 = 65,
    squall_frequency: u8 = 50,
    squall_strength: u8 = 45,
    windbreaks: Vec<Region> = vec![],
});
channel!(Rain {
    density: u8 = 80,
    wind_response: u8 = 75,
    tint: Color = Color([111, 137, 166]),
});
channel!(Fog {
    density: u8 = 35,
    wind_response: u8 = 65,
    color: Color = Color([149, 169, 196]),
    top: i32 = 0,
    height: u32 = 240,
    edge_fade: u8 = 25,
    ground: u8 = 55,
    breakup: u8 = 70,
});
channel!(Leaves {
    amount: u8 = 35, wind_response: u8 = 85, flutter: u8 = 60,
    fall_speed: u8 = 50, palette: LeafPalette = LeafPalette::Autumn,
    depth: Depth = Depth::Mixed, sources: Vec<Region> = vec![],
});
channel!(Embers {
    amount: u8 = 60, wind_response: u8 = 80, heat: u8 = 80,
    ambient: u8 = 30, cinders: u8 = 20, glints: bool = true,
    depth: Depth = Depth::Mixed, sources: Vec<Region> = vec![],
});
channel!(Lightning { strength: u8 = 100 });
channel!(Clouds {
    cover: u8 = 45, shadow: u8 = 32, softness: u8 = 55, wind_response: u8 = 70,
    sky: Option<Region> = None,
});
channel!(Storm {
    frequency: u8 = 50, rumble: bool = true, gain: u8 = 80, sounds: Vec<String> = vec![],
});

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Atmosphere {
    #[serde(skip_serializing_if = "is_default")]
    pub audio: crate::audio::WeatherAudio,
    pub seed: u32,
    #[serde(skip_serializing_if = "is_default")]
    pub disabled: bool,
    #[serde(skip_serializing_if = "is_default")]
    pub clouds: Clouds,
    /// Absence retains the fixed cadence for old scenes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storm: Option<Storm>,
    pub wind: WindSettings,
    pub rain: Rain,
    pub fog: Fog,
    pub leaves: Leaves,
    pub embers: Embers,
    pub lightning: Lightning,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("atmosphere: {0}")]
pub struct InvalidAtmosphere(pub &'static str);

impl Atmosphere {
    pub fn from_weather(weather: Weather) -> Self {
        let mut a = Self::default();
        a.rain.enabled = matches!(weather, Weather::Rain | Weather::Storm);
        a.fog.enabled = weather != Weather::Clear;
        a.lightning.enabled = weather == Weather::Storm;
        if a.rain.enabled {
            a.fog.density = 14;
            a.wind.enabled = true;
            a.wind.direction = Direction::Left;
        }
        a
    }

    pub fn controls(&mut self, channel: Channel) -> (&mut bool, &mut u8) {
        match channel {
            Channel::Clouds => (&mut self.clouds.enabled, &mut self.clouds.cover),
            Channel::Thunder => {
                let s = self.storm.get_or_insert_with(Default::default);
                (&mut s.enabled, &mut s.frequency)
            }
            Channel::Rumble => {
                let s = self.storm.get_or_insert_with(Default::default);
                (&mut s.rumble, &mut s.gain)
            }
            Channel::Wind => (&mut self.wind.enabled, &mut self.wind.strength),
            Channel::Rain => (&mut self.rain.enabled, &mut self.rain.density),
            Channel::Fog => (&mut self.fog.enabled, &mut self.fog.density),
            Channel::Leaves => (&mut self.leaves.enabled, &mut self.leaves.amount),
            Channel::Embers => (&mut self.embers.enabled, &mut self.embers.amount),
            Channel::Lightning => (&mut self.lightning.enabled, &mut self.lightning.strength),
        }
    }

    pub fn validate(&self) -> Result<(), InvalidAtmosphere> {
        if self
            .audio
            .bindings()
            .any(|(_, cue, _)| !crate::audio::valid_id(cue))
        {
            return Err(InvalidAtmosphere("invalid sound cue ID"));
        }
        let percentages = [
            self.clouds.cover,
            self.clouds.shadow,
            self.clouds.softness,
            self.clouds.wind_response,
            self.wind.strength,
            self.wind.gustiness,
            self.wind.squall_frequency,
            self.wind.squall_strength,
            self.rain.density,
            self.rain.wind_response,
            self.fog.density,
            self.fog.wind_response,
            self.fog.ground,
            self.fog.breakup,
            self.fog.edge_fade,
            self.leaves.amount,
            self.leaves.flutter,
            self.leaves.wind_response,
            self.leaves.fall_speed,
            self.embers.amount,
            self.embers.heat,
            self.embers.wind_response,
            self.embers.ambient,
            self.embers.cinders,
            self.lightning.strength,
        ];
        if percentages.iter().any(|&p| p > 100) {
            return Err(InvalidAtmosphere("percentages must be between 0 and 100"));
        }
        if self.clouds.sky.is_some_and(|sky| sky.size.contains(&0)) {
            return Err(InvalidAtmosphere("sky size must be positive"));
        }
        if let Some(s) = &self.storm {
            if s.frequency > 100
                || s.gain > 100
                || s.sounds.len() > 16
                || s.sounds.iter().any(|id| id.trim().is_empty())
            {
                return Err(InvalidAtmosphere(
                    "use 0–100 for thunder and up to 16 non-empty sound IDs",
                ));
            }
        }
        if self.fog.height == 0 {
            return Err(InvalidAtmosphere("fog height must be positive"));
        }
        for rects in [
            &self.wind.windbreaks,
            &self.leaves.sources,
            &self.embers.sources,
        ] {
            if rects.len() > 64 || rects.iter().any(|r| r.size.contains(&0)) {
                return Err(InvalidAtmosphere(
                    "use up to 64 positive-sized rectangles per channel",
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
pub enum AtmosphereCommand {
    SetTime {
        time: crate::environment::DayPart,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fade_ticks: Option<u16>,
    },
    ResetTime {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fade_ticks: Option<u16>,
    },
    SetWeather {
        enabled: bool,
        #[serde(default)]
        fade_ticks: u16,
    },
    TriggerStrike,
    Set {
        channel: Channel,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        enabled: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        intensity: Option<u8>,
        #[serde(default)]
        fade_ticks: u16,
    },
    Reset {
        channel: Channel,
        #[serde(default)]
        fade_ticks: u16,
    },
    Gust {
        strength: u8,
        ticks: u16,
    },
}

impl AtmosphereCommand {
    pub fn validate(&self) -> Result<(), InvalidAtmosphere> {
        match self {
            Self::Set {
                enabled: None,
                intensity: None,
                ..
            } => Err(InvalidAtmosphere("Set needs enabled or intensity")),
            Self::Set {
                intensity: Some(101..),
                ..
            }
            | Self::Gust {
                strength: 101.., ..
            } => Err(InvalidAtmosphere("strength must be 0 to 100")),
            Self::Gust { ticks: 0, .. } => Err(InvalidAtmosphere("a gust needs at least one tick")),
            _ => Ok(()),
        }
    }

    pub fn channel(self) -> Option<Channel> {
        match self {
            Self::Set { channel, .. } | Self::Reset { channel, .. } => Some(channel),
            Self::Gust { .. } => Some(Channel::Wind),
            Self::TriggerStrike => Some(Channel::Thunder),
            _ => None,
        }
    }
}

impl Serialize for AtmosphereCommand {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, s)
    }
}
impl<'de> Deserialize<'de> for AtmosphereCommand {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let cmd = Self::deserialize(d)?;
        cmd.validate().map_err(serde::de::Error::custom)?;
        Ok(cmd)
    }
}
