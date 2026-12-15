//! The named corpus subsets: `pick` is deterministic for a seed, ascending,
//! within bounds, and of the documented size per corpus.

use fluentim_eval::subset::{
    Corpus, REDUCED_AJIMEE, REDUCED_MOZC, REDUCED_UD_GSD_TEST, SMOKE_AJIMEE, SMOKE_MOZC,
    SMOKE_UD_GSD_TEST, Subset, pick, seeded_sample,
};

const SEED: u64 = 20261211;
const CORPORA: [Corpus; 3] = [Corpus::UdGsdTest, Corpus::Ajimee, Corpus::Mozc];

fn reduced_size(c: Corpus) -> usize {
    match c {
        Corpus::UdGsdTest => REDUCED_UD_GSD_TEST,
        Corpus::Ajimee => REDUCED_AJIMEE,
        Corpus::Mozc => REDUCED_MOZC,
    }
}

fn smoke_size(c: Corpus) -> usize {
    match c {
        Corpus::UdGsdTest => SMOKE_UD_GSD_TEST,
        Corpus::Ajimee => SMOKE_AJIMEE,
        Corpus::Mozc => SMOKE_MOZC,
    }
}

fn assert_ascending_within(v: &[usize], len: usize) {
    assert!(
        v.windows(2).all(|w| w[0] < w[1]),
        "not strictly ascending: {v:?}"
    );
    assert!(v.iter().all(|&i| i < len), "index out of 0..{len}: {v:?}");
}

#[test]
fn reduced_sizes_are_pinned() {
    // The sizes fixed by the committed reduced baselines (M005 emulated run).
    assert_eq!(REDUCED_UD_GSD_TEST, 15);
    assert_eq!(REDUCED_AJIMEE, 50);
    assert_eq!(REDUCED_MOZC, 100);
}

#[test]
fn reduced_is_seeded_deterministic_ascending_and_sized() {
    // Corpus lengths of the pinned data (UD GSD test, AJIMEE, Mozc oss+regression)
    // are of this order; any length above the reduced size behaves the same.
    for &len in &[200usize, 543, 1000, 5000] {
        for c in CORPORA {
            let a = pick(Subset::Reduced, SEED, c, len);
            let b = pick(Subset::Reduced, SEED, c, len);
            assert_eq!(a, b, "{c:?} not deterministic");
            assert_eq!(a.len(), reduced_size(c), "{c:?} len {len}");
            assert_ascending_within(&a, len);
        }
    }
}

#[test]
fn reduced_depends_on_seed_and_corpus() {
    let len = 1000;
    let a = pick(Subset::Reduced, SEED, Corpus::Ajimee, len);
    assert_ne!(a, pick(Subset::Reduced, SEED + 1, Corpus::Ajimee, len));
    // Each corpus has its own salt, so equal sizes still pick differently.
    let ud = pick(Subset::Reduced, SEED, Corpus::UdGsdTest, len);
    assert_ne!(
        ud[..REDUCED_AJIMEE.min(REDUCED_UD_GSD_TEST)],
        a[..REDUCED_AJIMEE.min(REDUCED_UD_GSD_TEST)]
    );
}

#[test]
fn reduced_takes_all_of_a_short_corpus() {
    for c in CORPORA {
        let len = reduced_size(c) - 1;
        assert_eq!(
            pick(Subset::Reduced, SEED, c, len),
            (0..len).collect::<Vec<_>>()
        );
        assert_eq!(pick(Subset::Reduced, SEED, c, 0), Vec::<usize>::new());
    }
}

#[test]
fn seeded_sample_is_pinned() {
    // The generator is part of the subset's name: a change here changes every
    // reported reduced number on every ISA.
    assert_eq!(seeded_sample(SEED, 100, 5), PINNED_SAMPLE);
    assert_eq!(seeded_sample(SEED, 100, 5), seeded_sample(SEED, 100, 5));
}

const PINNED_SAMPLE: [usize; 5] = [25, 29, 43, 45, 54];

#[test]
fn full_is_everything() {
    for c in CORPORA {
        for &len in &[0usize, 1, 7, 1000] {
            assert_eq!(
                pick(Subset::Full, SEED, c, len),
                (0..len).collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn smoke_is_the_first_few_in_corpus_order() {
    for c in CORPORA {
        let n = smoke_size(c);
        assert_eq!(
            pick(Subset::Smoke, SEED, c, 1000),
            (0..n).collect::<Vec<_>>()
        );
        // Independent of the seed.
        assert_eq!(pick(Subset::Smoke, 1, c, 1000), (0..n).collect::<Vec<_>>());
        assert_eq!(
            pick(Subset::Smoke, SEED, c, n - 1),
            (0..n - 1).collect::<Vec<_>>()
        );
    }
}
