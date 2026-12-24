//! Optional project action layout. Movement, interaction and UI keys are reserved.
use serde::{Deserialize, Deserializer, Serialize};
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActionKey {
    Space,
    Digit1,
    Digit2,
    Digit3,
    Q,
    F,
    R,
    ShiftLeft,
}

impl ActionKey {
    pub const ALL: [Self; 8] = [
        Self::Space,
        Self::Digit1,
        Self::Digit2,
        Self::Digit3,
        Self::Q,
        Self::F,
        Self::R,
        Self::ShiftLeft,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Space => "Space",
            Self::Digit1 => "1",
            Self::Digit2 => "2",
            Self::Digit3 => "3",
            Self::Q => "Q",
            Self::F => "F",
            Self::R => "R",
            Self::ShiftLeft => "Left Shift",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Controls {
    pub primary: ActionKey,
    pub secondary: Option<ActionKey>,
    pub dodge: Option<ActionKey>,
    /// Retreat opposite the current facing and hold aim until landing.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub backstep: bool,
    /// Total travel in world pixels. Duration and cooldown use 60 Hz ticks.
    pub distance: u16,
    pub duration: u16,
    pub cooldown: u16,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            primary: ActionKey::Space,
            secondary: None,
            dodge: None,
            backstep: false,
            distance: 32,
            duration: 9,
            cooldown: 36,
        }
    }
}
impl Controls {
    pub fn action_layout() -> Self {
        Self {
            primary: ActionKey::Digit1,
            secondary: Some(ActionKey::Digit2),
            dodge: Some(ActionKey::Space),
            ..Self::default()
        }
    }
    pub(super) fn is_default(&self) -> bool {
        *self == Self::default()
    }
    pub(super) fn read<'de, D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let c = Self::deserialize(d)?;
        c.validate().map_err(serde::de::Error::custom)?;
        Ok(c)
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.secondary == Some(self.primary)
            || self.dodge == Some(self.primary)
            || self.dodge.is_some() && self.dodge == self.secondary
        {
            return Err("Choose a different key for each action");
        }
        if !(1..=256).contains(&self.distance)
            || !(1..=120).contains(&self.duration)
            || self.cooldown < self.duration
        {
            return Err(
                "Use 1–256 pixels, 1–120 ticks and a cooldown at least as long as the dodge",
            );
        }
        Ok(())
    }
}
