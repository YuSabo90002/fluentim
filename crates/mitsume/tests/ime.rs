//! `ImeJudge`: the IME's Mitsume judge (INTENT E5 as corrected by C9, E6, E7,
//! N2). Needs `FLUENTIM_TEST_MITSUME` (the bundle without `english.dat`,
//! `.#mitsume-v1-nano`) and `FLUENTIM_TEST_MITSUME_IME` (the installed
//! bundle with `english.dat`, `$out/share/fluentim/mitsume-v1-nano`).
//!
//! Fixed spans and English spellings split the reading; each other stretch is
//! converted with the public `convert` after the request context plus the
//! surfaces before it, which the tests check through the running hash (the
//! exact context and reading of every conversion, in order). The readings and
//! spellings of the English cases come from the IME's own input machine
//! (`fluentim_input::InputMachine::judge_ticket`).
//!
//! Homophone gap (owner ruling 2026-12-16): the last segment of the reading,
//! when a stretch conversion gave it, carries `logic::homophone_gap` over the
//! candidates of `Mitsume::convert("", <its reading>, K)`, one more counted
//! and hashed conversion after the stretch conversions; every other segment
//! keeps `f64::INFINITY`.

use fluentim_input::{InputMachine, Key};
use fluentim_mitsume::ime::CARRY_UNKNOWN_WORD;
use fluentim_mitsume::judge::{self as mitsume_judge, Fnv1a, K};
use fluentim_mitsume::{ImeJudge, Mitsume, ime_threads};
use fluentim_rule::{FixedSpan, Judge, Request, Response, RuleConfig, SegmentView, SpanCandidate, logic};

/// Serialises the tests that run Mitsume: two Mitsume runtimes converting at
/// the same time in one process do not give repeatable bits (the IME never
/// runs two at once, INTENT E6).
static MODEL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn model_lock() -> std::sync::MutexGuard<'static, ()> {
    MODEL.lock().unwrap_or_else(|e| e.into_inner())
}

fn env_dir(name: &str, how: &str) -> std::path::PathBuf {
    match std::env::var_os(name) {
        Some(p) => std::path::PathBuf::from(p),
        None => panic!("{name} is not set: set it to {how}"),
    }
}

/// The bundle without `english.dat`.
fn nano() -> std::path::PathBuf {
    env_dir("FLUENTIM_TEST_MITSUME", "$(nix build .#mitsume-v1-nano --no-link --print-out-paths)")
}

/// The installed bundle with `english.dat`: `FLUENTIM_TEST_MITSUME_IME`, or
/// else `$FLUENTIM_TEST_ASSETS/mitsume-v1-nano` (the same installed bundle).
fn installed() -> std::path::PathBuf {
    if let Some(p) = std::env::var_os("FLUENTIM_TEST_MITSUME_IME") {
        return std::path::PathBuf::from(p);
    }
    match std::env::var_os("FLUENTIM_TEST_ASSETS") {
        Some(a) => std::path::PathBuf::from(a).join("mitsume-v1-nano"),
        None => panic!(
            "neither FLUENTIM_TEST_MITSUME_IME nor FLUENTIM_TEST_ASSETS is set: set FLUENTIM_TEST_MITSUME_IME to \
             $(nix build .#fluentim --no-link --print-out-paths)/share/fluentim/mitsume-v1-nano"
        ),
    }
}

fn open(dir: &std::path::Path) -> ImeJudge {
    ImeJudge::open(dir, ime_threads()).expect("the Mitsume bundle opens")
}

fn request<'a>(context: &'a str, reading: &'a str, fixed: &'a [FixedSpan]) -> Request<'a> {
    Request { left_context: context, reading, fixed, right_context: 3, detect: false, cut: Some(reading.len()) }
}

fn sp(start: usize, end: usize, surface: &str) -> SpanCandidate {
    SpanCandidate { start, end, surface: surface.to_string() }
}

/// The reading and spellings the IME's input machine sends after `keys`
/// (typed from an empty preedit, nothing judged yet).
fn typed(keys: &str) -> (String, Vec<SpanCandidate>) {
    let mut m = InputMachine::new(RuleConfig::default());
    for c in keys.chars() {
        assert!(m.handle(Key::Char(c)), "{keys:?}: {c:?} not eaten");
    }
    let t = m.judge_ticket().expect("a ticket after typing");
    (t.reading, t.spellings)
}

