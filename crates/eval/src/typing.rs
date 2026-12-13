//! Typing metrics of the synchronous replay: wrong-commit rate, hold rate and
//! keystrokes until flush.
//!
//! Definitions (one line = one [`TypedLine`] replayed by
//! [`crate::replay::replay_keys`]):
//!
//! - An *implicit flush* is a non-empty `take_commit()` after a typed key,
//!   before the final Enter.
//! - Committed text and gold text are compared after the same folding on both
//!   sides ([`fold`]): half-width forms are widened and ASCII or full-width
//!   punctuation becomes the character the composer produces for its key
//!   (`,` → 、, `!` → ！, `?` → ？, ...). UD GSD keeps the ASCII forms in its
//!   gold text while the user types the composer's.
//! - *Wrong-commit rate* = implicit flushes after which the committed text is
//!   no longer a prefix of the gold text, counting at most the first such
//!   flush per line, ÷ all implicit flushes. The share of lines with a wrong
//!   commit is printed beside it.
//! - *Hold rate* = gold characters not implicitly flushed (committed only by
//!   the final Enter) ÷ gold characters, over the lines without a wrong
//!   commit.
//! - *Keystrokes until flush*, per token implicitly flushed while the
//!   committed text is still a gold prefix: the keystrokes typed after the
//!   token's last key until the keystroke whose flush first covers the
//!   token's last gold character (0 when that key itself flushes it).
//!   Summarised as mean, p50 and p95 (nearest rank).
//!
//! Every count is an integer and every printed number is formatted by fixed
//! integer arithmetic, so two runs print the same bytes.

use fluentim_input::InputConfig;
use fluentim_rule::Judge;

use crate::cli::TypingSplit;
use crate::corpus::TypedLine;
use crate::keys;
use crate::replay::{self, LineRun};
use crate::report::{self, Section};
use crate::subset::Subset;

/// Folds text for the commit-versus-gold comparison: widen half-width forms,
/// then map punctuation to the composer's character for its key.
pub fn fold(s: &str) -> String {
    keys::widen(s).chars().map(|c| keys::typed_symbol(c).unwrap_or(c)).collect()
}

/// The metrics of one line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineMetrics {
    pub implicit_flushes: u64,
    /// Whether an implicit flush left the committed text off the gold prefix.
    pub wrong: bool,
    /// Characters of the folded gold text.
    pub gold_chars: u64,
    /// Gold characters not implicitly flushed (meaningful without `wrong`).
    pub held_chars: u64,
    /// Keystrokes until flush of each token flushed implicitly on a gold
    /// prefix, in token order.
    pub until_flush: Vec<u64>,
}

/// Computes the metrics of `line` from its replay.
pub fn line_metrics(line: &TypedLine, run: &LineRun) -> LineMetrics {
    let gold = fold(&line.gold);
    // Folded byte end of each token's gold text.
    let gold_ends: Vec<usize> = line.tokens.iter().map(|t| fold(&line.gold[..t.gold_end]).len()).collect();
    let mut m = LineMetrics { gold_chars: gold.chars().count() as u64, ..LineMetrics::default() };
    let mut committed = String::new();
    let mut next_token = 0usize;
    for (i, c) in run.commits.iter().enumerate() {
        if c.is_empty() {
            continue;
        }
        m.implicit_flushes += 1;
        if m.wrong {
            continue;
        }
        committed.push_str(c);
        let folded = fold(&committed);
        if !gold.starts_with(&folded) {
            m.wrong = true;
            continue;
        }
        let keystroke = i as u64 + 1;
        while next_token < line.tokens.len() && gold_ends[next_token] <= folded.len() {
            let last_key = line.tokens[next_token].key_end as u64;
            m.until_flush.push(keystroke.saturating_sub(last_key));
            next_token += 1;
        }
    }
    if !m.wrong {
        m.held_chars = m.gold_chars - fold(&committed).chars().count() as u64;
    }
    m
}

/// The sums over all lines of a run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub lines: u64,
    pub keystrokes: u64,
    pub judgments: u64,
    pub dropped: u64,
    pub implicit_flushes: u64,
    /// Lines with a wrong commit (= wrong implicit flushes, one per line).
    pub wrong_lines: u64,
    /// Gold and held characters over the lines without a wrong commit.
    pub gold_chars: u64,
    pub held_chars: u64,
    /// Tokens of all lines, and keystrokes until flush of those flushed.
    pub tokens: u64,
    pub until_flush: Vec<u64>,
}

