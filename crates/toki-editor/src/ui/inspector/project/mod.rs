mod controls;
mod display;
mod flags;
mod general;
mod metadata;
mod palettes;
mod runtime;
mod splash;
mod transitions;

use super::*;
use crate::project::apply_project_settings_draft;
#[cfg(test)]
use crate::project::ProjectSettingsDraft;
use crate::project::{validate_project_settings_draft, ProjectAssets, ProjectViewportModeDraft};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use toki_core::palette::{
    save_palette_asset_to_path, Palette, PaletteMismatchStrategy, PaletteSize,
};
use toki_core::project_assets::load_project_palettes;

impl InspectorSystem {
    pub(super) fn render_project_settings_panel(
        ui_state: &mut EditorUI,
        ui: &mut egui::Ui,
        project: Option<&mut Project>,
        _project_assets: Option<&mut ProjectAssets>,
        _config: Option<&EditorConfig>,
    ) {
        let Some(project) = project else {
            ui.heading("Project");
            ui.separator();
            ui.label("No project open.");
            ui.label("Open or create a project to edit project-wide settings.");
            return;
        };

        ui.heading("Project");
        ui.separator();

        let mut draft = ui_state.project_settings_draft_for(project).clone();
        let mut changed = false;
        let mut palette_files_changed = false;
        changed |= general::render_general_section(ui, &mut draft);
        ui.separator();
        flags::render_flags_section(ui, ui_state, project);
        ui.separator();
        changed |= transitions::render_transitions_section(ui, &mut draft);
        ui.separator();
        if controls::render(ui, &mut draft.controls) {
            crate::editor_services::commands::change_controls(ui_state, project, draft.controls);
        }
        ui.separator();
        changed |= display::render_display_section(ui_state, ui, &mut draft);
        ui.separator();
        changed |= splash::render_splash_section(ui, &mut draft);
        ui.separator();
        changed |= runtime::render_runtime_section(ui, project, &mut draft);
        ui.separator();
        let palette_outcome = palettes::render_palettes_section(ui_state, ui, project, &mut draft);
        changed |= palette_outcome.changed;
        palette_files_changed |= palette_outcome.palette_files_changed;
        ui.separator();
        metadata::render_metadata_section(ui, project);

        if changed && apply_project_settings_draft(project, &draft) {
            ui_state.set_title(&project.name);
            ui_state
                .project
                .set_available_palettes(&load_project_palette_files(project));
        } else if palette_files_changed {
            ui_state
                .project
                .set_available_palettes(&load_project_palette_files(project));
        }

        ui_state.project_settings_draft = Some((project.path.clone(), draft));
    }

    #[cfg(test)]
    pub(super) fn apply_project_settings_draft(
        project: &mut Project,
        draft: &ProjectSettingsDraft,
    ) -> bool {
        apply_project_settings_draft(project, draft)
    }
}

fn load_project_palette_files(project: &Project) -> BTreeMap<String, Palette> {
    load_project_palettes(&project.path).unwrap_or_else(|error| {
        tracing::warn!(
            "Failed to load project palettes from '{}': {}",
            project.path.display(),
            error
        );
        BTreeMap::new()
    })
}

fn project_palette_file_path(project: &Project, palette_id: &str) -> PathBuf {
    project
        .path
        .join("palettes")
        .join(format!("{palette_id}.json"))
}

fn save_project_palette_file(
    project: &Project,
    palette_id: &str,
    palette: &Palette,
) -> anyhow::Result<()> {
    let path = project_palette_file_path(project, palette_id);
    save_palette_asset_to_path(&path, palette).map_err(anyhow::Error::from)
}

