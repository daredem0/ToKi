//! Watchtower buoyancy and cooling in continuous world coordinates.
use super::smooth;
use glam::Vec2;

use super::{
    flow::PIXELS_PER_UNIT,
    particles::{noise, Airflow, Field, Track},
    response::Grain,
    wind::Air,
    Channel, Depth, Particle, ParticleKind,
};
// Ground source and base lifetime. The denser plume stays near the Watchtower.
const TRACKS: [(f32, f32); 36] = [
    (-8.6, 3.8),
    (7.5, 4.4),
    (-12.0, 5.2),
    (8.6, 4.05),
    (-10.3, 5.7),
    (6.9, 4.55),
    (-7.0, 4.85),
    (7.6, 5.9),
    (-13.7, 6.1),
    (6.5, 4.7),
    (-9.4, 5.45),
    (9.5, 4.25),
    (-11.2, 4.65),
    (10.6, 5.65),
    (-7.8, 5.05),
    (6.8, 4.15),
    (-12.6, 5.35),
    (11.4, 5.75),
    (-14.8, 4.32),
    (12.1, 5.12),
    (-6.6, 5.48),
    (9.2, 4.52),
    (-15.5, 5.82),
    (13.5, 4.72),
    (-9.1, 4.02),
    (6.9, 5.92),
    (-11.6, 5.28),
    (12.8, 4.28),
    (-16.2, 4.92),
    (8.2, 5.68),
    (-6.2, 5.18),
    (10.7, 4.82),
    (-13.1, 4.58),
    (14.2, 5.38),
    (-8.9, 5.52),
    (9.6, 4.18),
];
// Pane-relative sources, including ground beyond both edges.
const AMBIENT_TRACKS: [(f32, f32); 16] = [
    (-0.09, 4.65),
    (0.31, 5.72),
    (0.57, 4.28),
    (0.84, 5.49),
    (0.18, 5.15),
    (0.42, 4.8),
    (0.69, 5.92),
    (1.08, 4.46),
    (0.04, 5.34),
    (0.28, 4.37),
    (0.61, 5.68),
    (0.82, 4.97),
    (0.12, 5.54),
    (0.36, 4.53),
    (0.66, 5.23),
    (0.93, 4.16),
];
const FLIGHT_LENGTH: f32 = 3.5;
const WAKE_DELAY: f32 = 0.13;

struct Flight {
    origin: Vec2,
    phase: f32,
    lifetime: f32,
    rise: f32,
    scale: f32,
    drag: f32,
}

impl Flight {
    fn position(&self, age: f32, travel: Vec2, drift: f32) -> Vec2 {
        let curl = 0.40 * ((2.8 * age + self.phase).sin() - self.phase.sin());
        let life = age / self.lifetime;
        let lift = self.rise * life * (1.18 - 0.24 * life);
        let sway = travel * self.drag + Vec2::splat(curl);
        self.origin + Vec2::new(drift + sway.x, 0.35 * sway.y) * self.scale - Vec2::Y * lift
    }

    fn glow(&self, age: f32, heat: f32) -> f32 {
        let fade = smooth(age / 0.65) * (1.0 - smooth((age / self.lifetime - 0.60) / 0.40));
        let flicker = 0.69 + 0.21 * (8.1 * age + self.phase).sin() + 0.10 * (14.3 * age).sin();
        (heat * fade * flicker).min(1.)
    }
}

struct Ember {
    flight: Flight,
    grain: Grain,
    depth: Depth,
    ambient: bool,
    heat: f32,
}

impl Ember {
    fn path(&self, wind: &Airflow<'_>, age: f32, air: Air) -> Vec2 {
        let travel = Vec2::new(air.x - wind.birth.x, air.y - wind.birth.y);
        // Air response changes external forcing only. Tiny convection curls
        // still give sparks their own motion in otherwise still air.
        let drift = air.drift - wind.birth.drift;
        let point = self
            .flight
            .position(age, travel * wind.response(), drift * wind.response());
        let coupling = if self.ambient {
            0.28
        } else if self.depth == Depth::Behind {
            1.
        } else {
            0.44
        };
        wind.bend(point, air, age, coupling)
    }

    fn draw(&self, field: &Field<'_>, wind: &Airflow<'_>, out: &mut Vec<Particle>) {
        let track = wind.track;
        let head = self.path(wind, track.age, wind.current);
        if !field.visible(head) || self.heat < 0.08 {
            return;
        }
        let rate = match self.grain {
            Grain::Cinder => 2.4 + 0.15 * (track.index % 7) as f32,
            Grain::Fine => 3.4 + 0.3 * (track.index % 12) as f32,
        };
        let cinder = self.grain == Grain::Cinder;
        let alpha = track.alpha;
        out.push(Particle {
            position: head,
            depth: self.depth,
            alpha,
            kind: ParticleKind::Spark {
                heat: self.heat,
                cinder,
                turn: track.turn(rate),
            },
        });
        if cinder
            && self.heat > 0.6
            && field.state.settings.embers.glints
            && self.depth == Depth::Front
        {
            if let Some((position, falloff)) = field.glint(head) {
                out.push(Particle {
                    position,
                    depth: self.depth,
                    alpha: alpha * self.heat * 0.32 * falloff,
                    kind: ParticleKind::Glint { head },
                });
            }
        }
        if !self.ambient {
            self.trail(wind, head, out);
        }
    }

