use super::labels::{object, requirement};
use super::*;
use crate::rule_graph_ui::{
    rule_graph_action_summary, rule_graph_trigger_summary, RuleGraphSummaryStyle,
};
use toki_core::{
    entity::EntityId,
    game::trace::{Evaluation, Tick},
    Scene,
};

fn atmosphere_reason(reason: toki_core::atmosphere::HiddenBy) -> &'static str {
    use toki_core::atmosphere::HiddenBy;
    match reason {
        HiddenBy::Scene => "Off in the scene",
        HiddenBy::Rule => "Disabled by a rule",
        HiddenBy::Player => "Hidden in F2 → Atmosphere",
        HiddenBy::Quality => "Lighting quality is Off",
        HiddenBy::Effects => "Effects are Off",
        HiddenBy::Particles => "Particle budget is zero",
        HiddenBy::ReducedFlashes => "Reduce flashes is on",
        HiddenBy::NoSound => "No rumble sound assigned",
        HiddenBy::ThunderOff => "Thunder is off",
        HiddenBy::ColdEmbers => "Ember heat is zero",
    }
}

#[test]
fn the_trace_explains_the_requirement_in_the_terms_on_the_map() {
    let room: Scene = serde_json::from_str(include_str!(
        "../../../../example_project/StarfallFerry/scenes/03_TwoBells.json"
    ))
    .unwrap();
    let sail = room
        .rules
        .rules
        .iter()
        .find(|r| r.id == "raise_sail")
        .unwrap();
    assert_eq!(
        requirement(&room, &sail.conditions[1]),
        "star #12 must be inactive"
    );
    let room: Scene = serde_json::from_str(include_str!(
        "../../../../example_project/Bellwake/scenes/02_Mosswalk.json"
    ))
    .unwrap();
    let timer = room
        .rules
        .rules
        .iter()
        .find(|r| r.id == "tick_charge")
        .unwrap();
    assert_eq!(
        requirement(&room, &timer.conditions[0]),
        "Allowed on slot restore or later ticks"
    );
    assert_eq!(
        requirement(&room, &timer.conditions[1]),
        "charge must be greater than 0"
    );
}

pub(super) enum Jump {
    Entity(EntityId),
    Flat(String, Part),
    Graph(String, Part),
}

impl PlaytestPanel {
    /// Prefer the last recorded firing. A later blocked check must not hide it.
    pub(in crate::ui) fn last_observation(&self, scene: &str, id: &str) -> Option<(&Tick, bool)> {
        let mut blocked = None;
        for tick in self
            .report
            .as_ref()?
            .history
            .iter()
            .rev()
            .filter(|t| t.scene == scene)
        {
            for evaluation in tick.rules.iter().filter(|evaluation| evaluation.id == id) {
                if evaluation.fired() {
                    return Some((tick, true));
                }
                blocked.get_or_insert((tick, false));
            }
        }
        blocked
    }

    pub(in crate::ui) fn inspect_observation(&mut self, id: &str, number: u64, fired: bool) {
        self.followed_frame = self.report.as_ref().map(|r| r.frame);
        self.open = true;
        self.tick = Some(number);
        self.entity = None;
        self.filter = format!("id:{id}");
        self.fired_only = fired;
    }

