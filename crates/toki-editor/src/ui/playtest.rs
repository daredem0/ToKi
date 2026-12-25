//! Inspect play. Runtime session files live outside the project.
use super::{
    editor_ui::{self, CenterPanelTab, ProjectRequest, Selection},
    rule_graph::RuleGraph,
    EditorUI,
};
use toki_core::{
    playtest::{self, Control, Controls, Launch, Recording, Report, Start},
    rules::Rule,
    FlagValue,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule_graph::RuleGraphNodeKind;
    #[test]
    fn replay_opens_the_exact_whirlpool_action_once_and_respects_the_revision() {
        use toki_core::game::trace::{Effect, Evaluation, Tick};
        let scene: toki_core::Scene = serde_json::from_str(include_str!(
            "../../../../example_project/StarfallFerry/scenes/04_Undertow.json"
        ))
        .unwrap();
        let mut editor = EditorUI::new();
        let graph = RuleGraph::from_rule_set(&scene.rules);
        let rev = playtest::revision(&scene.rules);
        let key = graph
            .stable_node_key(resolve_node(&graph, &rev, "current", Part::Action(1)).unwrap())
            .unwrap();
        let mut effect = Effect {
            reads: vec![],
            command: String::new(),
            order: Some(1),
            write: None,
            result: "Applied".into(),
        };
        let sound = effect.clone();
        effect.write = Some("player".into());
        let tick = Tick {
            scene: scene.name.clone(),
            revision: rev,
            number: 217,
            entry: toki_core::rules::EntryReason::Later,
            rules: vec![Evaluation {
                id: "current".into(),
                subject: None,
                other: None,
                conditions: vec![],
                actions: vec![sound, effect],
                reactive: false,
            }],
            stats: vec![],
            activity: Default::default(),
            spent: vec![],
            truncated: false,
        };
        editor.scenes = vec![scene];
        let mut panel = PlaytestPanel {
            report: Some(Report {
                replay: true,
                frame: 217,
                difference: Some(playtest::Difference {
                    key: "player".into(),
                    expected: "144".into(),
                    actual: "160".into(),
                }),
                history: [tick].into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        panel.follow_difference(&ctx, &mut editor);
        assert_eq!(panel.filter, "current");
        assert!(
            matches!(editor.selection.as_ref(),Some(Selection::RuleGraphNode{node_key,..}) if node_key==&key),
            "{}",
            panel.error
        );
        editor.clear_selection();
        panel.follow_difference(&ctx, &mut editor);
        assert!(editor.selection.is_none());
        editor.scenes[0].rules.rules[0].priority += 1;
        panel.report.as_mut().unwrap().frame += 1;
        panel.follow_difference(&ctx, &mut editor);
        assert!(editor.selection.is_none() && panel.error.contains("changed"));
    }

    fn forge_trace(root: &std::path::Path) -> (toki_core::Scene, Report) {
        use toki_core::{game::RuleSystem, rules::RuleAction};
        let scene = "01_Hushport";
        let mut game = crate::test_support::run_scene(root, scene, "kip.json");
        let mut rules = game.scene().active_rules().clone();
        let rule = rules.rules.iter_mut().find(|r| r.id == "sunblade").unwrap();
        let RuleAction::RemoveInventoryItem { count, .. } = &mut rule.actions[0] else {
            panic!("Flint's first action should debit the player's shells");
        };
        *count = 3;
        let mut authored = toki_core::game::SceneSystem::active_scene(&game)
            .unwrap()
            .clone();
        authored.rules = rules.clone();
        RuleSystem::set_rules(&mut game, rules);
        let id = game.world().player_id().unwrap();
        let bag = game
            .world_mut()
            .entity_manager_mut()
            .storage_mut()
            .components_mut()
            .ensure_inventory(id);
        bag.add_item("Shell", 4);
        bag.add_item("Reed", 1);
        game.set_flag("started", FlagValue::Int(1));
        RuleSystem::start_trace(&mut game, 1);
        RuleSystem::record_dialog_completion(&mut game, "smith", "forge");
        crate::test_support::tick(root, scene, &mut game);
        let report = Report {
            replay: true,
            frame: 5,
            difference: Some(playtest::Difference {
                key: "bag.Shell".into(),
                expected: "0".into(),
                actual: "1".into(),
            }),
            history: RuleSystem::trace(&game).unwrap().clone(),
            ..Default::default()
        };
        (authored, report)
    }

    #[test]
    fn the_rule_detail_reopens_the_last_firing_in_this_room_only_while_revisions_match() {
        let copy = crate::test_support::example("Bellwake");
        let (scene, mut report) = forge_trace(copy.path());
        let tick = report.history.back().unwrap().clone();
        let mut later = tick.clone();
        later.number += 1;
        let eval = later.rules.iter_mut().find(|r| r.id == "sunblade").unwrap();
        eval.conditions.push(toki_core::game::trace::Check {
            passed: Some(false),
            reads: vec![],
        });
        report.history.push_back(later);
        let mut other = tick.clone();
        other.number += 2;
        other.scene = "Elsewhere".into();
        report.history.push_back(other);
        let mut editor = EditorUI::new();
        editor.load_scenes_from_project(vec![scene]);
        let ctx = egui::Context::default();
        focus(
            &ctx,
            &mut editor,
            &tick.scene,
            &tick.revision,
            details::Jump::Flat("sunblade".into(), Part::Action(0)),
        )
        .unwrap();
        editor.playtest.report = Some(report);
        editor.playtest.entity = Some(999);
        let draw = |editor: &mut EditorUI, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(970., 680.),
                )),
                ..Default::default()
            };
            let output = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    crate::ui::panels::PanelSystem::render_scene_graph(ui, editor, &[], None);
                });
            });
            output.shapes.into_iter().find_map(|s| match s.shape {
                egui::Shape::Text(t)
                    if t.galley.text() == format!("Last fired · tick {}", tick.number) =>
                {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
        };
        let pos =
            draw(&mut editor, vec![]).expect("An earlier firing still explains the shell debit");
        for pressed in [true, false] {
            draw(
                &mut editor,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
        let panel = &editor.playtest;
        assert!(panel.open);
        assert!(panel.entity.is_none());
        assert_eq!(panel.tick, Some(tick.number));
        assert_eq!(panel.filter, "id:sunblade");
        assert!(panel.fired_only);
        editor.scenes[0].rules.rules[0].priority += 1;
        assert!(draw(&mut editor, vec![]).is_none());
    }

    #[test]
    fn bellwake_replay_follows_the_shell_debit_in_both_inspectors() {
        let copy = crate::test_support::example("Bellwake");
        let (scene, report) = forge_trace(copy.path());
        let tick = report.history.back().unwrap().clone();
        let (rule, index) = tick.writer("bag.Shell").unwrap();
        assert_eq!((rule, index), ("sunblade", 0));
        let part = Part::Action(index);
        let mut editor = EditorUI::new();
        editor.load_scenes_from_project(vec![scene]);
        let ctx = egui::Context::default();
        focus(
            &ctx,
            &mut editor,
            &tick.scene,
            &tick.revision,
            details::Jump::Flat(rule.into(), part),
        )
        .unwrap();
        assert_eq!(
            ctx.data(|data| data.get_temp::<Part>(focus_id(&tick.scene, rule))),
            Some(part)
        );
        let mut panel = PlaytestPanel {
            report: Some(report),
            ..Default::default()
        };
        panel.follow_difference(&ctx, &mut editor);
        assert!(panel.error.is_empty(), "{}", panel.error);
        assert_eq!(panel.filter, "sunblade");
        let graph = editor_ui::rule_graph_for_scene(&editor, &tick.scene).unwrap();
        let node = resolve_node(graph, &tick.revision, rule, part).unwrap();
        let key = graph.stable_node_key(node).unwrap();
        assert!(matches!(editor.selection.as_ref(),
            Some(Selection::RuleGraphNode { scene_name, node_key }) if node_key == &key && scene_name == &tick.scene
        ));
    }

    #[test]
    fn playtest_follows_compiled_conditions_and_stops_at_stale_graphs() {
        let scene: toki_core::Scene = serde_json::from_str(include_str!(
            "../../../../example_project/StarfallFerry/scenes/03_TwoBells.json"
        ))
        .unwrap();
        let rev = playtest::revision(&scene.rules);
        let mut graph = RuleGraph::from_rule_set(&scene.rules);
        let id = resolve_node(&graph, &rev, "raise_sail", Part::Condition(1)).unwrap();
        let key = graph.stable_node_key(id).unwrap();
        assert_eq!(graph.node_id_for_stable_key(&key), Some(id));
        assert!(matches!(
            &graph.nodes.iter().find(|node| node.id == id).unwrap().kind,
            RuleGraphNodeKind::Condition(toki_core::rules::RuleCondition::EntityActive {
                target: toki_core::rules::RuleTarget::Entity(12),
                ..
            })
        ));
        let index = graph
            .chains
            .iter()
            .position(|c| c.rule_id == "raise_sail")
            .unwrap();
        graph.chains[index].priority += 1;
        assert!(resolve_node(&graph, &rev, "raise_sail", Part::Condition(1)).is_none());

        // A valid but different draft must survive navigation too. Opening a
        // result must never rebuild the graph and discard an in-progress edit.
        let mut editor = EditorUI::new();
        let name = scene.name.clone();
        editor.scenes = vec![scene];
        editor_ui::set_rule_graph_for_scene(&mut editor, name.clone(), graph.clone());
        let result = focus(
            &egui::Context::default(),
            &mut editor,
            &name,
            &rev,
            details::Jump::Graph("raise_sail".into(), Part::Condition(1)),
        );
        assert!(
            result.is_err(),
            "a trace must never overwrite a different draft"
        );
        assert!(editor.selection.is_none());
        assert_eq!(
            editor_ui::rule_graph_for_scene(&editor, &name),
            Some(&graph)
        );
    }
}

pub(crate) use super::rule_graph::RulePart as Part;

pub(super) fn resolve_node(graph: &RuleGraph, revision: &str, id: &str, part: Part) -> Option<u64> {
    let mut picked = None;
    let rules = graph
        .compile_with_origins(|index, node, current| {
            if graph.chains[index].rule_id == id && current == part {
                picked = Some(node);
            }
        })
        .ok()?;
    picked.filter(|_| playtest::revision(&rules) == revision)
}

#[test]
fn playtest_session_publishes_to_an_isolated_directory_and_preserves_a_baseline() {
    let project = tempfile::tempdir().unwrap();
    let mut panel = PlaytestPanel::default();
    let start = Start {
        scene: "pond".into(),
        ..Start::default()
    };
    panel.queue(Launch {
        start: start.clone(),
        paused: true,
        recording: None,
    });
    let dir = panel.prepare(project.path()).unwrap().to_path_buf();
    assert!(!dir.starts_with(project.path()));
    let launch: Launch = playtest::read(&dir.join("launch.json")).unwrap();
    assert!(launch.paused);
    assert!(!launch.start.revision.is_empty());
    let saved = Recording {
        start: launch.start,
        frames: vec![Default::default()],
    };
    playtest::publish(&dir.join("recording.json"), &saved).unwrap();
    playtest::publish(
        &dir.join("status.json"),
        &Report {
            paused: true,
            frame: 1,
            ..Default::default()
        },
    )
    .unwrap();
    panel.refresh().unwrap();
    assert_eq!(panel.reference.as_ref(), Some(&saved));
    panel.queue(Launch::replay(saved.clone()));
    let replay = panel.prepare(project.path()).unwrap();
    assert_ne!(replay, dir);
    assert_eq!(panel.reference, Some(saved));
}

use crate::editor_services::rule_links::Links;
use std::{
    path::{Path, PathBuf},
    process::Child,
    time::{Duration, Instant, SystemTime},
};

struct RuntimeSession {
    dir: std::sync::Arc<tempfile::TempDir>,
    controls: Controls,
    child: Option<Child>,
    stamp: Option<SystemTime>,
    checked: Option<Instant>,
    replay: bool,
    changed_project: bool,
    reference_owned: bool,
}

impl RuntimeSession {
    // Switching projects must stay responsive. Keep the control directory alive
    // until the runtime consumes Stop, including when the editor itself exits.
    fn stop(&mut self) -> Option<std::thread::JoinHandle<()>> {
        let mut child = self.child.take()?;
        if let Err(error) = self.controls.send(Control::Stop) {
            tracing::warn!("Could not ask Inspect to stop. {error}");
        }
        let dir = self.dir.clone();
        Some(std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(3);
            while Instant::now() < deadline {
                match child.try_wait() {
                    Ok(Some(_)) => return,
                    Ok(None) => std::thread::sleep(Duration::from_millis(10)),
                    Err(_) => break,
                }
            }
            tracing::warn!("Inspect did not stop in time. Closing the child process.");
            let _ = child.kill();
            let _ = child.wait();
            drop(dir);
        }))
    }
}

