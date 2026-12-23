use anyhow::Result;
use jsonschema::JSONSchema;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

use crate::io::{read_text_file_with_limit, DEFAULT_TEXT_FILE_SIZE_LIMIT};
use crate::project::ProjectAssets;
use toki_core::entity::validate_entity_definition_warnings;
use toki_core::Scene;

pub(crate) mod layout;

pub struct AssetValidator {
    schemas: HashMap<String, JSONSchema>,
}

impl AssetValidator {
    pub fn new() -> Result<Self> {
        let mut schemas = HashMap::new();

        for (schema_type, schema_content) in toki_schemas::SCHEMA_FILES {
            let schema_value: Value = serde_json::from_str(schema_content)
                .map_err(|e| anyhow::anyhow!("Failed to parse {} schema: {}", schema_type, e))?;

            let compiled_schema = JSONSchema::compile(&schema_value)
                .map_err(|e| anyhow::anyhow!("Failed to compile {} schema: {}", schema_type, e))?;

            schemas.insert(schema_type.to_string(), compiled_schema);
        }

        tracing::info!("Loaded {} JSON schemas for validation", schemas.len());
        Ok(Self { schemas })
    }

    pub fn validate_project_assets(&self, project_assets: &ProjectAssets) -> Result<()> {
        tracing::info!("🔍 Starting project asset validation");

        let mut total_files = 0;
        let mut valid_files = 0;

        // Validate scenes
        for (scene_name, scene_asset) in &project_assets.scenes {
            total_files += 1;
            if self.validate_and_log_file(&scene_asset.path, "scene", scene_name) {
                valid_files += 1;
            }
        }

        // Validate entities
        for (entity_name, entity_asset) in &project_assets.entities {
            total_files += 1;
            if self.validate_and_log_file(&entity_asset.path, "entity", entity_name) {
                valid_files += 1;
            }
        }

        // Validate sprite atlases
        for (atlas_name, atlas_asset) in &project_assets.sprite_atlases {
            total_files += 1;
            if self.validate_and_log_file(&atlas_asset.path, "atlas", atlas_name) {
                valid_files += 1;
            }
        }

        // Validate tilemaps
        for (map_name, map_asset) in &project_assets.tilemaps {
            total_files += 1;
            if self.validate_and_log_file(&map_asset.path, "map", map_name) {
                valid_files += 1;
            }
        }

        // Validate authored UI layouts
        for (layout_name, layout_asset) in &project_assets.ui_layouts {
            total_files += 1;
            if self.validate_and_log_file(&layout_asset.path, "ui_layout", layout_name) {
                valid_files += 1;
            }
        }

        tracing::info!(
            "✅ Project validation complete: {}/{} files valid",
            valid_files,
            total_files
        );

        Ok(())
    }

    fn validate_and_log_file(&self, file_path: &Path, schema_type: &str, asset_name: &str) -> bool {
        let file_path_str = file_path.to_string_lossy();

        // Read and parse JSON
        let content = match read_text_file_with_limit(
            file_path,
            DEFAULT_TEXT_FILE_SIZE_LIMIT,
            "validation asset",
        ) {
            Ok(content) => content,
            Err(e) => {
                tracing::error!(
                    "❌ {} '{}': Failed to read file {}: {}",
                    schema_type,
                    asset_name,
                    file_path_str,
                    e
                );
                return false;
            }
        };

        let json_value: Value = match serde_json::from_str(&content) {
            Ok(value) => value,
            Err(e) => {
                tracing::error!(
                    "❌ {} '{}': Invalid JSON in {}: {}",
                    schema_type,
                    asset_name,
                    file_path_str,
                    e
                );
                return false;
            }
        };

        // Get schema
        let schema = match self.schemas.get(schema_type) {
            Some(schema) => schema,
            None => {
                tracing::error!(
                    "❌ {} '{}': No schema found for type: {}",
                    schema_type,
                    asset_name,
                    schema_type
                );
                return false;
            }
        };

        // Validate
        let validation_result = schema.validate(&json_value);
        match validation_result {
            Ok(_) => {
                tracing::info!("✅ {} '{}': Valid", schema_type, asset_name);
                self.log_phase7_warnings(schema_type, asset_name, &json_value);
                true
            }
            Err(errors) => {
                tracing::error!(
                    "❌ {} '{}': Schema validation failed:",
                    schema_type,
                    asset_name
                );
                for error in errors {
                    tracing::error!("   At '{}': {}", error.instance_path, error);
                }
                false
            }
        }
    }

    fn log_phase7_warnings(&self, schema_type: &str, asset_name: &str, json_value: &Value) {
        match schema_type {
            "entity" => {
                if let Ok(definition) = serde_json::from_value::<toki_core::entity::EntityDefinition>(
                    json_value.clone(),
                ) {
                    for warning in validate_entity_definition_warnings(&definition) {
                        tracing::warn!("⚠ entity '{}': {}", asset_name, warning);
                    }
                }
            }
            "scene" => {
                if let Ok(scene) = serde_json::from_value::<Scene>(json_value.clone()) {
                    for entity in scene.entities() {
                        let stored = toki_core::entity::StoredEntity::new(
                            entity.clone(),
                            scene.optional_components(entity.id),
                        );
                        for warning in toki_core::entity::validate_stored_entity_warnings(&stored) {
                            tracing::warn!(
                                "⚠ scene '{}' entity {}: {}",
                                asset_name,
                                stored.entity.id,
                                warning
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
