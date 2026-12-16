//! fluentim-eval: offline evaluation of fluentim's implicit-commit judgment
//! on pinned public corpora (UD Japanese GSD, AJIMEE-Bench, Mozc
//! quality_regression_test, ITA corpus).

pub mod against;
pub mod cli;
pub mod compare;
pub mod composer_check;
pub mod conversion;
pub mod corpus;
pub mod cutoff;
pub mod golden;
pub mod keys;
pub mod latency;
pub mod machine;
pub mod memory;
pub mod mitsume;
pub mod mitsume_judge;
pub mod reading;
pub mod replay;
pub mod report;
pub mod sample;
pub mod stats;
pub mod subset;
pub mod typing;
pub mod versus;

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

/// The header of a run with `o`. `feature path:` is the kernel the own
/// runtime selects for `o.kernel` on this CPU.
pub fn header_section(o: &Options) -> Section {
    header_section_with(o, machine::own_feature_path(o.kernel))
}

/// [`header_section`] with the `feature path:` value `feature_path`.
pub fn header_section_with(o: &Options, feature_path: &str) -> Section {
    let mut s = Section::new("header");
    s.line("tool: fluentim-eval");
    s.line(format!("commit: {}", machine::commit()));
    s.line(format!("machine: {}", machine::cpu_model()));
    s.line(format!("isa: {}", machine::isa()));
    s.line(format!("feature path: {feature_path}"));
    s.line(format!("emulation: {}", machine::emulation()));
    s.line("runtime: own");
    s.line(format!("model: {}", o.model.header()));
    s.line(format!("seed: {}", o.seed));
    s.line(format!("subset: {}", o.subset.label()));
    s.line(format!("args: {}", o.canonical_args()));
    s
}

/// The header of a `--engine mitsume` run with `o` on `engine`: the zenz
/// header's lines with `feature path:` the ggml CPU features
/// ([`mitsume::cpu_features`] joined by `+`), `runtime: mitsume`, `model:
/// mitsume-v1-nano`, then the pinned engine commit, model revision and
/// backend.
pub fn mitsume_header_section(o: &Options, engine: &mitsume::Mitsume) -> Section {
    let mut s = Section::new("header");
    s.line("tool: fluentim-eval");
    s.line(format!("commit: {}", machine::commit()));
    s.line(format!("machine: {}", machine::cpu_model()));
    s.line(format!("isa: {}", machine::isa()));
    s.line(format!("feature path: {}", mitsume::cpu_features().join("+")));
    s.line(format!("emulation: {}", machine::emulation()));
    s.line("runtime: mitsume");
    s.line("model: mitsume-v1-nano");
    s.line(format!("mitsume engine: {}", mitsume::engine_commit()));
    s.line(format!("mitsume model revision: {}", mitsume::model_revision()));
    s.line(format!("mitsume backend: {}", engine.backend()));
    s.line(format!("seed: {}", o.seed));
    s.line(format!("subset: {}", o.subset.label()));
    s.line(format!("args: {}", o.canonical_args()));
    s
}

/// The Mitsume bundle directory: `--mitsume-assets`, else the bundle baked
/// in at build time.
pub fn mitsume_dir(o: &Options) -> anyhow::Result<PathBuf> {
    o.mitsume_assets
        .clone()
        .or_else(mitsume::default_bundle_dir)
        .context("no Mitsume bundle: pass --mitsume-assets")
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
        Corpora::load_split(data, subset, seed, cli::TypingSplit::Test)
    }

    /// [`Corpora::load`] with the typing replay on the UD GSD `split`
    /// (AJIMEE and Mozc unchanged).
    pub fn load_split(data: &Path, subset: Subset, seed: u64, split: cli::TypingSplit) -> anyhow::Result<Corpora> {
        let lines = corpus::typing_lines_of(data, subset, seed, split.label())?;
        let items = ajimee::load(data)?;
        let rows = mozc::load(data)?;
        let ajimee = subset::pick(subset, seed, Corpus::Ajimee, items.len()).into_iter().map(|i| items[i].clone()).collect();
        let mozc = subset::pick(subset, seed, Corpus::Mozc, rows.len()).into_iter().map(|i| rows[i].clone()).collect();
        Ok(Corpora { typing_corpus: typing::corpus_label_of(subset, split), lines, ajimee, mozc })
    }
}

/// The quality sections (`typing`, `conversion`, `distributions`), judged
/// synchronously on this thread by `judge` with the IME's `cfg`.
pub fn quality_sections(judge: &mut dyn Judge, cfg: InputConfig, corpora: &Corpora) -> anyhow::Result<Vec<Section>> {
    quality_sections_with(judge, cfg, corpora, false)
}

