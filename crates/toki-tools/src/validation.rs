//! Validate a complete scan. Bad documents are findings, while failed setup
//! (loading the project or compiling the schemas) prevents a scan.
use anyhow::Result;
use jsonschema::JSONSchema;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
};

use crate::io::{read_text_file_with_limit, DEFAULT_TEXT_FILE_SIZE_LIMIT};
use crate::Inventory;
use anyhow::ensure;
use toki_core::{
    assets::{atlas::AtlasMeta, tilemap::TileMap},
    entity::{
        validate_entity_definition_warnings, validate_stored_entity_warnings, EntityDefinition,
    },
    ui_layout::UiLayoutAsset,
    Scene,
};

mod audio;
#[path = "validation/icons.rs"]
mod icons;
pub mod layout;

pub struct AssetValidator {
    schemas: HashMap<&'static str, JSONSchema>,
}

#[derive(Default, Debug)]
pub struct ValidationReport {
    total: usize,
    findings: BTreeMap<PathBuf, Vec<Finding>>,
}

#[derive(Debug)]
enum Finding {
    Read(String),
    Json(String),
    Schema(String, String),
    Decode(String, String),
    Reference(String, String),
    Warning(String),
}

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Warning(message) => f.write_str(message),
            Self::Read(reason) => write!(f, "Read failed. {reason}"),
            Self::Json(reason) => write!(f, "Invalid JSON. {reason}"),
            Self::Schema(field, reason) => write!(f, "Schema {field} — {reason}"),
            Self::Decode(field, reason) => write!(f, "Decode {field} — {reason}"),
            Self::Reference(field, reason) => write!(f, "Reference {field} — {reason}"),
        }
    }
}

impl ValidationReport {
    fn record(&mut self, path: &Path, issues: Vec<Finding>) {
        self.total += 1;
        if issues.is_empty() {
            tracing::info!("{} passed validation", path.display());
            return;
        }
        for issue in &issues {
            if matches!(issue, Finding::Warning(_)) {
                tracing::warn!("{} — {issue}", path.display())
            } else {
                tracing::error!("{} — {issue}", path.display());
            }
        }
        self.findings.insert(path.to_owned(), issues);
    }

    fn record_decoded<T, E: std::fmt::Display>(&mut self, path: &Path, decoded: Result<T, E>) {
        let issues = decoded
            .err()
            .map(|e| Finding::Decode(String::new(), e.to_string()))
            .into_iter()
            .collect();
        self.record(path, issues);
    }
    pub fn count(&self) -> usize {
        self.total
    }
    pub fn issues(&self, root: &Path) -> Vec<Value> {
        self.findings
            .iter()
            .flat_map(|(path, list)| {
                let path = path.strip_prefix(root).unwrap_or(path);
                list.iter().map(move |issue| issue.diagnostic(path))
            })
            .collect()
    }
    fn errors(&self) -> impl Iterator<Item = (&Path, &Finding)> {
        self.findings.iter().flat_map(|(path, list)| {
            list.iter()
                .filter(|issue| issue.is_error())
                .map(move |issue| (path.as_path(), issue))
        })
    }
    pub fn has_errors(&self) -> bool {
        self.errors().next().is_some()
    }
    pub fn counts(&self) -> String {
        let invalid = self
            .findings
            .values()
            .filter(|v| v.iter().any(Finding::is_error))
            .count();
        format!("{}/{} files valid", self.total - invalid, self.total)
    }
    pub fn summary(&self) -> String {
        let counts = self.counts();
        let Some((file, issue)) = self.errors().next() else {
            return counts;
        };
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        format!("{counts}. {name} — {issue}. See Console for details.")
    }
    pub fn diagnostics(&self) -> Vec<String> {
        self.errors()
            .map(|(file, issue)| format!("{} — {issue}", file.display()))
            .collect()
    }
}
impl Finding {
    fn is_error(&self) -> bool {
        !matches!(self, Self::Warning(_))
    }
    fn diagnostic(&self, path: &Path) -> Value {
        let (code, pointer) = match self {
            Self::Warning(_) => ("component", ""),
            Self::Read(_) => ("read", ""),
            Self::Json(_) => ("json", ""),
            Self::Schema(field, _) => ("schema", field.as_str()),
            Self::Decode(field, _) => ("decode", field.as_str()),
            Self::Reference(field, _) => ("reference", field.as_str()),
        };
        let severity = if self.is_error() { "error" } else { "warning" };
        serde_json::json!({"code":code,"severity":severity,"path":path,"pointer":pointer,"message":self.to_string()})
    }
}