/// `r` with every float replaced by its bits, so that equality is bitwise.
fn bits(r: &Response) -> String {
    let mut out = format!(
        "bound {} fallback {} surviving {} memo {} elapsed {:?}\n",
        r.length_bound, r.fallback_used, r.surviving_candidates, r.memo, r.elapsed
    );
    for s in &r.segments {
        out.push_str(&format!(
            "s {}..{} {} {} m {:016x} agree {} hg {:016x} unknown {} ud {:?}",
            s.start,
            s.end,
            s.reading,
            s.surface,
            s.margin.to_bits(),
            s.agree,
            s.homophone_gap.to_bits(),
            s.unknown,
            s.unconstrained_differs
        ));
        for c in &s.candidates {
            out.push_str(&format!(" [{}..{} {}]", c.start, c.end, c.surface));
        }
        out.push('\n');
    }
    for d in &r.draft {
        out.push_str(&format!("d {}..{} {}\n", d.start, d.end, d.surface));
    }
    out
}

/// The response covers `reading` with contiguous non-empty segments on
/// character boundaries whose `reading` is their slice, and every segment has
/// the fixed `agree` and `unconstrained_differs`; every segment but the last
/// has an infinite `homophone_gap`, the last one a non-NaN gap.
fn check_shape(reading: &str, r: &Response) {
    let mut at = 0;
    let n = r.segments.len();
    for (i, s) in r.segments.iter().enumerate() {
        assert_eq!(s.start, at, "{reading:?}: not contiguous: {:?}", r.segments);
        assert!(s.end > s.start, "{reading:?}: empty segment {s:?}");
        assert!(reading.is_char_boundary(s.start) && reading.is_char_boundary(s.end), "{reading:?}: {s:?}");
        assert_eq!(s.reading, reading[s.start..s.end], "{reading:?}: {s:?}");
        assert!(s.agree, "{reading:?}: agree must be true: {s:?}");
        if i + 1 < n || r.length_bound {
            assert_eq!(s.homophone_gap, f64::INFINITY, "{reading:?}: {s:?}");
        } else {
            assert!(!s.homophone_gap.is_nan() && s.homophone_gap >= 0.0, "{reading:?}: {s:?}");
        }
        assert_eq!(s.unconstrained_differs, None, "{reading:?}: {s:?}");
        for c in &s.candidates {
            assert_eq!((c.start, c.end), (s.start, s.end), "{reading:?}: candidate span: {s:?}");
        }
        at = s.end;
    }
    assert_eq!(at, reading.len(), "{reading:?}: segments do not cover the reading: {:?}", r.segments);
    let draft: Vec<SpanCandidate> = r.segments.iter().map(|s| sp(s.start, s.end, &s.surface)).collect();
    assert_eq!(r.draft, draft);
}

/// The segment views a stretch conversion gives, moved to `offset`, with
/// `unknown` per `CARRY_UNKNOWN_WORD`.
fn expected_views(stretch: &str, offset: usize, c: &fluentim_mitsume::Converted) -> Vec<SegmentView> {
    let mut views = mitsume_judge::segment_views(stretch, c).unwrap();
    for (v, seg) in views.iter_mut().zip(&c.segments) {
        v.start += offset;
        v.end += offset;
        for cand in &mut v.candidates {
            cand.start += offset;
            cand.end += offset;
        }
        v.unknown = CARRY_UNKNOWN_WORD && seg.unknown == Some(true);
    }
    views
}

/// Converts `calls` (context, reading) in order on a fresh engine of `dir`
/// and returns the conversions and the hash `ImeJudge` must report.
fn replay(dir: &std::path::Path, calls: &[(String, String)]) -> (Vec<fluentim_mitsume::Converted>, u64) {
    let mut m = Mitsume::open(dir, ime_threads()).unwrap();
    let mut h = Fnv1a::default();
    let mut out = Vec::new();
    for (ctx, reading) in calls {
        let c = m.convert(ctx, reading, K).unwrap();
        mitsume_judge::hash_call(&mut h, ctx, reading, &c);
        out.push(c);
    }
    (out, h.0)
}

/// The context-free homophone gap of a conversion: `logic::homophone_gap`
/// over its candidates (scores `f32` as `f64`).
fn gap_of(c: &fluentim_mitsume::Converted) -> f64 {
    let surfaces: Vec<String> = c.candidates.iter().map(|(t, _)| t.clone()).collect();
    let scores: Vec<f64> = c.candidates.iter().map(|&(_, v)| f64::from(v)).collect();
    logic::homophone_gap(&surfaces, &scores)
}

