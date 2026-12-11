//! fluentim-eval: offline evaluation of fluentim's implicit-commit judgment
//! on pinned public corpora (UD Japanese GSD, AJIMEE-Bench, Mozc
//! quality_regression_test, ITA corpus).

pub mod cli;
pub mod compare;
pub mod conversion;
pub mod corpus;
pub mod keys;
pub mod latency;
pub mod machine;
pub mod memory;
pub mod reading;
pub mod replay;
pub mod report;
pub mod sample;
pub mod stats;
pub mod subset;
pub mod typing;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Context;

use cli::Options;
use corpus::{ajimee, ita, mozc, ud_gsd};
use fluentim_input::InputConfig;
use fluentim_rule::Judge;
use subset::{Corpus, Subset};
use reading::Exclusion;
use report::Section;

/// The evaluation data directory: `--data`, else the path baked in at build
/// time.
pub fn data_dir(o: &Options) -> anyhow::Result<PathBuf> {
    o.data
        .clone()
        .or_else(|| option_env!("FLUENTIM_EVAL_DATA_DIR").map(PathBuf::from))
        .context("no evaluation data directory: pass --data")
}

/// The assets directory (system.dict and the zenz models): `--assets`, else
/// the path baked in at build time.
pub fn assets_dir(o: &Options) -> anyhow::Result<PathBuf> {
    o.assets
        .clone()
        .or_else(|| option_env!("FLUENTIM_EVAL_ASSETS_DIR").map(PathBuf::from))
        .context("no assets directory: pass --assets")
}

/// The hand-checked reading sample: baked in at build time, else the file in
/// the source tree.
pub fn sample_path() -> PathBuf {
    match option_env!("FLUENTIM_EVAL_SAMPLE") {
        Some(p) => PathBuf::from(p),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../../eval/ud-gsd-reading-sample.tsv"),
    }
}

pub fn header_section(o: &Options) -> Section {
    let mut s = Section::new("header");
    s.line("tool: fluentim-eval");
    s.line(format!("commit: {}", machine::commit()));
    s.line(format!("machine: {}", machine::cpu_model()));
    s.line(format!("isa: {}", machine::isa()));
    s.line(format!("feature path: {}", machine::feature_path()));
    s.line(format!("emulation: {}", machine::emulation()));
    s.line(format!("model: {}", o.model.header()));
    s.line(format!("seed: {}", o.seed));
    s.line(format!("subset: {}", o.subset.label()));
    s.line(format!("args: {}", o.canonical_args()));
    s
}

/// Current rebuilt readings of the non-excluded UD GSD test sentences, by
/// sent_id.
pub fn current_test_readings(test: &ud_gsd::Split) -> BTreeMap<String, String> {
    test.lines.iter().map(|l| (l.id.clone(), l.reading.clone())).collect()
}

/// The data section: always over the full corpora, whatever the subset.
pub fn data_section(data: &Path, sample: &Path) -> anyhow::Result<Section> {
    let mut s = Section::new("data");
    let mut lines = 0usize;
    let mut failures = 0usize;
    let mut count = |l: &corpus::TypedLine| {
        lines += 1;
        if !l.round_trips() {
            failures += 1;
        }
    };
    let mut test_readings = BTreeMap::new();
    for name in ud_gsd::SPLITS {
        eprintln!("fluentim-eval: reading UD GSD {name}");
        let split = ud_gsd::load_split(data, name)?;
        s.line(format!("ud-gsd {name} sentences: {}", split.sentences));
        s.line(format!("ud-gsd {name} excluded: {}", split.excluded()));
        for e in Exclusion::ALL {
            s.line(format!("ud-gsd {name} excluded by {}: {}", e.label(), split.excluded_by[e.index()]));
        }
        s.line(format!("ud-gsd {name} bunsetsu: {}", split.bunsetsu));
        split.lines.iter().for_each(&mut count);
        if name == "test" {
            test_readings = current_test_readings(&split);
        }
    }
    let ita = ita::load(data)?;
    for file in ita::FILES {
        let in_file: Vec<&ita::ItaLine> = ita.iter().filter(|l| l.file == file).collect();
        let typable = in_file.iter().filter(|l| l.line.is_ok()).count();
        s.line(format!("ita {file} lines: {}, untypable: {}", in_file.len(), in_file.len() - typable));
    }
    ita.iter().filter_map(|l| l.line.as_ref().ok()).for_each(&mut count);
    let items = ajimee::load(data)?;
    let mut typable = 0usize;
    for item in &items {
        let pieces = vec![(item.reading.clone(), item.reading.clone())];
        if let Ok(line) = corpus::build_line(&item.index, &pieces) {
            typable += 1;
            count(&line);
        }
    }
    s.line(format!("ajimee items: {}, typable readings: {typable}", items.len()));
    let rows = mozc::load(data)?;
    for file in mozc::FILES {
        s.line(format!("mozc {file} rows: {}", rows.iter().filter(|r| r.file == file).count()));
    }
    s.line(format!("keystroke lines: {lines}, round-trip failures: {failures}"));
    let sample = sample::load(sample)?;
    let (a, n) = sample::agreement(&sample, &test_readings);
    s.line(format!("reading sample: {a}/{n} agree ({}%)", report::pct(a as u64, n as u64)));
    Ok(s)
}

