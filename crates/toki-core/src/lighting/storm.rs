use super::{bursts::noise, *};
use crate::atmosphere::Flash;

impl LightingFrame {
    pub(super) fn illuminate_storm(&mut self, flash: Flash, bounds: glam::UVec2, limits: Limits) {
        let size = bounds.as_vec2().max(glam::Vec2::ONE);
        let pos = [flash.world_x as i32, (size.y * 0.42) as i32];
        let mut lamp = Sample::from_light(
            &Light {
                preset: Preset::Moonlight,
                priority: 205,
                radius: (size.x * 0.43).clamp(72., 360.),
                ..Default::default()
            },
            pos,
            flash.energy * limits.effects * 1.65,
        );
        lamp.glow = 0.18;
        self.lights.push(lamp.clone());
        let Some(shape) = flash.fork else { return };
        lamp.shape = Shape::Line;
        lamp.glow = 0.86;
        lamp.radius = 2.;
        lamp.priority = 206;
        let segments = if limits.quality == Quality::Low {
            5
        } else {
            12
        };
        let height = lamp.center[1];
        for i in 0..segments {
            let turn = noise(u32::from(shape).wrapping_mul(37) ^ i) - 0.5;
            lamp.extent = [turn * 14., -height / segments as f32];
            self.lights.push(lamp.clone());
            if segments > 5 && i % 4 == 1 {
                let mut fork = lamp.clone();
                fork.extent = [turn.signum() * 14., 10.];
                fork.radius = 1.2;
                self.lights.push(fork);
            }
            lamp.center[0] += lamp.extent[0];
            lamp.center[1] += lamp.extent[1];
        }
    }
}
