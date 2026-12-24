use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use toki_core::rules::{Rule, RuleAction, RuleCondition, RuleSet, RuleTrigger};

pub type RuleGraphNodeId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum RulePart {
    #[default]
    Trigger,
    Condition(usize),
    Action(usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleGraphNodeKind {
    Trigger(RuleTrigger),
    Condition(RuleCondition),
    Action(RuleAction),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuleGraphNode {
    pub id: RuleGraphNodeId,
    pub kind: RuleGraphNodeKind,
    pub position: [f32; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleGraphEdge {
    pub from: RuleGraphNodeId,
    pub to: RuleGraphNodeId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleGraphChain {
    pub rule_id: String,
    pub enabled: bool,
    pub priority: i32,
    pub once: bool,
    pub log_enabled: bool,
    pub trigger_node_id: RuleGraphNodeId,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuleGraph {
    pub nodes: Vec<RuleGraphNode>,
    pub edges: Vec<RuleGraphEdge>,
    pub chains: Vec<RuleGraphChain>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleGraphError {
    MissingTriggerNode {
        rule_id: String,
        node_id: RuleGraphNodeId,
    },
    TriggerNodeKindMismatch {
        rule_id: String,
        node_id: RuleGraphNodeId,
    },
    MissingNode {
        rule_id: String,
        node_id: RuleGraphNodeId,
    },
    NonLinearChain {
        rule_id: String,
        node_id: RuleGraphNodeId,
    },
    CycleDetected {
        rule_id: String,
        node_id: RuleGraphNodeId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleGraphEditError {
    GraphInvalid(RuleGraphError),
    MissingChain { trigger_node_id: RuleGraphNodeId },
    MissingNode { node_id: RuleGraphNodeId },
    InvalidConnection { reason: String },
}

/// One adjacency index serves all chains, including joined triggers and invalid drafts.
pub(crate) struct ChainPaths<'a> {
    pub nodes: HashMap<u64, &'a RuleGraphNode>,
    pub outgoing: HashMap<u64, Vec<u64>>,
}

impl ChainPaths<'_> {
    pub fn sequence(&self, chain: &RuleGraphChain) -> Result<Vec<u64>, RuleGraphError> {
        let trigger_node_id = chain.trigger_node_id;
        let Some(trigger_node) = self.nodes.get(&trigger_node_id).copied() else {
            return Err(RuleGraphError::MissingTriggerNode {
                rule_id: chain.rule_id.clone(),
                node_id: trigger_node_id,
            });
        };
        if !matches!(trigger_node.kind, RuleGraphNodeKind::Trigger(_)) {
            return Err(RuleGraphError::TriggerNodeKindMismatch {
                rule_id: chain.rule_id.clone(),
                node_id: trigger_node_id,
            });
        }

        let mut sequence = vec![trigger_node_id];
        let mut visited = HashSet::new();
        visited.insert(trigger_node_id);
        let mut current_id = trigger_node_id;
        loop {
            let next_nodes = self
                .outgoing
                .get(&current_id)
                .map(Vec::as_slice)
                .unwrap_or_default();
            if next_nodes.len() > 1 {
                return Err(RuleGraphError::NonLinearChain {
                    rule_id: chain.rule_id.clone(),
                    node_id: current_id,
                });
            }
            let Some(next_id) = next_nodes.first().copied() else {
                break;
            };
            if !visited.insert(next_id) {
                return Err(RuleGraphError::CycleDetected {
                    rule_id: chain.rule_id.clone(),
                    node_id: next_id,
                });
            }
            if !self.nodes.contains_key(&next_id) {
                return Err(RuleGraphError::MissingNode {
                    rule_id: chain.rule_id.clone(),
                    node_id: next_id,
                });
            }
            sequence.push(next_id);
            current_id = next_id;
        }
        Ok(sequence)
    }
}

impl RuleGraph {
    // Auto-layout spacing between node edges.
    const H_SPACING: f32 = 60.0;
    const V_SPACING: f32 = 40.0;
    // Keep in sync with graph_canvas::NODE_WIDTH and BASE_NODE_HEIGHT.
    const AUTO_LAYOUT_NODE_WIDTH: f32 = 240.0;
    const AUTO_LAYOUT_NODE_HEIGHT: f32 = 86.0;
    const AUTO_LAYOUT_START_X: f32 = 60.0;
    const AUTO_LAYOUT_START_Y: f32 = 50.0;

    pub fn from_rule_set(rule_set: &RuleSet) -> Self {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let mut chains = Vec::new();
        let mut next_node_id: RuleGraphNodeId = 1;
        let mut edge_set = HashSet::<(RuleGraphNodeId, RuleGraphNodeId)>::new();
        let mut suffix_cache = Vec::<(
            (RuleGraphNodeKind, Option<RuleGraphNodeId>),
            RuleGraphNodeId,
        )>::new();

        for rule in &rule_set.rules {
            let trigger_id = next_node_id;
            next_node_id += 1;
            nodes.push(RuleGraphNode {
                id: trigger_id,
                kind: RuleGraphNodeKind::Trigger(rule.trigger.clone()),
                position: [0.0, 0.0],
            });
            let mut next_in_chain = None::<RuleGraphNodeId>;

            for action in rule.actions.iter().rev() {
                let node_id = Self::get_or_create_suffix_node(
                    &mut nodes,
                    &mut next_node_id,
                    &mut suffix_cache,
                    RuleGraphNodeKind::Action(action.clone()),
                    next_in_chain,
                );
                if let Some(next_node) = next_in_chain {
                    Self::insert_edge_unique(&mut edges, &mut edge_set, node_id, next_node);
                }
                next_in_chain = Some(node_id);
            }

            for condition in rule.conditions.iter().rev() {
                let node_id = Self::get_or_create_suffix_node(
                    &mut nodes,
                    &mut next_node_id,
                    &mut suffix_cache,
                    RuleGraphNodeKind::Condition(condition.clone()),
                    next_in_chain,
                );
                if let Some(next_node) = next_in_chain {
                    Self::insert_edge_unique(&mut edges, &mut edge_set, node_id, next_node);
                }
                next_in_chain = Some(node_id);
            }

            if let Some(first_node) = next_in_chain {
                Self::insert_edge_unique(&mut edges, &mut edge_set, trigger_id, first_node);
            }

            chains.push(RuleGraphChain {
                rule_id: rule.id.clone(),
                enabled: rule.enabled,
                priority: rule.priority,
                once: rule.once,
                log_enabled: rule.log_enabled,
                trigger_node_id: trigger_id,
            });
        }

        let mut graph = Self {
            nodes,
            edges,
            chains,
        };
        graph.apply_auto_layout_positions();
        graph
    }

    fn get_or_create_suffix_node(
        nodes: &mut Vec<RuleGraphNode>,
        next_node_id: &mut RuleGraphNodeId,
        suffix_cache: &mut Vec<(
            (RuleGraphNodeKind, Option<RuleGraphNodeId>),
            RuleGraphNodeId,
        )>,
        kind: RuleGraphNodeKind,
        next_node: Option<RuleGraphNodeId>,
    ) -> RuleGraphNodeId {
        if let Some((_, node_id)) =
            suffix_cache
                .iter()
                .find(|((existing_kind, existing_next), _)| {
                    *existing_kind == kind && *existing_next == next_node
                })
        {
            return *node_id;
        }

        let node_id = *next_node_id;
        *next_node_id += 1;
        nodes.push(RuleGraphNode {
            id: node_id,
            kind: kind.clone(),
            position: [0.0, 0.0],
        });
        suffix_cache.push(((kind, next_node), node_id));
        node_id
    }

    fn insert_edge_unique(
        edges: &mut Vec<RuleGraphEdge>,
        edge_set: &mut HashSet<(RuleGraphNodeId, RuleGraphNodeId)>,
        from: RuleGraphNodeId,
        to: RuleGraphNodeId,
    ) {
        if edge_set.insert((from, to)) {
            edges.push(RuleGraphEdge { from, to });
        }
    }

    pub(crate) fn apply_auto_layout_positions(&mut self) {
        let paths = self.paths();
        let mut positions = HashMap::with_capacity(self.nodes.len());
        for (row, chain) in self.chains.iter().enumerate() {
            let Ok(sequence) = paths.sequence(chain) else {
                continue;
            };
            let y = Self::AUTO_LAYOUT_START_Y + row as f32 * Self::auto_layout_vertical_step();
            for (column, id) in sequence.into_iter().enumerate() {
                let x =
                    Self::AUTO_LAYOUT_START_X + column as f32 * Self::auto_layout_horizontal_step();
                positions.entry(id).or_insert([x, y]);
            }
        }
        for node in &mut self.nodes {
            node.position = positions
                .get(&node.id)
                .copied()
                .unwrap_or([Self::AUTO_LAYOUT_START_X, Self::AUTO_LAYOUT_START_Y]);
        }
    }

    pub(crate) fn auto_layout_node_height() -> f32 {
        Self::AUTO_LAYOUT_NODE_HEIGHT
    }

    pub(crate) fn auto_layout_vertical_edge_spacing() -> f32 {
        Self::V_SPACING
    }

    fn auto_layout_vertical_step() -> f32 {
        Self::auto_layout_node_height() + Self::auto_layout_vertical_edge_spacing()
    }

    pub(crate) fn auto_layout_node_width() -> f32 {
        Self::AUTO_LAYOUT_NODE_WIDTH
    }

    pub(crate) fn auto_layout_horizontal_edge_spacing() -> f32 {
        Self::H_SPACING
    }

    fn auto_layout_horizontal_step() -> f32 {
        Self::auto_layout_node_width() + Self::auto_layout_horizontal_edge_spacing()
    }

    pub(crate) fn auto_layout_start_x() -> f32 {
        Self::AUTO_LAYOUT_START_X
    }

    pub(crate) fn auto_layout_start_y() -> f32 {
        Self::AUTO_LAYOUT_START_Y
    }

    pub fn to_rule_set(&self) -> Result<RuleSet, RuleGraphError> {
        self.compile_with_origins(|_, _, _| {})
    }

    pub(crate) fn compile_with_origins(
        &self,
        mut record: impl FnMut(usize, RuleGraphNodeId, RulePart),
    ) -> Result<RuleSet, RuleGraphError> {
        let paths = self.paths();
        let mut rules = Vec::with_capacity(self.chains.len());
        for chain in &self.chains {
            let sequence = paths.sequence(chain)?;
            let RuleGraphNodeKind::Trigger(trigger) = &paths.nodes[&chain.trigger_node_id].kind
            else {
                unreachable!("sequence checks the trigger kind");
            };
            record(rules.len(), chain.trigger_node_id, RulePart::Trigger);
            let mut conditions = Vec::new();
            let mut actions = Vec::new();
            for next_id in sequence.into_iter().skip(1) {
                let next_node = paths.nodes[&next_id];
                match &next_node.kind {
                    RuleGraphNodeKind::Trigger(_) => {}
                    RuleGraphNodeKind::Condition(condition) => {
                        record(rules.len(), next_id, RulePart::Condition(conditions.len()));
                        conditions.push(condition.clone());
                    }
                    RuleGraphNodeKind::Action(action) => {
                        record(rules.len(), next_id, RulePart::Action(actions.len()));
                        actions.push(action.clone());
                    }
                }
            }

            rules.push(Rule {
                id: chain.rule_id.clone(),
                enabled: chain.enabled,
                priority: chain.priority,
                once: chain.once,
                log_enabled: chain.log_enabled,
                trigger: trigger.clone(),
                conditions,
                actions,
            });
        }

        Ok(RuleSet { rules })
    }

    pub fn set_node_position(
        &mut self,
        node_id: RuleGraphNodeId,
        position: [f32; 2],
    ) -> Result<(), RuleGraphEditError> {
        let Some(node) = self.nodes.iter_mut().find(|node| node.id == node_id) else {
            return Err(RuleGraphEditError::MissingNode { node_id });
        };
        node.position = position;
        Ok(())
    }

    pub fn stable_node_key(&self, node_id: RuleGraphNodeId) -> Option<String> {
        self.nodes
            .iter()
            .any(|node| node.id == node_id)
            .then_some(format!("node:{node_id}"))
    }

    /// Resolve a persisted canonical node key to a live node id.
    pub fn node_id_for_stable_key(&self, stable_key: &str) -> Option<RuleGraphNodeId> {
        if let Some(node_id) = stable_key.strip_prefix("node:") {
            let parsed_id = node_id.parse::<RuleGraphNodeId>().ok()?;
            if self.nodes.iter().any(|node| node.id == parsed_id) {
                return Some(parsed_id);
            }
        }
        None
    }

    pub fn add_trigger_chain(&mut self) -> Result<String, RuleGraphEditError> {
        let mut rules = self
            .to_rule_set()
            .map_err(RuleGraphEditError::GraphInvalid)?;
        let rule_id = Self::next_rule_id(&rules);
        rules.rules.push(Rule {
            id: rule_id.clone(),
            enabled: true,
            priority: 0,
            once: false,
            log_enabled: false,
            trigger: RuleTrigger::OnUpdate,
            conditions: Vec::new(),
            actions: Vec::new(),
        });
        self.replace_rules(&rules)?;
        Ok(rule_id)
    }

    pub fn logging_for_node(&self, node_id: RuleGraphNodeId) -> Option<bool> {
        let mut first = None;
        self.compile_with_origins(|i, id, _| {
            if id == node_id && first.is_none() {
                first = Some(self.chains[i].log_enabled);
            }
        })
        .ok()?;
        first
    }

    pub fn set_logging_for_node(
        &mut self,
        node_id: RuleGraphNodeId,
        log_enabled: bool,
    ) -> Result<(), RuleGraphEditError> {
        let mut hits = Vec::new();
        self.compile_with_origins(|i, id, _| {
            if id == node_id {
                hits.push(i);
            }
        })
        .map_err(RuleGraphEditError::GraphInvalid)?;
        if hits.is_empty() {
            return Err(RuleGraphEditError::MissingNode { node_id });
        }
        for i in hits {
            self.chains[i].log_enabled = log_enabled;
        }
        Ok(())
    }

    pub fn add_condition_node(
        &mut self,
        condition: RuleCondition,
    ) -> Result<RuleGraphNodeId, RuleGraphEditError> {
        let node_id = self.next_node_id();
        self.nodes.push(RuleGraphNode {
            id: node_id,
            kind: RuleGraphNodeKind::Condition(condition),
            position: [
                Self::AUTO_LAYOUT_START_X + (self.nodes.len() as f32 * 12.0),
                Self::AUTO_LAYOUT_START_Y + (self.nodes.len() as f32 * 8.0),
            ],
        });
        Ok(node_id)
    }

    pub fn add_action_node(
        &mut self,
        action: RuleAction,
    ) -> Result<RuleGraphNodeId, RuleGraphEditError> {
        let node_id = self.next_node_id();
        self.nodes.push(RuleGraphNode {
            id: node_id,
            kind: RuleGraphNodeKind::Action(action),
            position: [
                Self::AUTO_LAYOUT_START_X + (self.nodes.len() as f32 * 12.0),
                Self::AUTO_LAYOUT_START_Y + (self.nodes.len() as f32 * 8.0),
            ],
        });
        Ok(node_id)
    }

    pub fn set_trigger_for_chain(
        &mut self,
        trigger_node_id: RuleGraphNodeId,
        trigger: RuleTrigger,
    ) -> Result<(), RuleGraphEditError> {
        let mut rules = self
            .to_rule_set()
            .map_err(RuleGraphEditError::GraphInvalid)?;
        let rule_id = self
            .chains
            .iter()
            .find(|chain| chain.trigger_node_id == trigger_node_id)
            .map(|chain| chain.rule_id.clone())
            .ok_or(RuleGraphEditError::MissingChain { trigger_node_id })?;
        let rule = rules
            .rules
            .iter_mut()
            .find(|rule| rule.id == rule_id)
            .ok_or(RuleGraphEditError::MissingChain { trigger_node_id })?;
        rule.trigger = trigger;
        self.replace_rules(&rules)?;
        Ok(())
    }

    pub fn remove_node(&mut self, node_id: RuleGraphNodeId) -> Result<(), RuleGraphEditError> {
        if !self.nodes.iter().any(|n| n.id == node_id) {
            return Err(RuleGraphEditError::MissingNode { node_id });
        }
        let mut hits = Vec::new();
        let mut rules = self
            .compile_with_origins(|i, id, part| {
                if id == node_id {
                    hits.push((i, part));
                }
            })
            .map_err(RuleGraphEditError::GraphInvalid)?;
        if hits.is_empty() {
            self.nodes.retain(|n| n.id != node_id);
            self.edges.retain(|e| e.from != node_id && e.to != node_id);
            return Ok(());
        }
        for (i, part) in hits.into_iter().rev() {
            match part {
                RulePart::Trigger => {
                    rules.rules.remove(i);
                }
                RulePart::Condition(n) => {
                    rules.rules[i].conditions.remove(n);
                }
                RulePart::Action(n) => {
                    rules.rules[i].actions.remove(n);
                }
            }
        }
        self.replace_rules(&rules)
    }

    // Describe the edit to the actual node. The editor offers one path or
    // all affected rules before publishing this proposed graph.
    pub fn set_condition_for_node(
        &mut self,
        node_id: RuleGraphNodeId,
        condition: RuleCondition,
    ) -> Result<(), RuleGraphEditError> {
        let Some(RuleGraphNodeKind::Condition(value)) = self
            .nodes
            .iter_mut()
            .find(|node| node.id == node_id)
            .map(|node| &mut node.kind)
        else {
            return Err(RuleGraphEditError::MissingNode { node_id });
        };
        *value = condition;
        Ok(())
    }

    pub fn set_action_for_node(
        &mut self,
        node_id: RuleGraphNodeId,
        action: RuleAction,
    ) -> Result<(), RuleGraphEditError> {
        let Some(RuleGraphNodeKind::Action(value)) = self
            .nodes
            .iter_mut()
            .find(|node| node.id == node_id)
            .map(|node| &mut node.kind)
        else {
            return Err(RuleGraphEditError::MissingNode { node_id });
        };
        *value = action;
        Ok(())
    }

    pub fn connect_nodes(
        &mut self,
        from: RuleGraphNodeId,
        to: RuleGraphNodeId,
    ) -> Result<(), RuleGraphEditError> {
        self.validate_connection(from, to)?;
        if self
            .edges
            .iter()
            .any(|edge| edge.from == from && edge.to == to)
        {
            return Ok(());
        }
        self.edges.push(RuleGraphEdge { from, to });
        Ok(())
    }

    pub fn can_connect_nodes(
        &self,
        from: RuleGraphNodeId,
        to: RuleGraphNodeId,
    ) -> Result<(), RuleGraphEditError> {
        self.validate_connection(from, to)
    }

    fn validate_connection(
        &self,
        from: RuleGraphNodeId,
        to: RuleGraphNodeId,
    ) -> Result<(), RuleGraphEditError> {
        if from == to {
            return Err(RuleGraphEditError::InvalidConnection {
                reason: "Cannot connect a node to itself".to_string(),
            });
        }
        let node_by_id = self
            .nodes
            .iter()
            .map(|node| (node.id, node))
            .collect::<HashMap<_, _>>();
        if !node_by_id.contains_key(&from) {
            return Err(RuleGraphEditError::MissingNode { node_id: from });
        }
        if !node_by_id.contains_key(&to) {
            return Err(RuleGraphEditError::MissingNode { node_id: to });
        }

        if self.is_reachable(to, from) {
            return Err(RuleGraphEditError::InvalidConnection {
                reason: "Connection would create a cycle".to_string(),
            });
        }
        Ok(())
    }

    pub fn disconnect_nodes(&mut self, from: RuleGraphNodeId, to: RuleGraphNodeId) -> bool {
        let original_len = self.edges.len();
        self.edges
            .retain(|edge| !(edge.from == from && edge.to == to));
        self.edges.len() != original_len
    }

    pub fn disconnect_node(&mut self, node_id: RuleGraphNodeId) -> Result<(), RuleGraphEditError> {
        if !self.nodes.iter().any(|node| node.id == node_id) {
            return Err(RuleGraphEditError::MissingNode { node_id });
        }
        self.edges
            .retain(|edge| edge.from != node_id && edge.to != node_id);
        Ok(())
    }

    pub fn chain_node_sequence(
        &self,
        trigger_node_id: RuleGraphNodeId,
    ) -> Result<Vec<RuleGraphNodeId>, RuleGraphError> {
        let chain = self
            .chains
            .iter()
            .find(|chain| chain.trigger_node_id == trigger_node_id)
            .ok_or(RuleGraphError::MissingTriggerNode {
                rule_id: "<unknown>".to_string(),
                node_id: trigger_node_id,
            })?;
        self.paths().sequence(chain)
    }

    pub(crate) fn paths(&self) -> ChainPaths<'_> {
        let mut outgoing = HashMap::<u64, Vec<u64>>::new();
        for edge in &self.edges {
            outgoing.entry(edge.from).or_default().push(edge.to);
        }
        ChainPaths {
            nodes: self.nodes.iter().map(|n| (n.id, n)).collect(),
            outgoing,
        }
    }

    fn next_rule_id(rule_set: &RuleSet) -> String {
        let mut index = 1_u32;
        loop {
            let candidate = format!("rule_{}", index);
            if !rule_set.rules.iter().any(|rule| rule.id == candidate) {
                return candidate;
            }
            index += 1;
        }
    }

    fn next_node_id(&self) -> RuleGraphNodeId {
        self.nodes.iter().map(|node| node.id).max().unwrap_or(0) + 1
    }

    fn is_reachable(&self, start: RuleGraphNodeId, goal: RuleGraphNodeId) -> bool {
        if start == goal {
            return true;
        }
        let mut stack = vec![start];
        let mut visited = HashSet::new();
        while let Some(node_id) = stack.pop() {
            if !visited.insert(node_id) {
                continue;
            }
            for edge in self.edges.iter().filter(|edge| edge.from == node_id) {
                if edge.to == goal {
                    return true;
                }
                stack.push(edge.to);
            }
        }
        false
    }
}

#[cfg(test)]
#[path = "rule_graph_tests.rs"]
mod tests;

#[path = "rule_graph_edits.rs"]
mod edits;
