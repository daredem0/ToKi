//! Check links against the catalog used by preview and runtime playback.
use super::{AssetValidator, Finding, ValidationReport};
use std::path::Path;
use toki_audio::CueCatalog;
use toki_core::{
    audio::{ActorCues, Cue, CueId, CueKind},
    project_assets::find_json_files,
    rules::{RuleAction, RuleTrigger},
    Scene,
};

pub(super) fn scan(
    root: &Path,
    validator: &AssetValidator,
    report: &mut ValidationReport,
) -> CueCatalog {
    let dir = root.join("assets/audio/cues");
    let (catalog, files) =
        match CueCatalog::load(root).and_then(|lib| Ok((lib, find_json_files(&dir)?))) {
            Ok(pair) => pair,
            Err(err) => {
                report.record(&dir, vec![Finding::Read(err.to_string())]);
                return Default::default();
            }
        };
    let mut ids = std::collections::BTreeMap::new();
    for file in files {
        validator.validate_and_log_file(report, &file, "cue", |cue: Cue, issues| {
            if let Err(why) = cue.validate() {
                issues.push(Finding::Reference("/".into(), why.into()));
            }
            if let Some(first) = ids.insert(cue.id.clone(), file.clone()) {
                issues.push(Finding::Reference(
                    "/id".into(),
                    format!("Duplicate cue {} in {}", cue.id, first.display()),
                ));
            }
            for (i, id) in cue.clips.iter().enumerate() {
                if catalog.path(id).is_none() {
                    issues.push(Finding::Reference(
                        format!("/clips/{i}"),
                        format!("Missing or ambiguous recording {id}"),
                    ));
                }
            }
        });
    }
    catalog
}

pub(super) struct Bindings<'a> {
    pub catalog: &'a CueCatalog,
    pub issues: &'a mut Vec<Finding>,
}

impl Bindings<'_> {
    fn check(&mut self, path: String, id: &CueId, kind: CueKind) {
        if let Err(why) = self.catalog.check(id, kind) {
            self.issues.push(Finding::Reference(path, why));
        }
    }

    pub fn actor(
        &mut self,
        prefix: &str,
        profile: Option<&ActorCues>,
        frames: impl FnOnce() -> toki_core::animation::FrameCounts,
    ) {
        let Some(profile) = profile else {
            return;
        };
        if !profile.markers.is_empty() {
            let counts = frames();
            for (i, m) in profile.markers.iter().enumerate() {
                let path = format!("{prefix}/audio/cues/markers/{i}");
                match counts.get(&m.state) {
                    None => self.issues.push(Finding::Reference(
                        format!("{path}/state"),
                        format!("Missing animation {:?}", m.state),
                    )),
                    Some(&n) if usize::from(m.frame) >= n => self.issues.push(Finding::Reference(
                        format!("{path}/frame"),
                        format!("{:?} has {n} frames, starting at 0", m.state),
                    )),
                    _ => {}
                }
            }
        }
        for (field, id) in profile.bindings() {
            self.check(format!("{prefix}/audio/cues/{field}"), id, CueKind::OneShot);
        }
    }

    pub fn scene(&mut self, scene: &Scene) {
        if let Some(weather) = &scene.atmosphere {
            for (field, cue, kind) in weather.audio.bindings() {
                self.check(format!("/atmosphere/audio/{field}"), cue, kind);
            }
        }
        for (i, e) in scene.audio.emitters.iter().enumerate() {
            self.check(format!("/audio/emitters/{i}/cue"), &e.cue, CueKind::Loop);
            if let Some(id) = e.entity.filter(|id| scene.entity(*id).is_none()) {
                self.issues.push(Finding::Reference(
                    format!("/audio/emitters/{i}/entity"),
                    format!("Missing entity {id}"),
                ));
            }
        }
        for (i, entity) in scene.entities().iter().enumerate() {
            self.actor(
                &format!("/entities/{i}"),
                entity.audio.cues.as_deref(),
                || entity.rendering.frame_counts(),
            );
        }
        self.rules(scene);
    }

    fn rules(&mut self, scene: &Scene) {
        for (i, rule) in scene.rules.rules.iter().enumerate() {
            for (j, a) in rule.actions.iter().enumerate() {
                if let RuleAction::PlayCue(action) = a {
                    self.check(
                        format!("/rules/rules/{i}/actions/{j}/PlayCue/cue"),
                        &action.cue,
                        CueKind::OneShot,
                    );
                }
                if let RuleAction::PlaySound { sound_id, .. } = a {
                    self.warn_on_overlap(scene, &rule.trigger, &rule.id, sound_id);
                }
            }
        }
    }

    fn warn_on_overlap(&self, scene: &Scene, trigger: &RuleTrigger, rule: &str, clip: &str) {
        let death = matches!(trigger, RuleTrigger::OnDeath { .. });
        if !death && !matches!(trigger, RuleTrigger::OnDamaged { .. }) {
            return;
        }
        let overlap = scene
            .entities()
            .iter()
            .filter_map(|e| e.audio.cues.as_deref())
            .any(|c| {
                let slots = if death {
                    [&c.death, &None, &None]
                } else {
                    [&c.hurt, &c.swing, &c.impact]
                };
                slots.iter().filter_map(|c| c.as_ref()).any(|id| {
                    self.catalog
                        .get(id)
                        .is_some_and(|cue| cue.clips.iter().any(|name| name.as_str() == clip))
                })
            });
        if overlap {
            tracing::warn!(
                "Scene {} rule {rule} and actor cues may both play {clip}",
                scene.name
            );
        }
    }
}