/// The reading of the last view (the one the homophone conversion is for).
fn last_reading(views: &[SegmentView]) -> String {
    views.last().expect("a segment").reading.clone()
}

/// `views` with the last one's `homophone_gap` set from the conversion of its
/// reading alone.
fn with_gap(mut views: Vec<SegmentView>, alone: &fluentim_mitsume::Converted) -> Vec<SegmentView> {
    views.last_mut().expect("a segment").homophone_gap = gap_of(alone);
    views
}

fn concat(views: &[SegmentView]) -> String {
    views.iter().map(|v| v.surface.as_str()).collect()
}

/// Opens with the pruner's limit (256 tokens minus `<bos>`, `<sep>`, `<eos>`)
/// and reports the bundle's `english.dat` (present only in the installed one).
#[test]
fn open_reads_the_limit_and_english() {
    let _g = model_lock();
    let j = open(&nano());
    assert_eq!(j.max_stretch_chars(), 253);
    assert!(!j.has_english());
    assert!(!j.backend().is_empty());
    drop(j);
    let j = open(&installed());
    assert_eq!(j.max_stretch_chars(), 253);
    assert!(j.has_english(), "the installed bundle carries english.dat");
}

/// A request without spellings or fixed spans is exactly one `convert` of
/// the reading after the request context, plus the homophone conversion of
/// its last segment's reading alone (counted and hashed after it).
#[test]
fn plain_request_is_one_convert() {
    let _g = model_lock();
    let cases = [("", "きょうはいいてんきですね"), ("今日は", "いいてんきですね"), ("", "がっこうにいって、ともだちとあった。")];
    let mut calls: Vec<(String, String)> = Vec::new();
    for (ctx, reading) in cases {
        let c = replay_one(ctx, reading);
        calls.push((ctx.to_string(), reading.to_string()));
        calls.push((String::new(), last_reading(&expected_views(reading, 0, &c))));
    }
    let (convs, hash) = replay(&nano(), &calls);
    let mut j = open(&nano());
    for ((ctx, reading), c) in cases.iter().zip(convs.chunks(2)) {
        let r = j.judge(&request(ctx, reading, &[])).unwrap();
        check_shape(reading, &r);
        assert_eq!(r.segments, with_gap(expected_views(reading, 0, &c[0]), &c[1]), "{reading:?}");
        assert!(r.segments.last().unwrap().homophone_gap.is_finite() || c[1].candidates.len() < 2, "{reading:?}");
        assert!(!r.length_bound);
        assert_eq!(j.take_calls(), 2, "{reading:?}: the stretch and the homophone conversion");
        // `cut: None` is the same request.
        let none = j.judge(&Request { cut: None, ..request(ctx, reading, &[]) }).unwrap();
        assert_eq!(bits(&none), bits(&r));
        j.take_calls();
    }
    // The hash over the conversions of each case: replay again in the order
    // the judge made them (each case judged twice).
    let twice: Vec<(String, String)> = calls.chunks(2).flat_map(|c| [c[0].clone(), c[1].clone(), c[0].clone(), c[1].clone()]).collect();
    drop(j);
    let (_, hash2) = replay(&nano(), &twice);
    let mut j = open(&nano());
    for (ctx, reading) in cases {
        j.judge(&request(ctx, reading, &[])).unwrap();
        j.judge(&Request { cut: None, ..request(ctx, reading, &[]) }).unwrap();
    }
    assert_eq!(j.hasher(), hash2);
    assert_ne!(hash, hash2);
    // draft: the segments of a plain conversion without context.
    let d = j.draft("きょうはいいてんきですね").unwrap();
    assert_eq!(d, expected_views("きょうはいいてんきですね", 0, &replay_one("", "きょうはいいてんきですね")).iter().map(|v| sp(v.start, v.end, &v.surface)).collect::<Vec<_>>());
}

fn replay_one(ctx: &str, reading: &str) -> fluentim_mitsume::Converted {
    let mut m = Mitsume::open(&nano(), ime_threads()).unwrap();
    m.convert(ctx, reading, K).unwrap()
}

