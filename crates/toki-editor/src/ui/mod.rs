mod action_editor;
pub(crate) mod audio;
pub(crate) mod dialog_graph;
pub(crate) mod editor_context;
pub mod editor_domain;
pub mod editor_ui;
pub mod entity_editor;
pub(crate) mod entity_kind_policy;
pub(crate) mod graph_canvas;
pub mod hierarchy;
pub mod inspector;
pub mod inspector_trait;
pub mod interactions;
pub mod menus;
pub(crate) mod object_sheet_browser;
pub mod panel_layout;
pub mod panels;
mod presentation;
mod rule_validation;
pub mod sprite_editor;
pub(crate) mod ui_event_registry;
pub mod undo_redo;
pub mod widgets;

pub(crate) use crate::rule_graph;
pub use editor_ui::EditorUI;
pub(crate) mod atmosphere;
pub(crate) mod behavior;
pub(crate) mod behaviors;
pub(crate) mod hud_preview;
pub(crate) mod lighting;
pub(crate) mod playtest;
pub(crate) mod rule_presets;
pub(crate) mod spatial;

#[cfg(test)]
mod action_tests;

mod rule_browser;
#[cfg(test)]
mod scene_rules_bench;