impl Drop for RuntimeSession {
    fn drop(&mut self) {
        self.stop();
    }
}

#[derive(Default)]
pub(crate) struct PlaytestPanel {
    pub open: bool,
    pub error: String,
    project: Option<PathBuf>,
    session: Option<RuntimeSession>,
    retiring: Vec<std::thread::JoinHandle<()>>,
    pending: Option<Launch>,
    reference: Option<Recording>,
    candidate: Option<Recording>,
    pub(crate) report: Option<Report>,
    setup: Start,
    paused: bool,
    flag: String,
    item: String,
    filter: String,
    entity: Option<toki_core::entity::EntityId>,
    tick: Option<u64>,
    fired_only: bool,
    watch: String,
    followed_frame: Option<usize>,
}

impl PlaytestPanel {
    fn retire(&mut self) {
        self.retiring.retain(|worker| !worker.is_finished());
        if let Some(worker) = self.session.take().and_then(|mut session| session.stop()) {
            self.retiring.push(worker);
        }
    }

    pub(crate) fn next_project(&mut self) -> Self {
        self.retire();
        Self {
            retiring: std::mem::take(&mut self.retiring),
            ..Self::default()
        }
    }

    pub(crate) fn shutdown(&mut self) {
        self.retire();
        for worker in self.retiring.drain(..) {
            if worker.join().is_err() {
                tracing::warn!("An Inspect cleanup worker failed");
            }
        }
    }

