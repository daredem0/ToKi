//! An editor-only audition of project SFX. Seeking never calls the audio device.
use std::path::{Path, PathBuf};
use toki_core::project_assets::{discover_audio_files, DiscoveredAudioAsset};

#[derive(Default)]
pub(super) struct Audition {
    root: Option<PathBuf>,
    choices: Vec<DiscoveredAudioAsset>,
}

impl Audition {
    pub fn bind(&mut self, root: Option<&Path>) {
        if root != self.root.as_deref() {
            self.root = root.map(Path::to_owned);
            self.refresh();
        }
    }

    fn refresh(&mut self) {
        self.choices = self
            .root
            .as_ref()
            .and_then(|root| discover_audio_files(&root.join("assets/audio/sfx")).ok())
            .unwrap_or_default();
    }

    pub fn picker(&mut self, ui: &mut egui::Ui, ids: &mut Vec<String>) {
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("rumble-sfx")
                .selected_text("Add project SFX")
                .show_ui(ui, |ui| {
                    for asset in &self.choices {
                        if ui
                            .add_enabled(
                                ids.len() < 16 && !ids.contains(&asset.name),
                                egui::Button::new(&asset.name),
                            )
                            .clicked()
                        {
                            ids.push(asset.name.clone());
                        }
                    }
                });
            if ui.small_button("Refresh").clicked() {
                self.refresh();
            }
        });
        if ids.is_empty() {
            ui.small("Choose a sound from assets/audio/sfx for audible thunder.");
        }
        ids.retain(|id| {
            ui.horizontal(|ui| {
                let keep = !ui.small_button("Remove").clicked();
                if self.choices.iter().any(|a| &a.name == id) {
                    ui.label(id);
                } else {
                    ui.colored_label(ui.visuals().warn_fg_color, format!("Missing {id}"));
                }
                keep
            })
            .inner
        });
    }
}