/// [`quality_sections`]; with `length_bound`, `== typing ==` ends with the
/// own runtime's `length-bound holds:` line.
pub fn quality_sections_with(
    judge: &mut dyn Judge,
    cfg: InputConfig,
    corpora: &Corpora,
    length_bound: bool,
) -> anyhow::Result<Vec<Section>> {
    quality_sections_caveat(judge, cfg, corpora, length_bound, conversion::AJIMEE_CAVEAT)
}

/// [`quality_sections_with`] with the AJIMEE caveat line `caveat`.
pub fn quality_sections_caveat(
    judge: &mut dyn Judge,
    cfg: InputConfig,
    corpora: &Corpora,
    length_bound: bool,
    caveat: &str,
) -> anyhow::Result<Vec<Section>> {
    let mut rec = stats::Recording::new(judge);
    let totals = typing::replay_lines(&mut rec, cfg, &corpora.lines)?;
    let typing = if length_bound {
        typing::section_with_length_bound(corpora.typing_corpus, &totals, rec.length_bound)
    } else {
        typing::section(corpora.typing_corpus, &totals)
    };
    let dist = stats::section(&rec.margins, &rec.gaps);
    let right = cfg.rule.right_context;
    let a = conversion::judge_ajimee(judge, right, &corpora.ajimee)?;
    let m = conversion::judge_mozc(judge, right, &corpora.mozc)?;
    Ok(vec![typing, conversion::section_with_caveat(&a, &m, caveat), dist])
}

/// Runs the evaluation and returns the report text. The typing replay and
/// the latency passes judge at `o`'s thresholds ([`Options::input_config`])
/// on `o`'s UD GSD split. First restricts the
/// process to `--threads` CPUs (before any engine loads); then the header,
/// data and quality sections (with the score log on), with `--curves` the
/// curves section ([`cutoff`], score log off), then the golden
/// section, and last the latency section: the peak resident memory
/// after the quality passes and the latency passes, each on a freshly loaded
/// engine.
pub fn run(o: &Options) -> anyhow::Result<String> {
    if o.engine == cli::EngineChoice::Mitsume {
        return run_mitsume(o);
    }
    let cpus = latency::pin(o.threads)?;
    let data = data_dir(o)?;
    let assets = assets_dir(o)?;
    let data_section = data_section(&data, &sample_path())?;
    let corpora = Corpora::load_split(&data, o.subset, o.seed, o.typing_split)?;
    let cfg = o.input_config();
    eprintln!("fluentim-eval: loading the engine ({})", o.model.dir());
    let mut engine = replay::load_engine(&assets, o.model, o.runtime_options())?;
    let header = header_section_with(o, engine.kernel().label());
    let body = zenz_body(o, &mut engine, &assets, &corpora)?;
    drop(engine);
    let peak_mib = memory::peak_resident_mib()?;
    let mut sections = vec![header, data_section];
    sections.extend(body);
    if o.latency_passes > 0 {
        let mut passes = Vec::with_capacity(o.latency_passes);
        for i in 0..o.latency_passes {
            eprintln!("fluentim-eval: latency pass {}/{}: loading a fresh engine", i + 1, o.latency_passes);
            let mut engine = replay::load_engine(&assets, o.model, o.runtime_options())?;
            passes.push(latency::pass(&mut engine, cfg, &corpora.lines)?);
        }
        sections.push(latency::section_with_threads(o.threads, &cpus, &passes, peak_mib));
    }
    Ok(report::render(&sections))
}

/// The sections of a zenz run between `== data ==` and `== latency ==`,
/// judged by `engine` (loaded from `assets`) on `corpora` with `o`'s
/// `InputConfig`: the quality sections with the score log on; with
/// `--curves`, the score log off and the `== curves ==` section ([`cutoff`],
/// `margin` over [`cutoff::MARGIN_GRID`], shared inference); then `==
/// golden ==` from the quality passes' score log.
pub fn zenz_body(
    o: &Options,
    engine: &mut fluentim_rule::Engine,
    assets: &Path,
    corpora: &Corpora,
) -> anyhow::Result<Vec<Section>> {
    let cfg = o.input_config();
    engine.set_score_log(true);
    let mut sections = quality_sections_with(engine, cfg, corpora, true)?;
    let calls = engine.take_score_log();
    engine.set_score_log(false);
    if o.curves {
        let (points, reuse) = cutoff::zenz_curves(engine, cfg, &corpora.lines, &cutoff::MARGIN_GRID, true)?;
        cutoff::report_reuse(reuse);
        sections.push(cutoff::section(&points));
    }
    eprintln!("fluentim-eval: re-scoring {} calls from a cold cache", calls.len());
    let mut rt = fluentim_runtime::Runtime::load(&assets.join(o.model.dir()), o.runtime_options())
        .context("cannot load the own runtime for the cold-prefill hash")?;
    let cold = golden::rescore_cold(&mut rt, &calls);
    sections.push(golden::section(&calls, &cold));
    Ok(sections)
}