    pub(super) fn details(&mut self, ui: &mut egui::Ui, editor: &mut EditorUI) {
        let Some(report) = &self.report else {
            return;
        };
        ui.separator();
        let status = if !self.running() {
            "Stopped"
        } else if report.paused {
            "Paused"
        } else if report.replay {
            "Replaying"
        } else {
            "Recording"
        };
        ui.strong(format!(
            "{status} · {} · frame {}",
            report.scene, report.frame
        ));
        if let Some(delta) = &report.difference {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                format!("First difference · {}", delta.key),
            );
            ui.columns(2, |columns| {
                columns[0].strong("Recorded");
                columns[0].monospace(&delta.expected);
                columns[1].strong("Replay");
                columns[1].monospace(&delta.actual);
            });
        } else if !report.message.is_empty() {
            let color = if report.message.starts_with("Replay matched") {
                egui::Color32::LIGHT_GREEN
            } else {
                ui.visuals().warn_fg_color
            };
            ui.colored_label(color, &report.message);
        }
        if !report.sound_cues.is_empty() {
            ui.collapsing("Sound cues", |ui| {
                ui.small("Recent playback decisions, latest first. Times are scene ticks.");
                for line in report.sound_cues.iter().rev() {
                    ui.monospace(line);
                }
            });
        }
        if !report.atmosphere.is_empty() || !report.daylight_source.is_empty() {
            ui.collapsing("Weather & Daylight", |ui| {
                ui.label(format!("Time of day  {}", report.daylight_source));
                for status in &report.atmosphere {
                    ui.horizontal(|ui| {
                        ui.label(format!("{:?}", status.channel));
                        if let Some(reason) = status.reason {
                            ui.small(atmosphere_reason(reason));
                        } else {
                            ui.strong(format!("{}%", status.percent));
                        }
                    });
                }
            });
        }
        if !report.checkpoints.is_empty() {
            ui.small(format!("Checkpoints {:?}", report.checkpoints));
        }
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("watch-flag")
                .selected_text(if self.watch.is_empty() {
                    "Watch a flag"
                } else {
                    &self.watch
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.watch, String::new(), "No watch");
                    for key in report.state.keys().filter(|s| s.starts_with("flags.")) {
                        ui.selectable_value(&mut self.watch, key.clone(), key);
                    }
                });
            if let Some(value) = report.state.get(&self.watch) {
                ui.strong(value);
            }
        });
        ui.collapsing("Current values", |ui| {
            for (key, value) in &report.state {
                ui.monospace(format!("{key}   {value}"));
            }
        });
        let Some(latest) = report.history.back() else {
            ui.label("Pause, stop or add a checkpoint to inspect the last 32 simulation ticks.");
            return;
        };
        let number = self.tick.get_or_insert(latest.number);
        if let Some(first) = report.history.front() {
            ui.add(egui::Slider::new(number, first.number..=latest.number).text("Tick"));
        }
        let tick = report
            .history
            .iter()
            .find(|t| t.number == *number)
            .unwrap_or(latest);
        let Some(scene) = editor.get_scene(&tick.scene) else {
            ui.label("This scene is no longer loaded.");
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{} · {:?}", tick.scene, tick.entry));
            ui.add(
                egui::TextEdit::singleline(&mut self.filter)
                    .desired_width(160.0)
                    .hint_text("Find a rule"),
            );
            ui.checkbox(&mut self.fired_only, "Fired only");
            if let Some(&id) = editor
                .selected_entity_ids()
                .first()
                .filter(|_| editor.active_scene.as_ref() == Some(&tick.scene))
            {
                if ui.button(format!("Follow #{id}")).clicked() {
                    self.entity = Some(id);
                }
            }
            if let Some(id) = self.entity {
                if ui.button(format!("Clear #{id}")).clicked() {
                    self.entity = None;
                }
            }
        });
        for change in &tick.stats {
            ui.label(format!(
                "{} to #{} · {} {} to {} at {:?}",
                change.rule.clone().unwrap_or_else(|| change
                    .source
                    .map_or("Health change".into(), |id| format!("#{id}"))),
                change.target,
                change.stat,
                change.before.unwrap_or_default(),
                change.after,
                change.center
            ));
        }
        if tick.truncated {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "Trace limit reached. Some checks are missing.",
            );
        }
        let current = playtest::revision(&scene.rules) == tick.revision;
        if !current {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "Recorded rules differ. Links to this scene are disabled.",
            );
        }
        ui.small("In execution order. Within a trigger, higher priorities run first. Ties use rule ID. Commands apply after collection.");
        let mut detail = Details {
            scene,
            tick,
            current,
            jump: None,
            subject: self.entity,
            query: self.filter.trim().to_owned(),
        };
        detail.rules(ui, self.fired_only);
        if let Some(jump) = detail.jump {
            if let Err(error) = focus(ui.ctx(), editor, &tick.scene, &tick.revision, jump) {
                self.error = error;
            }
        }
    }
}

