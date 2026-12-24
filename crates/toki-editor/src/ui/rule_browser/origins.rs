//! A projection of a graph never changes node positions or the authored edges.
use super::{Location, RuleGraph, RulePart};
use std::collections::{BTreeSet, HashMap};

#[derive(Default)]
pub(super) struct Origins {
    pub compiled: Option<toki_core::rules::RuleSet>,
    pub drafts: BTreeSet<u64>,
    pub error: Option<String>,
    paths: HashMap<String, Vec<(RulePart, u64)>>,
    uses: HashMap<u64, Vec<Location>>,
}

pub(super) struct Cached {
    pub scene: String,
    pub graph: Option<RuleGraph>,
    pub origins: Origins,
}

impl Origins {
    pub fn build(scene: &str, graph: &RuleGraph) -> Self {
        let mut result = Self::default();
        let compiled = graph.compile_with_origins(|i, node, part| {
            let id = &graph.chains[i].rule_id;
            result
                .paths
                .entry(id.clone())
                .or_default()
                .push((part, node));
            result
                .uses
                .entry(node)
                .or_default()
                .push(Location::new(scene, id, part));
        });
        match compiled {
            Ok(rules) => result.compiled = Some(rules),
            Err(error) => {
                // Compilation may have visited only a prefix. Never navigate via a partial map.
                result.error = Some(format!("Unfinished graph · {error:?}"));
                result.paths.clear();
                result.uses.clear();
            }
        }
        result.drafts.extend(
            graph
                .nodes
                .iter()
                .map(|n| n.id)
                .filter(|id| !result.uses.contains_key(id)),
        );
        result
    }

    pub fn node(&self, rule: &str, part: RulePart) -> Option<u64> {
        let mut matches = self.paths.get(rule)?.iter().filter(|(p, _)| *p == part);
        let id = matches.next()?.1;
        matches.next().is_none().then_some(id)
    }

    pub fn consumers(&self, node: u64) -> &[Location] {
        self.uses.get(&node).map_or(&[], Vec::as_slice)
    }

    pub fn focus(&self, graph: &RuleGraph, rule: &str) -> Option<RuleGraph> {
        let id = self.node(rule, RulePart::Trigger)?;
        let nodes: BTreeSet<_> = graph.chain_node_sequence(id).ok()?.into_iter().collect();
        Some(RuleGraph {
            chains: graph
                .chains
                .iter()
                .filter(|c| c.trigger_node_id == id)
                .cloned()
                .collect(),
            nodes: graph
                .nodes
                .iter()
                .filter(|n| nodes.contains(&n.id))
                .cloned()
                .collect(),
            edges: graph
                .edges
                .iter()
                .filter(|e| nodes.contains(&e.from) && nodes.contains(&e.to))
                .copied()
                .collect(),
        })
    }
}
