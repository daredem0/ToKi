//! An editor opts into a private, local, read-only session directory.
//! Only copying the current scene and last Inspect report happens on the UI thread.
use crate::inspect;
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::{Duration, Instant, SystemTime},
};
use toki_core::{
    playtest::{self, Report},
    Scene,
};

pub struct Snapshot {
    pub scene: Option<Scene>,
    pub selection: Vec<u32>,
    pub report: Option<Report>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    pub tool: String,
    pub entity: Option<u32>,
    pub rule: Option<String>,
    pub revision: Option<String>,
}
impl Snapshot {
    fn answer(&self, q: Query) -> Result<Value> {
        let revision = crate::fingerprint(&(&self.scene, &self.selection))?;
        ensure!(
            q.revision.is_none_or(|expected| expected == revision),
            "Stale working revision. Request the current selection again."
        );
        let value = match q.tool.as_str() {
            "editor_selection" => {
                json!({"scene":self.scene.as_ref().map(|s|&s.name),"entities":self.selection})
            }
            "editor_inspect" => {
                let scene = self
                    .scene
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("No active scene"))?;
                inspect::authored(scene, q.entity, q.rule.as_deref()).map_err(anyhow::Error::msg)?
            }
            "editor_trace" => {
                let report = self
                    .report
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("No Inspect Play report"))?;
                let matches = self.scene.as_ref().is_some_and(|s| {
                    s.name == report.scene && playtest::revision(&s.rules) == report.revision
                });
                json!({"frame":report.frame,"scene":report.scene,"rule_revision":report.revision,
                    "matches_active_rules":matches,"difference":report.difference,
                    "history":report.history.iter().rev().take(8).rev().map(|t|inspect::observed(t,q.rule.as_deref())).collect::<Vec<_>>()})
            }
            _ => anyhow::bail!("Unknown tool"),
        };
        Ok(json!({"working_revision":revision,"result":value}))
    }
}

pub struct Bridge {
    requests: mpsc::Receiver<mpsc::SyncSender<Snapshot>>,
    stop: mpsc::Sender<()>,
}
impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = self.stop.send(());
    }
}

impl Bridge {
    pub fn start(dir: PathBuf, wake: impl Fn() + Send + 'static) -> Result<Self> {
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&dir)?;
        playtest::publish(&dir.join("session.json"), &"toki-inspect-v1")?;
        let (send, requests) = mpsc::sync_channel(1);
        let (stop, shutdown) = mpsc::channel();
        thread::Builder::new()
            .name("editor observation".into())
            .spawn(move || {
                let path = dir.join("request.json");
                let mut last = 0;
                while matches!(
                    shutdown.recv_timeout(Duration::from_millis(40)),
                    Err(mpsc::RecvTimeoutError::Timeout)
                ) {
                    if !path.is_file() {
                        continue;
                    }
                    let Ok((nonce, q)) = playtest::read::<(u64, Query)>(&path) else {
                        continue;
                    };
                    if nonce == last {
                        continue;
                    }
                    last = nonce;
                    let (reply, rx) = mpsc::sync_channel::<Snapshot>(1);
                    if send.try_send(reply).is_err() {
                        continue;
                    }
                    wake();
                    let Ok(snapshot) = rx.recv_timeout(Duration::from_secs(3)) else {
                        continue;
                    };
                    let response = snapshot.answer(q).map_err(|e| e.to_string());
                    let _ = playtest::publish(&dir.join("response.json"), &(nonce, response));
                }
            })?;
        Ok(Self { requests, stop })
    }
    pub fn respond(&self, snapshot: impl FnOnce() -> Snapshot) {
        if let Ok(tx) = self.requests.try_recv() {
            let _ = tx.try_send(snapshot());
        }
    }
}
pub fn request(dir: &Path, q: Query) -> Result<Value> {
    ensure!(
        playtest::read::<String>(&dir.join("session.json")).is_ok_and(|s| s == "toki-inspect-v1"),
        "Expected a ToKi editor inspection directory"
    );
    let id = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_nanos() as u64;
    playtest::publish(&dir.join("request.json"), &(id, q))?;
    let start = Instant::now();
    loop {
        thread::sleep(Duration::from_millis(40));
        if let Ok((nonce, reply)) =
            playtest::read::<(u64, Result<Value, String>)>(&dir.join("response.json"))
        {
            if nonce == id {
                return reply.map_err(anyhow::Error::msg);
            }
        }
        ensure!(
            start.elapsed() < Duration::from_secs(4),
            "No response from this editor session"
        );
    }
}