struct Details<'a> {
    scene: &'a Scene,
    tick: &'a Tick,
    current: bool,
    jump: Option<Jump>,
    subject: Option<EntityId>,
    query: String,
}
impl Details<'_> {
    fn matches(&self, id: &str) -> bool {
        if let Some(exact) = self.query.strip_prefix("id:") {
            return id == exact;
        }
        self.query.is_empty() || id.to_lowercase().contains(&self.query.to_lowercase())
    }

    fn rules(&mut self, ui: &mut egui::Ui, fired_only: bool) {
        let rules = self
            .scene
            .rules
            .rules
            .iter()
            .map(|r| (r.id.as_str(), r))
            .collect::<std::collections::BTreeMap<_, _>>();
        let mut seen = std::collections::BTreeSet::new();
        for (i, eval) in self.tick.rules.iter().enumerate() {
            seen.insert(eval.id.as_str());
            if (fired_only && !eval.fired()) || !self.matches(&eval.id) {
                continue;
            }
            let rule = rules
                .get(eval.id.as_str())
                .copied()
                .filter(|_| self.current);
            let links = rule.map(Links::inspect).unwrap_or_default();
            if let Some(id) = self.subject {
                if eval.subject != Some(id) && eval.other != Some(id) && !links.mentions(id) {
                    continue;
                }
            }
            let phase = if eval.reactive { "reaction" } else { "check" };
            let result = if eval.fired() { "Fired" } else { "Blocked" };
            let priority = rule.map_or(String::new(), |r| format!(" · priority {}", r.priority));
            egui::CollapsingHeader::new(format!(
                "{}  {} · {result}{priority} · {phase}",
                i + 1,
                eval.id
            ))
            .id_salt(("observed", &self.scene.name, &eval.id, i))
            .default_open(!self.query.is_empty() || self.subject.is_some())
            .show(ui, |ui| {
                if let Some(rule) = rule {
                    ui.label(rule_graph_trigger_summary(
                        rule.trigger.clone(),
                        RuleGraphSummaryStyle::Compact,
                    ));
                    self.jump_buttons(ui, &rule.id, Part::Trigger);
                }
                if eval.subject.is_some() || eval.other.is_some() {
                    ui.horizontal_wrapped(|ui| {
                        for (label, id) in [("Subject", eval.subject), ("Other", eval.other)] {
                            if let Some(id) = id {
                                ui.label(label);
                                self.entity_button(ui, id);
                            }
                        }
                    });
                }
                self.steps(ui, eval, rule, &links);
                if let Some(rule) = rule {
                    self.dependencies(ui, rule, &links);
                }
            });
        }
        if fired_only || !self.current || self.tick.truncated {
            return;
        }
        for rule in &self.scene.rules.rules {
            if seen.contains(rule.id.as_str()) || !self.matches(&rule.id) {
                continue;
            }
            let links = Links::inspect(rule);
            if self.subject.is_some_and(|id| !links.mentions(id)) {
                continue;
            }
            let status = if !rule.enabled {
                "Disabled"
            } else if self.tick.spent.contains(&rule.id) {
                "Already fired once"
            } else {
                "Trigger did not match"
            };
            ui.collapsing(format!("{} · {status}", rule.id), |ui| {
                let trigger = rule_graph_trigger_summary(
                    rule.trigger.clone(),
                    RuleGraphSummaryStyle::Compact,
                );
                ui.label(format!("{trigger} · priority {}", rule.priority));
                self.jump_buttons(ui, &rule.id, Part::Trigger);
                self.dependencies(ui, rule, &links);
            });
        }
    }

    fn steps(&mut self, ui: &mut egui::Ui, eval: &Evaluation, rule: Option<&Rule>, links: &Links) {
        for (i, check) in eval.conditions.iter().enumerate() {
            let (label, color) = match check.passed {
                Some(true) => ("Passed", egui::Color32::LIGHT_GREEN),
                Some(false) => ("Failed", ui.visuals().warn_fg_color),
                None => ("Skipped", ui.visuals().weak_text_color()),
            };
            ui.colored_label(color, format!("Condition {} · {label}", i + 1));
            if let Some(condition) = rule.and_then(|r| r.conditions.get(i)) {
                ui.label(requirement(self.scene, condition));
                self.jump_buttons(ui, &eval.id, Part::Condition(i));
                self.targets(ui, links.checks.get(i));
            }
            for read in &check.reads {
                ui.monospace(read);
            }
        }
        for (i, action) in eval.actions.iter().enumerate() {
            let order = action
                .order
                .map_or("Skipped".into(), |n| format!("Queued #{n}"));
            let summary = rule
                .and_then(|r| r.actions.get(i))
                .map(|a| rule_graph_action_summary(a, RuleGraphSummaryStyle::Detailed))
                .unwrap_or_else(|| action.command.clone());
            let response = ui.label(format!("Action {} · {order}   {summary}", i + 1));
            if !action.command.is_empty() {
                response.on_hover_text(&action.command);
            }
            for read in &action.reads {
                ui.monospace(read);
            }
            ui.monospace(&action.result);
            if rule.is_some() {
                self.jump_buttons(ui, &eval.id, Part::Action(i));
                self.targets(ui, links.effects.get(i));
            }
        }
    }

    fn targets(&mut self, ui: &mut egui::Ui, ids: Option<&std::collections::BTreeSet<EntityId>>) {
        if let Some(ids) = ids.filter(|ids| !ids.is_empty()) {
            ui.horizontal_wrapped(|ui| {
                for &id in ids {
                    self.entity_button(ui, id);
                }
            });
        }
    }
    fn entity_button(&mut self, ui: &mut egui::Ui, id: EntityId) {
        if let Some(entity) = self.scene.entity(id).filter(|_| self.current) {
            let label = object(self.scene, id);
            if ui
                .small_button(format!("{label}  {}", entity.position))
                .clicked()
            {
                self.jump = Some(Jump::Entity(id));
            }
        } else {
            ui.label(format!("#{id}"));
        }
    }

    fn jump_buttons(&mut self, ui: &mut egui::Ui, id: &str, part: Part) {
        ui.horizontal(|ui| {
            if ui.small_button("Graph").clicked() {
                self.jump = Some(Jump::Graph(id.into(), part));
            }
            if ui.small_button("Rule inspector").clicked() {
                self.jump = Some(Jump::Flat(id.into(), part));
            }
        });
    }

    fn dependencies(&mut self, ui: &mut egui::Ui, rule: &Rule, links: &Links) {
        ui.separator();
        ui.small("All linked objects at tick start, including skipped checks");
        for (kind, ids) in [("Reads", &links.reads), ("Changes", &links.writes)] {
            if ids.is_empty() {
                continue;
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(kind);
                for id in ids {
                    self.entity_button(ui, *id);
                    if let Some(active) = self.tick.activity.get(id) {
                        ui.small(if *active { "active" } else { "inactive" });
                    }
                }
            });
        }
        for text in links.flags.union(&links.flag_writes) {
            ui.label(format!("Flag · {text}"));
        }
        for item in &links.items {
            ui.label(format!("Item · {item}"));
        }
        for (room, dock) in &links.exits {
            ui.label(format!("Exit · {room} / {dock}"));
        }
        for dialog in &links.dialogs {
            ui.label(format!("Dialogue · {dialog}"));
        }
        for warning in &links.warnings {
            ui.colored_label(ui.visuals().warn_fg_color, warning);
        }
        if rule.once {
            ui.small("Runs once per installation of the scene rules.");
        }
    }
}

