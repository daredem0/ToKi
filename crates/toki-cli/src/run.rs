use super::*;
use toki_core::playtest::{self, Launch, Outcome, Recording, Start, MAX_FRAMES};
use toki_runtime::app::headless::Run;
use toki_tools::script::Script;

pub fn document<T: serde::de::DeserializeOwned>(p: &Path) -> Result<T> {
    playtest::read(p).map_err(|e| invalid("document", format!("{}: {e}", p.display())))
}

pub fn open(root: &Path, launch: Launch, history: usize) -> Result<Run> {
    inspect::scene(root, &launch.start.scene).map_err(|e| invalid("scene", e.to_string()))?;
    Run::new(root, launch, history).map_err(|e| Failure(4, "startup", format!("{e:#}")).into())
}
pub fn route(path: &Path, report: &mut Value, strict: bool) -> Result<Recording> {
    let route: Recording = document(path)?;
    if !(1..=MAX_FRAMES).contains(&route.frames.len()) {
        return Err(invalid("length", "Invalid route length"));
    }
    if route.frames.iter().any(|f| f.inputs.len() > 1024) {
        return Err(invalid("length", "Too many events in a frame"));
    }
    report["route_digest"] = json!(toki_tools::fingerprint(&route)?);
    report["reference_revision"] = json!(route.start.revision);
    if strict && report["revision"] != route.start.revision {
        return Err(Failure(
            4,
            "revision",
            "Reference and current revisions differ".into(),
        )
        .into());
    }
    Ok(route)
}
pub fn target(route: &Recording, frame: Option<usize>, checkpoint: Option<usize>) -> Result<usize> {
    let n = if let Some(index) = checkpoint {
        route
            .frames
            .iter()
            .enumerate()
            .filter(|(_, f)| f.checkpoint)
            .map(|(i, _)| i + 1)
            .nth(
                index
                    .checked_sub(1)
                    .context("Checkpoints start at 1")
                    .map_err(|e| invalid("checkpoint", e.to_string()))?,
            )
            .ok_or_else(|| invalid("checkpoint", "Unknown checkpoint"))?
    } else {
        frame.unwrap_or(route.frames.len())
    };
    if n > route.frames.len() {
        return Err(invalid("frame", "Frame beyond end of route"));
    }
    Ok(n)
}
pub fn replay(root: &Path, route: Recording, end: usize, history: usize) -> Result<Run> {
    let mut run = open(root, Launch::replay(route), history)?;
    advance(&mut run, end, |_, _| Ok(()))?;
    Ok(run)
}

/// Routes count input frames even when the world is paused. Idle runs count updates.
pub fn advance(
    game: &mut Run,
    target: usize,
    mut after: impl FnMut(&mut Run, bool) -> Result<()>,
) -> Result<()> {
    let started = std::time::Instant::now();
    let progress = |game: &Run| {
        if game.session().replaying() {
            game.session().index()
        } else {
            game.ticks() as usize
        }
    };
    while progress(game) < target && !game.session().finished() {
        check_deadline(started)?;
        game.step(&[]);
        let last = progress(game) == target;
        after(game, last)?;
        if !last && !game.session().replaying() && game.waiting() {
            break;
        }
    }
    Ok(())
}

pub fn reached(game: &Run, target: usize, report: &mut Value) -> Result<u8> {
    let code = outcome(game, report, None);
    if code == 0 && !game.session().replaying() && game.ticks() != target as u64 {
        let reason = if game.waiting() {
            "Waiting for input. Supply a route to continue."
        } else {
            "Frame limit reached before target tick"
        };
        return Err(Failure(4, "blocked", reason.into()).into());
    }
    Ok(code)
}