    pub(crate) fn queue(&mut self, launch: Launch) {
        self.error.clear();
        self.pending = Some(launch);
    }
    pub fn requested_scene(&self) -> Option<String> {
        self.pending
            .as_ref()
            .map(|options| options.start.scene.clone())
    }
    pub fn prepare(&mut self, project: &Path) -> anyhow::Result<&Path> {
        let mut launch = self
            .pending
            .take()
            .ok_or_else(|| anyhow::anyhow!("No playtest configured"))?;
        let revision = playtest::project_revision(project)?;
        let replay = launch.recording.is_some();
        let changed_project = replay && launch.start.revision != revision;
        if !replay {
            launch.start.revision = revision;
        }
        let dir = tempfile::Builder::new().prefix("toki-inspect-").tempdir()?;
        playtest::publish(&dir.path().join("launch.json"), &launch)?;
        self.report = None;
        self.followed_frame = None;
        self.candidate = None;
        self.tick = None;
        self.project = Some(project.to_path_buf());
        self.retire();
        let session = self.session.insert(RuntimeSession {
            controls: Controls::new(dir.path()),
            dir: std::sync::Arc::new(dir),
            child: None,
            stamp: None,
            checked: None,
            replay,
            changed_project,
            reference_owned: false,
        });
        Ok(session.dir.path())
    }
    pub fn attach(&mut self, child: Child) {
        if let Some(session) = &mut self.session {
            session.child = Some(child);
        }
    }
    fn running(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.child.is_some())
    }
    fn control(&mut self, cmd: Control) {
        if let Some(session) = &mut self.session {
            if let Err(e) = session.controls.send(cmd) {
                self.error = e.to_string();
            }
        }
    }
    fn refresh(&mut self) -> anyhow::Result<()> {
        let Some(session) = self.session.as_mut() else {
            return Ok(());
        };
        let mut closed = false;
        if let Some(child) = &mut session.child {
            if let Some(code) = child.try_wait()? {
                session.child = None;
                closed = true;
                if !code.success() {
                    self.error = format!("Runtime stopped ({code}). Check the console.");
                }
            }
        }
        let path = session.dir.path().join("status.json");
        if !path.try_exists()? {
            if closed {
                self.error = "Runtime closed before inspection began. Check the console.".into();
            }
            return Ok(());
        }
        let stamp = path.metadata()?.modified()?;
        if session.stamp == Some(stamp) && !closed {
            return Ok(());
        }
        let report: Report = playtest::read(&path)?;
        if !session.replay
            && report.frame > 0
            && (closed || report.paused || !report.history.is_empty())
        {
            let path = session.dir.path().join("recording.json");
            if path.try_exists()? {
                let recorded: Recording = playtest::read(&path)?;
                if self.reference.is_none() || session.reference_owned {
                    self.reference = Some(recorded);
                    session.reference_owned = true;
                } else {
                    self.candidate = Some(recorded);
                }
            }
        }
        session.stamp = Some(stamp);
        self.tick = None;
        self.report = Some(report);
        Ok(())
    }
}

