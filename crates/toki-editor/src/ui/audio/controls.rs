use egui::Ui;
use toki_core::audio::*;

fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    choices: &[T],
    name: impl Fn(T) -> &'static str,
) {
    egui::ComboBox::from_label(label)
        .selected_text(name(*value))
        .show_ui(ui, |ui| {
            for &v in choices {
                ui.selectable_value(value, v, name(v));
            }
        });
}

pub(super) fn recipe(ui: &mut Ui, cue: &mut Cue) {
    ui.horizontal_wrapped(|ui| {
        choice(
            ui,
            "Kind",
            &mut cue.kind,
            &[CueKind::OneShot, CueKind::Loop],
            |kind| match kind {
                CueKind::OneShot => "One-shot",
                CueKind::Loop => "Loop",
            },
        );
        choice(ui, "Bus", &mut cue.bus, &Bus::ALL, Bus::label);
    });
    choice(
        ui,
        "Selection",
        &mut cue.selection,
        &[
            Selection::ShuffleBag,
            Selection::Sequential,
            Selection::Random,
        ],
        |selection| match selection {
            Selection::ShuffleBag => "Shuffle bag",
            Selection::Sequential => "Sequential",
            Selection::Random => "Random",
        },
    );
    ui.add(egui::Slider::new(&mut cue.gain_db, -60..=12).text("Gain (dB)"));
    ui.add(egui::Slider::new(&mut cue.gain_variation_db, 0..=12).text("Gain variation ± dB"));
    ui.horizontal_wrapped(|ui| {
        ui.label("Pitch range (cents)");
        let [lo, hi] = &mut cue.pitch_cents;
        ui.add(egui::DragValue::new(lo).range(-1200..=*hi));
        ui.label("to");
        ui.add(egui::DragValue::new(hi).range(*lo..=1200));
    });
    ui.horizontal_wrapped(|ui| {
        let mut spatial = cue.radius_px.is_some();
        if ui.checkbox(&mut spatial, "Spatial").changed() {
            cue.radius_px = spatial.then_some(160);
        }
        if let Some(px) = &mut cue.radius_px {
            ui.add(
                egui::DragValue::new(px)
                    .range(1..=u32::MAX)
                    .suffix(" px radius"),
            );
        }
        if cue.kind == CueKind::Loop {
            ui.add(egui::DragValue::new(&mut cue.fade_ms).suffix(" ms fade"));
        } else {
            ui.add(egui::DragValue::new(&mut cue.cooldown_ticks).suffix(" ticks cooldown"));
        }
    });
    ui.collapsing("Voice limits and priority", |ui| voice_limits(ui, cue));
}

fn voice_limits(ui: &mut Ui, cue: &mut Cue) {
    ui.add(egui::Slider::new(&mut cue.priority, 0..=100).text("Priority"));
    ui.add(egui::Slider::new(&mut cue.limit.voices, 1..=64).text("Voices"));
    choice(
        ui,
        "Limit by",
        &mut cue.limit.scope,
        &[Scope::Cue, Scope::Source],
        |scope| match scope {
            Scope::Cue => "Cue",
            Scope::Source => "Source",
        },
    );
    if cue.kind == CueKind::OneShot {
        choice(
            ui,
            "When full",
            &mut cue.limit.overflow,
            &[Overflow::ReplaceOldest, Overflow::Ignore],
            |overflow| match overflow {
                Overflow::ReplaceOldest => "Replace oldest",
                Overflow::Ignore => "Skip new sound",
            },
        );
    } else {
        ui.small("Additional loops wait for an available voice.");
    }
    let mut shared = cue.limit.group.is_some();
    if ui.checkbox(&mut shared, "Shared voice group").changed() {
        cue.limit.group = shared.then(|| "group".to_owned());
    }
    if let Some(group) = &mut cue.limit.group {
        ui.text_edit_singleline(group);
    }
}

pub(super) fn clips(ui: &mut Ui, cue: &mut Cue, available: &[String]) {
    ui.horizontal(|ui| {
        ui.strong("Recordings");
        egui::ComboBox::from_id_salt("add-clip")
            .selected_text("Add clip")
            .show_ui(ui, |ui| {
                for c in available {
                    let can_add =
                        cue.clips.len() < 64 && !cue.clips.iter().any(|id| id.as_str() == c);
                    if ui.add_enabled(can_add, egui::Button::new(c)).clicked() {
                        cue.clips.push(c.clone().into());
                        ui.close();
                    }
                }
            });
    });
    if available.is_empty() {
        ui.small("Import audio or place WAV, OGG or MP3 files in assets/audio/sfx and refresh.");
    }
    recording_list(ui, &mut cue.clips, available);
}

fn recording_list(ui: &mut Ui, clips: &mut Vec<ClipId>, available: &[String]) {
    let mut remove = None;
    let mut reorder = None;
    for (i, id) in clips.iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            if !available.iter().any(|s| s == id.as_str()) {
                ui.colored_label(ui.visuals().warn_fg_color, "Missing");
            }
            ui.label(id.as_str());
            if ui.small_button("Listen").clicked() {
                super::audition_clip(ui.ctx(), id.clone(), 100);
            }
            if clips.len() > 1 {
                if ui
                    .add_enabled(i > 0, egui::Button::new("Up").small())
                    .clicked()
                {
                    reorder = Some((i, i - 1));
                }
                if ui
                    .add_enabled(i + 1 < clips.len(), egui::Button::new("Down").small())
                    .clicked()
                {
                    reorder = Some((i, i + 1));
                }
            }
            if ui.small_button("Remove").clicked() {
                remove = Some(i);
            }
        });
    }
    if let Some(i) = remove {
        clips.remove(i);
    } else if let Some((a, b)) = reorder {
        clips.swap(a, b);
    }
}
