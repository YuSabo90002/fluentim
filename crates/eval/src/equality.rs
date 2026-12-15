//! `--equality`: the old composer and word classes (sweet-engine) against
//! fluentim's own, side by side in one process, over every keystroke stream
//! of the evaluation corpora (INTENT SC1, E1–E5). Temporary: it needs
//! sweet-engine's composer and goes with it (M007 T003); its committed output
//! is `eval/baseline/composer-equality.txt`.
//!
//! - Corpus lines: every line the `== data ==` section counts (UD GSD train,
//!   dev, test; ITA; AJIMEE) plus every Mozc row reading `judge_mozc` would
//!   check. The old composer decides the line set ([`keys::round_trip`],
//!   unchanged); a line whose round trip differs between the composers is
//!   counted. On the old line set the readings are compared line-final
//!   (`kana()` after every key pushed one by one and `flush`, E1).
//! - Class units (E2): for every keystroke prefix of a line in the old line
//!   set, the trailing run `InputMachine::english_tail` would pass (letters,
//!   digits and `-`, from its first letter; the decided-segment cut is not
//!   modelled), compared as `english_word(run)` old against own. A unit
//!   differs in class when presence or class differs, in start when only the
//!   start differs. A difference is explained by a spelling of the dropped
//!   `english.tsv`, `tech_terms.tsv` or `vrchat.tsv` when that spelling (case
//!   ignored, ` `, `.`, `-`, `_` optional) is the run's tail at the old or the
//!   own start, or when the reading its letters type through the old composer
//!   occurs in the old reading of the run.
//! - Table spellings (E3): every ASCII spelling of the three tables, typed as
//!   its letters, digits and `-`, compared as `english_word(keys)`.
//! - Corner cases (E5): fixed key strings the corpora never type, with
//!   `kana()|pending()` after the keys and after `flush`.
//!
//! The report is deterministic byte for byte (no commit, machine or timing
//! line); progress and the wall time go to stderr.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::time::Instant;

use fluentim_input::WordClass;

use crate::conversion::MOZC_COMMANDS;
use crate::corpus::{self, ajimee, ita, mozc, ud_gsd};
use crate::keys;
use crate::report::{self, Section};

/// The result of `english_word` on one run.
pub type Class = Option<(usize, WordClass)>;

/// One side of the comparison: a composer and a word classifier.
#[derive(Clone, Copy)]
pub struct Side {
    /// `(kana(), pending())` after pushing every key of the string one by one,
    /// then, when the flag is set, after `flush`.
    pub state: fn(&str, bool) -> (String, String),
    /// `english_word` of a run.
    pub english_word: fn(&str) -> Class,
}

fn old_state(keys: &str, flush: bool) -> (String, String) {
    let mut c = sweet_engine::romaji::Composer::new();
    for k in keys.chars() {
        c.push(k);
    }
    if flush {
        c.flush();
    }
    (c.kana().to_string(), c.pending().to_string())
}

fn own_state(keys: &str, flush: bool) -> (String, String) {
    let mut c = fluentim_input::kana::Composer::new();
    for k in keys.chars() {
        c.push(k);
    }
    if flush {
        c.flush();
    }
    (c.kana().to_string(), c.pending().to_string())
}

/// sweet-engine's composer (the one [`keys::round_trip`] uses) and
/// `fluentim_input::english_word` (the IME's current class path).
pub const OLD: Side = Side { state: old_state, english_word: fluentim_input::english_word };

/// `fluentim_input::kana::Composer` and `fluentim_input::own_english::english_word`.
pub const OWN: Side = Side { state: own_state, english_word: fluentim_input::own_english::english_word };

/// One typed line: its keys and the reading they should compose to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub keys: String,
    pub reading: String,
}

/// The lines of one corpus, in corpus order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorpusLines {
    pub name: String,
    pub lines: Vec<Line>,
}

/// The distinct ASCII spellings of one dropped table, in file order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub name: String,
    pub spellings: Vec<String>,
}

/// Everything the report compares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub corpora: Vec<CorpusLines>,
    pub tables: Vec<Table>,
    pub probes: Vec<String>,
}

/// The corner-case probes (E5): key strings the corpora never type.
pub const PROBES: &[&str] = &[
    "5.5", "1,000", "5.", "5,", "12.34.56", "1,2,3", "a5.5", "5.a", "５.５", "５,０００", "５．５", "１，０００", "５。",
    "z/", "z.", "z,", "zh", "zj", "zk", "zl", "z-", "z[", "z]", "z", "zz", "zzh", "zzz", "zz.", "zza", "zhz", "nz.",
    "n'", "n", "nn", "nnn", "n1", "xtu", "ltsu", "tt", "ky",
];

