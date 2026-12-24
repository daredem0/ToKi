//! A canopy follows the prevailing air, filtering out individual gusts.
use super::Region;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloudFrame {
    pub cover: f32,
    pub shadow: f32,
    pub softness: f32,
    pub sky: Option<Region>,
    pub travel: f64,
    pub seed: u32,
}

#[derive(Default, Debug, Clone)]
pub(super) struct Drift {
    velocity: f32,
    pub travel: f64,
}
impl Drift {
    pub fn advance(&mut self, speed: f32) {
        self.velocity += (speed - self.velocity) * (1. - (-1_f32 / 180.).exp());
        if self.velocity.abs() < 0.001 && speed == 0. {
            self.velocity = 0.;
        }
        self.travel += f64::from(self.velocity) / 60.;
    }
}