pub(crate) fn show(
    ctx: &egui::Context,
    editor: &mut EditorUI,
    path: Option<&Path>,
    project: Option<&crate::project::Project>,
) {
    let panel = &mut editor.playtest;
    if panel.project.is_some() && panel.project.as_deref() != path {
        *panel = PlaytestPanel::default();
    }
    if panel.running() {
        ctx.request_repaint_after(Duration::from_millis(120));
        if panel
            .session
            .as_ref()
            .and_then(|s| s.checked)
            .is_none_or(|t| t.elapsed() >= Duration::from_millis(120))
        {
            if let Some(session) = &mut panel.session {
                session.checked = Some(Instant::now());
            }
            if let Err(error) = panel.refresh() {
                panel.error = error.to_string();
            }
        }
    }
    if !panel.open {
        return;
    }
    let mut panel = std::mem::take(panel);
    panel.follow_difference(ctx, editor);
    let mut open = true;
    egui::Window::new("Inspect play")
        .id(inspect_window_id())
        .open(&mut open)
        .default_width(510.0)
        .default_height(530.0)
        .resizable(true)
        .vscroll(true)
        .show(ctx, |ui| {
            panel.controls(ui, editor, project);
            panel.details(ui, editor);
        });
    panel.open = open;
    editor.playtest = panel;
}