impl Totals {
    pub fn add(&mut self, line: &TypedLine, run: &LineRun, m: &LineMetrics) {
        self.lines += 1;
        self.keystrokes += run.keystrokes;
        self.judgments += run.judgments;
        self.dropped += run.dropped;
        self.implicit_flushes += m.implicit_flushes;
        self.tokens += line.tokens.len() as u64;
        if m.wrong {
            self.wrong_lines += 1;
        } else {
            self.gold_chars += m.gold_chars;
            self.held_chars += m.held_chars;
        }
        self.until_flush.extend_from_slice(&m.until_flush);
    }
}

/// `num / den` with three decimals, rounded half up; `0.000` when `den` is 0.
pub fn fixed3(num: u64, den: u64) -> String {
    if den == 0 {
        return "0.000".to_string();
    }
    let (num, den) = (num as u128, den as u128);
    let basis = (num * 2000 + den) / (2 * den);
    format!("{}.{:03}", basis / 1000, basis % 1000)
}

/// The `p`-th percentile (nearest rank) of `values`; 0 when empty.
pub fn nearest_rank(values: &[u64], p: u64) -> u64 {
    if values.is_empty() {
        return 0;
    }
    let mut v = values.to_vec();
    v.sort_unstable();
    let n = v.len() as u64;
    let rank = (p * n).div_ceil(100).max(1);
    v[(rank - 1) as usize]
}

/// The corpus the typing section replays for `subset` (UD GSD test split).
pub fn corpus_label(subset: Subset) -> &'static str {
    corpus_label_of(subset, TypingSplit::Test)
}

/// The corpus the typing section replays for `subset` and the UD GSD
/// `split` (`dev` only with the full subset).
pub fn corpus_label_of(subset: Subset, split: TypingSplit) -> &'static str {
    match (subset, split) {
        (Subset::Smoke, _) => "ita recitation",
        (Subset::Full | Subset::Reduced, TypingSplit::Test) => "ud-gsd test",
        (Subset::Full | Subset::Reduced, TypingSplit::Dev) => "ud-gsd dev",
    }
}

/// The `== typing ==` section of an own-runtime run: [`section`] ending with
/// `length-bound holds: <n>`, the typing judgments whose response the length
/// bound held.
pub fn section_with_length_bound(corpus: &str, t: &Totals, length_bound: u64) -> Section {
    let mut s = section(corpus, t);
    s.line(format!("length-bound holds: {length_bound}"));
    s
}

/// The `== typing ==` section of `totals`.
pub fn section(corpus: &str, t: &Totals) -> Section {
    let mut s = Section::new("typing");
    s.line(format!("corpus: {corpus}, lines: {}", t.lines));
    s.line(format!("keystrokes: {}, judgments: {}, dropped: {}", t.keystrokes, t.judgments, t.dropped));
    s.line(format!("implicit flushes: {}", t.implicit_flushes));
    s.line(format!("wrong-commit rate: {}%", report::pct(t.wrong_lines, t.implicit_flushes)));
    s.line(format!(
        "lines with a wrong commit: {}/{} ({}%)",
        t.wrong_lines,
        t.lines,
        report::pct(t.wrong_lines, t.lines)
    ));
    s.line(format!("hold rate: {}%", report::pct(t.held_chars, t.gold_chars)));
    s.line(format!("tokens flushed on a gold prefix: {}/{}", t.until_flush.len(), t.tokens));
    let sum: u64 = t.until_flush.iter().sum();
    s.line(format!(
        "keystrokes until flush: mean {}, p50 {}, p95 {}",
        fixed3(sum, t.until_flush.len() as u64),
        fixed3(nearest_rank(&t.until_flush, 50), 1),
        fixed3(nearest_rank(&t.until_flush, 95), 1)
    ));
    s
}

/// Replays every line (one machine per line, one judge for the run) and
/// returns the totals. Progress goes to stderr.
pub fn replay_lines(judge: &mut dyn Judge, cfg: InputConfig, lines: &[TypedLine]) -> anyhow::Result<Totals> {
    let mut t = Totals::default();
    for (i, line) in lines.iter().enumerate() {
        eprint!("\rfluentim-eval: typing line {}/{}", i + 1, lines.len());
        let run = replay::replay_keys(judge, cfg, &line.keys).map_err(|e| e.context(format!("line {}", line.id)))?;
        let m = line_metrics(line, &run);
        t.add(line, &run, &m);
    }
    if !lines.is_empty() {
        eprintln!();
    }
    Ok(t)
}
