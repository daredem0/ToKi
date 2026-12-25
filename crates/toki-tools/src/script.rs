//! Input plans contain no expected state. Record actual outcomes via the runtime.
use anyhow::{ensure, Result};
use serde::Deserialize;
use toki_core::playtest::{Button, MAX_FRAMES};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Script {
    version: u8,
    steps: Vec<Step>,
}
#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Step {
    Wait { wait: usize },
    Hold { hold: String, frames: usize },
    Events { events: Vec<Event> },
    Mark { checkpoint: bool },
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Event {
    key: Button,
    pressed: bool,
}
#[derive(Default, Clone)]
pub struct InputFrame {
    pub events: Vec<(Button, bool)>,
    pub checkpoint: bool,
}
impl Script {
    pub fn compile(self) -> Result<Vec<InputFrame>> {
        ensure!(self.version == 1, "Expected script version 1");
        let mut frames = Vec::<InputFrame>::new();
        let mut release = None;
        for step in self.steps {
            let mut events = Vec::new();
            if let Step::Mark { checkpoint } = step {
                ensure!(
                    checkpoint && !frames.is_empty(),
                    "A checkpoint needs a completed frame"
                );
                frames.last_mut().unwrap().checkpoint = true;
                continue;
            }
            if let Some(b) = release.take() {
                events.push((b, false));
            }
            let n = match step {
                Step::Wait { wait } => wait,
                Step::Hold { hold, frames } => {
                    let mut key = hold.to_ascii_lowercase();
                    if let Some(head) = key.get_mut(..1) {
                        head.make_ascii_uppercase();
                    }
                    let b = serde_json::from_value(serde_json::Value::String(key))?;
                    events.push((b, true));
                    release = Some(b);
                    frames
                }
                Step::Events { events: ordered } => {
                    ensure!(ordered.len() <= 64, "Too many inputs in one frame");
                    events.extend(ordered.into_iter().map(|e| (e.key, e.pressed)));
                    1
                }
                Step::Mark { .. } => unreachable!(),
            };
            ensure!(
                n > 0 && n <= MAX_FRAMES - frames.len(),
                "Frame count out of range"
            );
            frames.push(InputFrame {
                events,
                ..Default::default()
            });
            frames.resize_with(frames.len() + n - 1, InputFrame::default);
        }
        ensure!(!frames.is_empty(), "Empty script");
        ensure!(
            release.is_none(),
            "End a hold with a wait frame to release the button"
        );
        Ok(frames)
    }
}

#[test]
fn holds_release_in_order_and_checkpoints_do_not_advance() {
    let plan:Script=serde_json::from_str(r#"{"version":1,"steps":[{"hold":"left","frames":2},{"checkpoint":true},{"events":[{"key":"Up","pressed":true},{"key":"Primary","pressed":true}]}]}"#).unwrap();
    let frames = plan.compile().unwrap();
    assert_eq!(frames.len(), 3);
    assert_eq!(frames[0].events, [(Button::Left, true)]);
    assert!(frames[1].events.is_empty() && frames[1].checkpoint);
    assert_eq!(
        frames[2].events,
        [
            (Button::Left, false),
            (Button::Up, true),
            (Button::Primary, true)
        ]
    );
}
#[test]
fn invalid_plans_fail_before_execution() {
    for step in [
        r#"{"hold":"left","frames":1}"#,
        r#"{"wait":0}"#,
        r#"{"wait":18001}"#,
        r#"{"checkpoint":true}"#,
    ] {
        let plan: Script =
            serde_json::from_str(&format!(r#"{{"version":1,"steps":[{step}]}}"#)).unwrap();
        assert!(plan.compile().is_err());
    }
}
