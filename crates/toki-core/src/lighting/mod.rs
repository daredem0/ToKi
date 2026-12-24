//! Authoring data and deterministic presentation. Rendering never writes game state.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

macro_rules! options {
    ($name:ident, $first:ident $(,$other:ident)*) => {
        #[repr(u8)]
        #[derive(Debug,Clone,Copy,PartialEq,Eq,Default,Serialize,Deserialize)]
        #[serde(rename_all="snake_case")]
        pub enum $name { #[default] $first, $($other),* }
        impl $name { pub const ALL:&'static [Self]=&[Self::$first,$(Self::$other),*]; }
    };
}
options!(Style, HarborDusk, Original, SpiritBloom, Woodblock);
options!(ColorMode, Truecolor, Palette);
options!(Quality, Standard, Low, High, Off);
options!(Effects, Full, Reduced, Off);
options!(Shape, Point, Cone, Line, Rectangle, Ring, Sun);
options!(Motion, Steady, Flicker, Pulse);
options!(Preset, WarmLantern, Moonlight, Jade, Fire, Arcane);
options!(Material, Stone, Unlit, Emissive, Water, Metal, Blocker);
options!(Weather, Clear, Rain, Mist, Storm);
options!(Layer, Terrain, Sprites, Both);
options!(DebugView, Final, Materials, LightMap);

impl Quality {
    pub fn budget(self) -> (usize, usize, usize) {
        match self {
            Self::Off => (0, 0, 0),
            Self::Low => (8, 0, 128),
            Self::Standard => (32, 4, 512),
            Self::High => (64, 8, 1024),
        }
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields, remote = "Self")]
pub struct LightingSettings {
    pub enabled: bool,
    pub style: Style,
    pub color_mode: ColorMode,
    pub quality: Quality,
    pub palette: Vec<Color>,
    pub ramps: Vec<Ramp>,
    pub dither: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct LightingPreferences {
    #[serde(with = "suppression")]
    pub suppressed: [bool; crate::atmosphere::Channel::ALL.len()],
    pub quality: Option<Quality>,
    pub effects: Effects,
    pub reduce_flashes: bool,
    pub particles: u8,
    pub shake: u8,
}
impl Default for LightingPreferences {
    fn default() -> Self {
        Self {
            suppressed: Default::default(),
            quality: None,
            effects: Effects::Full,
            reduce_flashes: false,
            particles: 100,
            shake: 100,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub quality: Quality,
    pub effects: f32,
    pub reduce_flashes: bool,
    pub particles: usize,
    pub shake: f32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ramp {
    pub id: String,
    pub material: Material,
    pub indices: [u8; 4],
}
impl Serialize for LightingSettings {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, s)
    }
}
impl<'de> Deserialize<'de> for LightingSettings {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let settings = Self::deserialize(d)?;
        settings.validate().map_err(serde::de::Error::custom)?;
        Ok(settings)
    }
}
impl LightingSettings {
    pub fn validate(&self) -> Result<(), InvalidLighting> {
        if !matches!(self.palette.len(), 0 | 4 | 8 | 16 | 32 | 64 | 256) {
            return Err(InvalidLighting("palette size".into()));
        }
        let mut ids = BTreeSet::new();
        let mut materials = BTreeSet::new();
        let count = self.palette.len().max(4);
        for r in &self.ramps {
            if r.id.trim().is_empty()
                || !ids.insert(&r.id)
                || !materials.insert(r.material as u8)
                || r.indices.iter().any(|&i| usize::from(i) >= count)
                || r.material == Material::Unlit
            {
                return Err(InvalidLighting(format!("ramp '{}'", r.id)));
            }
        }
        Ok(())
    }
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }
    pub fn resolve(&self, p: &LightingPreferences) -> Option<Limits> {
        if !self.enabled {
            return None;
        }
        self.visual_limits(p)
    }

    fn visual_limits(&self, p: &LightingPreferences) -> Option<Limits> {
        let quality = p.quality.unwrap_or(self.quality);
        if quality == Quality::Off {
            return None;
        }
        let effects = match p.effects {
            Effects::Full => 1.,
            Effects::Reduced => 0.4,
            Effects::Off => 0.,
        };
        Some(Limits {
            quality,
            effects,
            reduce_flashes: p.reduce_flashes,
            particles: quality.budget().2 * usize::from(p.particles.min(100)) / 100,
            shake: f32::from(p.shake.min(100)) / 100.,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Color(pub [u8; 3]);
impl Default for Color {
    fn default() -> Self {
        Self([255; 3])
    }
}
impl TryFrom<String> for Color {
    type Error = &'static str;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        let hex = s
            .strip_prefix('#')
            .filter(|v| v.len() == 6 && v.bytes().all(|c| c.is_ascii_hexdigit()))
            .ok_or("expected #RRGGBB")?;
        let [_, r, g, b] = u32::from_str_radix(hex, 16)
            .map_err(|_| "invalid RGB")?
            .to_be_bytes();
        Ok(Self([r, g, b]))
    }
}
impl From<Color> for String {
    fn from(Color([r, g, b]): Color) -> Self {
        format!("#{r:02X}{g:02X}{b:02X}")
    }
}
impl Color {
    pub fn linear(self) -> [f32; 3] {
        self.0.map(|v| {
            let s = v as f32 / 255.;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ambient {
    pub color: Color,
    pub intensity: f32,
}
impl Default for Ambient {
    fn default() -> Self {
        Self {
            color: Color::default(),
            intensity: 1.,
        }
    }
}
impl Ambient {
    pub fn linear(self) -> [f32; 3] {
        self.color.linear().map(|x| x * self.intensity)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Light {
    pub id: String,
    pub group: String,
    pub preset: Preset,
    pub position: [i32; 2],
    pub radius: f32,
    pub intensity: f32,
    pub shape: Shape,
    pub motion: Motion,
    pub color: Option<Color>,
    pub attachment: Option<u32>,
    pub direction: f32,
    pub angle: f32,
    pub extent: [f32; 2],
    pub softness: f32,
    pub period: u16,
    pub priority: u8,
    pub shadows: bool,
    pub layer: Layer,
    pub enabled: bool,
}
impl Default for Light {
    fn default() -> Self {
        Self {
            id: String::new(),
            group: String::new(),
            preset: Preset::default(),
            position: [0; 2],
            radius: 48.,
            intensity: 1.,
            shape: Shape::Point,
            motion: Motion::Steady,
            color: None,
            attachment: None,
            direction: 0.,
            angle: 60.,
            extent: [32., 8.],
            softness: 1.,
            period: 60,
            priority: 0,
            shadows: false,
            layer: Layer::Both,
            enabled: true,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paint {
    pub position: [i32; 2],
    pub size: [u32; 2],
    pub material: Material,
    #[serde(default)]
    pub layer: Layer,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SceneLighting {
    pub disabled: bool,
    pub ambient: Option<Ambient>,
    pub style: Option<Style>,
    pub weather: Weather,
    pub lights: Vec<Light>,
    pub paint: Vec<Paint>,
    pub timelines: Vec<Timeline>,
    pub day_ticks: u32,
}
impl Default for SceneLighting {
    fn default() -> Self {
        Self {
            disabled: false,
            ambient: None,
            style: None,
            weather: Weather::Clear,
            lights: vec![],
            paint: vec![],
            timelines: vec![],
            day_ticks: 0,
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("lighting: invalid {0}")]
pub struct InvalidLighting(pub String);

impl SceneLighting {
    pub fn validate(&self) -> Result<(), InvalidLighting> {
        if self
            .ambient
            .is_some_and(|a| !(0.0..=8.).contains(&a.intensity))
        {
            return Err(InvalidLighting("ambient.intensity".into()));
        }
        let mut ids = BTreeSet::new();
        for light in &self.lights {
            let id = &light.id;
            if id.trim().is_empty() || !ids.insert(id) {
                return Err(InvalidLighting(format!("light id '{id}'")));
            }
            for (field, valid) in [
                ("radius", (0.1..=8192.).contains(&light.radius)),
                ("intensity", (0.0..=32.).contains(&light.intensity)),
                ("angle", (1.0..=360.).contains(&light.angle)),
                ("direction", light.direction.is_finite()),
                ("period", light.period > 0),
                ("softness", (0.01..=1.).contains(&light.softness)),
                ("extent", light.extent.iter().all(|x| x.abs() <= 8192.)),
            ] {
                if !valid {
                    return Err(InvalidLighting(format!("{id}.{field}")));
                }
            }
        }
        ids.clear();
        for timeline in &self.timelines {
            if timeline.id.trim().is_empty() || !ids.insert(&timeline.id) {
                return Err(InvalidLighting(format!("timeline id '{}'", timeline.id)));
            }
            timeline.validate()?;
        }
        if self.paint.len() > 128 {
            return Err(InvalidLighting("paint count exceeds 128".into()));
        }
        if self.paint.iter().any(|r| r.size.contains(&0)) {
            return Err(InvalidLighting("paint.size".into()));
        }
        Ok(())
    }
}
options!(Effect, Lightning, Charge, Bell, Sparkle, Beam, Explosion);
mod timeline;
pub use timeline::*;
mod bursts;
mod frame;
mod storm;
mod suppression;
mod visual;
pub use frame::*;
pub use visual::*;
