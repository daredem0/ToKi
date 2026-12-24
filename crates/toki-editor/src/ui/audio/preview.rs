use std::time::{Duration, Instant};
use toki_audio::{AudioSession, AudioUpdate, ClipBank, CueCatalog, KiraOutput};
use toki_core::{
    audio::{Cue, CueKind, CueRequest, LoopLayer},
    game::AudioEvent,
};

/// One lazily opened device for all explicit auditions. The runtime and editor
/// share the resolver, including variation history across successive clicks.
#[derive(Default)]
pub(super) struct Preview {
    output: Option<KiraOutput>,
    current: Option<(Cue, AudioSession)>,
    warning: Option<String>,
    tick: u32,
    until: Option<Instant>,
}

impl Preview {
    fn prepare(lib: &CueCatalog, cue: &Cue) -> Result<(CueCatalog, ClipBank), String> {
        let mut catalog = lib.preview(cue.clone())?;
        let bank = ClipBank::prepare(&mut catalog);
        if catalog.get(&cue.id).is_none() {
            return Err(bank.errors().join("\n"));
        }
        Ok((catalog, bank))
    }

    pub fn stop(&mut self) {
        if let (Some((_, session)), Some(output)) = (&mut self.current, &mut self.output) {
            session.reset(output);
        }
        self.until = None;
    }
    pub fn active(&self) -> bool {
        self.until.is_some()
    }

    /// A working alternative can play while the creator fixes the other clips.
    pub fn play(&mut self, lib: &CueCatalog, cue: Cue, gain: u8) -> Result<Option<String>, String> {
        if self.current.as_ref().is_none_or(|(cur, _)| cur != &cue) {
            let (catalog, bank) = Self::prepare(lib, &cue)?;
            let warning = (!bank.errors().is_empty()).then(|| bank.errors().join("\n"));
            self.stop();
            if let Some(output) = &mut self.output {
                output.replace_bank(bank);
            } else {
                self.output = Some(KiraOutput::open(bank)?);
            }
            self.warning = warning;
            self.current = Some((cue, AudioSession::new(catalog)));
        }
        let (Some((cue, session)), Some(output)) = (&mut self.current, &mut self.output) else {
            return Err("Audio preview unavailable".into());
        };
        self.tick = self.tick.wrapping_add(u32::from(cue.cooldown_ticks) + 1);
        let mut layers = vec![];
        let mut events = vec![];
        match cue.kind {
            CueKind::OneShot => events.push(AudioEvent::PlayCue(CueRequest {
                gain,
                ..CueRequest::global(cue.id.clone())
            })),
            CueKind::Loop => layers.push(LoopLayer {
                slot: "preview".into(),
                cue: cue.id.clone(),
                gain: f32::from(gain) / 100.,
                position: None,
            }),
        }
        session.update(
            AudioUpdate {
                visit: 0,
                tick: self.tick,
                listener: None,
                events: &events,
                layers: Some(&layers),
                thunder: true,
                paused: false,
            },
            output,
        );
        self.until = Some(
            Instant::now() + Duration::from_secs(if cue.kind == CueKind::Loop { 12 } else { 30 }),
        );
        Ok(self.warning.clone())
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        let Some(end) = self.until else {
            return;
        };
        if Instant::now() >= end {
            self.stop();
            return;
        }
        if let (Some((_, session)), Some(output)) = (&mut self.current, &mut self.output) {
            session.update(
                AudioUpdate {
                    visit: 0,
                    tick: self.tick,
                    listener: None,
                    events: &[],
                    layers: None,
                    thunder: true,
                    paused: false,
                },
                output,
            );
            if session.active_count() == 0 {
                self.until = None;
                return;
            }
        }
        ctx.request_repaint_after(Duration::from_millis(100));
    }
}

#[test]
fn audition_keeps_playable_alternatives_and_reports_the_bad_recording() {
    use std::fs;
    let project = tempfile::tempdir().unwrap();
    let sfx = project.path().join("assets/audio/sfx");
    fs::create_dir_all(&sfx).unwrap();
    fs::write(sfx.join("damaged.ogg"), b"unreadable").unwrap();
    fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../scripts/demo_audio/sfx/bw_swing_a.ogg"
        ),
        sfx.join("blade.ogg"),
    )
    .unwrap();
    let lib = CueCatalog::load(project.path()).unwrap();
    let mut cue = Cue::new("swing".into(), CueKind::OneShot, vec!["damaged".into()]);
    assert!(Preview::prepare(&lib, &cue).is_err());
    cue.clips.push("blade".into());
    let (catalog, bank) = Preview::prepare(&lib, &cue).unwrap();
    assert_eq!(catalog.get("swing").unwrap().clips, &cue.clips[1..]);
    assert!(bank.errors().iter().any(|e| e.contains("damaged")));
}
