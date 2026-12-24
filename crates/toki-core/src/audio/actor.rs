//! Optional reactions and attack choices, shared by definitions and instances.
use super::{valid_id, CueId};
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ActorCues {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footstep: Option<CueId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collision: Option<CueId>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<FrameCue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swing: Option<CueId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impact: Option<CueId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hurt: Option<CueId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub death: Option<CueId>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub weapons: Vec<WeaponCues>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeaponCues {
    pub item: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swing: Option<CueId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub impact: Option<CueId>,
}

/// Request a one-shot each time the animation actually enters this zero-based frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrameCue {
    pub state: crate::animation::AnimationState,
    pub frame: u16,
    pub cue: CueId,
}

#[derive(Debug, Default)]
pub(crate) struct Attack {
    pub swing: Option<CueId>,
    pub impact: Option<CueId>,
}

impl ActorCues {
    pub fn bindings(&self) -> impl Iterator<Item = (String, &CueId)> {
        let slots = [
            ("footstep", &self.footstep),
            ("collision", &self.collision),
            ("swing", &self.swing),
            ("impact", &self.impact),
            ("hurt", &self.hurt),
            ("death", &self.death),
        ];
        let actor = slots
            .into_iter()
            .filter_map(|(name, id)| Some((name.to_owned(), id.as_ref()?)));
        let frames = self
            .markers
            .iter()
            .enumerate()
            .map(|(i, m)| (format!("markers/{i}/cue"), &m.cue));
        actor
            .chain(frames)
            .chain(self.weapons.iter().enumerate().flat_map(|(i, w)| {
                [("swing", &w.swing), ("impact", &w.impact)]
                    .into_iter()
                    .filter_map(move |(name, id)| {
                        Some((format!("weapons/{i}/{name}"), id.as_ref()?))
                    })
            }))
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        if self.bindings().any(|(_, cue)| !valid_id(cue)) {
            return Err("invalid actor cue ID");
        }
        for (i, w) in self.weapons.iter().enumerate() {
            if w.item.trim().is_empty()
                || self.weapons[..i].iter().any(|other| w.item == other.item)
            {
                return Err("choose a unique inventory item for each weapon override");
            }
        }
        Ok(())
    }

    pub(crate) fn read<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Box<Self>>, D::Error> {
        let value = Self::deserialize(d)?;
        value.validate().map_err(serde::de::Error::custom)?;
        Ok((value != Self::default()).then(|| Box::new(value)))
    }

    /// The first owned item in authored order takes precedence, slot by slot.
    pub(crate) fn attack(&self, inventory: Option<&crate::entity::Inventory>) -> Attack {
        let weapon = self
            .weapons
            .iter()
            .find(|w| inventory.is_some_and(|inv| inv.item_count(&w.item) > 0));
        Attack {
            swing: weapon
                .and_then(|w| w.swing.as_ref())
                .or(self.swing.as_ref())
                .cloned(),
            impact: weapon
                .and_then(|w| w.impact.as_ref())
                .or(self.impact.as_ref())
                .cloned(),
        }
    }
}
