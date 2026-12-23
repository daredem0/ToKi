//! Reconcile executable rule edits against the live graph. Build on a copy
//! so even a failed compile cannot leave half an edit in the draft.
use super::*;

impl RuleGraph {
    pub(crate) fn apply_rule_edits(
        &mut self,
        before: &RuleSet,
        after: &RuleSet,
    ) -> Result<(), String> {
        if self.to_rule_set().as_ref() != Ok(before) {
            return Err(
                "The graph has uncompiled edits. Resolve them before changing the rules.".into(),
            );
        }
        let matches = match_rules(before, after)?;
        let mut edit = GraphEdit::new(self)?;
        for (rule, source) in after.rules.iter().zip(matches) {
            let previous = source.map(|i| (i, &before.rules[i]));
            edit.apply(rule, previous)?;
        }
        *self = edit.finish(after)?;
        Ok(())
    }

    pub(super) fn replace_rules(&mut self, rules: &RuleSet) -> Result<(), RuleGraphEditError> {
        let before = self
            .to_rule_set()
            .map_err(RuleGraphEditError::GraphInvalid)?;
        self.apply_rule_edits(&before, rules)
            .map_err(|reason| RuleGraphEditError::InvalidConnection { reason })
    }
}

/// A rename can retain the original trigger when precisely one identifier
/// changed and the rest of the rule is identical. Never infer it from row order.
fn match_rules(before: &RuleSet, after: &RuleSet) -> Result<Vec<Option<usize>>, String> {
    let ids = |rules: &RuleSet| {
        rules
            .rules
            .iter()
            .enumerate()
            .map(|(i, rule)| (rule.id.clone(), i))
            .collect::<HashMap<_, _>>()
    };
    let old = ids(before);
    let new = ids(after);
    if old.len() != before.rules.len() || new.len() != after.rules.len() {
        return Err("Resolve duplicate rule IDs before editing this graph.".into());
    }
    let removed = before
        .rules
        .iter()
        .enumerate()
        .filter(|(_, r)| !new.contains_key(&r.id))
        .collect::<Vec<_>>();
    let mut matched = after
        .rules
        .iter()
        .map(|r| old.get(&r.id).copied())
        .collect::<Vec<_>>();
    if let [(index, source)] = removed.as_slice() {
        if let Some(target) = matched.iter().position(Option::is_none) {
            let mut renamed = (*source).clone();
            renamed.id.clone_from(&after.rules[target].id);
            if renamed == after.rules[target] && old.len() == new.len() {
                matched[target] = Some(*index);
            }
        }
    }
    Ok(matched)
}

struct GraphEdit<'a> {
    original: &'a RuleGraph,
    candidate: RuleGraph,
    paths: Vec<Vec<RuleGraphNodeId>>,
    shared: HashSet<RuleGraphNodeId>,
    keep: HashSet<RuleGraphNodeId>,
    bottom: f32,
}

impl<'a> GraphEdit<'a> {
    fn new(original: &'a RuleGraph) -> Result<Self, String> {
        let mut compiled = HashSet::new();
        let mut shared = HashSet::new();
        let mut paths = Vec::new();
        for chain in &original.chains {
            let ids = original
                .chain_node_sequence(chain.trigger_node_id)
                .map_err(|err| format!("{err:?}"))?;
            shared.extend(ids.iter().copied().filter(|id| !compiled.insert(*id)));
            paths.push(ids);
        }
        let keep = detached_work(original, &compiled);
        shared.extend(keep.iter().copied());
        let mut candidate = original.clone();
        candidate.chains.clear();
        Ok(Self {
            original,
            candidate,
            paths,
            shared,
            keep,
            bottom: original
                .nodes
                .iter()
                .map(|n| n.position[1])
                .fold(0., f32::max),
        })
    }

    fn apply(&mut self, rule: &Rule, previous: Option<(usize, &Rule)>) -> Result<(), String> {
        let trigger = if let Some((index, old)) = previous {
            let ids = &self.paths[index];
            if old.actions == rule.actions && old.conditions == rule.conditions {
                self.keep.extend(ids);
                let node = self
                    .candidate
                    .nodes
                    .iter_mut()
                    .find(|n| n.id == ids[0])
                    .unwrap();
                node.kind = RuleGraphNodeKind::Trigger(rule.trigger.clone());
                ids[0]
            } else {
                self.rewrite_path(rule, ids.clone())?
            }
        } else {
            self.rewrite_path(rule, Vec::new())?
        };
        self.candidate.chains.push(RuleGraphChain {
            trigger_node_id: trigger,
            rule_id: rule.id.clone(),
            enabled: rule.enabled,
            priority: rule.priority,
            once: rule.once,
            log_enabled: rule.log_enabled,
        });
        Ok(())
    }

