//! The pinned Mitsume runtime inside fluentim-eval (needs
//! `FLUENTIM_TEST_MITSUME`): two fresh runtimes at 1 thread give bit-equal
//! results, segments tile the reading in char indices, alternatives are
//! sorted best first, DAG edges lie inside the reading, and `open` refuses
//! bad arguments.

mod support;

use std::path::Path;

use fluentim_eval::mitsume::{BUNDLE_FILES, Converted, Mitsume};

/// (left context, reading): with and without context, ー, っ, small kana,
/// punctuation and a long reading.
const READINGS: [(&str, &str); 8] = [
    ("", "きょうはいいてんきですね"),
    ("今日は", "いいてんきですね"),
    ("", "こーひーをのみにいきませんか"),
    ("", "がっこうにいって、ともだちとあった。"),
    ("", "ちょっとまってください"),
    ("私は", "にほんごのにゅうりょくほうほうをけんきゅうしています"),
    ("", "しゅっぱつのじかんがちかづいてきたので、いそいでえきにむかった。"),
    ("", "ふぁいるをほぞんしますか？"),
];

const K: usize = 5;

fn run(dir: &Path) -> Vec<Converted> {
    let mut m = Mitsume::open(dir, 1).expect("open the Mitsume bundle at 1 thread");
    READINGS.iter().map(|(c, r)| m.convert(c, r, K).expect("convert")).collect()
}

/// `c` with every float replaced by its bits, so that equality is bitwise.
fn bits(c: &Converted) -> (Vec<(String, u32)>, Vec<(usize, usize, String, Vec<(String, u32)>)>, Vec<(usize, usize, String, u32, u32)>) {
    (
        c.candidates.iter().map(|(t, s)| (t.clone(), s.to_bits())).collect(),
        c.segments
            .iter()
            .map(|s| (s.start, s.end, s.surface.clone(), s.alternatives.iter().map(|(t, x)| (t.clone(), x.to_bits())).collect()))
            .collect(),
        c.dag.iter().map(|e| (e.start, e.end, e.surface.clone(), e.marginal.to_bits(), e.attn_marginal.to_bits())).collect(),
    )
}

#[test]
fn one_thread_runs_are_bit_identical_and_well_formed() {
    let dir = support::mitsume_bundle();
    let a = run(&dir);
    let b = run(&dir);
    assert_eq!(a.len(), READINGS.len());
    for (((context, reading), x), y) in READINGS.iter().zip(&a).zip(&b) {
        assert_eq!(bits(x), bits(y), "two 1-thread runs differ on {context:?} {reading:?}");
        assert_eq!(x, y);

        let n = reading.chars().count();
        assert!(!x.candidates.is_empty() && x.candidates.len() <= K, "{reading:?}: {} candidates", x.candidates.len());
        assert!(
            x.candidates.windows(2).all(|w| w[0].1 >= w[1].1),
            "{reading:?}: candidates not best first: {:?}",
            x.candidates
        );

        // The segments tile the reading in char indices, and spell candidate 0.
        assert!(!x.segments.is_empty(), "{reading:?}: no segments");
        let mut at = 0;
        for s in &x.segments {
            assert_eq!(s.start, at, "{reading:?}: segments not contiguous: {:?}", x.segments);
            assert!(s.end > s.start, "{reading:?}: empty segment {s:?}");
            at = s.end;
            assert!(!s.alternatives.is_empty(), "{reading:?}: segment {s:?} has no alternatives");
            assert!(
                s.alternatives.windows(2).all(|w| w[0].1 >= w[1].1),
                "{reading:?}: alternatives not best first: {:?}",
                s.alternatives
            );
        }
        assert_eq!(at, n, "{reading:?}: segments end at {at}, the reading has {n} chars");
        let spelled: String = x.segments.iter().map(|s| s.surface.as_str()).collect();
        assert_eq!(spelled, x.candidates[0].0, "{reading:?}: segments do not spell candidate 0");

        // The pruned DAG is non-empty and inside the reading.
        assert!(!x.dag.is_empty(), "{reading:?}: empty pruned DAG");
        for e in &x.dag {
            assert!(e.start < e.end && e.end <= n, "{reading:?}: DAG edge {e:?} outside 0..{n}");
            assert!(e.marginal.is_finite() && e.attn_marginal.is_finite(), "{reading:?}: DAG edge {e:?}");
        }
    }
}

#[test]
fn open_refuses_zero_threads() {
    let dir = support::mitsume_bundle();
    let err = Mitsume::open(&dir, 0).err().expect("threads == 0 must be refused");
    assert!(err.to_string().contains("thread"), "{err:#}");
}

#[test]
fn open_refuses_a_bundle_without_the_lexicon() {
    let dir = support::mitsume_bundle();
    let tmp = std::env::temp_dir().join(format!("fluentim-mitsume-no-lexicon-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    for name in BUNDLE_FILES.iter().filter(|n| **n != "lexicon.dict") {
        let dst = tmp.join(name);
        let _ = std::fs::remove_file(&dst);
        std::os::unix::fs::symlink(std::fs::canonicalize(dir.join(name)).unwrap(), &dst).unwrap();
    }
    let result = Mitsume::open(&tmp, 1);
    std::fs::remove_dir_all(&tmp).unwrap();
    let err = result.err().expect("a bundle without lexicon.dict must be refused");
    assert!(format!("{err:#}").contains("lexicon.dict"), "{err:#}");
}
