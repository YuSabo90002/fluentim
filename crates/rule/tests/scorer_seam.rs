//! The scorer seam: an `Engine` judges through per-family slots of the own runtime
//! and logs each scorer call, and `Engine::load` judges exactly like `load_with`
//! with the default runtime options.
//!
//! The asset tests need `FLUENTIM_TEST_ASSETS` (the `share/fluentim` directory of
//! `nix build .#fluentim`) and fail when it is unset; they never skip.

use std::path::PathBuf;

use fluentim_rule::{Engine, EngineOptions, Judge, Request, ScoreCall};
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

fn load() -> Engine {
    let root = assets();
    let opts = fluentim_runtime::Options {
        threads: 4,
        kernel: fluentim_runtime::KernelChoice::Auto,
        activations: fluentim_runtime::Activations::F32,
    };
    Engine::load_with(&root.join("system.dict"), &root.join("zenz-v3.1-xsmall"), EngineOptions::default(), opts)
        .unwrap_or_else(|e| panic!("load: {e:#}"))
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
fn own_engine_judges_with_families() {
    let mut own = load();
    assert!(["scalar", "avx2", "neon"].contains(&own.kernel().label()));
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

    // Turning the log off clears it and stops recording.
    own.set_score_log(false);
    judge_all(&mut own);
    assert!(own.take_score_log().is_empty());
}

#[test]
fn load_is_load_with_default_options() {
    let root = assets();
    // `load` is the own runtime with its default options, and judges exactly
    // like `load_with(.., Options::default())`.
    let mut dflt = Engine::load(&root.join("system.dict"), &root.join("zenz-v3.1-xsmall"), EngineOptions::default())
        .expect("load");
    let b = judge_all(&mut dflt);
    let mut same = Engine::load_with(
        &root.join("system.dict"),
        &root.join("zenz-v3.1-xsmall"),
        EngineOptions::default(),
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
