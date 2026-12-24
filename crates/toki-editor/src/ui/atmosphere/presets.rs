//! A preset copies weather tuning. Scene geometry, time and decorative layers
//! always belong to the destination scene.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Preset {
    disabled: bool,
    wind: WindSettings,
    rain: Rain,
    fog: Fog,
    clouds: Clouds,
    lightning: Lightning,
    storm: Option<Storm>,
}

impl Preset {
    pub fn capture(data: &Atmosphere) -> Self {
        Self {
            disabled: data.disabled,
            wind: WindSettings {
                windbreaks: vec![],
                ..data.wind.clone()
            },
            rain: data.rain.clone(),
            fog: data.fog.clone(),
            clouds: Clouds {
                sky: None,
                ..data.clouds.clone()
            },
            storm: data.storm.clone(),
            lightning: data.lightning.clone(),
        }
    }

    pub fn apply(&self, data: &mut Atmosphere) {
        data.disabled = self.disabled;
        data.wind = WindSettings {
            windbreaks: std::mem::take(&mut data.wind.windbreaks),
            ..self.wind.clone()
        };
        data.clouds = Clouds {
            sky: data.clouds.sky,
            ..self.clouds.clone()
        };
        data.fog = self.fog.clone();
        data.rain = self.rain.clone();
        data.storm = self.storm.clone();
        data.lightning = self.lightning.clone();
    }

    fn built_in(i: usize) -> Self {
        let mut a = Atmosphere::default();
        a.wind.enabled = i >= 1;
        a.clouds.enabled = i >= 2;
        a.rain.enabled = i >= 3;
        if i == 4 {
            a.storm = Some(Storm {
                enabled: true,
                ..Default::default()
            });
            a.lightning.enabled = true;
            a.clouds.cover = 80;
            a.wind.strength = 72;
        }
        Self::capture(&a)
    }

    fn load(path: &std::path::Path) -> anyhow::Result<Self> {
        let file = crate::io::read_text_file_with_limit(
            path,
            crate::io::DEFAULT_TEXT_FILE_SIZE_LIMIT,
            "weather preset",
        )?;
        let value: Self = serde_json::from_str(&file)?;
        let mut test = Atmosphere::default();
        value.apply(&mut test);
        test.validate()?;
        Ok(value)
    }

    fn save(&self, path: &std::path::Path) -> anyhow::Result<()> {
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Picker {
    selected: usize,
    custom: Option<Preset>,
    message: Option<String>,
}
impl Picker {
    pub fn show(&mut self, ui: &mut egui::Ui, data: &mut Atmosphere) {
        ui.collapsing("Weather presets", |ui| self.controls(ui, data));
    }

    fn controls(&mut self, ui: &mut egui::Ui, data: &mut Atmosphere) {
        let names = [
            "Clear",
            "Breezy",
            "Overcast",
            "Rain",
            "Thunderstorm",
            "Custom",
        ];
        egui::ComboBox::from_label("Weather preset")
            .selected_text(names[self.selected])
            .show_ui(ui, |ui| {
                let count = 5 + usize::from(self.custom.is_some());
                for (i, name) in names.iter().enumerate().take(count) {
                    ui.selectable_value(&mut self.selected, i, *name);
                }
            });
        ui.small("Replaces weather switches, wind, rain, fog, clouds and thunder. Keeps time, seed, particles and regions.");
        if ui.button("Apply weather preset").clicked() {
            if let Some(preset) = self.custom.as_ref().filter(|_| self.selected == 5) {
                preset.apply(data);
            } else {
                Preset::built_in(self.selected).apply(data);
            }
        }
        ui.horizontal(|ui| {
            if ui.button("Save current…").clicked() {
                if let Some(path) = dialog().set_file_name("weather.json").save_file() {
                    self.message = Preset::capture(data)
                        .save(&path)
                        .err()
                        .map(|e| e.to_string());
                }
            }
            if ui.button("Load…").clicked() {
                self.load();
            }
        });
        if let Some(e) = &self.message {
            ui.colored_label(ui.visuals().warn_fg_color, e);
        }
    }

    fn load(&mut self) {
        let Some(path) = dialog().pick_file() else {
            return;
        };
        match Preset::load(&path) {
            Ok(preset) => {
                self.custom = Some(preset);
                self.selected = 5;
                self.message = None;
            }
            Err(e) => self.message = Some(e.to_string()),
        }
    }
}
fn dialog() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("Weather preset", &["json"])
}