#[test]
fn the_map_marker_matches_the_linked_star_and_disappears_outside_inspection() {
    use crate::editor_viewport::EditorViewportContext;
    let room: Scene = serde_json::from_str(include_str!(
        "../../../../example_project/StarfallFerry/scenes/03_TwoBells.json"
    ))
    .unwrap();
    let mut editor = EditorUI::new();
    let scene = room.name.clone();
    let revision = playtest::revision(&room.rules);
    editor.scenes = vec![room];
    editor.playtest.open = true;
    let view = EditorViewportContext::new(
        egui::Rect::from_min_size(egui::pos2(10., 20.), egui::vec2(480., 352.)),
        (240, 176),
        false,
        glam::IVec2::ZERO,
        1.0,
    );
    assert!(selection_marker(&editor, &view).is_none());
    focus(
        &egui::Context::default(),
        &mut editor,
        &scene,
        &revision,
        Jump::Entity(12),
    )
    .unwrap();
    let (rect, label) =
        selection_marker(&editor, &view).expect("a failed check should highlight the star");
    assert_eq!(rect.min, egui::pos2(298., 84.));
    assert_eq!(rect.size(), egui::vec2(32., 32.));
    assert_eq!(label, "star #12");
    editor.playtest.open = false;
    assert!(selection_marker(&editor, &view).is_none());
}

fn selection_marker(
    editor: &EditorUI,
    view: &crate::editor_viewport::EditorViewportContext,
) -> Option<(egui::Rect, String)> {
    if !editor.playtest.open {
        return None;
    }
    let scene = editor.get_scene(editor.active_scene.as_deref()?)?;
    let &id = editor.selected_entity_ids().first()?;
    let entity = scene.entity(id)?;
    let rect = view.bounds_to_screen(entity.position, entity.size)?;
    Some((rect, object(scene, id)))
}

pub(crate) fn paint_marker(
    ui: &egui::Ui,
    editor: &EditorUI,
    view: &crate::editor_viewport::EditorViewportContext,
) {
    let Some((rect, label)) = selection_marker(editor, view) else {
        return;
    };
    let clip = view.display_rect();
    if !clip.intersects(rect) {
        return;
    }
    let painter = ui.painter().with_clip_rect(clip);
    let dark = egui::Color32::from_rgb(18, 19, 40);
    let accent = egui::Color32::from_rgb(105, 255, 215);
    for (width, color) in [(5.0_f32, dark), (2.0_f32, accent)] {
        painter.rect_stroke(
            rect.expand(2.),
            3.,
            egui::Stroke::new(width, color),
            egui::StrokeKind::Middle,
        );
    }
    let text = painter.layout_no_wrap(label, egui::FontId::proportional(13.), accent);
    let size = text.size();
    let mut pos = rect.center_top() - egui::vec2(size.x / 2., size.y + 8.);
    if pos.y < clip.top() + 2. {
        pos.y = rect.bottom() + 8.;
    }
    pos.x = pos.x.max(clip.left() + 4.).min(clip.right() - size.x - 4.);
    painter.rect_filled(egui::Rect::from_min_size(pos, size).expand(3.), 2., dark);
    painter.galley(pos, text, accent);
}