/// A decided fixed span keeps its surface (margin infinite, its one
/// candidate) and the stretch after it is converted after the request
/// context plus that surface; byte offsets on multibyte kana are right.
#[test]
fn decided_fixed_span_is_kept() {
    let _g = model_lock();
    let reading = "きょうはいいてんきですね";
    let at = "きょうは".len();
    let fixed = [FixedSpan { end: at, surface: Some("今日は".to_string()) }];
    let mut j = open(&nano());
    let r = j.judge(&request("昨日は雨。", reading, &fixed)).unwrap();
    check_shape(reading, &r);
    assert_eq!(r.segments[0].start, 0);
    assert_eq!(r.segments[0].end, at);
    assert_eq!(r.segments[0].surface, "今日は");
    assert_eq!(r.segments[0].margin, f64::INFINITY);
    assert_eq!(r.segments[0].candidates, vec![sp(0, at, "今日は")]);
    assert_eq!(r.segments[0].homophone_gap, f64::INFINITY);
    assert_eq!(j.take_calls(), 2);
    let hash = j.hasher();
    drop(j);
    let tail = expected_views("いいてんきですね", at, &replay_one("昨日は雨。今日は", "いいてんきですね"));
    let calls = vec![("昨日は雨。今日は".to_string(), "いいてんきですね".to_string()), (String::new(), last_reading(&tail))];
    let (convs, want) = replay(&nano(), &calls);
    assert_eq!(hash, want, "the stretch after the decided span is converted after context + its surface");
    assert_eq!(r.segments[1..], with_gap(expected_views("いいてんきですね", at, &convs[0]), &convs[1])[..]);
}

/// A boundary-only fixed span (`surface: None`) is a hard boundary: both
/// sides are converted separately, the later one after the request context
/// plus the earlier one's surfaces.
#[test]
fn boundary_only_fixed_span_splits() {
    let _g = model_lock();
    let reading = "きょうはいいてんきですね";
    let at = "きょうはいい".len();
    let fixed = [FixedSpan { end: at, surface: None }];
    let mut j = open(&nano());
    let r = j.judge(&request("", reading, &fixed)).unwrap();
    check_shape(reading, &r);
    assert!(r.segments.iter().any(|s| s.end == at), "no boundary at {at}: {:?}", r.segments);
    assert_eq!(j.take_calls(), 3);
    let hash = j.hasher();
    drop(j);
    let first = replay_one("", "きょうはいい");
    let head = expected_views("きょうはいい", 0, &first);
    let tail = expected_views("てんきですね", at, &replay_one(&concat(&head), "てんきですね"));
    let calls = vec![
        ("".to_string(), "きょうはいい".to_string()),
        (concat(&head), "てんきですね".to_string()),
        (String::new(), last_reading(&tail)),
    ];
    let (convs, want) = replay(&nano(), &calls);
    assert_eq!(hash, want, "the later stretch's context is the earlier surfaces");
    let mut views = expected_views("きょうはいい", 0, &convs[0]);
    views.extend(expected_views("てんきですね", at, &convs[1]));
    assert_eq!(r.segments, with_gap(views, &convs[2]));
}

