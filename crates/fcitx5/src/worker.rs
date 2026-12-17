//! The judgment worker thread.
//!
//! Same shape as sweet-engine's live-conversion worker: one thread, only the
//! latest request is kept, the judge runs under `catch_unwind`, and the result
//! goes to a completion callback on the worker thread (which stores it and
//! wakes the frontend). The judge is any [`fluentim_rule::Judge`]; the addon
//! uses one Mitsume judge ([`fluentim_mitsume::ImeJudge`]) for every input
//! context in the process.
//!
//! The judge can be replaced ([`JudgeWorker::replace`]; the addon no longer
//! does since the converter choice was removed in M008 T012):
//! [`JudgeWorker::replace`] returns at once and loads the new judge on a
//! separate loader thread, so neither the caller (the fcitx5 main loop) nor
//! the judgments wait for it. Until the load finishes the current judge keeps
//! judging; the worker thread then swaps the judges between two jobs and
//! advances the [`epoch`](JudgeWorker::epoch). A load that fails or panics
//! leaves the current judge in place.
//!
//! The judge is asked with [`Judge::judge_spelled`] and the ticket's English
//! spellings ([`JudgeTicket::spellings`]), so the
//! English segments are judged with their typed spelling as a candidate.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use fluentim_input::JudgeTicket;
use fluentim_rule::{Judge, Response};

/// Called on the worker thread with the ticket and its judgment.
pub type Completion = Box<dyn FnOnce(JudgeTicket, Response) + Send>;

type BoxedJudge = Box<dyn Judge + Send>;

struct Job {
    ticket: JudgeTicket,
    done: Completion,
}

#[derive(Default)]
struct Pending {
    job: Option<Job>,
    closed: bool,
    /// A loaded judge waiting for the worker thread to take it.
    swap: Option<BoxedJudge>,
    /// Key of the judge in use (or handed over in `swap`).
    current: &'static str,
    /// Key of the judge being loaded, if any.
    loading: Option<&'static str>,
    /// Number of loads started; a loader whose number is no longer the latest
    /// drops its result.
    loads: u64,
}

#[derive(Default)]
struct Queue {
    pending: Mutex<Pending>,
    ready: Condvar,
    /// Number of swaps done by the worker thread.
    epoch: AtomicU64,
}

impl Queue {
    fn lock(&self) -> std::sync::MutexGuard<'_, Pending> {
        self.pending.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// A worker thread owning a judge. Dropping it stops the thread after the
/// judgment in flight (if any).
pub struct JudgeWorker {
    queue: Arc<Queue>,
}

impl JudgeWorker {
    /// Starts the thread; it owns `judge` from now on. The judge has the empty
    /// key (see [`JudgeWorker::with_key`]).
    pub fn new<J: Judge + Send + 'static>(judge: J) -> JudgeWorker {
        JudgeWorker::with_key("", judge)
    }

    /// Starts the thread with `judge`, known by `key` to [`JudgeWorker::replace`].
    pub fn with_key<J: Judge + Send + 'static>(key: &'static str, judge: J) -> JudgeWorker {
        let queue = Arc::new(Queue::default());
        queue.lock().current = key;
        let q = Arc::clone(&queue);
        let _ = std::thread::Builder::new()
            .name("fluentim-judge".into())
            .spawn(move || run(Box::new(judge), &q));
        JudgeWorker { queue }
    }

    /// Replaces any request not yet started. `done` runs on the worker thread
    /// when the judgment succeeds; a failed or panicking judgment is dropped
    /// (the caller asks again on the next keystroke).
    pub fn submit(&self, ticket: JudgeTicket, done: impl FnOnce(JudgeTicket, Response) + Send + 'static) {
        let replaced = self.queue.lock().job.replace(Job { ticket, done: Box::new(done) });
        self.queue.ready.notify_one();
        drop(replaced);
    }

    /// Asks for the judge known by `key`, built by `load`. Returns at once;
    /// `load` runs on its own thread while the current judge keeps judging,
    /// and the worker thread swaps the judges between two jobs once it
    /// returns `Some`. `None` or a panic keeps the current judge (`load`
    /// reports its own failure).
    ///
    /// Nothing happens when `key` is the judge in use with no other load
    /// pending, or the one being loaded. Asking for the judge in use while
    /// another one loads cancels that load. Returns whether a load was
    /// started or cancelled.
    pub fn replace<J, F>(&self, key: &'static str, load: F) -> bool
    where
        J: Judge + Send + 'static,
        F: FnOnce() -> Option<J> + Send + 'static,
    {
        let seq = {
            let mut p = self.queue.lock();
            if p.closed || p.loading == Some(key) || (p.loading.is_none() && p.current == key) {
                return false;
            }
            p.loads += 1;
            if p.current == key {
                // Back to the judge in use: the pending load is now stale.
                p.loading = None;
                return true;
            }
            p.loading = Some(key);
            p.loads
        };
        let q = Arc::clone(&self.queue);
        let spawned = std::thread::Builder::new().name("fluentim-load".into()).spawn(move || {
            let loaded = catch_unwind(AssertUnwindSafe(load)).ok().flatten();
            let mut p = q.lock();
            if p.loads != seq || p.closed {
                return;
            }
            p.loading = None;
            if let Some(judge) = loaded {
                p.swap = Some(Box::new(judge));
                p.current = key;
                drop(p);
                q.ready.notify_one();
            }
        });
        if spawned.is_err() {
            let mut p = self.queue.lock();
            if p.loads == seq {
                p.loading = None;
            }
            return false;
        }
        true
    }

    /// Number of judge swaps so far. Inside a completion (on the worker
    /// thread) it is the epoch of the judge that produced that result, since
    /// swaps happen only on the worker thread between jobs.
    pub fn epoch(&self) -> u64 {
        self.queue.epoch.load(Ordering::SeqCst)
    }

    /// Key of the judge in use, or of the loaded judge about to replace it.
    pub fn current(&self) -> &'static str {
        self.queue.lock().current
    }

    /// Key of the judge being loaded, if any.
    pub fn loading(&self) -> Option<&'static str> {
        self.queue.lock().loading
    }
}

impl Drop for JudgeWorker {
    fn drop(&mut self) {
        self.queue.lock().closed = true;
        self.queue.ready.notify_one();
    }
}

fn run(mut judge: BoxedJudge, q: &Queue) {
    loop {
        let (job, swap) = {
            let p = q.lock();
            let mut p = q
                .ready
                .wait_while(p, |p| p.job.is_none() && p.swap.is_none() && !p.closed)
                .unwrap_or_else(|e| e.into_inner());
            if p.closed {
                return;
            }
            // A loaded judge is taken before the next job, so every job that
            // starts after the swap uses it.
            match p.swap.take() {
                Some(s) => (None, Some(s)),
                None => (p.job.take(), None),
            }
        };
        if let Some(new) = swap {
            let old = std::mem::replace(&mut judge, new);
            q.epoch.fetch_add(1, Ordering::SeqCst);
            // Dropping a model must not take the worker down.
            let _ = catch_unwind(AssertUnwindSafe(move || drop(old)));
            continue;
        }
        let Some(job) = job else { continue };
        let result = catch_unwind(AssertUnwindSafe(|| judge.judge_spelled(&job.ticket.request(), &job.ticket.spellings)));
        if let Ok(Ok(resp)) = result {
            (job.done)(job.ticket, resp);
        }
    }
}