impl PlaytestPanel {
    fn follow_difference(&mut self, ctx: &egui::Context, editor: &mut EditorUI) {
        let Some(report) = &self.report else { return };
        if !report.replay || self.followed_frame == Some(report.frame) {
            return;
        }
        let Some(delta) = &report.difference else {
            return;
        };
        let Some(tick) = report.history.back() else {
            return;
        };
        self.followed_frame = Some(report.frame);
        let Some((id, action)) = tick.writer(&delta.key) else {
            return;
        };
        self.entity = None;
        self.filter = id.into();
        self.tick = Some(tick.number);
        if let Err(why) = focus(
            ctx,
            editor,
            &tick.scene,
            &tick.revision,
            details::Jump::Graph(id.to_owned(), Part::Action(action)),
        ) {
            self.error = why;
        }
    }

    fn controls(
        &mut self,
        ui: &mut egui::Ui,
        editor: &mut EditorUI,
        project: Option<&crate::project::Project>,
    ) {
        let Some(scene) = editor
            .active_scene
            .as_deref()
            .and_then(|s| editor.get_scene(s))
        else {
            ui.label("Open a scene to inspect a playtest.");
            return;
        };
        let running = self.running();
        let replay = self.session.as_ref().is_some_and(|s| s.replay);
        if !running {
            if self.setup.scene != scene.name {
                self.setup.scene = scene.name.clone();
                self.setup.anchor = None;
            }
            ui.horizontal_wrapped(|ui| {
                ui.strong(&scene.name);
                egui::ComboBox::from_id_salt("start-anchor")
                    .selected_text(self.setup.anchor.as_deref().unwrap_or("Scene start"))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.setup.anchor, None, "Scene start");
                        for a in scene
                            .anchors
                            .iter()
                            .filter(|_| scene.player_entry.is_some())
                        {
                            ui.selectable_value(&mut self.setup.anchor, Some(a.id.clone()), &a.id);
                        }
                    });
                ui.checkbox(&mut self.paused, "Start paused");
            });
            ui.collapsing("Initial flags and inventory", |ui| {
                self.overrides(ui, project);
            });
        }
        let mut launch = None;
        ui.horizontal_wrapped(|ui| {
            if !running {
                if ui
                    .button("Record")
                    .on_hover_text("Save edits and launch in a private session")
                    .clicked()
                {
                    launch = Some(Launch {
                        start: self.setup.clone(),
                        paused: self.paused,
                        recording: None,
                    });
                }
                if let Some(record) = &self.reference {
                    if ui
                        .button(format!("Replay · {}", record.start.scene))
                        .on_hover_text(
                            "Compare with the current project, keeping the recorded route intact",
                        )
                        .clicked()
                    {
                        if editor.get_scene(&record.start.scene).is_some() {
                            launch = Some(Launch::replay(record.clone()));
                        } else {
                            self.error = format!("Scene {} is missing", record.start.scene);
                        }
                    }
                    if ui.button("Save route…").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("route.tokiroute")
                            .save_file()
                        {
                            if let Err(error) =
                                playtest::publish(&path.with_extension("tokiroute"), record)
                            {
                                self.error = error.to_string();
                            }
                        }
                    }
                }
                if ui.button("Open route…").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("ToKi route", &["tokiroute", "json"])
                        .pick_file()
                    {
                        match playtest::read::<Recording>(&path) {
                            Ok(route) if !route.frames.is_empty() => {
                                self.reference = Some(route);
                                self.candidate = None;
                                self.error.clear();
                            }
                            Ok(_) => self.error = "The route is empty.".into(),
                            Err(error) => self.error = error.to_string(),
                        }
                    }
                }
            } else {
                let paused = self.report.as_ref().is_some_and(|r| r.paused);
                if ui.button(if paused { "Resume" } else { "Pause" }).clicked() {
                    self.control(if paused {
                        Control::Resume
                    } else {
                        Control::Pause
                    });
                }
                if ui.button("Step").clicked() {
                    self.control(Control::Step);
                }
                if !replay && ui.button("Add checkpoint").clicked() {
                    self.control(Control::Checkpoint);
                }
                if ui.button("Stop").clicked() {
                    self.control(Control::Stop);
                }
            }
        });
        if let Some(launch) = launch {
            self.queue(launch);
            editor.project.request(ProjectRequest::InspectScene);
        }
        if !running {
            if let Some(candidate) = &self.candidate {
                if ui
                    .button(format!(
                        "Use new recording as reference ({} frames)",
                        candidate.frames.len()
                    ))
                    .clicked()
                {
                    self.reference = self.candidate.take();
                }
            }
            if let Some(route) = &self.reference {
                ui.small(format!(
                    "Reference · {} frames · {} checkpoints",
                    route.frames.len(),
                    route.frames.iter().filter(|f| f.checkpoint).count()
                ));
            }
        }
        if self.session.as_ref().is_some_and(|s| s.changed_project) {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "The project changed. Replay compares the new result to the original recording.",
            );
        }
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
        if running && self.report.is_none() {
            ui.spinner();
            ui.label("Starting the runtime…");
        }
        ui.small("F8 pause or resume · F9 step · F10 checkpoint. Save slots are temporary.");
        ui.small("Space requests a primary attack. Holding E repeats interaction checks.");
    }

    fn overrides(&mut self, ui: &mut egui::Ui, project: Option<&crate::project::Project>) {
        let flags = project
            .map(|p| p.metadata.runtime.flags.declarations.as_slice())
            .unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label("Seed");
            ui.add(egui::DragValue::new(&mut self.setup.seed));
        });
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("flag-picker")
                .selected_text("Flag")
                .show_ui(ui, |ui| {
                    for f in flags {
                        ui.selectable_value(&mut self.flag, f.id.clone(), &f.id);
                    }
                });
            ui.add(
                egui::TextEdit::singleline(&mut self.flag)
                    .desired_width(140.0)
                    .hint_text("Flag name"),
            );
            if ui.button("Add flag").clicked() && !self.flag.trim().is_empty() {
                let default = flags
                    .iter()
                    .find(|f| f.id == self.flag.trim())
                    .map(|f| f.default_value.clone())
                    .unwrap_or(FlagValue::Int(0));
                self.setup.flags.insert(self.flag.trim().into(), default);
                self.flag.clear();
            }
        });
        self.setup.flags.retain(|name, value| {
            !ui.horizontal(|ui| {
                ui.label(name);
                egui::ComboBox::from_id_salt(("type", name))
                    .selected_text(match value {
                        FlagValue::Bool(_) => "Switch",
                        FlagValue::Int(_) => "Number",
                        FlagValue::String(_) => "Text",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(value, FlagValue::Int(0), "Number");
                        ui.selectable_value(value, FlagValue::Bool(false), "Switch");
                        ui.selectable_value(value, FlagValue::String(String::new()), "Text");
                    });
                match value {
                    FlagValue::Bool(v) => {
                        ui.checkbox(v, "On");
                    }
                    FlagValue::Int(v) => {
                        ui.add(egui::DragValue::new(v));
                    }
                    FlagValue::String(v) => {
                        ui.text_edit_singleline(v);
                    }
                }
                ui.small_button("Remove").clicked()
            })
            .inner
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.item)
                    .desired_width(140.0)
                    .hint_text("Item name"),
            );
            if ui.button("Add item").clicked() && !self.item.trim().is_empty() {
                self.setup.inventory.insert(self.item.trim().into(), 1);
                self.item.clear();
            }
        });
        self.setup.inventory.retain(|name, value| {
            !ui.horizontal(|ui| {
                ui.label(name);
                ui.add(egui::DragValue::new(value));
                ui.small_button("Remove").clicked()
            })
            .inner
        });
    }
}

