//! Editor graph nodes are the only flag references outside project data.
use super::rule_links::FlagReferences;
use crate::rule_graph::{RuleGraph, RuleGraphNodeKind};
use anyhow::Result;

pub(super) fn graph(refs: &mut FlagReferences, scene: &str, graph: &mut RuleGraph) -> Result<()> {
    for node in &mut graph.nodes {
        let path = format!("{scene} / graph node {}", node.id);
        match &mut node.kind {
            RuleGraphNodeKind::Trigger(_) => (),
            RuleGraphNodeKind::Condition(c) => refs.condition(path, c)?,
            RuleGraphNodeKind::Action(a) => refs.action(path, a)?,
        }
    }
    Ok(())
}
