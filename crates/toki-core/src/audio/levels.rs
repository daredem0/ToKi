use super::Bus;
use serde::{Deserialize, Serialize};

/// Author and player percentages. Neutral levels are omitted from older projects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BusLevels {
    pub effects: u8,
    pub combat: u8,
    pub environment: u8,
    pub ui: u8,
}

impl Default for BusLevels {
    fn default() -> Self {
        Self {
            effects: 100,
            combat: 100,
            environment: 100,
            ui: 100,
        }
    }
}

impl BusLevels {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
    pub fn get(mut self, bus: Bus) -> u8 {
        (*self.level_mut(bus)).min(100)
    }
    pub fn level_mut(&mut self, bus: Bus) -> &mut u8 {
        match bus {
            Bus::Effects => &mut self.effects,
            Bus::Combat => &mut self.combat,
            Bus::Environment => &mut self.environment,
            Bus::Ui => &mut self.ui,
        }
    }
}

impl Bus {
    pub fn label(self) -> &'static str {
        match self {
            Bus::Effects => "Effects",
            Bus::Combat => "Combat",
            Bus::Environment => "Environment",
            Bus::Ui => "UI",
        }
    }
}