#[path = "playtest_labels.rs"]
mod labels;

pub(crate) use details::paint_marker;

#[path = "playtest_details.rs"]
mod details;

pub(crate) fn focus_id(scene: &str, rule: &str) -> egui::Id {
    egui::Id::new(("inspect-rule", scene, rule))
}
fn inspect_window_id() -> egui::Id {
    egui::Id::new("Inspect play")
}

pub(super) fn take_graph_focus(
    ctx: &egui::Context,
    scene: &str,
) -> Option<(u64, Option<egui::Rect>)> {
    let node = ctx.data_mut(|d| d.remove_temp::<u64>(egui::Id::new(("inspect-graph", scene))))?;
    Some((node, ctx.memory(|m| m.area_rect(inspect_window_id()))))
}

fn focus(
    ctx: &egui::Context,
    editor: &mut EditorUI,
    scene: &str,
    revision: &str,
    selection: details::Jump,
) -> Result<(), String> {
    let rules = &editor.get_scene(scene).ok_or("Scene was removed")?.rules;
    if playtest::revision(rules) != revision {
        return Err(
            "Rules changed since this tick. Record a fresh session to select the new nodes.".into(),
        );
    }
    match selection {
        details::Jump::Entity(id) => {
            editor.set_active_tab(CenterPanelTab::SceneViewport);
            editor.active_scene = Some(scene.into());
            editor.set_selection(Selection::Entity(id));
        }
        details::Jump::Flat(id, part) => {
            super::rule_browser::reveal_trace(ctx, editor, scene, revision, &id, part, false)?;
            ctx.data_mut(|d| d.insert_temp(focus_id(scene, &id), part));
        }
        details::Jump::Graph(id, part) => {
            super::rule_browser::reveal_trace(ctx, editor, scene, revision, &id, part, true)?;
        }
    }
    editor.visibility.show_inspector = true;
    editor.workspace.right_panel_tab = editor_ui::RightPanelTab::Inspector;
    Ok(())
}

