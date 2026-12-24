//! Scene-local, deterministic wind and atmospheric effects.
//! Watchtower motion ported from Difficile ff5f6e6, src/tui/watchtower/
//! embers.rs, embers/airflow.rs, lightning.rs and clouds.rs.
//! See LICENSE-DIFFICILE for the MIT notice.

mod audio;
mod clouds;
mod storm;
pub use clouds::CloudFrame;
pub use storm::{Flash, ThunderEvent};
mod embers;
mod flow;
mod frame;
mod inspect;
mod leaves;
mod particles;
mod response;
mod settings;
mod state;
mod wake;
mod wind;

pub use frame::{AtmosphereFrame, FogFrame, RainFrame};
pub use inspect::{ChannelStatus, HiddenBy};
pub use particles::{Particle, ParticleKind};
pub use settings::*;
pub use state::AtmosphereState;

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
