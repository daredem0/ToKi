use serde::Serialize;
use std::time::Duration;

#[derive(Debug, Serialize)]
pub struct Timing {
    pub samples: usize,
    pub median_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub worst_ms: f64,
    pub elapsed_ms: f64,
}
impl Timing {
    pub fn from_samples(samples: &mut [Duration], elapsed: Duration) -> Option<Self> {
        if samples.is_empty() {
            return None;
        }
        samples.sort_unstable();
        let percentile =
            |p: usize| samples[(samples.len() * p).div_ceil(100) - 1].as_secs_f64() * 1000.;
        Some(Self {
            samples: samples.len(),
            median_ms: percentile(50),
            p95_ms: percentile(95),
            p99_ms: percentile(99),
            worst_ms: percentile(100),
            elapsed_ms: elapsed.as_secs_f64() * 1000.,
        })
    }
}
#[test]
fn full_run_percentiles_include_early_stalls() {
    let mut samples = (1..=100)
        .rev()
        .map(Duration::from_millis)
        .collect::<Vec<_>>();
    let t = Timing::from_samples(&mut samples, Duration::ZERO).unwrap();
    assert_eq!(
        [t.median_ms, t.p95_ms, t.p99_ms, t.worst_ms],
        [50., 95., 99., 100.]
    );
}

#[derive(Default)]
pub struct Samples {
    frames: Vec<Duration>,
    updates: Vec<Duration>,
    preparations: Vec<Duration>,
    submissions: Vec<Duration>,
}
pub struct Measurements {
    pub timing: Timing,
    pub update: Timing,
    pub prepare: Option<Timing>,
    pub submit_and_wait: Option<Timing>,
}
impl Samples {
    pub fn push(&mut self, update: Duration, render: Option<(Duration, Duration)>) {
        self.updates.push(update);
        let mut frame = update;
        if let Some((prepare, submit)) = render {
            self.preparations.push(prepare);
            self.submissions.push(submit);
            frame += prepare + submit;
        }
        self.frames.push(frame);
    }
    pub fn summarize(mut self, elapsed: Duration) -> Option<Measurements> {
        fn part(samples: &mut [Duration]) -> Option<Timing> {
            let total = samples.iter().sum();
            Timing::from_samples(samples, total)
        }
        Some(Measurements {
            timing: Timing::from_samples(&mut self.frames, elapsed)?,
            update: part(&mut self.updates)?,
            prepare: part(&mut self.preparations),
            submit_and_wait: part(&mut self.submissions),
        })
    }
}
