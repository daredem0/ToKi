//! Schedule requests on the world clock and resolve a repeatable choice before mixing.
use crate::{
    variation::{Take, Variations},
    AudioUpdate, CueCatalog,
};
use toki_core::{
    atmosphere::ThunderEvent,
    audio::{CueKind, CueRequest},
    game::AudioEvent,
};

enum Pending {
    Cue(CueRequest),
    Clip(String, u8),
}
struct Scheduled {
    at: u32,
    storm: bool,
    sound: Pending,
}

pub(super) enum Decision {
    Start(CueRequest, Take),
    Skipped(CueRequest, String),
    Legacy(String, u8),
    Notice(String),
}

#[derive(Default)]
pub(super) struct Planner {
    pending: Vec<Scheduled>,
    variations: Variations,
}

impl Planner {
    pub fn plan(&mut self, lib: &CueCatalog, input: &AudioUpdate<'_>) -> Vec<Decision> {
        let mut decisions = Vec::new();
        if !input.thunder {
            self.cancel_thunder(&mut decisions);
        }
        if input.tick.is_multiple_of(512) {
            self.variations.prune(input.tick);
        }
        for event in input.events {
            match event {
                AudioEvent::CancelCueGroup(group) => self.cancel_group(group, &mut decisions),
                AudioEvent::Thunder(ThunderEvent::Cancel) => self.cancel_thunder(&mut decisions),
                AudioEvent::Thunder(event) if input.thunder && !input.paused => {
                    self.thunder(input.tick, event, &mut decisions)
                }
                AudioEvent::PlayCue(q) if !input.paused => self.queue(input.tick, false, q),
                AudioEvent::PlayCue(q)
                    if lib
                        .get(&q.cue)
                        .is_some_and(|c| c.bus == toki_core::audio::Bus::Ui) =>
                {
                    if q.delay_ticks == 0 {
                        decisions.push(Self::resolve(
                            &mut self.variations,
                            lib,
                            input.tick,
                            q.clone(),
                        ));
                    } else {
                        self.queue(input.tick, false, q);
                    }
                }
                _ => {}
            }
        }
        if input.paused {
            return decisions;
        }
        // Drain only after all same-tick cancellations, preserving insertion order.
        let due = self
            .pending
            .extract_if(.., |s| input.tick.wrapping_sub(s.at) <= i32::MAX as u32);
        for s in due {
            let decision = match s.sound {
                Pending::Clip(id, gain) => Decision::Legacy(id, gain),
                Pending::Cue(q) => Self::resolve(&mut self.variations, lib, input.tick, q),
            };
            decisions.push(decision);
        }
        decisions
    }

    fn resolve(
        variations: &mut Variations,
        lib: &CueCatalog,
        tick: u32,
        q: CueRequest,
    ) -> Decision {
        let cue = match lib.check(&q.cue, CueKind::OneShot) {
            Ok(c) => c,
            Err(e) => return Decision::Skipped(q, e),
        };
        match variations.draw(cue, q.source, tick) {
            Some(take) => Decision::Start(q, take),
            None => Decision::Skipped(q, format!("cooldown ({})", cue.bus.name())),
        }
    }

    fn cancel_group(
        &mut self,
        group: &toki_core::audio::CueGroupId,
        decisions: &mut Vec<Decision>,
    ) {
        let count = self.pending.len();
        self.pending.retain(|s| {
            s.storm || !matches!(&s.sound,Pending::Cue(q) if q.cancel_group.as_ref()==Some(group))
        });
        if count > self.pending.len() {
            decisions.push(Decision::Notice(format!(
                "{group} cancelled ({} pending)",
                count - self.pending.len()
            )));
        }
    }

    fn cancel_thunder(&mut self, decisions: &mut Vec<Decision>) {
        let count = self.pending.len();
        self.pending.retain(|s| !s.storm);
        if count > self.pending.len() {
            decisions.push(Decision::Notice(format!(
                "Thunder cancelled ({} pending)",
                count - self.pending.len()
            )));
        }
    }

    fn thunder(&mut self, tick: u32, event: &ThunderEvent, decisions: &mut Vec<Decision>) {
        match event {
            ThunderEvent::Cancel => self.cancel_thunder(decisions),
            ThunderEvent::Cue { strike_id, request } => {
                decisions.push(Decision::Notice(format!(
                    "Strike #{strike_id} · {} in {} ticks",
                    request.cue, request.delay_ticks
                )));
                self.queue(tick, true, request);
            }
            ThunderEvent::Rumble {
                sound_id,
                gain,
                delay_ticks,
                ..
            } => self.pending.push(Scheduled {
                at: tick.wrapping_add(u32::from(*delay_ticks)),
                storm: true,
                sound: Pending::Clip(sound_id.clone(), *gain),
            }),
        }
    }

    fn queue(&mut self, tick: u32, storm: bool, q: &CueRequest) {
        self.pending.push(Scheduled {
            at: tick.wrapping_add(u32::from(q.delay_ticks)),
            storm,
            sound: Pending::Cue(q.clone()),
        });
    }
}