fn check_deadline(start: std::time::Instant) -> Result<()> {
    if start.elapsed() > std::time::Duration::from_secs(300) {
        return Err(Failure(4, "timeout", "Run exceeded five minutes".into()).into());
    }
    Ok(())
}
pub fn outcome(run: &Run, report: &mut Value, rule: Option<&str>) -> u8 {
    let mut observed = run.report();
    let history = std::mem::take(&mut observed.history);
    let mut result = json!(&observed);
    result["rule_revision"] = result["revision"].take();
    result.as_object_mut().unwrap().remove("revision");
    result["history_truncated"] =
        json!(history.front().is_some_and(|t| t.number > 1) || history.iter().any(|t| t.truncated));
    result["outcome"] = json!(run.session().outcome());
    result["tick"] = json!(run.ticks());
    result["visual_tick"] = json!(run.visual_tick());
    result["scene_visit"] = json!(run.visit());
    result["waiting"] = json!(run.waiting());
    result["start"] = json!(&run.session().recording().start);
    let entries = |items: &[toki_core::menu::MenuViewEntry]| {
        items
            .iter()
            .map(|e| json!({"text":e.text,"selected":e.selected,"selectable":e.selectable}))
            .collect::<Vec<_>>()
    };
    if let Some(menu) = run.menu() {
        result["menu"] =
            json!({"id":menu.screen_id,"title":menu.title,"entries":entries(&menu.entries)});
    }
    if let Some(view) = run.dialog() {
        result["dialog"] = json!({"id":view.dialog_id,"title":view.title,"body":view.body,
            "entries":entries(&view.entries)});
    }
    result["history"] = json!(history
        .iter()
        .map(|t| inspect::observed(t, rule))
        .collect::<Vec<_>>());
    if let Some(diff) = &observed.difference {
        result["writer"] = json!(history
            .back()
            .and_then(|t| t.writer(&diff.key))
            .map(|(rule, index)| json!({"rule":rule,"action":index})));
    }
    report["result"] = result;
    let code = match run.session().outcome() {
        Outcome::Running | Outcome::Matched | Outcome::Limit => 0,
        Outcome::Interrupted => 4,
        _ => 3,
    };
    if code != 0 {
        report["diagnostics"] = json!([{"code":run.session().outcome(),"severity":"error","message":observed.message,
    "frame":observed.frame+usize::from(run.session().outcome()==Outcome::CursorMismatch)}]);
    }
    code
}
fn play(p: &Play, root: &Path, report: &mut Value) -> Result<u8> {
    let steps = document::<Script>(&p.inputs)?
        .compile()
        .map_err(|e| invalid("script", e.to_string()))?;
    let revision = report["revision"].as_str().unwrap().to_string();
    let mut run = if let Some(prefix) = &p.continue_from {
        let r = route(prefix, report, false)?;
        let end = r.frames.len();
        let mut run = replay(root, r, end, 4)?;
        if !run.extend_verified(revision) {
            if run.session().outcome() == Outcome::Matched {
                return Err(invalid("length", "Prefix is at the frame limit"));
            }
            return Ok(outcome(&run, report, None));
        }
        run
    } else {
        let mut start: Start = p
            .initial
            .as_deref()
            .map(document)
            .transpose()?
            .unwrap_or_default();
        start.scene = p.scene.clone().unwrap_or_default();
        start.revision = revision;
        start.seed = p.seed.unwrap_or(start.seed);
        start.anchor = p.anchor.clone().or(start.anchor);
        open(
            root,
            Launch {
                start,
                ..Default::default()
            },
            4,
        )?
    };
    if run.session().index() + steps.len() > MAX_FRAMES {
        return Err(invalid("length", "Combined route exceeds frame limit"));
    }
    let started = std::time::Instant::now();
    for step in steps {
        check_deadline(started)?;
        run.step(&step.events);
        if step.checkpoint {
            run.checkpoint()
        }
        if run.session().finished() {
            break;
        }
    }
    let code = outcome(&run, report, None);
    if let Some(path) = p.record.as_deref().filter(|_| code == 0) {
        if !playtest::is_route(path) {
            return Err(invalid("extension", "Use .tokiroute for recordings"));
        }
        artifact(path, |file| {
            Ok(serde_json::to_writer(file, run.session().recording())?)
        })?;
        report["recording"] = json!(path);
        report["recording_digest"] = json!(toki_tools::fingerprint(run.session().recording())?);
    }
    Ok(code)
}
pub fn artifact(path: &Path, write: impl FnOnce(&mut std::fs::File) -> Result<()>) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    write(tmp.as_file_mut())?;
    tmp.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}
fn inspect_route(
    root: &Path,
    r: Recording,
    n: usize,
    q: &Query,
    report: &mut Value,
) -> Result<Run> {
    use std::io::{BufWriter, Write};
    let history = q.history.unwrap_or(4);
    let Some(path) = &q.trace_output else {
        return replay(root, r, n, history);
    };
    if history == 0 || path.extension().is_none_or(|x| x != "jsonl") {
        return Err(invalid("trace", "Use a .jsonl output with tracing enabled"));
    }
    let mut game = open(root, Launch::replay(r), history)?;
    artifact(path, |file| {
        let mut writer = BufWriter::new(file);
        let mut previous = 0;
        advance(&mut game, n, |game, _| {
            let trace = if game.ticks() == previous {
                None
            } else {
                game.latest_trace()
                    .map(|t| inspect::observed(t, q.rule.as_deref()))
            };
            previous = game.ticks();
            let line = json!({"version":1,"frame":game.session().index(),"tick":previous,"visit":game.visit(),"trace":trace});
            serde_json::to_writer(&mut writer, &line)?;
            writeln!(writer)?;
            Ok(())
        })?;
        writer.flush()?;
        Ok(())
    })?;
    report["trace_output"] = json!(path);
    Ok(game)
}
pub fn execute(cmd: &Command, root: &Path, report: &mut Value) -> Result<u8> {
    match cmd {
        Command::Play(p) => play(p, root, report),
        Command::Replay {
            route: path,
            require_revision,
            ..
        } => {
            let r = route(path, report, *require_revision)?;
            let n = r.frames.len();
            let run = replay(root, r, n, 3)?;
            Ok(outcome(&run, report, None))
        }
        Command::Inspect(q) => {
            let r = route(q.route.as_deref().unwrap(), report, false)?;
            let n = target(&r, q.frame, q.checkpoint)?;
            let run = inspect_route(root, r, n, q, report)?;
            let code = outcome(&run, report, q.rule.as_deref());
            if code != 0 {
                return Ok(code);
            }
            let name = report["result"]["scene"]
                .as_str()
                .context("missing scene")?;
            if q.scene.as_ref().is_some_and(|s| s != name) {
                return Err(invalid("scene", format!("Active scene is {name}")));
            }
            let scene = inspect::scene(root, name)?;
            let live=q.entity.and_then(|id|run.entity(id).map(|(active,position,health)|json!({"id":id,"position":position,"active":active,"health":health})));
            report["result"]["authored"] =
                match inspect::authored(&scene, q.entity, q.rule.as_deref()) {
                    Ok(authored) => authored,
                    Err("unknown_entity") if live.is_some() => Value::Null,
                    Err(code) => return Err(invalid(code, "Unknown selection")),
                };
            if q.entity.is_some() {
                report["result"]["entity"] = json!(live);
            }
            Ok(0)
        }
        Command::Render(args) => crate::measure::render(root, args, report),
        Command::Benchmark(args) => crate::measure::benchmark(root, args, report),
        Command::Validate | Command::Mcp { .. } => unreachable!(),
    }
}
