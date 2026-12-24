use super::*;

impl Panel {
    pub(super) fn confirm(
        &mut self,
        ctx: &egui::Context,
        editor: &mut EditorUI,
        project: &Project,
    ) {
        let Some(proposal) = &self.proposal else {
            return;
        };
        let response = egui::Modal::new(egui::Id::new("linked-impact")).show(ctx, |ui| {
            ui.set_width((ctx.screen_rect().width() - 60.).clamp(210., 560.));
            ui.heading("Review changes");
            ui.strong(&proposal.summary);
            let kind = if proposal.changes.len() == 1 {
                "instance"
            } else {
                "instances"
            };
            ui.label(format!(
                "{} {kind} affected · {} overrides kept",
                proposal.changes.len(),
                proposal.skipped.len()
            ));
            egui::ScrollArea::vertical()
                .max_height((ctx.screen_rect().height() * 0.55).max(100.))
                .show(ui, |ui| {
                    impacts(ui, &proposal.changes);
                    if !proposal.skipped.is_empty() {
                        ui.separator();
                        ui.strong("Unchanged local values");
                        ui.push_id("exceptions", |ui| impacts(ui, &proposal.skipped));
                    }
                });
            ui.separator();
            ui.small(
                "Apply as one undo step. Save Project writes all affected documents together.",
            );
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    Some(false)
                } else if ui.button("Apply changes").clicked() {
                    Some(true)
                } else {
                    None
                }
            })
            .inner
        });
        let close = response.should_close();
        let Some(apply) = response.inner.or_else(|| close.then_some(false)) else {
            return;
        };
        let Some(proposal) = self.proposal.take() else {
            return;
        };
        if !apply {
            self.return_to_placement(editor);
            return;
        }
        if let Err(error) = proposal.apply(editor, project) {
            self.error = Some(format!("{error:#}"));
            self.return_to_placement(editor);
            return;
        }
        self.field = None;
        self.error = None;
        match self.after_apply {
            Destination::Stay => {}
            Destination::Shared(key) => self.open_shared(key),
            Destination::Library => self.open_library(),
            Destination::Latest => {
                editor.behavior = Default::default();
                if let Some((&id, _)) = editor
                    .project
                    .behaviors
                    .library()
                    .instances
                    .last_key_value()
                {
                    self.open_instance(id);
                }
            }
        }
    }
}

fn impacts(ui: &mut egui::Ui, items: &[Impact]) {
    let mut rooms: BTreeMap<&str, Vec<&Impact>> = BTreeMap::new();
    for change in items {
        rooms.entry(&change.scene).or_default().push(change);
    }
    for (name, events) in rooms {
        let first = &events[0].detail;
        let shared = events.len() > 1 && events.iter().all(|e| e.detail == *first);
        let mut label = format!("{name} · {}", events.len());
        if shared {
            label.push_str(&format!(" · {first} each"));
        }
        egui::CollapsingHeader::new(label)
            .id_salt(("impact", name, first))
            .default_open(items.len() <= 8)
            .show(ui, |ui| {
                for event in events {
                    ui.label(format!("#{} · {}", event.host, event.detail));
                }
            });
    }
}
