//! Schedule only on visual ticks. Menu pauses and scene changes never use wall time.
use toki_core::atmosphere::ThunderEvent;

pub(super) struct Sound {
    pub id: String,
    pub gain: u8,
    at: u32,
}

#[derive(Default)]
pub(super) struct ThunderQueue {
    visit: u64,
    tick: u32,
    enabled: bool,
    pending: Vec<Sound>,
}

impl ThunderQueue {
    pub fn begin(&mut self, visit: u64, tick: u32, enabled: bool) {
        if visit != self.visit || !enabled || tick.wrapping_sub(self.tick) > i32::MAX as u32 {
            self.pending.clear();
        }
        self.visit = visit;
        self.tick = tick;
        self.enabled = enabled;
    }

    pub fn handle(&mut self, event: &ThunderEvent) {
        match event {
            ThunderEvent::Cancel => self.pending.clear(),
            ThunderEvent::Rumble {
                sound_id,
                delay_ticks,
                gain,
                ..
            } if self.enabled => {
                self.pending.push(Sound {
                    id: sound_id.clone(),
                    gain: *gain,
                    at: self.tick.wrapping_add(u32::from(*delay_ticks)),
                });
            }
            _ => {}
        }
    }

    pub fn due(&mut self) -> Option<Sound> {
        let i = self
            .pending
            .iter()
            .position(|s| self.tick.wrapping_sub(s.at) <= i32::MAX as u32)?;
        Some(self.pending.remove(i))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cue() -> ThunderEvent {
        ThunderEvent::Rumble {
            sound_id: "distant".into(),
            gain: 42,
            strike_id: 1,
            delay_ticks: 9,
        }
    }
    #[test]
    fn thunder_waits_for_visual_ticks_only_and_is_cancelled_on_exit_or_mute() {
        let mut q = ThunderQueue::default();
        q.begin(1, 100, true);
        q.handle(&cue());
        for _ in 0..600 {
            q.begin(1, 100, true);
            assert!(q.due().is_none());
        }
        q.begin(1, 109, true);
        let sound = q.due().unwrap();
        assert_eq!((sound.id.as_str(), sound.gain), ("distant", 42));
        assert!(q.due().is_none());
        q.handle(&cue());
        q.begin(1, 118, true);
        q.handle(&ThunderEvent::Cancel);
        assert!(q.due().is_none());
        q.handle(&cue());
        q.begin(2, 127, true);
        assert!(q.due().is_none());
        q.handle(&cue());
        q.begin(2, 130, false);
        q.begin(2, 137, true);
        assert!(q.due().is_none());
    }
}
