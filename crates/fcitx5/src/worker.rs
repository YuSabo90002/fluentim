//! The judgment worker thread (sekkai M001 SC4).
//!
//! Same shape as sweet-engine's live-conversion worker: one thread, only the
//! latest request is kept, the judge runs under `catch_unwind`, and the result
//! goes to a completion callback on the worker thread (which stores it and
//! wakes the frontend). The judge is any [`sekkai_rule::Judge`]; the addon
//! uses one [`sekkai_rule::Engine`] for every input context in the process.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex};

use sekkai_input::JudgeTicket;
use sekkai_rule::{Judge, Response};

/// Called on the worker thread with the ticket and its judgment.
pub type Completion = Box<dyn FnOnce(JudgeTicket, Response) + Send>;

struct Job {
    ticket: JudgeTicket,
    done: Completion,
}

#[derive(Default)]
struct Pending {
    job: Option<Job>,
    closed: bool,
}

#[derive(Default)]
struct Queue {
    pending: Mutex<Pending>,
    ready: Condvar,
}

/// A worker thread owning a judge. Dropping it stops the thread after the
/// judgment in flight (if any).
pub struct JudgeWorker {
    queue: Arc<Queue>,
}

impl JudgeWorker {
    /// Starts the thread; it owns `judge` from now on.
    pub fn new<J: Judge + Send + 'static>(judge: J) -> JudgeWorker {
        let queue = Arc::new(Queue::default());
        let q = Arc::clone(&queue);
        let _ = std::thread::Builder::new()
            .name("sekkai-judge".into())
            .spawn(move || run(judge, &q));
        JudgeWorker { queue }
    }

    /// Replaces any request not yet started. `done` runs on the worker thread
    /// when the judgment succeeds; a failed or panicking judgment is dropped
    /// (the caller asks again on the next keystroke).
    pub fn submit(&self, ticket: JudgeTicket, done: impl FnOnce(JudgeTicket, Response) + Send + 'static) {
        let replaced = {
            let mut p = self.queue.pending.lock().unwrap_or_else(|e| e.into_inner());
            p.job.replace(Job { ticket, done: Box::new(done) })
        };
        self.queue.ready.notify_one();
        drop(replaced);
    }
}

impl Drop for JudgeWorker {
    fn drop(&mut self) {
        self.queue.pending.lock().unwrap_or_else(|e| e.into_inner()).closed = true;
        self.queue.ready.notify_one();
    }
}

fn run<J: Judge>(mut judge: J, q: &Queue) {
    loop {
        let job = {
            let p = q.pending.lock().unwrap_or_else(|e| e.into_inner());
            let mut p = q
                .ready
                .wait_while(p, |p| p.job.is_none() && !p.closed)
                .unwrap_or_else(|e| e.into_inner());
            if p.closed {
                return;
            }
            p.job.take()
        };
        let Some(job) = job else { continue };
        let result = catch_unwind(AssertUnwindSafe(|| judge.judge(&job.ticket.request())));
        if let Ok(Ok(resp)) = result {
            (job.done)(job.ticket, resp);
        }
    }
}