/// `kyouhatest,` as the IME composes it (`きょうはてst、`, the comma resolving
/// the last romaji): the kana stretch `きょうは` is converted, the spelling
/// `test` is its own segment, first among its candidates, with the
/// alternatives of its kana `てst` after it, and `、` is converted after the
/// context plus every surface before it (`test` as typed).
#[test]
fn spelling_is_its_own_segment() {
    let _g = model_lock();
    let (reading, spellings) = typed("kyouhatest,");
    assert_eq!(spellings.len(), 1, "{spellings:?}");
    let s = &spellings[0];
    assert_eq!(s.surface, "test");
    assert_eq!(&reading[..s.start], "きょうは");
    let tail = &reading[s.end..];
    let mut j = open(&nano());
    let r = j.judge_spelled(&request("", &reading, &[]), &spellings).unwrap();
    check_shape(&reading, &r);
    let k = r.segments.iter().position(|x| x.start == s.start).expect("a segment at the spelling");
    let seg = &r.segments[k];
    assert_eq!((seg.start, seg.end, seg.surface.as_str()), (s.start, s.end, "test"));
    assert_eq!(seg.candidates[0].surface, "test");
    assert!(seg.candidates.len() >= 2, "kana alternatives after the spelling: {:?}", seg.candidates);
    assert!(seg.candidates[1..].iter().all(|c| c.surface != "test"));
    assert_eq!(seg.homophone_gap, f64::INFINITY, "a spelling is fluentim's choice, not a homophone choice");
    assert_eq!(j.take_calls(), 4);
    let hash = j.hasher();
    drop(j);
    let head = expected_views("きょうは", 0, &replay_one("", "きょうは"));
    assert_eq!(r.segments[..k], head[..]);
    let tail_views = expected_views(tail, s.end, &replay_one(&format!("{}test", concat(&head)), tail));
    let calls = vec![
        ("".to_string(), "きょうは".to_string()),
        (concat(&head), reading[s.start..s.end].to_string()),
        (format!("{}test", concat(&head)), tail.to_string()),
        (String::new(), last_reading(&tail_views)),
    ];
    let (convs, want) = replay(&nano(), &calls);
    assert_eq!(hash, want, "every stretch after the context plus the surfaces before it");
    let alts: Vec<&str> = convs[1].candidates.iter().map(|(t, _)| t.as_str()).filter(|t| *t != "test").collect();
    let listed: Vec<&str> = seg.candidates[1..].iter().map(|c| c.surface.as_str()).collect();
    assert_eq!(listed, alts);
    let gap = match convs[1].candidates.as_slice() {
        [a, b, ..] => (a.1 - b.1) as f64,
        _ => f64::INFINITY,
    };
    assert_eq!(seg.margin.to_bits(), gap.to_bits());
    assert_eq!(r.segments[k + 1..], with_gap(expected_views(tail, s.end, &convs[2]), &convs[3])[..]);
}

/// The case is kept (`KeyBoard`), and a word readable both ways (`Made`)
/// lists its spelling first with kana among its candidates (Ctrl+J).
#[test]
fn spelling_keeps_case_and_lists_kana() {
    let _g = model_lock();
    let mut j = open(&nano());
    let (reading, spellings) = typed("KeyBoard,");
    assert_eq!(spellings, vec![sp(0, reading.len() - "、".len(), "KeyBoard")]);
    let r = j.judge_spelled(&request("私は", &reading, &[]), &spellings).unwrap();
    check_shape(&reading, &r);
    assert_eq!(r.segments[0].end, spellings[0].end);
    assert_eq!(r.segments[0].surface, "KeyBoard");
    assert_eq!(r.segments[0].candidates[0].surface, "KeyBoard");

    let (reading, spellings) = typed("Made");
    assert_eq!(reading, "まで");
    assert_eq!(spellings, vec![sp(0, reading.len(), "Made")]);
    let r = j.judge_spelled(&request("", &reading, &[]), &spellings).unwrap();
    check_shape(&reading, &r);
    assert_eq!(r.segments[0].surface, "Made");
    assert_eq!(r.segments[0].candidates[0].surface, "Made");
    assert_eq!(r.segments[0].homophone_gap, f64::INFINITY, "a last spelling keeps an infinite gap");
    assert!(
        r.segments[0].candidates[1..].iter().any(|c| !c.surface.bytes().any(|b| b.is_ascii_alphabetic())),
        "kana among the candidates: {:?}",
        r.segments[0].candidates
    );
}

