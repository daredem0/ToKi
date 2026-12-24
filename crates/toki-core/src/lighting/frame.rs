use super::*;

impl Preset {
    pub fn color(self) -> Color {
        Color(match self {
            Self::WarmLantern => [255, 181, 80],
            Self::Jade => [101, 255, 190],
            Self::Moonlight => [164, 204, 255],
            Self::Fire => [255, 90, 35],
            Self::Arcane => [214, 116, 255],
        })
    }
}
impl Style {
    pub fn ambient(self) -> Ambient {
        Ambient {
            color: Color(match self {
                Self::Original => [255; 3],
                Self::HarborDusk => [144, 157, 212],
                Self::SpiritBloom => [149, 112, 191],
                Self::Woodblock => [245, 222, 190],
            }),
            intensity: 1.,
        }
    }
    pub fn palette(self) -> Vec<Color> {
        let colors = match self {
            Self::Original => [[0; 3], [85; 3], [170; 3], [255; 3]],
            Self::HarborDusk => [[20, 18, 51], [69, 82, 134], [213, 139, 92], [255, 232, 163]],
            Self::SpiritBloom => [
                [32, 17, 60],
                [111, 63, 149],
                [85, 203, 178],
                [228, 253, 202],
            ],
            Self::Woodblock => [[36, 25, 36], [152, 54, 49], [209, 152, 91], [255, 241, 199]],
        };
        colors.map(Color).to_vec()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub center: [f32; 2],
    pub shape: Shape,
    pub radius: f32,
    pub energy: [f32; 3],
    pub extent: [f32; 2],
    pub angle: f32,
    pub direction: f32,
    pub softness: f32,
    /// Quadratic attenuation in units of the light's radius. Zero keeps only the soft edge.
    pub falloff: f32,
    pub priority: u8,
    pub shadows: bool,
    pub glow: f32,
    pub layer: Layer,
}
impl Sample {
    pub fn from_light(light: &Light, center: [i32; 2], strength: f32) -> Self {
        let color = light.color.unwrap_or_else(|| light.preset.color());
        Self {
            center: center.map(|v| v as f32),
            shape: light.shape,
            radius: light.radius,
            energy: color.linear().map(|x| x * strength * light.intensity),
            extent: light.extent,
            angle: light.angle,
            direction: light.direction,
            softness: light.softness,
            falloff: 0.,
            priority: light
                .priority
                .saturating_add(u8::from(light.attachment.is_some())),
            shadows: light.shadows,
            glow: 0.,
            layer: light.layer,
        }
    }
    pub fn intersects(&self, min: glam::Vec2, max: glam::Vec2) -> bool {
        let c = glam::Vec2::from_array(self.center);
        let ext = glam::Vec2::from_array(self.extent);
        let (lo, hi) = match self.shape {
            Shape::Point | Shape::Cone => (c, c),
            Shape::Rectangle => (c - ext.abs(), c + ext.abs()),
            Shape::Line => (c.min(c + ext), c.max(c + ext)),
            Shape::Ring => {
                let half_width = ext.x.abs().max(0.1);
                (c - half_width, c + half_width)
            }
            Shape::Sun => return true,
        };
        (hi + self.radius).cmpge(min).all() && (lo - self.radius).cmple(max).all()
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct LightingFrame {
    pub atmosphere: crate::atmosphere::AtmosphereFrame,
    /// Daylight overlays still use paint for masking and local glints.
    pub surface_lighting: bool,
    pub ambient: [f32; 3],
    pub lights: Vec<Sample>,
    pub paint: Vec<Paint>,
    pub palette: Vec<Color>,
    pub ramps: Vec<Ramp>,
    pub dither: bool,
    pub weather: Weather,
    pub tick: u32,
    pub quality: Quality,
    pub debug: DebugView,
    pub particles: usize,
    pub shake: [f32; 2],
    pub effects: f32,
}
impl LightingFrame {
    pub fn visible(&self, min: glam::Vec2, max: glam::Vec2) -> Vec<&Sample> {
        let mut visible: Vec<_> = self
            .lights
            .iter()
            .filter(|l| l.intersects(min, max))
            .collect();
        let mid = (min + max) * 0.5;
        visible.sort_by(|a, b| {
            let cost = |l: &Sample| glam::Vec2::from_array(l.center).distance(mid) - l.radius;
            b.priority
                .cmp(&a.priority)
                .then_with(|| cost(a).total_cmp(&cost(b)))
        });
        visible.truncate(self.quality.budget().0);
        visible
    }
}

pub fn entity_center(entity: &crate::entity::Entity) -> [i32; 2] {
    (entity.position + entity.size.as_ivec2() / 2).to_array()
}
