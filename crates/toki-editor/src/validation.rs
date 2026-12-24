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
use crate::project::ProjectAssets;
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
pub(crate) mod layout;

pub struct AssetValidator {
    schemas: HashMap<&'static str, JSONSchema>,
}

#[derive(Default, Debug)]
pub(crate) struct ValidationReport {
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
}

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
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
            tracing::error!("{} — {issue}", path.display());
        }
        self.findings.insert(path.to_owned(), issues);
    }

    pub(crate) fn summary(&self) -> String {
        let valid = self.total - self.findings.len();
        let counts = format!("{valid}/{} files valid", self.total);
        let Some((file, issues)) = self.findings.first_key_value() else {
            return counts;
        };
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        format!("{counts}. {name} — {}. See Console for details.", issues[0])
    }

    #[cfg(test)]
    pub(crate) fn diagnostics(&self) -> Vec<String> {
        self.findings
            .iter()
            .flat_map(|(file, issues)| {
                issues
                    .iter()
                    .map(|issue| format!("{} — {issue}", file.display()))
            })
            .collect()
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

    pub(crate) fn validate_project_assets(&self, assets: &ProjectAssets) -> ValidationReport {
        let mut report = ValidationReport::default();
        let catalog = audio::scan(&assets.project_path, self, &mut report);
        for asset in assets.scenes.values() {
            self.validate_and_log_file(
                &mut report,
                &asset.path,
                "scene",
                |scene: Scene, issues| {
                    if let Err(error) = assets.validate_presentation(&scene, &[]) {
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
                    log_scene_warnings(&asset.path, &scene);
                },
            );
        }
        for asset in assets.entities.values() {
            self.validate_and_log_file(
                &mut report,
                &asset.path,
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
                        tracing::warn!("{} — {warning}", asset.path.display());
                    }
                },
            );
        }
        for asset in assets.tilemaps.values() {
            self.validate_and_log_file(&mut report, &asset.path, "map", |_: TileMap, _| {});
        }
        let mut atlases = HashMap::new();
        for (name, asset) in &assets.sprite_atlases {
            self.validate_and_log_file(&mut report, &asset.path, "atlas", |atlas: AtlasMeta, _| {
                atlases.insert(name.as_str(), atlas);
            });
        }
        for asset in assets.ui_layouts.values() {
            self.validate_and_log_file(
                &mut report,
                &asset.path,
                "ui_layout",
                |layout: UiLayoutAsset, issues| {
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

fn log_scene_warnings(path: &Path, scene: &Scene) {
    for entity in scene.entities() {
        let Some(stored) = scene.stored_entity(entity.id) else {
            continue;
        };
        for warning in validate_stored_entity_warnings(&stored) {
            tracing::warn!("{} entity {} — {warning}", path.display(), entity.id);
        }
    }
}