/// A trailing spelling (`end == reading.len()`, the English word still being
/// typed) has margin exactly `0.0` and an infinite `homophone_gap`, so the
/// threshold holds it until Space, punctuation or Enter (owner ruling
/// 2026-12-16 "末尾の英単語は保留 (推奨)"); a spelling that ends earlier keeps
/// the top-1/top-2 gap of its candidate list (its kana converted with the same
/// left context). With the D-Bus harness's left context the trailing `KeyBoa`
/// of reading `けyぼあ` is held too (scene (29)).
#[test]
fn trailing_spelling_is_held() {
    let _g = model_lock();
    // `test,` resolves the last romaji; the spelling `test` is its kana `てst`.
    let (r1, s1) = typed("test,");
    assert_eq!(s1, vec![sp(0, r1.len() - "、".len(), "test")]);
    let r1 = r1[..s1[0].end].to_string();
    let (r2, s2) = typed("KeyBoa");
    assert_eq!(r2, "けyぼあ");
    assert_eq!(s2, vec![sp(0, r2.len(), "KeyBoa")]);
    let reading = format!("{r1}{r2}");
    let spellings = vec![sp(0, r1.len(), "test"), sp(r1.len(), reading.len(), "KeyBoa")];
    let mut j = open(&nano());
    let r = j.judge_spelled(&request("", &reading, &[]), &spellings).unwrap();
    check_shape(&reading, &r);
    assert_eq!(r.segments.len(), 2, "{:?}", r.segments);
    let (early, last) = (&r.segments[0], &r.segments[1]);
    assert_eq!((early.surface.as_str(), last.surface.as_str()), ("test", "KeyBoa"));
    assert_eq!(last.end, reading.len());
    assert_eq!(last.margin.to_bits(), 0.0f64.to_bits(), "a trailing spelling is held");
    assert_eq!(last.homophone_gap, f64::INFINITY);
    assert_eq!(early.homophone_gap, f64::INFINITY);
    assert_eq!(j.take_calls(), 2, "the two spellings' kana, no homophone conversion");
    drop(j);
    let c = replay_one("", &r1);
    let gap = match c.candidates.as_slice() {
        [a, b, ..] => (a.1 - b.1) as f64,
        _ => f64::INFINITY,
    };
    assert_eq!(early.margin.to_bits(), gap.to_bits(), "an earlier spelling keeps its candidate gap");

    let mut j = open(&nano());
    let r = j.judge_spelled(&request("今日はtest ", &r2, &[]), &s2).unwrap();
    check_shape(&r2, &r);
    assert_eq!(r.segments.len(), 1, "{:?}", r.segments);
    assert_eq!(r.segments[0].surface, "KeyBoa");
    assert_eq!(r.segments[0].margin.to_bits(), 0.0f64.to_bits(), "held with left context");
    assert_eq!(r.segments[0].homophone_gap, f64::INFINITY);
}

/// A spelling crossing a fixed boundary or overlapping a decided span is not
/// used (the fixed layout wins).
#[test]
fn spelling_across_a_fixed_boundary_is_unused() {
    let _g = model_lock();
    let (reading, spellings) = typed("kyouhatest,");
    let s = spellings[0].clone();
    let inside = s.start + "て".len();
    let mut j = open(&nano());
    let fixed = [FixedSpan { end: inside, surface: None }];
    let r = j.judge_spelled(&request("", &reading, &fixed), &spellings).unwrap();
    check_shape(&reading, &r);
    assert!(r.segments.iter().all(|x| x.surface != "test"), "{:?}", r.segments);
    assert!(r.segments.iter().any(|x| x.end == inside));
    assert!(r.segments.iter().all(|x| x.candidates.iter().all(|c| c.surface != "test")));
    let plain = j.judge(&request("", &reading, &fixed)).unwrap();
    assert_eq!(bits(&r), bits(&plain));
    // Overlapping a decided span.
    let fixed = [FixedSpan { end: inside, surface: Some("今日はテ".to_string()) }];
    let r = j.judge_spelled(&request("", &reading, &fixed), &spellings).unwrap();
    check_shape(&reading, &r);
    assert_eq!(r.segments[0].surface, "今日はテ");
    assert!(r.segments.iter().all(|x| x.surface != "test"));
}

/// The length bound: a stretch of exactly the pruner's limit converts (with a
/// long context, which shrinks first); one char more returns the hiragana
/// segmentation with `length_bound` and converts nothing. Spellings and
/// decided spans keep their surfaces in the bound response.
#[test]
fn length_bound_at_the_boundary() {
    let _g = model_lock();
    let mut j = open(&nano());
    let max = j.max_stretch_chars();
    let unit = "きょうはいいてんきですね";
    let long: String = unit.chars().cycle().take(max + 1).collect();
    let at_max: String = long.chars().take(max).collect();
    let context: String = "今日は晴れ。".chars().cycle().take(200).collect();

    let r = j.judge(&request(&context, &at_max, &[])).unwrap();
    check_shape(&at_max, &r);
    assert!(!r.length_bound, "{max} chars are admitted");
    assert_eq!(j.take_calls(), 2, "the stretch and the homophone conversion of its last segment");

    let r = j.judge(&request(&context, &long, &[])).unwrap();
    assert!(r.length_bound, "{} chars are beyond the limit", max + 1);
    check_shape(&long, &r);
    assert_eq!(r.segments.len(), 1);
    assert_eq!(r.segments[0].surface, long);
    assert_eq!(r.segments[0].homophone_gap, f64::INFINITY);
    assert_eq!(j.take_calls(), 0, "nothing converted under the length bound");
    assert!(j.draft(&long).unwrap() == vec![sp(0, long.len(), &long)]);
    assert_eq!(j.take_calls(), 0);

    // Fixed spans and spellings keep their surfaces; one segment per piece
    // (the stretch between them is still beyond the limit).
    let mut with_test: String = unit.chars().cycle().take(max + 10).collect();
    let s0 = with_test.len();
    with_test.push_str("てすと");
    let fixed = [FixedSpan { end: "きょうは".len(), surface: Some("今日は".to_string()) }];
    let spell = [sp(s0, with_test.len(), "test")];
    let r = j.judge_spelled(&request("", &with_test, &fixed), &spell).unwrap();
    assert!(r.length_bound);
    check_shape(&with_test, &r);
    let surfaces: Vec<&str> = r.segments.iter().map(|s| s.surface.as_str()).collect();
    assert_eq!(surfaces, vec!["今日は", &with_test["きょうは".len()..s0], "test"]);
    assert!(r.segments.iter().all(|s| s.homophone_gap == f64::INFINITY));
    assert_eq!(j.take_calls(), 0);
}

