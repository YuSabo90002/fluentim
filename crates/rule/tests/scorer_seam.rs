//! The scorer seam: `fluentim_runtime::prompt` builds the same prompt as
//! `sweet_zenz::Zenz::prompt`, an own-backed `Engine` judges through per-family
//! slots and logs each scorer call, and the own runtime's scores agree with
//! sweet-zenz's on the same calls within 0.05 nats per candidate.
//!
//! The asset tests need `FLUENTIM_TEST_ASSETS` (the `share/fluentim` directory of
//! `nix build .#fluentim`) and fail when it is unset; they never skip.

use std::path::PathBuf;

use fluentim_rule::{Engine, EngineOptions, Judge, Request, ScoreCall, ScorerKind};
use fluentim_runtime::{Family, Scored};

const ASSETS_VAR: &str = "FLUENTIM_TEST_ASSETS";

fn assets() -> PathBuf {
    let root = std::env::var_os(ASSETS_VAR).unwrap_or_else(|| {
        panic!("{ASSETS_VAR} is not set: point it at the share/fluentim directory of `nix build .#fluentim`")
    });
    let root = PathBuf::from(root);
    for f in ["system.dict", "zenz-v3.1-xsmall/model.safetensors"] {
        assert!(root.join(f).is_file(), "{ASSETS_VAR}: {} is missing", root.join(f).display());
    }
    root
}

fn load(kind: ScorerKind) -> Engine {
    let root = assets();
    // f32 activations: the 0.05-nat agreement with sweet-zenz below is about
    // the f32 numerics (int8 activations move scores further, measured by the
    // evaluation's distributions instead).
    let opts = fluentim_runtime::Options {
        threads: 4,
        kernel: fluentim_runtime::KernelChoice::Auto,
        activations: fluentim_runtime::Activations::F32,
    };
    Engine::load_with(&root.join("system.dict"), &root.join("zenz-v3.1-xsmall"), EngineOptions::default(), kind, opts)
        .unwrap_or_else(|e| panic!("load {kind:?}: {e:#}"))
}

#[test]
fn prompt_matches_sweet_zenz_byte_for_byte() {
    let long_ctx = "今日は　とても良い天気なので、公園まで散歩に行きました。そこで古い友人に会い、 長い時間 話し込んでしまいました。";
    assert!(long_ctx.chars().count() > 40);
    let contexts = [
        "",
        "はい",
        "a b",
        "行\r\n末\n改行\r",
        " ",
        "\r\n",
        long_ctx,
        &format!("{long_ctx}\r\nend line two"),
        "ＡＢＣ abc 123",
    ];
    let readings = [
        "",
        "きょうはいいてんきです",
        "カタカナ",
        "漢字かな",
        "abc",
        "ABC 123",
        "ひらがな と すぺーす",
        "かいぎょう\r\nあり",
        "ぁゃゎゔゕゖ",
        "ー〜",
    ];
    for c in contexts {
        for r in readings {
            let own = fluentim_runtime::prompt(r, c);
            let old = sweet_zenz::Zenz::prompt(r, c);
            assert_eq!(own.as_bytes(), old.as_bytes(), "reading {r:?}, context {c:?}");
        }
    }
}

#[test]
fn scorer_kind_parse_and_key_round_trip() {
    assert_eq!(ScorerKind::DEFAULT, ScorerKind::Own);
    for k in [ScorerKind::SweetZenz, ScorerKind::Own] {
        assert_eq!(ScorerKind::parse(k.key()), Some(k));
    }
    assert_eq!(ScorerKind::SweetZenz.key(), "sweet-zenz");
    assert_eq!(ScorerKind::Own.key(), "own");
    for bad in ["", "Own", "sweet_zenz", "sweetzenz", " own", "candle"] {
        assert_eq!(ScorerKind::parse(bad), None, "{bad:?}");
    }
}

fn requests() -> Vec<(&'static str, &'static str)> {
    vec![
        ("昨日は雨でした。", "きょうはいいてんきです"),
        ("お昼に", "かきをたべた"),
        ("", "わたしはねこがすきです"),
    ]
}

fn judge_all(engine: &mut Engine) -> Vec<fluentim_rule::Response> {
    requests()
        .into_iter()
        .map(|(left, reading)| {
            let req = Request { left_context: left, reading, fixed: &[], right_context: 3, detect: true, cut: None };
            engine.judge(&req).expect("judge")
        })
        .collect()
}

