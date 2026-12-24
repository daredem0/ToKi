//! Persist names so inserting a channel cannot move a player's preferences.
use crate::atmosphere::Channel;
use serde::{Deserialize, Deserializer, Serializer};

type Flags = [bool; Channel::ALL.len()];

pub fn serialize<S: Serializer>(flags: &Flags, s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(Channel::ALL.into_iter().filter(|ch| flags[*ch as usize]))
}

pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Flags, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Original([bool; 6]),
        Named(Vec<Channel>),
    }
    use Channel::*;
    let mut flags = Flags::default();
    match Saved::deserialize(d)? {
        Saved::Original(values) => {
            for (ch, value) in [Wind, Rain, Fog, Leaves, Embers, Lightning]
                .into_iter()
                .zip(values)
            {
                flags[ch as usize] = value;
            }
        }
        Saved::Named(names) => {
            for ch in names {
                flags[ch as usize] = true;
            }
        }
    }
    Ok(flags)
}
