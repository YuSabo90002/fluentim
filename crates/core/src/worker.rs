//! The judgment worker thread.
//!
//! Same shape as the earlier live-conversion worker: one thread, only the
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
//!
//! Local learning (issue #4): [`JudgeWorker::learn`] and
//! [`JudgeWorker::set_learning`] queue their work in order (none is dropped,
//! unlike judgment requests); the worker thread applies it between two jobs,
//! before the next judgment. What was learned goes to the files
//! ([`JudgeWorker::set_store`], [`Judge::sync_learned`]) on the worker thread
//! once the queue has been quiet for [`SAVE_IDLE`], and at least every
//! [`SAVE_EVERY`] while typing goes on, so a save never waits on a keystroke
//! and never blocks one. [`JudgeWorker::sync`] asks for the same at once,
//! also with nothing learned: a frontend whose files other processes share
//! (Windows) reads what they wrote.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use fluentim_input::JudgeTicket;
use fluentim_rule::{Commit, Judge, Learned, LearnedFiles, Response, UserWord};

/// How long the learn queue stays quiet before what was learned is saved.
pub const SAVE_IDLE: Duration = Duration::from_secs(3);
/// The longest time learned data waits to be saved while learning goes on.
pub const SAVE_EVERY: Duration = Duration::from_secs(60);

/// Where learned data is kept, used on the worker thread: the files
/// ([`LearnedFiles`]) and the end of each sync.
pub trait LearnStore: LearnedFiles + Send {
    /// The sync is over: let go of the lock, if held.
    fn release(&mut self);
}

/// A [`LearnStore`] with no files that hands what is written to a saver
/// ([`JudgeWorker::set_saver`]).
struct Saver<F> {
    saver: F,
    files: Learned,
}

impl<F: FnMut(Learned) + Send> LearnedFiles for Saver<F> {
    fn read(&mut self, _name: &str) -> Option<String> {
        None
    }
    fn lock(&mut self) -> bool {
        true
    }
    fn write(&mut self, name: &'static str, text: &str) -> bool {
        self.files.push((name, text.to_string()));
        true
    }
}

impl<F: FnMut(Learned) + Send> LearnStore for Saver<F> {
    fn release(&mut self) {
        let files = std::mem::take(&mut self.files);
        if !files.is_empty() {
            (self.saver)(files);
        }
    }
}

/// Learning work, applied in order.
enum LearnJob {
    Commit(Commit),
    Enable(bool),
    /// The words the user registered, all of them.
    Words(Vec<UserWord>),
    /// Read and write the files now.
    Sync,
}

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
    /// Learning work not yet applied, oldest first.
    learn: Vec<LearnJob>,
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
    /// Where learned data goes (none: it stays in memory).
    store: Mutex<Option<Box<dyn LearnStore>>>,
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

    /// Queues what the user committed for the judge to learn.
    pub fn learn(&self, commits: Vec<Commit>) {
        if commits.is_empty() {
            return;
        }
        self.queue.lock().learn.extend(commits.into_iter().map(LearnJob::Commit));
        self.queue.ready.notify_one();
    }

    /// Queues turning learning on or off ([`Judge::set_learning`]).
    pub fn set_learning(&self, on: bool) {
        self.queue.lock().learn.push(LearnJob::Enable(on));
        self.queue.ready.notify_one();
    }

    /// Queues replacing the words the user registered
    /// ([`Judge::set_user_words`]).
    pub fn set_user_words(&self, words: Vec<UserWord>) {
        self.queue.lock().learn.push(LearnJob::Words(words));
        self.queue.ready.notify_one();
    }

    /// Queues bringing the files and what was learned together now
    /// ([`Judge::sync_learned`]): what other processes saved is read, and
    /// what was learned here is saved.
    pub fn sync(&self) {
        self.queue.lock().learn.push(LearnJob::Sync);
        self.queue.ready.notify_one();
    }

    /// Sets where learned data is kept (used on the worker thread).
    pub fn set_store(&self, store: impl LearnStore + 'static) {
        *self.queue.store.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(store));
    }

    /// Sets a store that reads nothing and hands what is saved to `saver`
    /// (tests).
    pub fn set_saver(&self, saver: impl FnMut(Learned) + Send + 'static) {
        self.set_store(Saver { saver, files: Vec::new() });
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

/// Brings the store and what `judge` learned together; a panic in either is
/// dropped.
fn save(judge: &mut BoxedJudge, q: &Queue) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(store) = q.store.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            let store: &mut dyn LearnStore = &mut **store;
            let _ = catch_unwind(AssertUnwindSafe(|| judge.sync_learned(store)));
            store.release();
        }
    }));
}

fn run(mut judge: BoxedJudge, q: &Queue) {
    // When something was learned and not yet saved, and when the last save was.
    let mut unsaved = false;
    let mut last_save = Instant::now();
    loop {
        let (job, swap, learn, idle) = {
            let p = q.lock();
            let busy = |p: &mut Pending| p.job.is_some() || p.swap.is_some() || !p.learn.is_empty() || p.closed;
            let (mut p, idle) = if unsaved {
                let (p, timeout) =
                    q.ready.wait_timeout_while(p, SAVE_IDLE, |p| !busy(p)).unwrap_or_else(|e| e.into_inner());
                (p, timeout.timed_out())
            } else {
                (q.ready.wait_while(p, |p| !busy(p)).unwrap_or_else(|e| e.into_inner()), false)
            };
            if p.closed {
                drop(p);
                if unsaved {
                    save(&mut judge, q);
                }
                return;
            }
            let learn = std::mem::take(&mut p.learn);
            // A loaded judge is taken before the next job, so every job that
            // starts after the swap uses it.
            match p.swap.take() {
                Some(s) => (None, Some(s), learn, idle),
                None => (p.job.take(), None, learn, idle),
            }
        };
        // Learning first: the next judgment sees what was just committed.
        let mut now = false;
        for work in learn {
            let _ = catch_unwind(AssertUnwindSafe(|| match &work {
                LearnJob::Commit(c) => {
                    judge.learn(c);
                    unsaved = true;
                }
                LearnJob::Enable(on) => judge.set_learning(*on),
                LearnJob::Words(words) => judge.set_user_words(words),
                LearnJob::Sync => now = true,
            }));
        }
        if now || (unsaved && (idle || last_save.elapsed() >= SAVE_EVERY)) {
            save(&mut judge, q);
            unsaved = false;
            last_save = Instant::now();
        }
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