/// The `== mitsume ==` section: the quality passes' convert calls, their
/// Mitsume thread count (`--quality-threads`) and `result hash`
/// ([`mitsume_judge`]).
pub fn mitsume_section(calls: u64, quality_threads: usize, hash: u64) -> Section {
    let mut s = Section::new("mitsume");
    s.line(format!("convert calls: {calls}"));
    s.line("english.dat: not used");
    s.line(format!("quality threads: {quality_threads}"));
    s.line(format!("result hash: {hash:016x}"));
    s
}

/// [`run`] with `--engine mitsume`: only Mitsume is loaded (no zenz engine,
/// no cold-prefill pass, no `== golden ==`). First restricts the process to
/// `--threads` CPUs; then the header, data and quality sections judged by a
/// [`mitsume_judge::MitsumeJudge`] at `--quality-threads` threads (1 by
/// default), with `--curves` the curves
/// section, the `== mitsume ==`
/// section, and last the latency section: the peak resident memory after
/// the quality passes and the latency passes, each on a freshly opened
/// Mitsume at `--threads` threads.
pub fn run_mitsume(o: &Options) -> anyhow::Result<String> {
    let cpus = latency::pin(o.threads)?;
    let dir = mitsume_dir(o)?;
    let data = data_dir(o)?;
    eprintln!("fluentim-eval: opening Mitsume ({}) at {} thread(s)", dir.display(), o.quality_threads);
    let engine = mitsume::Mitsume::open(&dir, o.quality_threads)?;
    let header = mitsume_header_section(o, &engine);
    let data_section = data_section(&data, &sample_path())?;
    let corpora = Corpora::load_split(&data, o.subset, o.seed, o.typing_split)?;
    let cfg = o.input_config();
    let body = mitsume_body(o, engine, &corpora)?;
    let peak_mib = memory::peak_resident_mib()?;
    let mut sections = vec![header, data_section];
    sections.extend(body);
    if o.latency_passes > 0 {
        let mut passes = Vec::with_capacity(o.latency_passes);
        for i in 0..o.latency_passes {
            eprintln!("fluentim-eval: latency pass {}/{}: opening a fresh Mitsume at {} threads", i + 1, o.latency_passes, o.threads);
            let mut judge = mitsume_judge::MitsumeJudge::new(mitsume::Mitsume::open(&dir, o.threads)?);
            passes.push(latency::pass(&mut judge, cfg, &corpora.lines)?);
        }
        sections.push(latency::section_with_threads(o.threads, &cpus, &passes, peak_mib));
    }
    Ok(report::render(&sections))
}

/// The sections of a Mitsume run between `== data ==` and `== latency ==`,
/// judged by `engine` (the quality instance, `--quality-threads` threads) on
/// `corpora` with `o`'s `InputConfig`: the quality sections; with `--curves`,
/// the `==
/// curves ==` section ([`cutoff`], `gap` over [`cutoff::GAP_GRID`] then
/// `marginal` over [`cutoff::MARGINAL_GRID`], one shared set of
/// conversions); then `== mitsume ==` with the quality passes' convert calls
/// and result hash only. The engine is dropped before returning.
pub fn mitsume_body(o: &Options, engine: mitsume::Mitsume, corpora: &Corpora) -> anyhow::Result<Vec<Section>> {
    let cfg = o.input_config();
    let mut judge = mitsume_judge::MitsumeJudge::new(engine);
    let mut sections = quality_sections_caveat(&mut judge, cfg, corpora, false, conversion::AJIMEE_CAVEAT_MITSUME)?;
    let calls = judge.take_calls();
    let hash = judge.hasher();
    if o.curves {
        let (points, reuse) = cutoff::mitsume_curves(
            judge.engine_mut(),
            cfg,
            &corpora.lines,
            &cutoff::GAP_GRID,
            &cutoff::MARGINAL_GRID,
            true,
        )?;
        cutoff::report_reuse(reuse);
        sections.push(cutoff::section(&points));
    }
    sections.push(mitsume_section(calls, o.quality_threads, hash));
    Ok(sections)
}