#[cfg(unix)]
#[test]
fn closing_inspect_keeps_controls_alive_until_the_child_exits() {
    use std::process::{Command, Stdio};
    let project = tempfile::tempdir().unwrap();
    let mut panel = PlaytestPanel::default();
    panel.queue(Launch {
        start: Start::default(),
        paused: true,
        recording: None,
    });
    let dir = panel.prepare(project.path()).unwrap().to_path_buf();
    // Block the fake child on a pipe so the shutdown order is deterministic.
    let mut child = Command::new("sh")
        .args(["-c", "read line"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let input = child.stdin.take().unwrap();
    panel.attach(child);
    drop(panel);
    let command = Controls::new(&dir).receive().unwrap();
    drop(input);
    assert!(matches!(command, Some(Control::Stop)));
    let timeout = Instant::now() + Duration::from_secs(5);
    while dir.exists() && Instant::now() < timeout {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!dir.exists());
}

#[test]
fn inspect_play_opens_the_matching_rule_in_the_browser_and_leaves_the_graph_untouched() {
    let scene: toki_core::Scene = serde_json::from_str(include_str!(
        "../../../../example_project/StarfallFerry/scenes/06_Rebloom.json"
    ))
    .unwrap();
    let rev = playtest::revision(&scene.rules);
    let mut editor = EditorUI::new();
    let name = scene.name.clone();
    editor.load_scenes_from_project(vec![scene]);
    let ctx = egui::Context::default();
    focus(
        &ctx,
        &mut editor,
        &name,
        &rev,
        details::Jump::Flat("splash_16".into(), Part::Action(1)),
    )
    .unwrap();
    assert_eq!(editor.active_tab(), CenterPanelTab::SceneGraph);
    assert_eq!(
        editor.rule_graph_context_mut().graph.sub_view,
        editor_ui::SceneEditorSubView::Rules
    );
    assert!(editor_ui::rule_graph_for_scene(&editor, &name).is_none());
    focus(
        &ctx,
        &mut editor,
        &name,
        &rev,
        details::Jump::Graph("splash_16".into(), Part::Action(1)),
    )
    .unwrap();
    let graph = editor_ui::rule_graph_for_scene(&editor, &name)
        .unwrap()
        .clone();
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            crate::ui::panels::PanelSystem::render_scene_graph(ui, &mut editor, &[], None);
        });
    });
    assert_eq!(
        editor_ui::rule_graph_for_scene(&editor, &name),
        Some(&graph)
    );
    assert!(!editor_ui::is_graph_layout_dirty(&editor));
    assert!(!editor.scene_content_changed);
}
