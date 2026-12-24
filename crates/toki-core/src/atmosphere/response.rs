use super::wind::Air;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Grain {
    Fine,
    Cinder,
}

impl Grain {
    /// Apply the same lag to travel and speed so cinders eventually catch up.
    pub(super) fn respond(self, sample: impl Fn(f32) -> Air) -> Air {
        let now = sample(0.);
        match self {
            Self::Fine => now,
            Self::Cinder => {
                let recent = sample(0.36).lerp(sample(0.78), 0.375);
                now.lerp(recent, 0.64)
            }
        }
    }

    #[cfg(test)]
    pub(super) fn sample(self, wind: &super::wind::Wind, time: f32) -> Air {
        self.respond(|delay| wind.sample(time - delay))
    }
}
