use super::smooth;

pub(super) struct Wake {
    center: f32,
    width: f32,
    top: f32,
    height: f32,
}

impl Wake {
    pub(super) fn new([x, y]: [i32; 2], [width, height]: [u32; 2]) -> Self {
        Self {
            center: x as f32 + 0.5 * width as f32,
            width: width as f32,
            top: y as f32,
            height: height as f32,
        }
    }

    pub(super) fn bend(
        &self,
        position: (f32, f32),
        wind: f32,
        coupling: f32,
        split: f32,
        eddy_phase: Option<f32>,
    ) -> (f32, f32) {
        let (x, y) = position;
        let vertical = (y - self.top) / self.height;
        if !(0.0..1.0).contains(&vertical) {
            return position;
        }
        let direction = wind.signum();
        let along = direction * (x - self.center) / self.width;
        if !(-0.95..1.45).contains(&along) {
            return position;
        }
        // The deflection falls off at the crown, the foot, and either side of the shaft.
        let force = coupling
            * smooth(wind.abs() / 3.8)
            * smooth(vertical / 0.22)
            * smooth((1.0 - vertical) / 0.20);
        let shoulder = smooth((along + 0.95) / 0.50) * smooth((0.49 - along) / 0.72);
        let lee = smooth((along - 0.08) / 0.32) * smooth((1.45 - along) / 0.78);
        let (curl_x, curl_y) = if let Some(phase) = eddy_phase.filter(|_| lee > 0.0) {
            let (sin, cos) = (phase - 3.2 * along).sin_cos();
            (0.15 * cos, 0.14 * sin)
        } else {
            (0.0, 0.0)
        };
        (
            x + direction * self.width * force * lee * (curl_x - 0.08),
            y + self.height * force * (0.19 * split * shoulder + lee * curl_y),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bends_near_the_shaft_and_mirrors_when_the_wind_reverses() {
        let wake = Wake::new([40, 13], [20, 17]);
        let upper = wake.bend((42.0, 21.0), 6.0, 1.0, -1.0, None);
        let lower = wake.bend((42.0, 21.0), 6.0, 1.0, 1.0, None);
        assert!(upper.1 < 19.0 && lower.1 > 23.0);
        let mirror = wake.bend((58.0, 21.0), -6.0, 1.0, -1.0, None);
        assert!((mirror.1 - upper.1).abs() < 0.001);
        for position in [(20.0, 21.0), (50.0, 31.0), (50.0, 10.0)] {
            assert_eq!(wake.bend(position, 6.0, 1.0, 1.0, Some(0.0)), position);
        }
        let calm = wake.bend((42.0, 21.0), 0.001, 1.0, -1.0, None);
        assert!((calm.1 - 21.0).abs() < 0.001);
    }

    #[test]
    fn a_fleck_can_curl_back_on_the_lee_side() {
        let wake = Wake::new([40, 13], [20, 17]);
        let mut previous = f32::NEG_INFINITY;
        let mut curls_back = false;
        for tick in 0..50 {
            let time = tick as f32 * 0.05;
            let x = 58.0 + 1.8 * time;
            let projected = wake.bend((x, 21.0), 4.0, 1.0, 1.0, Some(2.0 * time)).0;
            curls_back |= projected < previous - 0.02;
            previous = projected;
        }
        assert!(curls_back);
        assert_eq!(wake.bend((58.0, 21.0), -4.0, 1.0, 1.0, Some(2.0)).0, 58.0);
    }
}