fn remove_project_palette_file(project: &Project, palette_id: &str) -> anyhow::Result<()> {
    let path = project_palette_file_path(project, palette_id);
    if path.exists() {
        fs::remove_file(&path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use toki_core::project_runtime::ProjectFlagDefinition;
    use toki_core::FlagValue;

    #[test]
    fn deleting_first_flag_preserves_remaining_references() {
        let mut editor = EditorUI::new();
        let mut scene = toki_core::Scene::new("pond".into());
        scene.rules = serde_json::from_str(
            r#"{"rules":[{
            "id":"door","trigger":"OnUpdate",
            "conditions":[{"FlagSet":{"flag":"B"}}],
            "actions":[{"ClearFlag":{"flag":"C"}}]
        }]}"#,
        )
        .unwrap();
        let before = scene.rules.clone();
        editor.scenes = vec![scene];
        let declarations =
            [("A", 1), ("B", 2), ("C", 3)].map(|(id, value)| ProjectFlagDefinition {
                id: id.into(),
                default_value: FlagValue::Int(value),
            });
        use crate::editor_services::flags::{confirm, preview, FlagOperation};
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::new("pond".into(), root.path().into());
        editor.project.session = Some(project.session);
        project.metadata.runtime.flags.declarations = declarations.to_vec();
        let plan = preview(&editor, &project, FlagOperation::Delete("A".into())).unwrap();
        confirm(&mut editor, &mut project, plan).unwrap();
        assert_eq!(
            project.metadata.runtime.flags.declarations,
            declarations[1..]
        );
        assert_eq!(editor.scenes[0].rules, before);
    }
}

#[cfg(test)]
mod flag_reference_tests {
    use super::*;
    use crate::ui::{editor_context as context, editor_ui};
    use toki_core::rules::{RuleAction, RuleCondition};

    #[test]
    fn rename_updates_parsed_paths_detached_nodes_and_dirty_hud_without_touching_prose() {
        let mut editor = EditorUI::new();
        let expression = r#""héllo flags.letter" == "héllo flags.letter" && flags.letter + flags.letter > flags.letterbox"#;
        let mut scene = toki_core::Scene::new("pond".into());
        scene.rules = serde_json::from_str(
            r#"{"rules":[{
            "id":"door","trigger":"OnUpdate",
            "actions":[{"ClearFlag":{"flag":"letter"}}]
        }]}"#,
        )
        .unwrap();
        scene.rules.rules[0]
            .conditions
            .push(RuleCondition::Expression {
                expression: expression.into(),
            });
        let mut graph = crate::rule_graph::RuleGraph::from_rule_set(&scene.rules);
        let id = graph
            .add_action_node(RuleAction::ClearFlag {
                flag: "letter".into(),
            })
            .unwrap();
        graph.set_node_position(id, [77., 545.]).unwrap();
        editor_ui::set_rule_graph_for_scene(&mut editor, "pond".into(), graph);
        editor.scenes = vec![scene];
        let layout = &mut context::ui_editor_state_mut(&mut editor).ui;
        layout.draft = Some(
            serde_json::from_str(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../example_project/Bellwake/ui/vitals.json"
            )))
            .unwrap(),
        );
        layout.dirty = true;

        use crate::editor_services::flags::{confirm, preview, FlagOperation};
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::new("pond".into(), root.path().into());
        editor.project.session = Some(project.session);
        project.metadata.runtime.flags.declarations.push(
            toki_core::project_runtime::ProjectFlagDefinition {
                id: "letter".into(),
                ..Default::default()
            },
        );
        let plan = preview(
            &editor,
            &project,
            FlagOperation::Rename {
                from: "letter".into(),
                to: "gate_open".into(),
            },
        )
        .unwrap();
        confirm(&mut editor, &mut project, plan).unwrap();
        let expected = r#""héllo flags.letter" == "héllo flags.letter" && flags.gate_open + flags.gate_open > flags.letterbox"#;
        assert_eq!(
            editor.scenes[0].rules.rules[0].conditions[0],
            RuleCondition::Expression {
                expression: expected.into()
            }
        );
        let graph = editor_ui::rule_graph_for_scene(&editor, "pond").unwrap();
        assert_eq!(graph.to_rule_set().unwrap(), editor.scenes[0].rules);
        assert!(graph.nodes.iter().any(|node| node.id == id && node.position == [77.,545.] && matches!(&node.kind,crate::rule_graph::RuleGraphNodeKind::Action(RuleAction::ClearFlag { flag }) if flag == "gate_open")));
        let hud = serde_json::to_string(&context::ui_editor_state(&editor).ui.draft).unwrap();
        assert_eq!(hud.matches("flags.gate_open").count(), 3);
        assert!(!hud.contains("flags.letter"));
    }
}
