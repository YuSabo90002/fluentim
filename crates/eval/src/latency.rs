//! Judgment latency, measured in a pass of its own after the quality
//! sections.
//!
//! At start, before any engine loads, the process CPU affinity is restricted
//! to the first `--threads` allowed CPUs ([`pin`]); sweet-zenz sizes its pool
//! from `available_parallelism()` (which follows the affinity) capped at 8,
//! so the pool has that many threads. Each latency pass loads a fresh engine
//! and replays the same typing lines, timing every `judge_spelled` call with
//! [`Instant`]. The own runtime runs `--threads` worker threads on the same
//! pinned CPUs. The run's peak resident memory is printed here too. Only
//! this section may differ between runs.

use std::time::{Duration, Instant};

use fluentim_input::InputConfig;
use fluentim_rule::{Judge, Request, Response, SpanCandidate};

use crate::corpus::TypedLine;
use crate::replay;
use crate::report::Section;

/// sweet-zenz caps its pool at this many threads.
pub const ZENZ_POOL_CAP: usize = 8;

/// The CPUs the process may run on, ascending.
pub fn allowed_cpus() -> anyhow::Result<Vec<usize>> {
    // SAFETY: cpu_set_t is plain data; sched_getaffinity writes at most its size.
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        if libc::sched_getaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &mut set) != 0 {
            anyhow::bail!("sched_getaffinity: {}", std::io::Error::last_os_error());
        }
        Ok((0..libc::CPU_SETSIZE as usize).filter(|&c| libc::CPU_ISSET(c, &set)).collect())
    }
}

/// Restricts the process (its calling thread, before any other thread
/// exists) to the first `threads` allowed CPUs and returns them.
pub fn pin(threads: usize) -> anyhow::Result<Vec<usize>> {
    let cpus: Vec<usize> = allowed_cpus()?.into_iter().take(threads).collect();
    anyhow::ensure!(!cpus.is_empty(), "no CPU allowed");
    // SAFETY: as above; the set only names CPUs taken from the allowed set.
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        for &c in &cpus {
            libc::CPU_SET(c, &mut set);
        }
        if libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set) != 0 {
            anyhow::bail!("sched_setaffinity: {}", std::io::Error::last_os_error());
        }
    }
    Ok(cpus)
}

/// `0-3,6,8-9` for ascending `cpus`.
pub fn cpu_list(cpus: &[usize]) -> String {
    let mut parts = Vec::new();
    let mut i = 0;
    while i < cpus.len() {
        let mut j = i;
        while j + 1 < cpus.len() && cpus[j + 1] == cpus[j] + 1 {
            j += 1;
        }
        parts.push(if i == j { cpus[i].to_string() } else { format!("{}-{}", cpus[i], cpus[j]) });
        i = j + 1;
    }
    parts.join(",")
}

/// A [`Judge`] that forwards to `inner` and times every `judge_spelled`.
pub struct Timing<'a> {
    pub inner: &'a mut dyn Judge,
    pub samples: Vec<Duration>,
}

impl Judge for Timing<'_> {
    fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response> {
        self.inner.judge(req)
    }

    fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>> {
        self.inner.draft(reading)
    }

    fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> {
        let t = Instant::now();
        let r = self.inner.judge_spelled(req, spellings);
        self.samples.push(t.elapsed());
        r
    }
}

/// One latency pass: replays every line through `judge`, returning the
/// duration of every judgment in order.
pub fn pass(judge: &mut dyn Judge, cfg: InputConfig, lines: &[TypedLine]) -> anyhow::Result<Vec<Duration>> {
    let mut t = Timing { inner: judge, samples: Vec::new() };
    for (i, line) in lines.iter().enumerate() {
        eprint!("\rfluentim-eval: latency line {}/{}", i + 1, lines.len());
        replay::replay_keys(&mut t, cfg, &line.keys).map_err(|e| e.context(format!("line {}", line.id)))?;
    }
    if !lines.is_empty() {
        eprintln!();
    }
    Ok(t.samples)
}

/// The `p`-th percentile (nearest rank) of `v`; zero when empty.
pub fn percentile(v: &[Duration], p: usize) -> Duration {
    if v.is_empty() {
        return Duration::ZERO;
    }
    let mut v = v.to_vec();
    v.sort_unstable();
    let r = (p * v.len()).div_ceil(100).max(1);
    v[r - 1]
}

/// Milliseconds with two decimals, rounded half up.
pub fn ms2(d: Duration) -> String {
    let h = (d.as_nanos() + 5_000) / 10_000;
    format!("{}.{:02}", h / 100, h % 100)
}

/// The `== latency ==` section of `passes` (judgment durations per pass) run
/// on `cpus`, with `peak_mib`, the run's peak resident memory after the
/// quality passes (INTENT C1: measured, not compared).
pub fn section(cpus: &[usize], passes: &[Vec<Duration>], peak_mib: u64) -> Section {
    section_with_threads(cpus.len().min(ZENZ_POOL_CAP), cpus, passes, peak_mib)
}

/// [`section`] with the scorer's worker `threads` (sweet-zenz: the CPUs
/// capped at [`ZENZ_POOL_CAP`]; the own runtime: `--threads`).
pub fn section_with_threads(threads: usize, cpus: &[usize], passes: &[Vec<Duration>], peak_mib: u64) -> Section {
    let mut s = Section::new("latency");
    let all: Vec<Duration> = passes.iter().flatten().copied().collect();
    s.line(format!("passes: {}", passes.len()));
    s.line(format!("threads: {threads}"));
    s.line(format!("cpus: {}", cpu_list(cpus)));
    s.line(format!("judgments: {}", all.len()));
    s.line(format!("judgment p50: {} ms", ms2(percentile(&all, 50))));
    s.line(format!("judgment p95: {} ms", ms2(percentile(&all, 95))));
    for (i, p) in passes.iter().enumerate() {
        s.line(format!("pass {} judgment p95: {} ms", i + 1, ms2(percentile(p, 95))));
    }
    s.line(format!("peak resident memory: {peak_mib} MiB"));
    s
}