/// The corpora a run judges, already reduced to its subset, in corpus
/// order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Corpora {
    /// What the typing lines are (`typing::corpus_label`).
    pub typing_corpus: &'static str,
    pub lines: Vec<corpus::TypedLine>,
    pub ajimee: Vec<ajimee::AjimeeItem>,
    pub mozc: Vec<mozc::MozcRow>,
}

impl Corpora {
    /// Loads the corpora of `subset` (seeded by `seed`) from `data`.
    pub fn load(data: &Path, subset: Subset, seed: u64) -> anyhow::Result<Corpora> {
        let lines = corpus::typing_lines(data, subset, seed)?;
        let items = ajimee::load(data)?;
        let rows = mozc::load(data)?;
        let ajimee = subset::pick(subset, seed, Corpus::Ajimee, items.len()).into_iter().map(|i| items[i].clone()).collect();
        let mozc = subset::pick(subset, seed, Corpus::Mozc, rows.len()).into_iter().map(|i| rows[i].clone()).collect();
        Ok(Corpora { typing_corpus: typing::corpus_label(subset), lines, ajimee, mozc })
    }
}

/// The quality sections (`typing`, `conversion`, `distributions`), judged
/// synchronously on this thread by `judge` with the IME's `cfg`.
pub fn quality_sections(judge: &mut dyn Judge, cfg: InputConfig, corpora: &Corpora) -> anyhow::Result<Vec<Section>> {
    let mut rec = stats::Recording::new(judge);
    let totals = typing::replay_lines(&mut rec, cfg, &corpora.lines)?;
    let typing = typing::section(corpora.typing_corpus, &totals);
    let dist = stats::section(&rec.margins, &rec.gaps);
    let right = cfg.rule.right_context;
    let a = conversion::judge_ajimee(judge, right, &corpora.ajimee)?;
    let m = conversion::judge_mozc(judge, right, &corpora.mozc)?;
    Ok(vec![typing, conversion::section(&a, &m), dist])
}

/// Runs the evaluation and returns the report text. First restricts the
/// process to `--threads` CPUs (before any engine loads); then the header,
/// data and quality sections, and last the latency section: the peak
/// resident memory after the quality passes and the latency passes, each on
/// a freshly loaded engine.
pub fn run(o: &Options) -> anyhow::Result<String> {
    let cpus = latency::pin(o.threads)?;
    let data = data_dir(o)?;
    let assets = assets_dir(o)?;
    let mut sections = vec![header_section(o), data_section(&data, &sample_path())?];
    let corpora = Corpora::load(&data, o.subset, o.seed)?;
    let cfg = sweet_fcitx5::Settings::default().input;
    {
        eprintln!("fluentim-eval: loading the engine ({})", o.model.dir());
        let mut engine = replay::load_engine(&assets, o.model)?;
        sections.extend(quality_sections(&mut engine, cfg, &corpora)?);
    }
    let peak_mib = memory::peak_resident_mib()?;
    if o.latency_passes > 0 {
        let mut passes = Vec::with_capacity(o.latency_passes);
        for i in 0..o.latency_passes {
            eprintln!("fluentim-eval: latency pass {}/{}: loading a fresh engine", i + 1, o.latency_passes);
            let mut engine = replay::load_engine(&assets, o.model)?;
            passes.push(latency::pass(&mut engine, cfg, &corpora.lines)?);
        }
        sections.push(latency::section(&cpus, &passes, peak_mib));
    }
    Ok(report::render(&sections))
}