/// The column `column` (0-based) of every non-`#` line of `text` that is
/// ASCII and has a letter, distinct, in file order.
pub fn table_spellings(text: &str, column: usize) -> Vec<String> {
    let mut seen = BTreeSet::new();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| l.split('\t').nth(column))
        .filter(|s| s.is_ascii() && s.bytes().any(|b| b.is_ascii_alphabetic()))
        .filter(|s| seen.insert(s.to_string()))
        .map(str::to_string)
        .collect()
}

/// The three dropped tables from the engine data: `english.tsv` column 1,
/// `tech_terms.tsv` and `vrchat.tsv` column 2.
pub fn dropped_tables() -> Vec<Table> {
    vec![
        Table { name: "english.tsv".into(), spellings: table_spellings(sweet_engine::english::ENGLISH_WORDS, 0) },
        Table { name: "tech_terms.tsv".into(), spellings: table_spellings(sweet_engine::dict::TECH_TERMS, 1) },
        Table { name: "vrchat.tsv".into(), spellings: table_spellings(sweet_engine::dict::VRCHAT_TERMS, 1) },
    ]
}

fn typed(line: &corpus::TypedLine) -> Line {
    Line { keys: line.keys.clone(), reading: line.reading.clone() }
}

/// The corpus lines from the evaluation data directory `data`: the lines
/// `data_section` counts, then the Mozc row readings `judge_mozc` would
/// check (judged command, non-empty, buildable).
pub fn load_corpora(data: &Path) -> anyhow::Result<Vec<CorpusLines>> {
    let mut out = Vec::new();
    for name in ud_gsd::SPLITS {
        eprintln!("fluentim-eval: reading UD GSD {name}");
        let split = ud_gsd::load_split(data, name)?;
        out.push(CorpusLines { name: format!("ud-gsd {name}"), lines: split.lines.iter().map(typed).collect() });
    }
    let ita = ita::load(data)?;
    out.push(CorpusLines { name: "ita".into(), lines: ita.iter().filter_map(|l| l.line.as_ref().ok()).map(typed).collect() });
    let items = ajimee::load(data)?;
    let ajimee = items
        .iter()
        .filter_map(|item| corpus::build_line(&item.index, &[(item.reading.clone(), item.reading.clone())]).ok())
        .map(|l| typed(&l))
        .collect();
    out.push(CorpusLines { name: "ajimee".into(), lines: ajimee });
    let rows = mozc::load(data)?;
    let mozc = rows
        .iter()
        .filter(|r| MOZC_COMMANDS.contains(&r.command.as_str()))
        .map(|r| keys::normalize(&r.key))
        .filter(|reading| !reading.is_empty())
        .filter_map(|reading| corpus::build_line("", &[(reading.clone(), reading)]).ok())
        .map(|l| typed(&l))
        .collect();
    out.push(CorpusLines { name: "mozc".into(), lines: mozc });
    Ok(out)
}

/// The run `InputMachine::english_tail` passes to `english_word` for the
/// keystroke prefix `prefix`: its longest suffix of ASCII letters, digits and
/// `-`, from the first letter; `None` when it has no letter.
pub fn tail_run(prefix: &str) -> Option<&str> {
    let start = prefix
        .char_indices()
        .rev()
        .take_while(|&(_, c)| c.is_ascii_alphanumeric() || c == '-')
        .last()
        .map(|(i, _)| i)?;
    let first = prefix[start..].find(|c: char| c.is_ascii_alphabetic())?;
    Some(&prefix[start + first..])
}

/// `none`, or `<Class>@<start>`.
pub fn class_label(c: Class) -> String {
    match c {
        None => "none".to_string(),
        Some((at, class)) => format!("{class:?}@{at}"),
    }
}

/// How two results differ: `Some(true)` in class (presence or class),
/// `Some(false)` in start only, `None` when equal.
fn differs(old: Class, own: Class) -> Option<bool> {
    match (old, own) {
        (a, b) if a == b => None,
        (Some((_, a)), Some((_, b))) if a == b => Some(false),
        _ => Some(true),
    }
}

/// Whether `run` types `spelling`: letters case-insensitively, ` `, `.`, `-`
/// and `_` of the spelling optional.
pub fn types_spelling(spelling: &str, run: &str) -> bool {
    let mut keys = run.chars().peekable();
    for ch in spelling.chars() {
        let matched = keys.next_if(|k| k.eq_ignore_ascii_case(&ch)).is_some();
        if !matched && !matches!(ch, ' ' | '.' | '-' | '_') {
            return false;
        }
    }
    keys.next().is_none()
}

/// A dropped spelling with the reading its letters type through the old
/// composer.
struct Dropped<'a> {
    table: &'a str,
    spelling: &'a str,
    reading: String,
}

