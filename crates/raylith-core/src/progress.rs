//! What a long calculation is doing, for whoever waits for it.
//!
//! A thread that watches gives a [`Meter`]; the calculations that this thread starts write in it, those of others do not.
//! Without one, a step costs a single test.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

/// A step that is over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Finished {
    pub name: &'static str,
    pub seconds: f64,
    /// What it made, such as a number of crystals; 0 when there is nothing to count.
    pub count: u64,
}

/// The step under way. `total` is 0 when nobody can tell how far it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Running {
    pub name: &'static str,
    pub seconds: f64,
    pub done: u64,
    pub total: u64,
}

#[derive(Default)]
struct Notes {
    running: Option<(&'static str, Instant, u64)>,
    finished: Vec<Finished>,
}

#[derive(Default)]
pub struct Meter {
    notes: Mutex<Notes>,
    done: AtomicU64,
    cancelled: AtomicBool,
}

/// What unwinds the calculation of a meter that was cancelled.
pub struct Cancelled;

impl Meter {
    /// Stops the calculation at its next step forward, by a panic that says nothing and holds [`Cancelled`].
    /// A section is built whole or not at all, so nothing is left half made.
    pub fn cancel(&self) {
        self.cancelled.store(true, Relaxed);
    }

    fn tick(&self, more: u64) {
        self.done.fetch_add(more, Relaxed);
        if self.cancelled.load(Relaxed) {
            std::panic::resume_unwind(Box::new(Cancelled));
        }
    }

    /// The steps finished since the last time, and the one under way.
    pub fn read(&self) -> (Vec<Finished>, Option<Running>) {
        let mut notes = self.notes.lock().unwrap_or_else(PoisonError::into_inner);
        let running = notes.running.map(|(name, start, total)| Running {
            name,
            seconds: start.elapsed().as_secs_f64(),
            done: self.done.load(Relaxed).min(total),
            total,
        });
        (std::mem::take(&mut notes.finished), running)
    }
}

thread_local! {
    static WATCHED: RefCell<Option<Arc<Meter>>> = const { RefCell::new(None) };
}

/// The calculations of this thread are told to `meter` from now on, or to nobody.
pub fn watch(meter: Option<Arc<Meter>>) {
    WATCHED.with(|w| *w.borrow_mut() = meter);
}

/// A step, over when it is dropped. It can be shared between the threads that do the work.
pub struct Step {
    meter: Option<Arc<Meter>>,
    count: AtomicU64,
}

impl Step {
    pub fn new(name: &'static str, total: u64) -> Self {
        let meter = WATCHED.with(|w| w.borrow().clone());
        if let Some(meter) = &meter {
            let mut notes = meter.notes.lock().unwrap_or_else(PoisonError::into_inner);
            meter.done.store(0, Relaxed);
            notes.running = Some((name, Instant::now(), total));
        }
        Self { meter, count: AtomicU64::new(0) }
    }

    /// So much more is done.
    pub fn tick(&self, more: u64) {
        if let Some(meter) = &self.meter {
            meter.tick(more);
        }
    }

    /// For a loop over many small things, told every 1024 of them.
    #[inline]
    pub fn tick_at(&self, at: usize) {
        if at & 1023 == 0 {
            self.tick(1024);
        }
    }

    pub fn made(&self, count: usize) {
        self.count.store(count as u64, Relaxed);
    }
}

impl Drop for Step {
    fn drop(&mut self) {
        let Some(meter) = &self.meter else { return };
        if std::thread::panicking() {
            return;
        }
        let mut notes = meter.notes.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((name, start, _)) = notes.running.take() {
            let (seconds, count) = (start.elapsed().as_secs_f64(), self.count.load(Relaxed));
            notes.finished.push(Finished { name, seconds, count });
        }
    }
}

/// The same as [`Step::tick`] for the step that this thread has under way, wherever it was opened.
pub fn tick(more: u64) {
    if let Some(meter) = WATCHED.with(|w| w.borrow().clone()) {
        meter.tick(more);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_told_to_the_thread_that_watches_only() {
        let meter = Arc::new(Meter::default());
        watch(Some(meter.clone()));
        {
            let step = Step::new("slide", 4000);
            (0..3000).for_each(|at| step.tick_at(at));
            step.made(7);
            std::thread::spawn(|| drop(Step::new("other", 1))).join().expect("no panic");
            let (finished, running) = meter.read();
            let running = running.expect("under way");
            assert_eq!((finished.len(), running.name, running.done), (0, "slide", 3072));
        }
        let (finished, running) = meter.read();
        assert_eq!((finished[0].name, finished[0].count, running), ("slide", 7, None));
        meter.cancel();
        let stopped = std::panic::catch_unwind(|| Step::new("slide", 2).tick(1));
        assert!(stopped.is_err_and(|e| e.is::<Cancelled>()));
        watch(None);
        drop(Step::new("silent", 1));
        assert!(meter.read().0.is_empty());
    }
}
