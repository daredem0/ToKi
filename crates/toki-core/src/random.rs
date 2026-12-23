//! Gameplay randomness, with a private stream for reproducible play sessions.
//! Audio, OS and renderer draws must never advance this stream.
use std::{cell::RefCell, marker::PhantomData, ops::RangeBounds, rc::Rc};
#[derive(Debug)]
struct Stream {
    rng: fastrand::Rng,
    draws: Vec<i64>,
}
thread_local! {static ACTIVE:RefCell<Option<Stream>>=const{RefCell::new(None)};}

#[derive(Debug)]
pub struct RandomCapture {
    previous: Option<Stream>,
    // The guard must be dropped on the thread that installed it.
    thread: PhantomData<Rc<()>>,
}
impl RandomCapture {
    pub fn start(seed: u64) -> Self {
        let previous = ACTIVE.with(|s| {
            s.replace(Some(Stream {
                rng: fastrand::Rng::with_seed(seed),
                draws: vec![],
            }))
        });
        Self {
            previous,
            thread: PhantomData,
        }
    }
    pub fn take_draws(&mut self) -> Vec<i64> {
        ACTIVE.with(|s| {
            s.borrow_mut()
                .as_mut()
                .map(|s| std::mem::take(&mut s.draws))
                .unwrap_or_default()
        })
    }
}
impl Drop for RandomCapture {
    fn drop(&mut self) {
        ACTIVE.with(|s| s.replace(self.previous.take()));
    }
}
pub(crate) fn draw_u32(range: impl RangeBounds<u32>) -> u32 {
    ACTIVE.with(|s| match s.borrow_mut().as_mut() {
        None => fastrand::u32(range),
        Some(s) => {
            let n = s.rng.u32(range);
            s.draws.push(n.into());
            n
        }
    })
}
pub(crate) fn draw_i32(range: impl RangeBounds<i32>) -> i32 {
    ACTIVE.with(|s| match s.borrow_mut().as_mut() {
        None => fastrand::i32(range),
        Some(s) => {
            let n = s.rng.i32(range);
            s.draws.push(n.into());
            n
        }
    })
}