impl AssetValidator {
    pub fn new() -> Result<Self> {
        let mut schemas = HashMap::new();
        for (kind, source) in toki_schemas::SCHEMA_FILES {
            let value: Value = serde_json::from_str(source)?;
            let schema = JSONSchema::compile(&value)
                .map_err(|error| anyhow::anyhow!("Failed to compile {kind} schema. {error}"))?;
            schemas.insert(kind, schema);
        }
        Ok(Self { schemas })
    }

    pub fn validate_project_assets(&self, assets: &Inventory) -> ValidationReport {
        let mut report = ValidationReport::default();
        let catalog = audio::scan(&assets.project_path, self, &mut report);
        for asset in assets.scenes.values() {
            self.validate_and_log_file(&mut report, asset, "scene", |scene: Scene, issues| {
                if let Err(error) = validate_presentation(&scene, &[], |id| {
                    assets.scenes.get(id).map(PathBuf::as_path)
                }) {
                    issues.push(Finding::Reference(
                        "/presentation".into(),
                        error.to_string(),
                    ));
                }
                audio::Bindings {
                    catalog: &catalog,
                    issues,
                }
                .scene(&scene);
                if let Err(error) = validate_lighting_links(&scene) {
                    issues.push(Finding::Reference("/lighting".into(), error.to_string()));
                }
                scene_warnings(&scene, issues);
            });
        }
        for asset in assets.documents.entities.values() {
            self.validate_and_log_file(
                &mut report,
                asset,
                "entity",
                |def: EntityDefinition, issues| {
                    audio::Bindings {
                        catalog: &catalog,
                        issues,
                    }
                    .actor("", def.audio.cues.as_deref(), || {
                        def.animations.frame_counts()
                    });
                    for warning in validate_entity_definition_warnings(&def) {
                        issues.push(Finding::Warning(warning));
                    }
                },
            );
        }
        for asset in assets.documents.tilemaps.values() {
            self.validate_and_log_file(&mut report, asset, "map", |_: TileMap, _| {});
        }
        for path in assets.documents.tilesets.values() {
            self.validate_and_log_file(
                &mut report,
                path,
                "tileset",
                |_: toki_core::assets::tileset::TileSetMeta, _| {},
            );
        }
        for path in assets.documents.palettes.values() {
            report.record_decoded(path, toki_core::palette::load_palette_asset_from_path(path));
        }
        for path in &assets.documents.unknown_sprites {
            self.validate_and_log_file(&mut report, path, "atlas", |_: AtlasMeta, _| {});
        }
        for path in assets.documents.object_sheets.values() {
            self.validate_and_log_file(
                &mut report,
                path,
                "object_sheet",
                |_: toki_core::assets::object_sheet::ObjectSheetMeta, _| {},
            );
        }
        for path in assets.documents.dialogs.values() {
            report.record_decoded(path, toki_core::project_assets::load_dialog_from_path(path));
        }
        let mut atlases = HashMap::new();
        for (name, asset) in &assets.documents.sprite_atlases {
            self.validate_and_log_file(&mut report, asset, "atlas", |atlas: AtlasMeta, _| {
                atlases.insert(name.as_str(), atlas);
            });
        }
        let events = match toki_core::project_assets::load_runtime_settings(&assets.project_path) {
            Ok(settings) => settings
                .map(|s| s.ui.event_declarations)
                .unwrap_or_default(),
            Err(error) => {
                report.record(
                    &assets.project_path.join("project.toml"),
                    vec![Finding::Decode("/runtime".into(), error.to_string())],
                );
                Vec::new()
            }
        };
        for asset in assets.documents.ui_layouts.values() {
            self.validate_and_log_file(
                &mut report,
                asset,
                "ui_layout",
                |layout: UiLayoutAsset, issues| {
                    issues.extend(
                        layout::validate_ui_layout(&layout, &events)
                            .into_iter()
                            .map(|message| Finding::Reference("/root".into(), message)),
                    );
                    icons::check(&atlases, &layout.root, issues);
                },
            );
        }
        tracing::info!("Validation complete. {}", report.summary());
        report
    }

    fn validate_and_log_file<T: DeserializeOwned>(
        &self,
        report: &mut ValidationReport,
        path: &Path,
        kind: &str,
        inspect: impl FnOnce(T, &mut Vec<Finding>),
    ) {
        let mut issues = Vec::new();
        match self.read_document(path, kind, &mut issues) {
            Ok(document) if issues.is_empty() => inspect(document, &mut issues),
            Ok(_) => {}
            Err(issue) => issues.push(issue),
        }
        report.record(path, issues);
    }

