use super::*;
use std::time::Instant;
use toki_core::playtest::{Launch, Start, MAX_FRAMES};
use toki_tools::timing::Samples;

fn workload(source: &Source, report: &mut Value) -> Result<Launch> {
    if let Some(p) = &source.route {
        return Ok(Launch::replay(run::route(p, report, false)?));
    }
    Ok(Launch {
        start: Start {
            scene: source.scene.clone().unwrap_or_default(),
            seed: source.seed.unwrap_or_default(),
            revision: report["revision"].as_str().unwrap().into(),
            ..Default::default()
        },
        ..Default::default()
    })
}
fn blocked(e: impl std::fmt::Display) -> anyhow::Error {
    Failure(4, "unavailable", e.to_string()).into()
}

fn write_png(path: &Path, size: (u32, u32), pixels: &[u8]) -> Result<()> {
    if path
        .extension()
        .is_none_or(|x| !x.eq_ignore_ascii_case("png"))
    {
        return Err(invalid("output", "Expected a .png output"));
    }
    run::artifact(path, |file| {
        let mut encoder = png::Encoder::new(file, size.0, size.1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(pixels)?;
        writer.finish()?;
        Ok(())
    })
}

pub fn render(root: &Path, args: &Render, report: &mut Value) -> Result<u8> {
    let launch = workload(&args.source, report)?;
    let target = match &launch.recording {
        Some(r) => run::target(r, args.frame, args.checkpoint)?,
        None => args.tick.unwrap_or_default(),
    };
    if target > MAX_FRAMES {
        return Err(invalid("range", "Target exceeds frame limit"));
    }
    let mut game = run::open(root, launch, 2)?;
    let capture = game.enable_capture().map_err(blocked)?;
    let daylight = args
        .daylight
        .as_deref()
        .map(|time| serde_json::from_value(json!(time)))
        .transpose()?;
    if target == 0 {
        game.draw(daylight).map_err(blocked)?
    }
    run::advance(&mut game, target, |game, last| {
        game.draw(if last { daylight } else { None })
            .map_err(blocked)
    })?;
    let code = run::reached(&game, target, report)?;
    if code != 0 {
        return Ok(code);
    }
    write_png(
        &args.output,
        capture.size(),
        &capture.rgba().map_err(blocked)?,
    )?;
    report["result"]["capture"] = json!({"output":args.output,"size":capture.size(),"camera":game.camera(),"adapter":capture.adapter,"lighting":game.lighting(),"daylight_override":daylight});
    Ok(0)
}

pub fn benchmark(root: &Path, args: &Benchmark, report: &mut Value) -> Result<u8> {
    if args.max_p95_ms.is_some_and(|x| !x.is_finite() || x < 0.) {
        return Err(invalid(
            "budget",
            "Expected a finite nonnegative p95 budget",
        ));
    }
    let launch = workload(&args.source, report)?;
    let n = if let Some(route) = &launch.recording {
        let n = route.frames.len();
        let verified = run::replay(root, route.clone(), n, 1)?;
        let code = run::outcome(&verified, report, None);
        if code != 0 {
            return Ok(code);
        }
        n
    } else {
        args.ticks.unwrap_or(3600)
    };
    if !(1..=MAX_FRAMES).contains(&n) || args.warmup > n {
        return Err(invalid("length", "Invalid sample or warmup count"));
    }
    measure(root, launch, args, n, report)
}

fn measure(
    root: &Path,
    launch: Launch,
    args: &Benchmark,
    n: usize,
    report: &mut Value,
) -> Result<u8> {
    if args.warmup > 0 {
        let warm = Launch {
            start: launch.start.clone(),
            recording: launch.recording.clone(),
            paused: false,
        };
        let mut game = run::open(root, warm, 0)?;
        let target = (args.mode == "rendered")
            .then(|| game.enable_capture())
            .transpose()
            .map_err(blocked)?;
        run::advance(&mut game, args.warmup, |game, _| {
            if target.is_some() {
                game.draw(None).map_err(blocked)?;
            }
            Ok(())
        })?;
        let code = run::reached(&game, args.warmup, report)?;
        if code != 0 {
            return Ok(code);
        }
        if let Some(t) = target {
            t.wait().map_err(blocked)?;
        }
    }
    let loading = Instant::now();
    let mut game = run::open(root, launch, 0)?;
    let capture = (args.mode == "rendered")
        .then(|| game.enable_capture())
        .transpose()
        .map_err(blocked)?;
    let load_ms = loading.elapsed().as_secs_f64() * 1000.;
    let mut samples = Samples::default();
    let start = Instant::now();
    run::advance(&mut game, n, |game, _| {
        let (update, prepare) = game.last_timings();
        let render = if let Some(c) = &capture {
            let submitting = Instant::now();
            game.draw(None).map_err(blocked)?;
            c.wait().map_err(blocked)?;
            Some((prepare, submitting.elapsed()))
        } else {
            None
        };
        samples.push(update, render);
        Ok(())
    })?;
    let elapsed = start.elapsed();
    let code = run::reached(&game, n, report)?;
    if code != 0 {
        return Ok(code);
    }
    let timing = samples.summarize(elapsed).context("No samples")?;
    let exceeded = args
        .max_p95_ms
        .is_some_and(|budget| timing.timing.p95_ms > budget);
    let result = &mut report["result"];
    result["timing"] = json!(timing.timing);
    result["update"] = json!(timing.update);
    result["load_ms"] = json!(load_ms);
    result["lighting"] = json!(game.lighting());
    result["mode"] = json!(args.mode);
    result["warmup"] = json!(args.warmup);
    result["gated_frames"] = json!(game.session().index() as u64 - game.ticks());
    result["os"] = json!(std::env::consts::OS);
    result["debug_assertions"] = json!(cfg!(debug_assertions));
    if let Some(c) = capture {
        result["adapter"] = json!(c.adapter);
        result["size"] = json!(c.size());
        result["prepare"] = json!(timing.prepare);
        result["submit_and_wait"] = json!(timing.submit_and_wait);
    }
    if exceeded {
        report["diagnostics"] = json!([{"code":"p95_budget","severity":"error","message":"p95 time exceeded the requested budget"}]);
        return Ok(1);
    }
    Ok(code)
}
