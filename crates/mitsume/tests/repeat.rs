//! INTENT E6 (needs `FLUENTIM_TEST_MITSUME`): at the IME's Mitsume thread
//! count (`ime_threads()`), a fresh engine converts a fixed list, then other
//! readings, then the list again, with identical results (scores by bits).
//! The engines in this file convert one at a time (two Mitsume runtimes
//! converting at once in one process are not repeatable, M006).

use fluentim_mitsume::{Converted, Mitsume, ime_threads};

const K: usize = 10;

fn mitsume_bundle() -> std::path::PathBuf {
    match std::env::var_os("FLUENTIM_TEST_MITSUME") {
        Some(p) => std::path::PathBuf::from(p),
        None => panic!(
            "FLUENTIM_TEST_MITSUME is not set: set it to the Mitsume bundle \
             ($(nix build .#mitsume-v1-nano --no-link --print-out-paths))"
        ),
    }
}

/// (left context, reading): with and without left context, long readings,
/// ー, っ, small kana, punctuation, and the stretches after a spelling with
/// the extended context (`stretch.rs`).
const LIST: [(&str, &str); 24] = [
    ("", "きょうはいいてんきですね"),
    ("今日は", "いいてんきですね"),
    ("", "こーひーをのみにいきませんか"),
    ("", "がっこうにいって、ともだちとあった。"),
    ("", "ちょっとまってください"),
    ("私は", "にほんごのにゅうりょくほうほうをけんきゅうしています"),
    ("", "しゅっぱつのじかんがちかづいてきたので、いそいでえきにむかった。"),
    ("", "ふぁいるをほぞんしますか？"),
    ("", "を"),
    ("", "きょうは"),
    ("昨日は雨でした。", "きょうは"),
    ("私は", "あたらしい"),
    ("私は新しいKeyBoard", "をかいました"),
    ("GitHub", "でこうかいしました"),
    ("今日はtest", "をします"),
    ("", "らーめんとぎょーざをちゅうもんした"),
    ("", "とうきょうとっきょきょかきょく"),
    ("", "すもももももももものうち"),
    ("彼は", "きっぷをかってでんしゃにのった"),
    ("", "ゔぁいおりんのえんそうかい"),
    ("", "にせんにじゅうろくねんじゅうにがつ"),
    ("", "えーと、それはですね…"),
    ("会議は", "あしたのごごさんじからです"),
    (
        "",
        "わがはいはねこである。なまえはまだない。どこでうまれたかとんとけんとうがつかぬ。なんでもうすぐらいじめじめしたところでにゃーにゃーないていたことだけはきおくしている。",
    ),
];

/// Readings converted between the two passes over [`LIST`].
const OTHERS: [(&str, &str); 4] = [
    ("", "まったくべつのぶんしょうをへんかんします"),
    ("前の文。", "あいだにはさむ"),
    ("", "かっこ（かっこ）とびっくり！"),
    ("", "おわり"),
];

fn bits(c: &Converted) -> String {
    let mut out = String::new();
    for (t, s) in &c.candidates {
        out.push_str(&format!("c {t} {:08x}\n", s.to_bits()));
    }
    for s in &c.segments {
        out.push_str(&format!("s {}..{} {} {:?}", s.start, s.end, s.surface, s.unknown));
        for (t, x) in &s.alternatives {
            out.push_str(&format!(" {t}:{:08x}", x.to_bits()));
        }
        out.push('\n');
    }
    for e in &c.dag {
        out.push_str(&format!("d {}..{} {} {:08x} {:08x}\n", e.start, e.end, e.surface, e.marginal.to_bits(), e.attn_marginal.to_bits()));
    }
    out
}

/// `c` with every `DagEdge.fused_marginal` cleared.
fn without_fused(c: &Converted) -> Converted {
    let mut c = c.clone();
    for e in &mut c.dag {
        e.fused_marginal = None;
    }
    c
}

fn pass(m: &mut Mitsume, list: &[(&str, &str)]) -> Vec<Converted> {
    list.iter().map(|(c, r)| m.convert(c, r, K).unwrap_or_else(|e| panic!("convert {r:?} after {c:?}: {e:#}"))).collect()
}

#[test]
fn ime_threads_is_clamped() {
    let n = ime_threads();
    assert!((1..=fluentim_mitsume::IME_THREADS_MAX).contains(&n), "{n}");
    let want = std::thread::available_parallelism().map_or(1, |p| p.get()).clamp(1, 8);
    assert_eq!(n, want);
}

#[test]
fn repeated_conversions_at_ime_threads_are_identical() {
    let threads = ime_threads();
    let mut m = Mitsume::open(&mitsume_bundle(), threads).expect("open Mitsume at the IME thread count");
    let first = pass(&mut m, &LIST);
    let others = pass(&mut m, &OTHERS);
    assert_eq!(others.len(), OTHERS.len());
    let second = pass(&mut m, &LIST);
    for (((context, reading), a), b) in LIST.iter().zip(&first).zip(&second) {
        assert!(!a.candidates.is_empty(), "{reading:?}: no candidate");
        assert_eq!(bits(a), bits(b), "{threads} threads: {context:?} {reading:?} differs on the second pass");
        // The converter output, without `DagEdge.fused_marginal` (M010 T001):
        // the engine's post-LM fused marginals are not bit-repeatable on a
        // fresh engine's first conversion. Measured: きょうはいいてんきですね
        // differs from its repeat on 5 of 53 edges by at most 1.8e-13; an
        // identical conversion history gives identical values. They are not
        // in the `result hash` either (INTENT C10).
        assert_eq!(without_fused(a), without_fused(b));
    }
    drop(m);
    // A second fresh engine (after the first is dropped) gives the same.
    let mut fresh = Mitsume::open(&mitsume_bundle(), threads).expect("open Mitsume again");
    let third = pass(&mut fresh, &LIST);
    for ((context, reading), (a, c)) in LIST.iter().zip(first.iter().zip(&third)) {
        assert_eq!(bits(a), bits(c), "{threads} threads: {context:?} {reading:?} differs on a fresh engine");
    }
}
