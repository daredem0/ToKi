//! Shared checks for the layout inspector and both document save paths.
use std::collections::BTreeSet;
use toki_core::{
    expression::Expression,
    project_runtime::ProjectUiEventDefinition,
    ui_layout::{
        UiBinding, UiLayoutAsset, UiProgressBinding, UiTextSegment, UiWidgetKind, UiWidgetNode,
    },
    value_path::ValuePath,
};

pub(crate) fn declared_ui_event_choices(declarations: &[ProjectUiEventDefinition]) -> Vec<String> {
    let mut choices = declarations
        .iter()
        .map(|declaration| declaration.id.trim())
        .filter(|id| !id.is_empty())
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    choices.sort();
    choices.dedup();
    choices
}

pub(crate) fn validate_ui_event_reference(
    event_id: &str,
    declarations: &[ProjectUiEventDefinition],
    label: &str,
) -> Option<String> {
    let trimmed = event_id.trim();
    if trimmed.is_empty() {
        return Some(format!("{label} requires a non-empty event id"));
    }
    let declared = declared_ui_event_choices(declarations);
    if !declared.is_empty() && !declared.iter().any(|candidate| candidate == trimmed) {
        return Some(format!(
            "{label} references undeclared UI event '{trimmed}'"
        ));
    }
    None
}

pub(crate) fn validate_ui_layout(
    layout: &UiLayoutAsset,
    declared_ui_events: &[ProjectUiEventDefinition],
) -> Vec<String> {
    let mut issues = Vec::new();
    if layout.id.as_str().trim().is_empty() {
        issues.push("Layout id must not be empty".to_string());
    }
    if let Err(e) = layout.root.validate_icons() {
        issues.push(e);
    }
    let mut seen = BTreeSet::<String>::new();
    validate_widget_recursive(&layout.root, declared_ui_events, &mut seen, &mut issues);
    issues
}

fn validate_widget_recursive(
    widget: &UiWidgetNode,
    declared_ui_events: &[ProjectUiEventDefinition],
    seen: &mut BTreeSet<String>,
    issues: &mut Vec<String>,
) {
    if widget.id.as_str().trim().is_empty() {
        issues.push("Widget id must not be empty".to_string());
    } else if !seen.insert(widget.id.to_string()) {
        issues.push(format!("Duplicate widget id '{}'", widget.id));
    }
    issues.extend(validate_widget(widget, declared_ui_events));
    for child in &widget.children {
        validate_widget_recursive(child, declared_ui_events, seen, issues);
    }
}

pub(crate) fn validate_widget(
    widget: &UiWidgetNode,
    declared_ui_events: &[ProjectUiEventDefinition],
) -> Vec<String> {
    let mut issues = Vec::new();
    if let Some(event_id) = widget.event_id.as_deref() {
        if let Some(issue) =
            validate_ui_event_reference(event_id, declared_ui_events, "Widget event")
        {
            issues.push(issue);
        }
    }
    for (label, gate) in [
        ("visible_if", widget.visible_if.as_deref()),
        ("enabled_if", widget.enabled_if.as_deref()),
    ] {
        if let Some(expression) = gate {
            if let Err(error) = Expression::parse(expression) {
                issues.push(format!(
                    "{} on '{}' is invalid: {}",
                    label, widget.id, error
                ));
            }
        }
    }
    validate_kind(widget, &mut issues);
    issues
}

fn validate_kind(widget: &UiWidgetNode, issues: &mut Vec<String>) {
    let mut check = |binding: &UiBinding| validate_binding(binding, issues, &widget.id);
    match &widget.kind {
        UiWidgetKind::Image { index, .. } => {
            if let Some(binding) = index {
                check(binding);
            }
        }
        UiWidgetKind::IconMeter { value, .. } => check(value),
        UiWidgetKind::Label { content } | UiWidgetKind::Button { label: content } => {
            for segment in &content.segments {
                if let UiTextSegment::Binding { binding } = segment {
                    check(binding);
                }
            }
        }
        UiWidgetKind::ProgressBar { value } | UiWidgetKind::Slider { value, .. } => match value {
            UiProgressBinding::CurrentMax { current, max } => {
                check(current);
                check(max);
            }
            UiProgressBinding::Percent { percent } => check(percent),
        },
        UiWidgetKind::GridContainer { columns, .. } => {
            if *columns == 0 {
                issues.push(format!(
                    "GridContainer '{}' must have at least one column",
                    widget.id
                ));
            }
        }
    }
}

fn validate_binding(
    binding: &UiBinding,
    issues: &mut Vec<String>,
    widget_id: &toki_core::UiWidgetId,
) {
    match binding {
        UiBinding::ValuePath { path, .. } => {
            if let Err(error) = ValuePath::parse(path) {
                issues.push(format!(
                    "Widget '{}' has invalid value path '{}': {}",
                    widget_id, path, error
                ));
            }
        }
        UiBinding::Expression { expression, .. } => {
            if let Err(error) = Expression::parse(expression) {
                issues.push(format!(
                    "Widget '{}' has invalid expression '{}': {}",
                    widget_id, expression, error
                ));
            }
        }
    }
}
