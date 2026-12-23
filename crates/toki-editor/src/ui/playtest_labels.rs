//! Readable descriptions of authored conditions. Actual values always come
//! from the trace, never from evaluating an expression a second time.
use crate::ui::editor_domain::{rule_key_label, rule_target_label};
use toki_core::{
    entity::EntityId,
    rules::{EntryReason, RangeArea, RuleCondition, RuleTarget},
    Scene,
};

pub(super) fn object(scene: &Scene, id: EntityId) -> String {
    let Some(e) = scene.entity(id) else {
        return format!("#{id}");
    };
    let label = e
        .definition_name
        .as_ref()
        .map(|n| n.as_str())
        .unwrap_or(&e.category);
    format!("{label} #{id}")
}

fn moments(reasons: &[EntryReason]) -> String {
    if reasons.is_empty() {
        return "No entry reason selected".to_string();
    }
    let names = reasons
        .iter()
        .map(|r| match r {
            EntryReason::Start => "project start",
            EntryReason::Transition => "room transition",
            EntryReason::Restore => "slot restore",
            EntryReason::Later => "later ticks",
        })
        .collect::<Vec<_>>();
    format!("Allowed on {}", names.join(" or "))
}

pub(super) fn requirement(scene: &Scene, condition: &RuleCondition) -> String {
    use RuleCondition::*;
    let name = |target: &RuleTarget| match target {
        RuleTarget::Entity(id) => object(scene, *id),
        _ => rule_target_label(*target),
    };
    match condition {
        Always => "Always allowed".into(),
        EntryReason { any_of } => moments(any_of),
        Expression { expression } => expression.clone(),
        TargetExists { target } => format!("{} must exist", name(target)),
        KeyHeld { key } => format!("{} must be held", rule_key_label(*key)),
        EntityActive { target, is_active } => {
            let state = if *is_active { "active" } else { "inactive" };
            format!("{} must be {state}", name(target))
        }
        HealthAbove { target, threshold } => {
            format!("{} needs more than {threshold} HP", name(target))
        }
        HealthBelow { target, threshold } => {
            format!("{} needs less than {threshold} HP", name(target))
        }
        TriggerOtherIsPlayer => "Other must be the player".into(),
        TriggerOtherIsKind { kind } => format!("Other must have kind {kind:?}"),
        TriggerOtherHasTag { tag } => format!("Other needs tag {tag}"),
        EntityIsKind { target, kind } => format!("{} must have kind {kind:?}", name(target)),
        EntityHasTag { target, tag } => format!("{} needs tag {tag}", name(target)),
        HasInventoryItem {
            target,
            item_id,
            min_count,
        } => format!(
            "{} must carry at least {min_count} × {item_id}",
            name(target)
        ),
        FlagEquals { flag, value } => format!(
            "{flag} must equal {}",
            crate::rule_graph_ui::flag_value_summary(value)
        ),
        FlagSet { flag } => format!("{flag} must be set"),
        FlagGreaterThan { flag, value } => format!("{flag} must be greater than {value}"),
        WithinRange {
            origin,
            target,
            area,
            inside,
        } => {
            let area = match area {
                RangeArea::Circle {radius} => format!("a circle of radius {radius} px"),
                RangeArea::Rectangle {half_width,half_height} => format!(
                    "a rectangle extending {half_width} px horizontally and {half_height} px vertically"
                ),
            };
            let relation = if *inside { "inside" } else { "outside" };
            format!(
                "{} must be {relation} {area} around {}",
                name(target),
                name(origin)
            )
        }
        InteractionFocus {
            target,
            radius,
            mode,
            focused,
        } => {
            let relation = if *focused { "must be" } else { "must not be" };
            format!(
                "{} {relation} the nearest eligible character within {radius} px · {mode:?}",
                name(target)
            )
        }
    }
}
