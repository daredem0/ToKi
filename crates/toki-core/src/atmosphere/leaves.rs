use super::{
    frame::percent,
    particles::{noise, Field},
    response::Grain,
    smooth, Channel, Particle, ParticleKind,
};
use glam::Vec2;

pub(super) fn sample(field: &Field<'_>, i: usize, density: f32) -> Option<Particle> {
    let settings = &field.state.settings.leaves;
    let period = 7.
        + 7. * (1. - percent(settings.fall_speed))
        + 5. * noise(field.state.settings.seed, i as u32);
    let track = field.track(Channel::Leaves, i, period, density)?;
    let source = track
        .source(&settings.sources)
        .unwrap_or_else(|| Vec2::new((noise(track.seed, 1) * 1.3 - 0.15) * field.size.x, -6.));
    let wind = field.air(&track, source.x, Grain::Cinder, settings.wind_response);
    let age = track.age;
    let life = age / track.lifetime;
    let flutter = percent(settings.flutter);
    let phase = track.phase + (1.6 + noise(track.seed, 2)) * age;
    let sway = (phase.sin() - track.phase.sin()) * flutter;
    let drift = wind.current.drift - wind.birth.drift;
    let travel = wind.current.x - wind.birth.x;
    let drag = 0.82 + 0.36 * noise(track.seed, 5);
    let gust = smooth((wind.current.vx.abs() - 2.) / 10.);
    let skim = smooth((life - 0.82) / 0.15);
    let floor = (field.size.y * (0.65 + 0.33 * noise(track.seed, 8))).max(source.y + 12.);
    let fall = (life / 0.84).min(1.) * (floor - source.y);
    let lift = gust * (6. + 10. * noise(track.seed, 4)) * wind.response();
    let offset = Vec2::new(
        (travel * drag + drift) * wind.scale + 10. * sway,
        fall - (lift + 4. * sway) * (1. - skim) + skim * phase.cos(),
    );
    let point = wind.bend(source + offset, wind.current, age, 1. - skim);
    if !field.visible(point) {
        return None;
    }
    Some(Particle {
        position: point,
        depth: track.depth(settings.depth),
        alpha: track.alpha * smooth(age / 0.36) * (1. - smooth((life - 0.85) / 0.15)),
        kind: ParticleKind::Leaf {
            palette: settings.palette,
            variant: (i % 3) as u8,
            turn: track.turn(1.3 + 2.3 * flutter + noise(track.seed, 6)),
        },
    })
}
