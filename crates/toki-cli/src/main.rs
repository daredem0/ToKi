//! Developer commands. Keep engine behaviour and project checks in their shared libraries.
mod args;
mod mcp;
mod measure;
mod run;
use anyhow::{Context, Result};
use args::*;
use clap::Parser;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use toki_core::playtest::project_revision;
use toki_tools::{inspect, validation::AssetValidator, Inventory};

#[derive(Debug)]
struct Failure(u8, &'static str, String);
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.2)
    }
}
impl std::error::Error for Failure {}
fn invalid(code: &'static str, msg: impl Into<String>) -> anyhow::Error {
    Failure(2, code, msg.into()).into()
}

fn project(path: Option<&Path>) -> Result<PathBuf> {
    let cwd = std::env::current_dir()?;
    let root = match path {
        Some(p)
            if p.components().count() == 1
                && cwd
                    .join("example_project")
                    .join(p)
                    .join("project.toml")
                    .is_file() =>
        {
            if p.join("project.toml").is_file() {
                return Err(invalid(
                    "ambiguous_project",
                    "Specify the full project path",
                ));
            }
            cwd.join("example_project").join(p)
        }
        Some(p) => p.to_owned(),
        None => cwd
            .ancestors()
            .find(|p| p.join("project.toml").is_file())
            .context("Specify --project or run in a project")?
            .to_owned(),
    };
    if !root.join("project.toml").is_file() {
        return Err(invalid(
            "missing_project",
            format!("Missing project.toml in {}", root.display()),
        ));
    }
    Ok(root.canonicalize()?)
}
fn execute(cmd: &Command, root: &Path, report: &mut Value) -> Result<u8> {
    match cmd {
        Command::Validate => {
            let inventory = Inventory::scan(root)?;
            let checked = AssetValidator::new()?.validate_project_assets(&inventory);
            let diagnostics = checked.issues(root);
            let code = u8::from(checked.has_errors());
            report["result"] = json!({"summary":checked.counts(),"files":checked.count()});
            report["diagnostics"] = json!(diagnostics);
            Ok(code)
        }
        Command::Inspect(q) if q.route.is_none() => {
            if q.frame.is_some() || q.checkpoint.is_some() || q.history.is_some() {
                return Err(invalid(
                    "selector",
                    "Supply --route for a recorded observation",
                ));
            }
            report["result"] = if let Some(name) = &q.scene {
                let scene =
                    inspect::scene(root, name).map_err(|e| invalid("scene", e.to_string()))?;
                inspect::authored(&scene, q.entity, q.rule.as_deref())
                    .map_err(|code| invalid(code, format!("Selection not found in {name}")))?
            } else {
                if q.entity.is_some() || q.rule.is_some() {
                    return Err(invalid("scene", "Specify --scene"));
                }
                inspect::overview(root).map_err(|e| invalid("scene", e.to_string()))?
            };
            Ok(0)
        }
        other => run::execute(other, root, report),
    }
}
fn run(cli: Cli, report: &mut Value) -> Result<u8> {
    report["command"] = json!(cli.command.name());
    let root = project(cli.project.as_deref()).map_err(|e| invalid("project", e.to_string()))?;
    let output = match &cli.command {
        Command::Render(args) => Some(&args.output),
        Command::Inspect(q) => q.trace_output.as_ref(),
        _ => None,
    };
    if let Some(path) = output {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .canonicalize()?;
        if toki_core::playtest::PROJECT_CONTENT
            .iter()
            .any(|dir| parent.starts_with(root.join(dir)))
        {
            return Err(invalid(
                "output",
                "Write output outside the authored project directories",
            ));
        }
    }
    let revision = project_revision(&root).map_err(|e| invalid("project", e.to_string()))?;
    report["revision"] = json!(revision);
    let code = execute(&cli.command, &root, report)?;
    if project_revision(&root)? != revision {
        return Err(Failure(4, "stale_revision", "Project changed during the run".into()).into());
    }
    Ok(code)
}
fn main() -> std::process::ExitCode {
    let json_mode = std::env::args_os().any(|a| a == "--json");
    let mut report =
        json!({"version":1,"engine":env!("CARGO_PKG_VERSION"),"diagnostics":[],"result":null});
    let result = match Cli::try_parse() {
        Ok(Cli {
            command: Command::Mcp { editor },
            ..
        }) => {
            if let Err(e) = mcp::serve(&editor) {
                eprintln!("{e}");
                return 5.into();
            }
            return 0.into();
        }
        Ok(cli) => run(cli, &mut report),
        Err(error) if !error.use_stderr() => {
            print!("{error}");
            return 0.into();
        }
        Err(error) => Err(invalid("arguments", error.to_string())),
    };
    let code = result.unwrap_or_else(|error| {
        let (exit, kind) = error
            .downcast_ref::<Failure>()
            .map_or((5, "io"), |f| (f.0, f.1));
        report["diagnostics"] =
            json!([{"severity":"error","code":kind,"message":format!("{error:#}")}]);
        exit
    });
    report["exit_code"] = json!(code);
    report["status"] = json!(if code == 0 { "ok" } else { "error" });
    if json_mode {
        println!("{report}")
    } else {
        for d in report["diagnostics"].as_array().unwrap() {
            eprintln!("{}", d["message"].as_str().unwrap_or_default());
        }
        human(&report);
    }
    code.into()
}

fn human(report: &Value) {
    let result = &report["result"];
    if result.is_null() {
        return;
    }
    if let Some(summary) = result["summary"].as_str() {
        println!("{summary}");
        return;
    }
    if report["command"] == "inspect" {
        println!("{result:#}");
        return;
    }
    println!(
        "{} · frame {} · tick {} · {}",
        result["scene"].as_str().unwrap_or_default(),
        result["frame"],
        result["tick"],
        result["outcome"].as_str().unwrap_or_default()
    );
    if let Some(p) = report["recording"]
        .as_str()
        .or_else(|| result["capture"]["output"].as_str())
    {
        println!("Wrote {p}");
    }
    let timing = &result["timing"];
    if let Some(p95) = timing["p95_ms"].as_f64() {
        println!(
            "{} samples · median {:.3} ms · p95 {p95:.3} ms · worst {:.3} ms",
            timing["samples"],
            timing["median_ms"].as_f64().unwrap_or_default(),
            timing["worst_ms"].as_f64().unwrap_or_default()
        );
    }
    if let Some(view) = result.get("dialog").or_else(|| result.get("menu")) {
        println!("{view:#}");
    }
}