#[test]
fn own_engine_judges_with_families_and_agrees_with_sweet_zenz() {
    let mut own = load(ScorerKind::Own);
    assert_eq!(own.scorer(), ScorerKind::Own);
    assert!(own.kernel().is_some());
    own.set_score_log(true);
    let responses = judge_all(&mut own);
    let log: Vec<ScoreCall> = own.take_score_log();
    assert!(own.take_score_log().is_empty(), "take drains the log");
    assert_eq!(log.len(), own.stats().score_calls, "one entry per scorer call");

    for ((_, reading), resp) in requests().iter().zip(&responses) {
        assert!(!resp.length_bound);
        assert!(!resp.segments.is_empty());
        let mut pos = 0;
        for s in &resp.segments {
            assert_eq!(s.start, pos);
            pos = s.end;
        }
        assert_eq!(pos, reading.len());
    }

    // Families: the context-free homophone prompts go to `Homophone`, everything else
    // (full, truncated and detect, with or without left context) to `Context`.
    let mut seen = [false; 2];
    for call in &log {
        match call.family {
            Family::Context => {
                seen[0] = true;
                // The full, truncated or detect prompt: a prefix of a request's reading
                // with that request's left context.
                let ok = requests().iter().any(|(left, reading)| {
                    reading
                        .char_indices()
                        .map(|(i, _)| i)
                        .skip(1)
                        .chain([reading.len()])
                        .any(|k| call.prompt == fluentim_runtime::prompt(&reading[..k], left))
                });
                assert!(ok, "context prompt of no request: {call:?}");
            }
            Family::Homophone => {
                seen[1] = true;
                // A segment reading alone, without left context.
                let ok = requests().iter().any(|(_, reading)| {
                    let starts: Vec<usize> = reading.char_indices().map(|(i, _)| i).collect();
                    starts.iter().any(|&a| {
                        starts.iter().copied().chain([reading.len()]).filter(|&b| b > a).any(|b| {
                            call.prompt == fluentim_runtime::prompt(&reading[a..b], "")
                        })
                    })
                });
                assert!(ok, "homophone prompt of no segment: {call:?}");
            }
        }
        assert!(matches!(call.scored, Scored::Scores(ref v) if v.len() == call.candidates.len()), "{call:?}");
    }
    assert_eq!(seen, [true, true], "both families used");
    // The first two calls of a judgment are on the full reading with its left context.
    assert_eq!(log[0].family, Family::Context);
    assert_eq!(log[0].prompt, fluentim_runtime::prompt("きょうはいいてんきです", "昨日は雨でした。"));

    // Own and sweet-zenz scores of the same calls agree within 0.05 nats.
    let root = assets();
    let zenz = sweet_zenz::Zenz::load(root.join("zenz-v3.1-xsmall")).expect("sweet-zenz load");
    let mut worst = 0.0f32;
    for call in &log {
        let Scored::Scores(own_scores) = &call.scored else { unreachable!() };
        let old = zenz.score(&call.prompt, &call.candidates);
        assert_eq!(old.len(), own_scores.len());
        for ((c, a), b) in call.candidates.iter().zip(own_scores).zip(&old) {
            let d = (a - b).abs();
            worst = worst.max(d);
            assert!(d <= 0.05, "candidate {c:?} after {:?}: own {a}, sweet-zenz {b} (|Δ| {d})", call.prompt);
        }
    }
    eprintln!("largest |own - sweet-zenz| = {worst}");

    // Turning the log off clears it and stops recording.
    own.set_score_log(false);
    judge_all(&mut own);
    assert!(own.take_score_log().is_empty());
}

#[test]
fn sweet_zenz_engine_logs_scores_and_load_is_own() {
    let root = assets();
    let mut old = load(ScorerKind::SweetZenz);
    assert_eq!(old.scorer(), ScorerKind::SweetZenz);
    assert_eq!(old.kernel(), None);
    old.set_score_log(true);
    let a = judge_all(&mut old);
    let log = old.take_score_log();
    assert_eq!(log.len(), old.stats().score_calls);
    assert!(log.iter().all(|c| matches!(c.scored, Scored::Scores(_))));
    assert!(a.iter().all(|r| !r.length_bound));

    // `load` is the own runtime with its default options, and judges exactly
    // like `load_with(Own, Options::default())`.
    let mut dflt = Engine::load(&root.join("system.dict"), &root.join("zenz-v3.1-xsmall"), EngineOptions::default())
        .expect("load");
    assert_eq!(dflt.scorer(), ScorerKind::Own);
    assert!(dflt.kernel().is_some());
    let b = judge_all(&mut dflt);
    let mut same = Engine::load_with(
        &root.join("system.dict"),
        &root.join("zenz-v3.1-xsmall"),
        EngineOptions::default(),
        ScorerKind::Own,
        fluentim_runtime::Options::default(),
    )
    .expect("load_with");
    let c = judge_all(&mut same);
    let strip = |v: Vec<fluentim_rule::Response>| {
        v.into_iter().map(|mut r| {
            r.elapsed = std::time::Duration::ZERO;
            r
        }).collect::<Vec<_>>()
    };
    assert_eq!(strip(b), strip(c));
}
