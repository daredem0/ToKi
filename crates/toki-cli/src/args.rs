use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;
#[derive(Parser)]
#[command(version, about = "Inspect and exercise a saved ToKi project")]
pub struct Cli {
    #[arg(long, global = true)]
    pub project: Option<PathBuf>,
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    pub command: Command,
}
#[derive(Subcommand)]
pub enum Command {
    /// Serve read-only editor observations over MCP stdio.
    Mcp {
        #[arg(long)]
        editor: PathBuf,
    },
    /// Check project assets with the editor validator.
    Validate,
    /// List scenes, inspect authored data or examine a recorded frame.
    Inspect(Query),
    /// Capture the runtime frame as a lossless RGBA PNG.
    Render(Render),
    /// Measure fixed updates or offscreen runtime frames.
    Benchmark(Benchmark),
    /// Execute a versioned input script and optionally record its outcomes.
    Play(Play),
    /// Verify every recorded frame without a display or audio device.
    Replay {
        route: PathBuf,
        #[arg(long)]
        headless: bool,
        #[arg(long)]
        require_revision: bool,
    },
}
impl Command {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Mcp { .. } => "mcp",
            Self::Validate => "validate",
            Self::Inspect(_) => "inspect",
            Self::Benchmark(_) => "benchmark",
            Self::Render(_) => "render",
            Self::Play(_) => "play",
            Self::Replay { .. } => "replay",
        }
    }
}
#[derive(Args)]
pub struct Query {
    #[arg(long)]
    pub scene: Option<String>,
    #[arg(long)]
    pub route: Option<PathBuf>,
    #[arg(long, conflicts_with = "checkpoint")]
    pub frame: Option<usize>,
    #[arg(long)]
    pub checkpoint: Option<usize>,
    #[arg(long)]
    pub history: Option<usize>,
    /// Stream one JSON Lines observation per input frame.
    #[arg(long, requires = "route")]
    pub trace_output: Option<PathBuf>,
    #[arg(long, conflicts_with = "rule")]
    pub entity: Option<u32>,
    #[arg(long)]
    pub rule: Option<String>,
}
#[derive(Args)]
pub struct Play {
    #[arg(
        long,
        required_unless_present = "continue_from",
        conflicts_with = "continue_from"
    )]
    pub scene: Option<String>,
    #[arg(long)]
    pub inputs: PathBuf,
    #[arg(long)]
    pub record: Option<PathBuf>,
    #[arg(long)]
    pub continue_from: Option<PathBuf>,
    #[arg(long, conflicts_with = "continue_from")]
    pub seed: Option<u64>,
    #[arg(long, conflicts_with = "continue_from")]
    pub anchor: Option<String>,
    /// Initial flags and inventory as a JSON Start document.
    #[arg(long, conflicts_with = "continue_from")]
    pub initial: Option<PathBuf>,
}
#[derive(Args)]
pub struct Source {
    #[arg(long, required_unless_present = "route", conflicts_with = "route")]
    pub scene: Option<String>,
    #[arg(long)]
    pub route: Option<PathBuf>,
    #[arg(long, conflicts_with = "route")]
    pub seed: Option<u64>,
}
#[derive(Args)]
pub struct Render {
    #[command(flatten)]
    pub source: Source,
    #[arg(long, conflicts_with = "route")]
    pub tick: Option<usize>,
    #[arg(long, requires = "route", conflicts_with = "checkpoint")]
    pub frame: Option<usize>,
    #[arg(long, requires = "route")]
    pub checkpoint: Option<usize>,
    #[arg(long,value_parser=["morning","lunchtime","afternoon","night"])]
    pub daylight: Option<String>,
    #[arg(long)]
    pub output: PathBuf,
}
#[derive(Args)]
pub struct Benchmark {
    #[command(flatten)]
    pub source: Source,
    #[arg(long, conflicts_with = "route")]
    pub ticks: Option<usize>,
    #[arg(long,default_value="simulation",value_parser=["simulation","rendered"])]
    pub mode: String,
    #[arg(long, default_value = "0")]
    pub warmup: usize,
    #[arg(long)]
    pub max_p95_ms: Option<f64>,
}
