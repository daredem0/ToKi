use super::*;
use crate::atmosphere::Flash;

impl LightingFrame {
    /// The strike lights exposed surfaces from far above the map. Only the
    /// cloud shader knows where a visible channel can be drawn.
    pub(super) fn illuminate_storm(&mut self, flash: Flash, bounds: glam::UVec2, limits: Limits) {
        let middle = bounds.x as f32 * 0.5;
        let direction = (bounds.y.max(1) as f32)
            .atan2(middle - flash.world_x)
            .to_degrees();
        let sky = Light {
            preset: Preset::Moonlight,
            shape: Shape::Sun,
            direction,
            shadows: true,
            radius: 160.,
            priority: 205,
            ..Default::default()
        };
        self.lights.push(Sample::from_light(
            &sky,
            [flash.world_x as i32, 0],
            flash.energy * limits.effects * 0.58,
        ));
    }
}
