use std::collections::BTreeMap;
use toki_core::audio::{ClipId, Cue, CueId, Selection};

#[derive(Default)]
pub(super) struct Variations(BTreeMap<(CueId, Origin), Bag>);

#[derive(PartialOrd, Ord, PartialEq, Eq)]
enum Origin {
    Actor(Option<u32>),
    Layer(String),
}
impl Origin {
    fn seed(&self) -> u64 {
        match self {
            Self::Actor(source) => u64::from(source.unwrap_or(u32::MAX)),
            Self::Layer(slot) => slot.bytes().fold(0x811c9dc5u64, |n, c| {
                n.wrapping_mul(16777619) ^ u64::from(c)
            }),
        }
    }
}

pub(super) struct Take {
    pub clip: ClipId,
    pub gain: f32,
    pub rate: f32,
}

impl Variations {
    pub fn draw(&mut self, cue: &Cue, source: Option<u32>, tick: u32) -> Option<Take> {
        self.draw_for(cue, Origin::Actor(source), tick)
    }

    pub fn layer(&mut self, cue: &Cue, slot: &str, tick: u32) -> Option<Take> {
        self.draw_for(cue, Origin::Layer(slot.to_owned()), tick)
    }

    fn draw_for(&mut self, cue: &Cue, origin: Origin, tick: u32) -> Option<Take> {
        let bag = self
            .0
            .entry((cue.id.clone(), origin))
            .or_insert_with_key(|(_, origin)| Bag::new(cue, origin.seed()));
        if bag
            .last_tick
            .is_some_and(|t| tick.wrapping_sub(t) < u32::from(cue.cooldown_ticks))
        {
            return None;
        }
        bag.last_tick = Some(tick);
        let index = bag.index(cue);
        let [lo, hi] = cue.pitch_cents;
        let cents = f32::from(lo) + f32::from(hi - lo) * bag.variation.unit();
        let db = f32::from(cue.gain_db)
            + f32::from(cue.gain_variation_db) * (2. * bag.variation.unit() - 1.);
        Some(Take {
            clip: cue.clips[index].clone(),
            gain: 10f32.powf(db / 20.),
            rate: 2f32.powf(cents / 1200.),
        })
    }

    pub fn prune(&mut self, tick: u32) {
        self.0.retain(|_, bag| {
            bag.last_tick
                .is_some_and(|t| tick.wrapping_sub(t) <= u16::MAX as u32)
        });
    }
}

// Stable streams per source. Changing pitch settings cannot change clip order.
struct Sequence(u64);
impl Sequence {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    fn unit(&mut self) -> f32 {
        self.next() as f32 / u32::MAX as f32
    }
    fn below(&mut self, count: usize) -> usize {
        self.next() as usize % count
    }
}

struct Bag {
    choice: Sequence,
    variation: Sequence,
    remaining: Vec<usize>,
    last: Option<usize>,
    last_tick: Option<u32>,
}

impl Bag {
    fn new(cue: &Cue, source: u64) -> Self {
        let seed = cue
            .id
            .bytes()
            .fold(source, |n, c| n.wrapping_mul(16777619) ^ u64::from(c));
        Self {
            choice: Sequence(seed),
            variation: Sequence(!seed),
            remaining: Vec::new(),
            last: None,
            last_tick: None,
        }
    }

    fn index(&mut self, cue: &Cue) -> usize {
        let n = cue.clips.len();
        let index = match cue.selection {
            Selection::Random => self.choice.below(n),
            Selection::Sequential => self.last.map_or(0, |i| (i + 1) % n),
            Selection::ShuffleBag => self.shuffle(n),
        };
        self.last = Some(index);
        index
    }

    fn shuffle(&mut self, n: usize) -> usize {
        if self.remaining.is_empty() {
            self.remaining.extend(0..n);
            for i in (1..n).rev() {
                self.remaining.swap(i, self.choice.below(i + 1));
            }
            if n > 1 && self.remaining.last() == self.last.as_ref() {
                self.remaining.swap(n - 1, self.choice.below(n - 1));
            }
        }
        self.remaining.pop().expect("validated nonempty clip list")
    }
}