/// The fixed list of requests: plain, with context, fixed spans (decided and
/// boundary-only), spellings typed through the input machine, and readings
/// with Latin letters.
fn fixed_list() -> Vec<(String, String, Vec<FixedSpan>, Vec<SpanCandidate>)> {
    let mut out = vec![
        ("".to_string(), "きょうはいいてんきですね".to_string(), Vec::new(), Vec::new()),
        ("今日は".to_string(), "いいてんきですね".to_string(), Vec::new(), Vec::new()),
        (
            "".to_string(),
            "きょうはいいてんきですね".to_string(),
            vec![FixedSpan { end: "きょうは".len(), surface: Some("今日は".to_string()) }],
            Vec::new(),
        ),
        (
            "".to_string(),
            "がっこうにいって、ともだちとあった。".to_string(),
            vec![FixedSpan { end: "がっこうに".len(), surface: None }],
            Vec::new(),
        ),
        ("".to_string(), "usbめもりをかう".to_string(), Vec::new(), Vec::new()),
        ("".to_string(), "html5のぺーじ".to_string(), Vec::new(), Vec::new()),
    ];
    for (ctx, keys) in [("", "kyouhatest,"), ("", "kyouhatest"), ("私は", "KeyBoard,"), ("", "Made"), ("昨日は", "GitHub,")] {
        let (reading, spellings) = typed(keys);
        out.push((ctx.to_string(), reading, Vec::new(), spellings));
    }
    out
}

fn judge_list(j: &mut ImeJudge, list: &[(String, String, Vec<FixedSpan>, Vec<SpanCandidate>)]) -> Vec<String> {
    list.iter()
        .map(|(ctx, reading, fixed, spellings)| {
            let r = j.judge_spelled(&request(ctx, reading, fixed), spellings).unwrap();
            check_shape(reading, &r);
            bits(&r)
        })
        .collect()
}

/// INTENT E7 as corrected by C9: `english.dat` is unused by the IME. The
/// installed bundle (with `english.dat`) and `.#mitsume-v1-nano` (without)
/// give identical responses, scores by bits, and the same running hash.
#[test]
fn english_dat_is_unused() {
    let _g = model_lock();
    let list = fixed_list();
    let mut with = open(&installed());
    assert!(with.has_english());
    let a = judge_list(&mut with, &list);
    let ha = with.hasher();
    drop(with);
    let mut without = open(&nano());
    assert!(!without.has_english());
    let b = judge_list(&mut without, &list);
    assert_eq!(a, b);
    assert_eq!(ha, without.hasher());
}

/// INTENT N2, E6: nothing typed is learned. The same requests on a fresh judge
/// and after many other conversions give identical responses (scores by
/// bits); a second fresh judge, opened after the first is dropped, too.
#[test]
fn repeat_identity() {
    let _g = model_lock();
    let list = fixed_list();
    let mut j = open(&nano());
    let first = judge_list(&mut j, &list);
    for (ctx, keys) in [("", "sinkansendetoukyouniikimasu"), ("", "kaigiwasanjikaradesu"), ("", "kyouhatest,wosimasu")] {
        let (reading, spellings) = typed(keys);
        for _ in 0..3 {
            j.judge_spelled(&request(ctx, &reading, &[]), &spellings).unwrap();
        }
    }
    for _ in 0..3 {
        assert_eq!(judge_list(&mut j, &list), first);
    }
    drop(j);
    let mut fresh = open(&nano());
    assert_eq!(judge_list(&mut fresh, &list), first);
}