    fn read_document<T: DeserializeOwned>(
        &self,
        path: &Path,
        kind: &str,
        issues: &mut Vec<Finding>,
    ) -> Result<T, Finding> {
        let source =
            read_text_file_with_limit(path, DEFAULT_TEXT_FILE_SIZE_LIMIT, "validation asset")
                .map_err(|e| Finding::Read(e.to_string()))?;
        let json: Value =
            serde_json::from_str(&source).map_err(|e| Finding::Json(e.to_string()))?;
        if let Err(errors) = self.schemas[kind].validate(&json) {
            issues.extend(
                errors.map(|error| {
                    Finding::Schema(error.instance_path.to_string(), error.to_string())
                }),
            );
        }
        // Decode the original bytes so duplicate fields are visible to Serde.
        let mut reader = serde_json::Deserializer::from_str(&source);
        serde_path_to_error::deserialize(&mut reader)
            .map_err(|error| Finding::Decode(json_pointer(error.path()), error.inner().to_string()))
    }
}

fn json_pointer(path: &serde_path_to_error::Path) -> String {
    use serde_path_to_error::Segment;
    path.iter()
        .map(|segment| match segment {
            Segment::Seq { index } => format!("/{index}"),
            _ => format!(
                "/{}",
                segment.to_string().replace('~', "~0").replace('/', "~1")
            ),
        })
        .collect()
}

fn scene_warnings(scene: &Scene, issues: &mut Vec<Finding>) {
    for entity in scene.entities() {
        let Some(stored) = scene.stored_entity(entity.id) else {
            continue;
        };
        for warning in validate_stored_entity_warnings(&stored) {
            issues.push(Finding::Warning(format!(
                "entity {} — {warning}",
                entity.id
            )));
        }
    }
}

pub fn validate_lighting_links(scene: &Scene) -> Result<()> {
    use toki_core::{lighting::LightCommand, rules::RuleAction};
    if let Some(data) = &scene.atmosphere {
        data.validate()
            .map_err(|e| anyhow::anyhow!("Scene '{}' {e}", scene.name))?;
    }
    if let Some(data) = &scene.lighting {
        for lamp in &data.lights {
            if let Some(id) = lamp.attachment {
                ensure!(
                    scene.get_entity(id).is_some(),
                    "Scene '{}' lamp '{}' refers to missing entity #{id}",
                    scene.name,
                    lamp.id
                );
            }
        }
    }
    for rule in &scene.rules.rules {
        for action in &rule.actions {
            if let RuleAction::Atmosphere(command) = action {
                command.validate().map_err(|e| {
                    anyhow::anyhow!("Scene '{}' rule '{}' {e}", scene.name, rule.id)
                })?;
            }
            let RuleAction::Lighting {
                command: LightCommand::PlayTimeline { timeline, .. },
                ..
            } = action
            else {
                continue;
            };
            ensure!(
                scene
                    .lighting
                    .as_ref()
                    .is_some_and(|s| s.timelines.iter().any(|t| t.id == *timeline)),
                "Scene '{}' rule '{}' refers to missing timeline '{timeline}'",
                scene.name,
                rule.id
            );
        }
    }
    Ok(())
}

pub fn validate_presentation<'a>(
    scene: &Scene,
    working: &[Scene],
    path: impl FnOnce(&str) -> Option<&'a Path>,
) -> Result<()> {
    let Some(sequence) = &scene.presentation else {
        return Ok(());
    };
    sequence.validate(&scene.name)?;
    let name = sequence.next_scene.as_str();
    let loaded;
    let target = if let Some(target) = working.iter().find(|s| s.name == name) {
        Some(target)
    } else if let Some(asset) = path(name) {
        loaded = toki_core::project_assets::load_scene_from_path(asset)?;
        Some(&loaded)
    } else {
        None
    };
    sequence.validate_destination(target)?;
    Ok(())
}

#[test]
fn advisory_findings_reach_tools_without_invalidating_a_document() {
    let mut report = ValidationReport::default();
    report.record(
        Path::new("scenes/quay.json"),
        vec![Finding::Warning("check component".into())],
    );
    assert!(!report.has_errors());
    assert_eq!(report.summary(), "1/1 files valid");
    let findings = report.issues(Path::new("scenes"));
    assert_eq!(findings[0]["severity"], "warning");
    assert_eq!(findings[0]["path"], "quay.json");
}