    fn trail(&self, wind: &Airflow<'_>, head: Vec2, out: &mut Vec<Particle>) {
        let speed = wind.current.vx.hypot(wind.current.vy) * wind.response();
        let strength = smooth((speed - 1.25) / 4.25);
        let glow = self.heat * self.heat * strength * 0.34;
        let delay = WAKE_DELAY * (18. / speed.max(18.));
        if glow <= 0.12 || wind.track.age <= delay {
            return;
        }
        let previous = self.path(wind, wind.track.age - delay, wind.earlier(delay));
        if previous.floor() != head.floor() && previous.distance_squared(head) < 144. {
            out.push(Particle {
                position: previous,
                depth: self.depth,
                alpha: glow * wind.track.alpha,
                kind: ParticleKind::Trail { head },
            });
        }
    }
}

fn origin(field: &Field<'_>, track: &Track, ambient: bool, x: f32) -> Vec2 {
    if !ambient {
        if let Some(point) = track.source(&field.state.settings.embers.sources) {
            return point;
        }
        return Vec2::new(field.size.x * (0.5 + x / 44.), field.size.y - 2.);
    }
    let jitter = 0.024 * (track.phase + 1.77 * track.cycle as f32).sin();
    Vec2::new(field.size.x * (x + jitter), field.size.y - 1.)
}

pub(super) fn sample(field: &Field<'_>, i: usize, density: f32, out: &mut Vec<Particle>) {
    let settings = &field.state.settings.embers;
    let ambient = (i * 37 + 13) % 100 < usize::from(settings.ambient);
    let (x, period) = if ambient {
        AMBIENT_TRACKS[i % AMBIENT_TRACKS.len()]
    } else {
        TRACKS[i % TRACKS.len()]
    };
    let Some(track) = field.track(Channel::Embers, i, period * FLIGHT_LENGTH, density) else {
        return;
    };
    let grain = if !ambient && noise(track.seed, 11) * 100. < f32::from(settings.cinders) {
        Grain::Cinder
    } else {
        Grain::Fine
    };
    let depth = track.depth(settings.depth);
    let pos = origin(field, &track, ambient, x);
    let wind = field.air(&track, pos.x, grain, settings.wind_response);
    let flight = Flight {
        origin: pos,
        phase: track.phase,
        lifetime: track.lifetime,
        rise: field.size.y.min(300.)
            * (0.80 + 0.055 * ((i * 7) % 13) as f32)
            * if grain == Grain::Cinder { 0.88 } else { 1. },
        scale: PIXELS_PER_UNIT * if ambient { 0.65 } else { 1. },
        drag: 0.83 + 0.045 * (i % 7) as f32,
    };
    let intensity = f32::from(settings.heat) / 80.
        * if ambient {
            0.66
        } else if depth == Depth::Front {
            1.14
        } else {
            1.
        };
    let heat = if field.reduce_flashes {
        let fade =
            smooth(track.age / 0.65) * (1. - smooth((track.age / track.lifetime - 0.60) / 0.40));
        (intensity * fade * 0.64).min(1.)
    } else {
        flight.glow(track.age, intensity)
    };
    Ember {
        flight,
        ambient,
        grain,
        depth,
        heat,
    }
    .draw(field, &wind, out);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atmosphere::{response::Grain, wind::Wind};

    #[test]
    fn original_cinder_flight_and_cooling_at_ten_seconds() {
        let mut wind = Wind::seeded(17);
        for tick in 0..=600 {
            wind.advance(tick as f32 / 60.);
        }
        let now = Grain::Cinder.sample(&wind, 10.);
        let birth = Grain::Cinder.sample(&wind, 7.7);
        let flight = Flight {
            origin: Vec2::new(32., 108.),
            rise: 98.,
            phase: 5.,
            lifetime: 12.,
            scale: 1.75,
            drag: 0.92,
        };
        let air = Vec2::new(now.x - birth.x, now.y - birth.y);
        let point = flight.position(2.3, air, 1.8 * 2.3);
        assert!(point.distance(Vec2::new(101.06404, 86.08496)) < 0.001);
        assert!((flight.glow(2.3, 1.) - 0.58001876).abs() < 0.0001);
        assert_eq!(flight.position(0., Vec2::ZERO, 0.), flight.origin);
        assert_eq!(flight.glow(0., 1.), 0.);
        assert_eq!(flight.glow(12., 1.), 0.);
    }
}