/// The IME sends `cut: Some(reading.len())` or `None`; any other cut is an
/// error naming it. Malformed spellings are errors too; an empty reading is
/// an empty response.
#[test]
fn other_cuts_and_bad_spellings_are_errors() {
    let _g = model_lock();
    let mut j = open(&nano());
    let reading = "きょうはいいてんきですね";
    let e = j.judge(&Request { cut: Some(3), ..request("", reading, &[]) }).unwrap_err();
    assert!(e.to_string().contains("cut at 3"), "{e}");
    let bad = [sp(0, 1, "x")];
    assert!(j.judge_spelled(&request("", reading, &[]), &bad).is_err());
    assert_eq!(j.take_calls(), 0);
    let r = j.judge(&Request { cut: None, ..request("", "", &[]) }).unwrap();
    assert!(r.segments.is_empty() && !r.length_bound);
}

/// The homophone gap (owner ruling 2026-12-16): finite for the reading `け`
/// alone and after a left context, equal (by bits) to `logic::homophone_gap`
/// over `Mitsume::convert("", "け", K)` computed here; infinite on every
/// other segment, on a last decided span and on a last spelling (no extra
/// conversion then).
#[test]
fn homophone_gap_of_the_last_segment() {
    let _g = model_lock();
    let alone = replay_one("", "け");
    let want = gap_of(&alone);
    assert!(want.is_finite(), "け has two distinct surfaces: {:?}", alone.candidates);
    let mut j = open(&nano());
    for ctx in ["", "私は"] {
        let r = j.judge(&request(ctx, "け", &[])).unwrap();
        check_shape("け", &r);
        assert_eq!(r.segments.len(), 1, "{ctx:?}: {:?}", r.segments);
        assert_eq!(r.segments[0].homophone_gap.to_bits(), want.to_bits(), "{ctx:?}");
        assert_eq!(j.take_calls(), 2, "{ctx:?}");
    }
    // `keyboard` typed as far as `ke`: the reading `け` with its context. (A capital
    // marks English from its key on: `Ke` is a last spelling, owner ruling 2026-12-28
    // 「2」.)
    let (reading, spellings) = typed("ke");
    assert_eq!(reading, "け");
    assert!(spellings.is_empty(), "{spellings:?}");
    let r = j.judge_spelled(&request("私は", &reading, &[]), &spellings).unwrap();
    assert_eq!(r.segments.last().unwrap().homophone_gap.to_bits(), want.to_bits());
    j.take_calls();

    // Several segments: only the last one is finite (`check_shape`), and it
    // is the gap of the last segment's reading alone.
    let reading = "きょうはいいてんきですね";
    let r = j.judge(&request("", reading, &[])).unwrap();
    check_shape(reading, &r);
    assert!(r.segments.len() >= 2, "{:?}", r.segments);
    let last = r.segments.last().unwrap();
    assert_eq!(last.homophone_gap.to_bits(), gap_of(&replay_one("", &last.reading)).to_bits());
    j.take_calls();

    // A last decided span: no homophone conversion, every gap infinite.
    let at = "きょうはいいてんき".len();
    let fixed = [FixedSpan { end: at, surface: None }, FixedSpan { end: reading.len(), surface: Some("ですね".to_string()) }];
    let r = j.judge(&request("", reading, &fixed)).unwrap();
    check_shape(reading, &r);
    assert_eq!(r.segments.last().unwrap().surface, "ですね");
    assert!(r.segments.iter().all(|s| s.homophone_gap == f64::INFINITY), "{:?}", r.segments);
    assert_eq!(j.take_calls(), 1);

    // A last spelling: every gap infinite, only the spelling's kana converted.
    let (reading, spellings) = typed("Made");
    assert_eq!(spellings, vec![sp(0, reading.len(), "Made")]);
    let r = j.judge_spelled(&request("私は", &reading, &[]), &spellings).unwrap();
    check_shape(&reading, &r);
    assert!(r.segments.iter().all(|s| s.homophone_gap == f64::INFINITY), "{:?}", r.segments);
    assert_eq!(j.take_calls(), 1);
}
