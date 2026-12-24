use super::*;
use crate::ui::editor_context::{graph_state, graph_state_mut};
use toki_core::playtest::revision;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Location {
    pub scene: String,
    pub id: String,
    pub part: RulePart,
}

impl Location {
    pub fn new(scene: &str, id: &str, part: RulePart) -> Self {
        Self {
            scene: scene.into(),
            id: id.into(),
            part,
        }
    }

    pub fn resolve(&self, editor: &EditorUI) -> Result<usize, String> {
        let rules = &editor
            .get_scene(&self.scene)
            .ok_or("Scene was removed")?
            .rules
            .rules;
        let mut matches = rules.iter().enumerate().filter(|(_, r)| r.id == self.id);
        let (index, rule) = matches.next().ok_or("Rule was removed or renamed")?;
        if matches.next().is_some() || self.id.trim().is_empty() {
            return Err(
                "This rule needs a unique, nonempty ID. Inspect the graph to repair it.".into(),
            );
        }
        let present = match self.part {
            RulePart::Trigger => true,
            RulePart::Condition(i) => i < rule.conditions.len(),
            RulePart::Action(i) => i < rule.actions.len(),
        };
        present
            .then_some(index)
            .ok_or_else(|| "This step has changed. Select the rule again.".into())
    }
}

#[derive(Default, Debug, Clone, PartialEq)]
pub(super) struct View {
    pub grouping: overview::Grouping,
    pub prefer_groups: bool,
    pub filter: Option<overview::GroupFilter>,
    pub query: String,
    pub selected: Option<Location>,
    pub scroll: f32,
    pub project: bool,
    pub subject: Option<Subject>,
    pub focused: bool,
    pub fitted: bool,
    pub canvas: crate::ui::graph_canvas::GraphCanvasState,
    pub editing: bool,
    pub collapsed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Subject {
    pub scene: String,
    pub id: u32,
    pub tile: Option<(u32, u32)>,
}

pub(super) struct Place {
    view: View,
    page: Page,
    scene: String,
    selection: Option<Selection>,
    tab: CenterPanelTab,
    camera: (f32, [f32; 2]),
}

impl Browser {
    pub(super) fn origins<'a>(&'a mut self, editor: &EditorUI, scene: &str) -> &'a Origins {
        let graph = editor_ui::rule_graph_for_scene(editor, scene);
        if self
            .paths
            .as_ref()
            .is_none_or(|old| old.scene != scene || old.graph.as_ref() != graph)
        {
            self.paths = Some(origins::Cached {
                scene: scene.into(),
                graph: graph.cloned(),
                origins: graph.map(|g| Origins::build(scene, g)).unwrap_or_default(),
            });
        }
        &self.paths.as_ref().unwrap().origins
    }

    fn place(&self, editor: &EditorUI) -> Place {
        let scene = editor.active_scene.clone().unwrap_or_default();
        Place {
            view: self.view.clone(),
            page: graph_state(editor).sub_view,
            selection: editor.selection.clone(),
            tab: editor.active_tab(),
            camera: editor_ui::graph_view_for_scene(editor, &scene),
            scene,
        }
    }

    pub(super) fn remember(&mut self, editor: &EditorUI) {
        if self.history.len() >= 64 {
            self.history.pop_front();
        }
        self.history.push_back(self.place(editor));
        self.forward.clear();
    }

    pub(super) fn back(&mut self, editor: &mut EditorUI) -> bool {
        let Some(place) = self.history.pop_back() else {
            return false;
        };
        self.forward.push(self.place(editor));
        self.restore(editor, place)
    }

    pub(super) fn next(&mut self, editor: &mut EditorUI) -> bool {
        let Some(place) = self.forward.pop() else {
            return false;
        };
        self.history.push_back(self.place(editor));
        self.restore(editor, place)
    }

    fn restore(&mut self, editor: &mut EditorUI, place: Place) -> bool {
        if editor.get_scene(&place.scene).is_none() {
            self.error = Some("The previous scene was deleted.".into());
            return false;
        }
        self.view = place.view;
        self.reveal_row = false;
        self.pending_tab = Some(place.tab);
        graph_state_mut(editor).sub_view = place.page;
        let (zoom, pan) = place.camera;
        if editor_ui::graph_view_for_scene(editor, &place.scene) != (zoom, pan) {
            editor_ui::set_graph_view_for_scene(editor, &place.scene, zoom, pan);
        }
        editor.active_scene = Some(place.scene);
        match place.selection {
            Some(s) => editor.set_selection(s),
            None => editor.clear_selection(),
        }
        true
    }

    pub(super) fn reveal(
        &mut self,
        editor: &mut EditorUI,
        target: &Location,
        expected: &str,
        graph: bool,
        ctx: &egui::Context,
    ) -> Result<(), String> {
        target.resolve(editor)?;
        let rules = &editor
            .get_scene(&target.scene)
            .ok_or("Scene was removed")?
            .rules;
        if revision(rules) != expected {
            return Err("Rules changed since this tick. Record a fresh session.".into());
        }
        let node = if graph {
            Some(self.resolve_node(editor, target, expected)?)
        } else {
            None
        };
        self.remember(editor);
        self.view = View {
            selected: Some(target.clone()),
            focused: graph,
            ..Default::default()
        };
        self.reveal_row = true;
        editor.active_scene = Some(target.scene.clone());
        editor.set_active_tab(CenterPanelTab::SceneGraph);
        if let Some((id, key)) = node {
            graph_state_mut(editor).sub_view = Page::Graph;
            editor.set_selection(Selection::RuleGraphNode {
                scene_name: target.scene.clone(),
                node_key: key,
            });
            ctx.data_mut(|d| d.insert_temp(egui::Id::new(("inspect-graph", &target.scene)), id));
        } else {
            graph_state_mut(editor).sub_view = Page::Rules;
            editor.clear_selection();
        }
        Ok(())
    }

    fn resolve_node(
        &mut self,
        editor: &mut EditorUI,
        target: &Location,
        expected: &str,
    ) -> Result<(u64, String), String> {
        let scene = &target.scene;
        if editor_ui::rule_graph_for_scene(editor, scene).is_none() {
            let graph = RuleGraph::from_rule_set(
                &editor.get_scene(scene).ok_or("Scene was removed")?.rules,
            );
            editor_ui::set_rule_graph_for_scene(editor, scene.clone(), graph);
        }
        let graph = editor_ui::rule_graph_for_scene(editor, scene).ok_or("Missing graph")?;
        let err = "Graph draft differs from compiled rules. Finish the draft before navigating.";
        let node = crate::ui::playtest::resolve_node(graph, expected, &target.id, target.part)
            .ok_or(err)?;
        Ok((node, graph.stable_node_key(node).ok_or("Missing node")?))
    }
}