/// Every `<table>:<spelling>` that explains a difference on `run`.
fn explain(run: &str, old: Class, own: Class, dropped: &[Dropped], old_side: &Side) -> Vec<String> {
    let lc = run.to_ascii_lowercase();
    let tails: Vec<&str> = [old, own].into_iter().flatten().map(|(at, _)| lc.get(at..).unwrap_or("")).collect();
    let reading = (old_side.state)(&lc, true).0;
    dropped
        .iter()
        .filter(|d| {
            tails.iter().any(|t| types_spelling(d.spelling, t))
                || (!d.reading.is_empty() && reading.contains(d.reading.as_str()))
        })
        .map(|d| format!("{}:{}", d.table, d.spelling))
        .collect()
}

/// `english_word` old and own of every run, on up to `threads` threads.
fn classify_all(runs: &[&str], old: &Side, own: &Side, threads: usize) -> Vec<(Class, Class)> {
    let threads = threads.clamp(1, runs.len().max(1));
    let chunk = runs.len().div_ceil(threads).max(1);
    let done = std::sync::atomic::AtomicUsize::new(0);
    let total = runs.len();
    std::thread::scope(|s| {
        let handles: Vec<_> = runs
            .chunks(chunk)
            .map(|part| {
                let done = &done;
                s.spawn(move || {
                    part.iter()
                        .map(|r| {
                            let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                            if n % 20000 == 0 {
                                eprint!("\rfluentim-eval: class units {n}/{total}");
                            }
                            ((old.english_word)(r), (own.english_word)(r))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let out: Vec<(Class, Class)> = handles.into_iter().flat_map(|h| h.join().expect("classifier thread")).collect();
        if total >= 20000 {
            eprintln!();
        }
        out
    })
}

#[derive(Default)]
struct CorpusCounts {
    lines: u64,
    rt_old: u64,
    rt_own: u64,
    rt_differs: u64,
    reading_differs: u64,
    runs: u64,
    class_differs: u64,
    start_differs: u64,
}

/// Renders the report on `input` with the two sides, classifying on up to
/// `threads` threads (the output does not depend on it).
pub fn render(input: &Input, old: &Side, own: &Side, threads: usize) -> String {
    // Lines: round trips, line-final readings, and the class units' runs.
    let mut counts: Vec<CorpusCounts> = Vec::new();
    let mut units: Vec<BTreeMap<String, u64>> = Vec::new();
    for c in &input.corpora {
        eprintln!("fluentim-eval: composing {} ({} lines)", c.name, c.lines.len());
        let mut n = CorpusCounts { lines: c.lines.len() as u64, ..CorpusCounts::default() };
        let mut runs: BTreeMap<String, u64> = BTreeMap::new();
        for l in &c.lines {
            let o = (old.state)(&l.keys, true).0;
            let w = (own.state)(&l.keys, true).0;
            let (ro, rw) = (o == l.reading, w == l.reading);
            n.rt_old += ro as u64;
            n.rt_own += rw as u64;
            n.rt_differs += (ro != rw) as u64;
            if !ro {
                continue;
            }
            n.reading_differs += (o != w) as u64;
            for (i, ch) in l.keys.char_indices() {
                if let Some(run) = tail_run(&l.keys[..i + ch.len_utf8()]) {
                    n.runs += 1;
                    *runs.entry(run.to_string()).or_default() += 1;
                }
            }
        }
        counts.push(n);
        units.push(runs);
    }
    let distinct: BTreeSet<&str> = units.iter().flat_map(|m| m.keys().map(String::as_str)).collect();
    let distinct: Vec<&str> = distinct.into_iter().collect();
    eprintln!("fluentim-eval: classifying {} distinct runs", distinct.len());
    let classes: HashMap<&str, (Class, Class)> =
        distinct.iter().copied().zip(classify_all(&distinct, old, own, threads)).collect();

    let dropped: Vec<Dropped> = input
        .tables
        .iter()
        .flat_map(|t| {
            t.spellings.iter().map(move |s| {
                let letters: String = s.chars().filter(char::is_ascii_alphabetic).collect::<String>().to_ascii_lowercase();
                (t.name.as_str(), s.as_str(), letters)
            })
        })
        .map(|(table, spelling, letters)| Dropped { table, spelling, reading: (old.state)(&letters, true).0 })
        .collect();
    let table_names: Vec<&str> = input.tables.iter().map(|t| t.name.as_str()).collect();
    let mut explanations: HashMap<&str, Vec<String>> = HashMap::new();

    let mut diff_lines = Vec::new();
    let mut by_table = vec![0u64; table_names.len()];
    let mut unexplained = 0u64;
    for ((c, runs), n) in input.corpora.iter().zip(&units).zip(counts.iter_mut()) {
        for (run, &count) in runs {
            let (o, w) = classes[run.as_str()];
            let Some(in_class) = differs(o, w) else { continue };
            if in_class {
                n.class_differs += count;
            } else {
                n.start_differs += count;
            }
            let ex = explanations.entry(run.as_str()).or_insert_with(|| explain(run, o, w, &dropped, old));
            if ex.is_empty() {
                unexplained += count;
            }
            for (i, t) in table_names.iter().enumerate() {
                if ex.iter().any(|e| e.split_once(':').is_some_and(|(table, _)| table == *t)) {
                    by_table[i] += count;
                }
            }
            let why = if ex.is_empty() { "unexplained".to_string() } else { ex.join(",") };
            diff_lines.push(format!("{}\t{run}\told {}\town {}\t{why}\t{count}", c.name, class_label(o), class_label(w)));
        }
    }

    let mut head = Section::new("composer equality");
    head.line("old: sweet_engine::romaji::Composer (default table), fluentim_input::{classify, english_word} (sweet-engine word lookup)");
    head.line("own: fluentim_input::kana::Composer, fluentim_input::own_english::{classify, english_word} (SCOWL only)");
    head.line("line set: the old composer's round trip (keys::round_trip); round-trip differs counts lines whose outcome differs");
    head.line("reading: kana() after every key and flush, line-final, on the old line set");
    head.line("class units: english_word of the english_tail run of every keystroke prefix, on the old line set");
    head.line("explained: a dropped english.tsv / tech_terms.tsv / vrchat.tsv spelling is the run's tail at the old or own start, or its letters' old reading occurs in the run's old reading");

    let mut corpora = Section::new("corpora");
    let mut total = CorpusCounts::default();
    for (c, n) in input.corpora.iter().zip(&counts) {
        corpora.line(format!(
            "{}: lines {}, round-trip old {}, round-trip own {}, round-trip differs {}, reading differs {}, runs {}, class differs {}, start differs {}",
            c.name, n.lines, n.rt_old, n.rt_own, n.rt_differs, n.reading_differs, n.runs, n.class_differs, n.start_differs
        ));
        total.rt_differs += n.rt_differs;
        total.reading_differs += n.reading_differs;
        total.class_differs += n.class_differs;
        total.start_differs += n.start_differs;
    }
    corpora.line(format!(
        "total: round-trip differs {}, reading differs {}, class differs {}, start differs {}, unexplained {unexplained}",
        total.rt_differs, total.reading_differs, total.class_differs, total.start_differs
    ));

    let mut diffs = Section::new("corpus differences");
    let tables: Vec<String> = table_names.iter().zip(&by_table).map(|(t, n)| format!("{t} {n}")).collect();
    diffs.line(format!("by table: {}, unexplained {unexplained}", tables.join(", ")));
    diff_lines.into_iter().for_each(|l| diffs.line(l));

    let mut spell = Section::new("table spellings");
    for t in &input.tables {
        let mut rows = Vec::new();
        let (mut class_n, mut start_n) = (0u64, 0u64);
        for s in &t.spellings {
            let keys: String = s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
            let (o, w) = ((old.english_word)(&keys), (own.english_word)(&keys));
            let Some(in_class) = differs(o, w) else { continue };
            if in_class {
                class_n += 1;
            } else {
                start_n += 1;
            }
            rows.push(format!("{s}\t{keys}\told {}\town {}", class_label(o), class_label(w)));
        }
        spell.line(format!("{}: spellings {}, class differs {class_n}, start differs {start_n}", t.name, t.spellings.len()));
        rows.into_iter().for_each(|r| spell.line(r));
    }

    let mut corner = Section::new("composer corner cases");
    for p in &input.probes {
        for flush in [false, true] {
            let (ok, op) = (old.state)(p, flush);
            let (wk, wp) = (own.state)(p, flush);
            let same = if (&ok, &op) == (&wk, &wp) { "same" } else { "differs" };
            let label = if flush { format!("{p} flush") } else { p.clone() };
            corner.line(format!("{label}\told {ok}|{op}\town {wk}|{wp}\t{same}"));
        }
    }

    report::render(&[head, corpora, diffs, spell, corner])
}

/// The report on the evaluation data directory `data`, with [`OLD`] and
/// [`OWN`], the dropped tables and [`PROBES`].
pub fn run(data: &Path) -> anyhow::Result<String> {
    let started = Instant::now();
    let input = Input {
        corpora: load_corpora(data)?,
        tables: dropped_tables(),
        probes: PROBES.iter().map(|p| p.to_string()).collect(),
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let text = render(&input, &OLD, &OWN, threads);
    eprintln!("fluentim-eval: equality report done in {:.1} s", started.elapsed().as_secs_f64());
    Ok(text)
}
