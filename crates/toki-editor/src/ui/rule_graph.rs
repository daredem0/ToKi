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

    fn apply_auto_layout_positions(&mut self) {
        let mut positioned = HashSet::<RuleGraphNodeId>::new();
        for (chain_index, chain) in self.chains.iter().enumerate() {
            let Ok(sequence) = self.chain_node_sequence(chain.trigger_node_id) else {
                continue;
            };

            let y = Self::AUTO_LAYOUT_START_Y
                + (chain_index as f32 * Self::auto_layout_vertical_step());
            let mut x = Self::AUTO_LAYOUT_START_X;
            for node_id in sequence {
                if positioned.insert(node_id) {
                    if let Some(node) = self.nodes.iter_mut().find(|node| node.id == node_id) {
                        node.position = [x, y];
                    }
                }
                x += Self::auto_layout_horizontal_step();
            }
        }

        for node in &mut self.nodes {
            if positioned.contains(&node.id) {
                continue;
            }
            node.position = [Self::AUTO_LAYOUT_START_X, Self::AUTO_LAYOUT_START_Y];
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
        let node_by_id = self
            .nodes
            .iter()
            .map(|node| (node.id, node))
            .collect::<HashMap<_, _>>();
        let mut outgoing = HashMap::<RuleGraphNodeId, Vec<RuleGraphNodeId>>::new();
        for edge in &self.edges {
            outgoing.entry(edge.from).or_default().push(edge.to);
        }

        let mut rules = Vec::with_capacity(self.chains.len());
        for chain in &self.chains {
            let Some(trigger_node) = node_by_id.get(&chain.trigger_node_id).copied() else {
                return Err(RuleGraphError::MissingTriggerNode {
                    rule_id: chain.rule_id.clone(),
                    node_id: chain.trigger_node_id,
                });
            };
            let RuleGraphNodeKind::Trigger(ref trigger) = trigger_node.kind else {
                return Err(RuleGraphError::TriggerNodeKindMismatch {
                    rule_id: chain.rule_id.clone(),
                    node_id: chain.trigger_node_id,
                });
            };

            record(rules.len(), chain.trigger_node_id, RulePart::Trigger);
            let mut conditions = Vec::new();
            let mut actions = Vec::new();
            let mut visited = HashSet::new();
            let mut current_id = chain.trigger_node_id;
            visited.insert(current_id);

            loop {
                let next_nodes = outgoing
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

                let Some(next_node) = node_by_id.get(&next_id).copied() else {
                    return Err(RuleGraphError::MissingNode {
                        rule_id: chain.rule_id.clone(),
                        node_id: next_id,
                    });
                };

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
                current_id = next_id;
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
        *self = Self::from_rule_set(&rules);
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
        let mut rules = self
            .to_rule_set()
            .map_err(RuleGraphEditError::GraphInvalid)?;

        let mut chain_hit = None::<usize>;
        for (chain_index, chain) in self.chains.iter().enumerate() {
            let sequence = self
                .chain_node_sequence(chain.trigger_node_id)
                .map_err(RuleGraphEditError::GraphInvalid)?;
            if sequence.contains(&node_id) {
                chain_hit = Some(chain_index);
                break;
            }
        }
        let Some(chain_index) = chain_hit else {
            return Err(RuleGraphEditError::MissingNode { node_id });
        };
        let chain = &self.chains[chain_index];
        let Some(rule) = rules.rules.iter_mut().find(|rule| rule.id == chain.rule_id) else {
            return Err(RuleGraphEditError::MissingChain {
                trigger_node_id: chain.trigger_node_id,
            });
        };
        rule.log_enabled = log_enabled;
        *self = Self::from_rule_set(&rules);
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
        *self = Self::from_rule_set(&rules);
        Ok(())
    }

    pub fn remove_node(&mut self, node_id: RuleGraphNodeId) -> Result<(), RuleGraphEditError> {
        let node_by_id = self
            .nodes
            .iter()
            .map(|node| (node.id, node))
            .collect::<HashMap<_, _>>();
        let node = node_by_id
            .get(&node_id)
            .copied()
            .ok_or(RuleGraphEditError::MissingNode { node_id })?;

        let mut rules = self
            .to_rule_set()
            .map_err(RuleGraphEditError::GraphInvalid)?;

        let mut chain_hit = None::<(usize, Vec<RuleGraphNodeId>)>;
        for (chain_index, chain) in self.chains.iter().enumerate() {
            let sequence = self
                .chain_node_sequence(chain.trigger_node_id)
                .map_err(RuleGraphEditError::GraphInvalid)?;
            if sequence.contains(&node_id) {
                chain_hit = Some((chain_index, sequence));
                break;
            }
        }
        let Some((chain_index, sequence)) = chain_hit else {
            self.nodes.retain(|candidate| candidate.id != node_id);
            self.edges
                .retain(|edge| edge.from != node_id && edge.to != node_id);
            return Ok(());
        };
        let chain = &self.chains[chain_index];
        let Some(rule) = rules.rules.iter_mut().find(|rule| rule.id == chain.rule_id) else {
            return Err(RuleGraphEditError::MissingChain {
                trigger_node_id: chain.trigger_node_id,
            });
        };

        let Some(node_position) = sequence.iter().position(|id| *id == node_id) else {
            return Err(RuleGraphEditError::MissingNode { node_id });
        };
        match node.kind {
            RuleGraphNodeKind::Trigger(_) => {
                rules
                    .rules
                    .retain(|candidate| candidate.id != chain.rule_id);
            }
            RuleGraphNodeKind::Condition(_) => {
                if node_position == 0 || node_position > rule.conditions.len() {
                    return Err(RuleGraphEditError::MissingNode { node_id });
                }
                rule.conditions.remove(node_position - 1);
            }
            RuleGraphNodeKind::Action(_) => {
                let action_start = 1 + rule.conditions.len();
                if node_position < action_start {
                    return Err(RuleGraphEditError::MissingNode { node_id });
                }
                let action_index = node_position - action_start;
                if action_index >= rule.actions.len() {
                    return Err(RuleGraphEditError::MissingNode { node_id });
                }
                rule.actions.remove(action_index);
            }
        }

        *self = Self::from_rule_set(&rules);
        Ok(())
    }

    pub fn set_condition_for_node(
        &mut self,
        node_id: RuleGraphNodeId,
        condition: RuleCondition,
    ) -> Result<(), RuleGraphEditError> {
        let mut rules = self
            .to_rule_set()
            .map_err(RuleGraphEditError::GraphInvalid)?;

        let mut chain_hit = None::<(usize, Vec<RuleGraphNodeId>)>;
        for (chain_index, chain) in self.chains.iter().enumerate() {
            let sequence = self
                .chain_node_sequence(chain.trigger_node_id)
                .map_err(RuleGraphEditError::GraphInvalid)?;
            if sequence.contains(&node_id) {
                chain_hit = Some((chain_index, sequence));
                break;
            }
        }
        let Some((chain_index, sequence)) = chain_hit else {
            let Some(node) = self
                .nodes
                .iter_mut()
                .find(|candidate| candidate.id == node_id)
            else {
                return Err(RuleGraphEditError::MissingNode { node_id });
            };
            if !matches!(node.kind, RuleGraphNodeKind::Condition(_)) {
                return Err(RuleGraphEditError::MissingNode { node_id });
            }
            node.kind = RuleGraphNodeKind::Condition(condition);
            return Ok(());
        };
        let chain = &self.chains[chain_index];
        let Some(rule) = rules.rules.iter_mut().find(|rule| rule.id == chain.rule_id) else {
            return Err(RuleGraphEditError::MissingChain {
                trigger_node_id: chain.trigger_node_id,
            });
        };
        let Some(node_position) = sequence.iter().position(|id| *id == node_id) else {
            return Err(RuleGraphEditError::MissingNode { node_id });
        };
        if node_position == 0 || node_position > rule.conditions.len() {
            return Err(RuleGraphEditError::MissingNode { node_id });
        }
        rule.conditions[node_position - 1] = condition;
        *self = Self::from_rule_set(&rules);
        Ok(())
    }

    pub fn set_action_for_node(
        &mut self,
        node_id: RuleGraphNodeId,
        action: RuleAction,
    ) -> Result<(), RuleGraphEditError> {
        let mut rules = self
            .to_rule_set()
            .map_err(RuleGraphEditError::GraphInvalid)?;

        let mut chain_hit = None::<(usize, Vec<RuleGraphNodeId>)>;
        for (chain_index, chain) in self.chains.iter().enumerate() {
            let sequence = self
                .chain_node_sequence(chain.trigger_node_id)
                .map_err(RuleGraphEditError::GraphInvalid)?;
            if sequence.contains(&node_id) {
                chain_hit = Some((chain_index, sequence));
                break;
            }
        }
        let Some((chain_index, sequence)) = chain_hit else {
            let Some(node) = self
                .nodes
                .iter_mut()
                .find(|candidate| candidate.id == node_id)
            else {
                return Err(RuleGraphEditError::MissingNode { node_id });
            };
            if !matches!(node.kind, RuleGraphNodeKind::Action(_)) {
                return Err(RuleGraphEditError::MissingNode { node_id });
            }
            node.kind = RuleGraphNodeKind::Action(action);
            return Ok(());
        };
        let chain = &self.chains[chain_index];
        let Some(rule) = rules.rules.iter_mut().find(|rule| rule.id == chain.rule_id) else {
            return Err(RuleGraphEditError::MissingChain {
                trigger_node_id: chain.trigger_node_id,
            });
        };
        let Some(node_position) = sequence.iter().position(|id| *id == node_id) else {
            return Err(RuleGraphEditError::MissingNode { node_id });
        };
        let action_start = 1 + rule.conditions.len();
        if node_position < action_start {
            return Err(RuleGraphEditError::MissingNode { node_id });
        }
        let action_index = node_position - action_start;
        if action_index >= rule.actions.len() {
            return Err(RuleGraphEditError::MissingNode { node_id });
        }
        rule.actions[action_index] = action;
        *self = Self::from_rule_set(&rules);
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
        let node_by_id = self
            .nodes
            .iter()
            .map(|node| (node.id, node))
            .collect::<HashMap<_, _>>();
        let mut outgoing = HashMap::<RuleGraphNodeId, Vec<RuleGraphNodeId>>::new();
        for edge in &self.edges {
            outgoing.entry(edge.from).or_default().push(edge.to);
        }

        let Some(trigger_node) = node_by_id.get(&trigger_node_id).copied() else {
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
            let next_nodes = outgoing.get(&current_id).cloned().unwrap_or_default();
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
            if !node_by_id.contains_key(&next_id) {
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

impl RuleGraph {
    /// Preserve unrelated nodes, shared suffixes, and editor positions when an
    /// independent group of rules is appended or a linked rule changes.
    pub(crate) fn apply_rule_edits(
        &mut self,
        before: &RuleSet,
        after: &RuleSet,
    ) -> Result<(), String> {
        if self.to_rule_set().as_ref() != Ok(before) {
            return Err(
                "The graph has uncompiled edits. Finish them before placing a copy.".into(),
            );
        }
        let mut next_id = self.next_node_id();
        let mut bottom = self
            .nodes
            .iter()
            .map(|n| n.position[1])
            .fold(0.0_f32, f32::max);
        let mut retired = HashSet::new();
        for (index, rule) in after.rules.iter().enumerate() {
            let previous = before.rules.get(index);
            if previous == Some(rule) {
                continue;
            }
            if let Some(prev) = previous {
                if prev.id != rule.id {
                    return Err("The rule order changed during placement".into());
                }
                if prev.actions == rule.actions && prev.conditions == rule.conditions {
                    let chain = &mut self.chains[index];
                    if let Some(trigger) = self
                        .nodes
                        .iter_mut()
                        .find(|n| n.id == chain.trigger_node_id)
                    {
                        trigger.kind = RuleGraphNodeKind::Trigger(rule.trigger.clone());
                        chain.enabled = rule.enabled;
                        chain.priority = rule.priority;
                        chain.once = rule.once;
                        chain.log_enabled = rule.log_enabled;
                        continue;
                    }
                }
            }
            // Detach edited branches so a shared action in an unrelated
            // chain cannot inherit a new target or a different threshold.
            let mut branch = Self::from_rule_set(&RuleSet {
                rules: vec![rule.clone()],
            });
            let mut chain = branch.chains.remove(0);
            let mut origin = [
                Self::AUTO_LAYOUT_START_X,
                bottom + Self::auto_layout_vertical_step(),
            ];
            if let Some(old) = self.chains.get(index) {
                let ids = self
                    .chain_node_sequence(old.trigger_node_id)
                    .map_err(|e| format!("{e:?}"))?;
                retired.extend(ids);
                if let Some(node) = self.nodes.iter().find(|n| n.id == old.trigger_node_id) {
                    origin = node.position;
                }
            }
            bottom = bottom.max(origin[1]);
            let delta = next_id - 1;
            for mut n in branch.nodes {
                n.id += delta;
                n.position = [
                    n.position[0] + origin[0] - Self::AUTO_LAYOUT_START_X,
                    origin[1],
                ];
                next_id = next_id.max(n.id + 1);
                self.nodes.push(n);
            }
            self.edges
                .extend(branch.edges.into_iter().map(|e| RuleGraphEdge {
                    from: e.from + delta,
                    to: e.to + delta,
                }));
            chain.trigger_node_id += delta;
            if index < self.chains.len() {
                self.chains[index] = chain;
            } else {
                self.chains.push(chain);
            }
        }
        if !retired.is_empty() {
            for c in &self.chains {
                for id in self
                    .chain_node_sequence(c.trigger_node_id)
                    .map_err(|e| format!("{e:?}"))?
                {
                    retired.remove(&id);
                }
            }
            self.nodes.retain(|n| !retired.contains(&n.id));
            self.edges
                .retain(|e| !retired.contains(&e.from) && !retired.contains(&e.to));
        }
        if self.to_rule_set().as_ref() != Ok(after) {
            return Err("Could not compile this placement".into());
        }
        Ok(())
    }
}
