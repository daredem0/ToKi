use super::{catalog, picker};
use egui::Ui;
use toki_core::{
    audio::{CueKind, Emitter, SceneAudio},
    Scene,
};

pub(in crate::ui) fn edit(ui: &mut Ui, scene: &Scene) -> Option<SceneAudio> {
    let mut audio = scene.audio.clone();
    let heading = format!("Sound emitters ({})", audio.emitters.len());
    egui::CollapsingHeader::new(heading)
        .id_salt("sound-emitters")
        .show(ui, |ui| {
            ui.small("Set the loop’s radius for distance and stereo.");
            let choices = catalog(ui.ctx());
            let first = choices.iter().find(|c| c.kind == CueKind::Loop);
            let mut remove = None;
            for (i, e) in audio.emitters.iter_mut().enumerate() {
                ui.push_id(e.id.clone(), |ui| {
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.strong(&e.id);
                        if ui.small_button("Remove").clicked() {
                            remove = Some(i);
                        }
                    });
                    picker(ui, "Loop", &mut e.cue, CueKind::Loop, false);
                    ui.add(egui::Slider::new(&mut e.gain, 0..=100).text("Gain %"));
                    source(ui, scene, e);
                    let mut key = e.while_flag.clone().unwrap_or_default();
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut key)
                                .hint_text("Optional flag to enable the loop"),
                        )
                        .changed()
                    {
                        e.while_flag = (!key.trim().is_empty()).then_some(key);
                    }
                });
            }
            if let Some(i) = remove {
                audio.emitters.remove(i);
            }
            if let Some(cue) = first {
                if ui.button("Add emitter").clicked() {
                    audio.emitters.push(new_emitter(&audio, &cue.id));
                }
            } else {
                ui.small("Create a loop in View → Audio · Sound cues first.");
            }
        });
    (audio != scene.audio).then_some(audio)
}

fn new_emitter(audio: &SceneAudio, cue: &toki_core::audio::CueId) -> Emitter {
    let id = (1..)
        .map(|i| format!("emitter_{i}"))
        .find(|id| audio.emitters.iter().all(|e| &e.id != id))
        .unwrap();
    Emitter {
        id,
        cue: cue.clone(),
        gain: 100,
        entity: None,
        position: None,
        while_flag: None,
    }
}

fn source(ui: &mut Ui, scene: &Scene, e: &mut Emitter) {
    let mut mode = if e.entity.is_some() {
        2
    } else if e.position.is_some() {
        1
    } else {
        0
    };
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut mode, 0, "Everywhere");
        ui.selectable_value(&mut mode, 1, "Point");
        ui.add_enabled_ui(!scene.entities().is_empty(), |ui| {
            ui.selectable_value(&mut mode, 2, "Entity");
        });
    });
    if mode != 1 {
        e.position = None;
    }
    if mode != 2 {
        e.entity = None;
    }
    if mode == 1 {
        let p = e.position.get_or_insert_default();
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut p.x).prefix("X "));
            ui.add(egui::DragValue::new(&mut p.y).prefix("Y "));
        });
    } else if mode == 2 {
        if e.entity.is_none() {
            e.entity = scene.entities().first().map(|ent| ent.id);
        }
        egui::ComboBox::from_id_salt("follow")
            .selected_text(format!("Entity #{}", e.entity.unwrap_or_default()))
            .show_ui(ui, |ui| {
                for ent in scene.entities() {
                    ui.selectable_value(
                        &mut e.entity,
                        Some(ent.id),
                        format!("#{} · {}", ent.id, ent.category),
                    );
                }
            });
        if e.entity.is_some_and(|id| scene.entity(id).is_none()) {
            ui.colored_label(ui.visuals().warn_fg_color, "Entity missing");
        }
    }
}

#[test]
fn emitter_ids_survive_deletion_and_another_add() {
    let mut audio = SceneAudio::default();
    let cue = "creak".into();
    for _ in 0..3 {
        audio.emitters.push(new_emitter(&audio, &cue));
    }
    audio.emitters.remove(1);
    audio.emitters.push(new_emitter(&audio, &cue));
    assert!(audio.validate().is_ok());
    assert_eq!(audio.emitters[1].id, "emitter_3");
}