    fn rewrite_path(&mut self, rule: &Rule, ids: Vec<u64>) -> Result<u64, String> {
        let old = ids
            .iter()
            .map(|id| self.original.nodes.iter().find(|n| n.id == *id).unwrap())
            .collect::<Vec<_>>();
        let origin = if let Some(trigger) = old.first() {
            if old
                .iter()
                .skip(1)
                .any(|n| matches!(n.kind, RuleGraphNodeKind::Trigger(_)))
            {
                return Err(
                    "This rule joins another trigger. Edit its connections in the graph.".into(),
                );
            }
            trigger.position
        } else {
            self.bottom += RuleGraph::auto_layout_vertical_step();
            [RuleGraph::AUTO_LAYOUT_START_X, self.bottom]
        };
        let mut successor = None;
        for (i, (kind, prior)) in align_steps(rule, old).into_iter().enumerate().rev() {
            let position = [
                origin[0] + i as f32 * RuleGraph::auto_layout_horizontal_step(),
                origin[1],
            ];
            let step = RuleGraphNode {
                id: prior.unwrap_or_default(),
                kind,
                position,
            };
            let id = self.link(step, prior, successor)?;
            self.keep.insert(id);
            successor = Some(id);
        }
        Ok(successor.expect("each rule has a trigger"))
    }

    fn link(
        &mut self,
        mut step: RuleGraphNode,
        prior: Option<u64>,
        next: Option<u64>,
    ) -> Result<u64, String> {
        if let Some(id) = prior {
            let successor = self
                .original
                .edges
                .iter()
                .find(|e| e.from == id)
                .map(|e| e.to);
            let existing = self
                .candidate
                .nodes
                .iter_mut()
                .find(|n| n.id == id)
                .unwrap();
            if existing.kind == step.kind && successor == next {
                return Ok(id);
            }
            if !self.shared.contains(&id) {
                existing.kind = step.kind;
                self.candidate.edges.retain(|e| e.from != id);
                if let Some(to) = next {
                    self.candidate.edges.push(RuleGraphEdge { from: id, to });
                }
                return Ok(id);
            }
        }
        let id = self
            .candidate
            .nodes
            .iter()
            .map(|n| n.id)
            .max()
            .unwrap_or_default()
            .checked_add(1)
            .ok_or("Rule graph node IDs exhausted")?;
        step.id = id;
        self.candidate.nodes.push(step);
        if let Some(to) = next {
            self.candidate.edges.push(RuleGraphEdge { from: id, to });
        }
        Ok(id)
    }

    fn finish(mut self, after: &RuleSet) -> Result<RuleGraph, String> {
        self.candidate
            .nodes
            .retain(|node| self.keep.contains(&node.id));
        self.candidate
            .edges
            .retain(|edge| self.keep.contains(&edge.from) && self.keep.contains(&edge.to));
        if self.candidate.to_rule_set().as_ref() != Ok(after) {
            return Err("The edit would change another rule. Check the graph connections.".into());
        }
        Ok(self.candidate)
    }
}

/// A detached branch can still point into a live chain.
fn detached_work(graph: &RuleGraph, compiled: &HashSet<u64>) -> HashSet<u64> {
    let mut keep = HashSet::new();
    let mut stack = graph
        .nodes
        .iter()
        .map(|n| n.id)
        .filter(|id| !compiled.contains(id))
        .collect::<Vec<_>>();
    while let Some(id) = stack.pop() {
        if keep.insert(id) {
            stack.extend(
                graph
                    .edges
                    .iter()
                    .filter(|edge| edge.from == id)
                    .map(|edge| edge.to),
            );
        }
    }
    keep
}

/// Match unchanged payloads first, then reuse the remaining nodes of the
/// same kind for parameter edits. Inserting a guard does not move its action.
fn align_steps(rule: &Rule, mut old: Vec<&RuleGraphNode>) -> Vec<(RuleGraphNodeKind, Option<u64>)> {
    use RuleGraphNodeKind::*;
    let mut steps = std::iter::once(Trigger(rule.trigger.clone()))
        .chain(rule.conditions.iter().cloned().map(Condition))
        .chain(rule.actions.iter().cloned().map(Action))
        .map(|kind| (kind, None))
        .collect::<Vec<_>>();
    for exact in [true, false] {
        for (kind, id) in steps.iter_mut().filter(|(_, id)| id.is_none()) {
            let index = old.iter().position(|node| {
                if exact {
                    node.kind == *kind
                } else {
                    std::mem::discriminant(&node.kind) == std::mem::discriminant(kind)
                }
            });
            *id = index.map(|i| old.remove(i).id);
        }
    }
    steps
}
