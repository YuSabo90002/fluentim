//! E8 (held-out): "The length bound is in tokens: when prompt tokens plus the
//! longest candidate exceed n_positions (1024) the judgment is a hold, never a
//! clamped position; pinned by a test with a prompt just under and just over
//! the bound." With the pinned xsmall model, exactly 1024 tokens score and
//! 1025 are refused as `Scored::TooLong { tokens: 1025 }`.

mod support;

use fluentim_runtime::{Family, KernelChoice, Scored, prompt};

/// A prompt of exactly `n` tokens: the conversion prompt for a reading of
/// `n - 6` katakana (U+EE00 and U+EE01 take three byte tokens each).
fn prompt_of(rt: &fluentim_runtime::Runtime, n: usize) -> String {
    let p = prompt(&"か".repeat(n - 6), "");
    assert_eq!(rt.encode(&p).len(), n, "prompt token count");
    p
}

#[test]
fn bound_is_in_tokens_and_holds_past_it() {
    let mut rt = support::load("xsmall", 8, KernelChoice::Auto);
    assert_eq!(rt.n_positions(), 1024);
    let cand = |n: usize| "カ".repeat(n);
    assert_eq!(rt.encode(&cand(7)).len(), 7, "one token per katakana");

    // Just under: 1017 + 7 = 1024 positions, the whole context.
    let p = prompt_of(&rt, 1017);
    match rt.score(Family::Context, &p, &[cand(7), cand(3)]) {
        Scored::Scores(s) => {
            assert_eq!(s.len(), 2);
            assert!(s.iter().all(|v| v.is_finite() && *v < 0.0), "{s:?}");
        }
        other => panic!("1024 tokens must score: {other:?}"),
    }
    // Just over through the candidate: 1017 + 8 = 1025.
    assert_eq!(
        rt.score(Family::Context, &p, &[cand(3), cand(8)]),
        Scored::TooLong { tokens: 1025 }
    );

    // Just over through the prompt: 1024 + 1 = 1025, while 1024 + 0 (an
    // empty candidate scores only the end of text) is still within the bound.
    let p = prompt_of(&rt, 1024);
    assert_eq!(
        rt.score(Family::Context, &p, &[cand(1)]),
        Scored::TooLong { tokens: 1025 }
    );
    match rt.score(Family::Context, &p, &[String::new()]) {
        Scored::Scores(s) => assert!(s[0].is_finite(), "{s:?}"),
        other => panic!("1024 tokens must score: {other:?}"),
    }
    let p = prompt_of(&rt, 1025);
    assert_eq!(
        rt.score(Family::Homophone, &p, &[String::new()]),
        Scored::TooLong { tokens: 1025 }
    );
}
