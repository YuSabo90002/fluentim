//! Named, seeded corpus subsets.
//!
//! `Full` is every item, `Smoke` the first few in corpus order, `Reduced` a
//! seeded pick of a fixed size per corpus. The pick uses its own splitmix64
//! generator, so the same seed selects the same items on every machine.

/// Reduced subset size: UD Japanese GSD test sentences. Sized in M005 so a
/// whole reduced run under CPU emulation (about 400x slower than native
/// AVX2+FMA) took about an hour; the size stays fixed by committed baselines.
pub const REDUCED_UD_GSD_TEST: usize = 15;
/// Reduced subset size: AJIMEE-Bench items.
pub const REDUCED_AJIMEE: usize = 50;
/// Reduced subset size: Mozc regression rows.
pub const REDUCED_MOZC: usize = 100;

/// Smoke subset size: UD Japanese GSD test sentences.
pub const SMOKE_UD_GSD_TEST: usize = 10;
/// Smoke subset size: AJIMEE-Bench items.
pub const SMOKE_AJIMEE: usize = 5;
/// Smoke subset size: Mozc regression rows.
pub const SMOKE_MOZC: usize = 10;
/// Smoke subset size: ITA recitation sentences (the smoke typing lines).
pub const SMOKE_ITA: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subset {
    Full,
    Reduced,
    Smoke,
}

impl Subset {
    pub fn label(self) -> &'static str {
        match self {
            Subset::Full => "full",
            Subset::Reduced => "reduced",
            Subset::Smoke => "smoke",
        }
    }

    pub fn parse(s: &str) -> Option<Subset> {
        match s {
            "full" => Some(Subset::Full),
            "reduced" => Some(Subset::Reduced),
            "smoke" => Some(Subset::Smoke),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corpus {
    UdGsdTest,
    Ajimee,
    Mozc,
}

impl Corpus {
    fn salt(self) -> u64 {
        match self {
            Corpus::UdGsdTest => 0x5544_4753_4454_4553, // "UDGSDTES"
            Corpus::Ajimee => 0x414a_494d_4545_0000,    // "AJIMEE"
            Corpus::Mozc => 0x4d4f_5a43_0000_0000,      // "MOZC"
        }
    }

    fn reduced(self) -> usize {
        match self {
            Corpus::UdGsdTest => REDUCED_UD_GSD_TEST,
            Corpus::Ajimee => REDUCED_AJIMEE,
            Corpus::Mozc => REDUCED_MOZC,
        }
    }

    fn smoke(self) -> usize {
        match self {
            Corpus::UdGsdTest => SMOKE_UD_GSD_TEST,
            Corpus::Ajimee => SMOKE_AJIMEE,
            Corpus::Mozc => SMOKE_MOZC,
        }
    }
}

/// splitmix64 (Steele, Lea and Flood): a tiny, well-mixed 64-bit generator.
#[derive(Clone, Debug)]
pub struct SplitMix64(u64);

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A value in `0..bound` (`bound > 0`), without modulo bias.
    pub fn below(&mut self, bound: u64) -> u64 {
        let zone = u64::MAX - u64::MAX % bound;
        loop {
            let v = self.next_u64();
            if v < zone {
                return v % bound;
            }
        }
    }
}

/// `k` distinct indices of `0..len` chosen by a seeded partial Fisher–Yates
/// shuffle, returned in ascending order. `k >= len` returns all indices.
pub fn seeded_sample(seed: u64, len: usize, k: usize) -> Vec<usize> {
    if k >= len {
        return (0..len).collect();
    }
    let mut rng = SplitMix64::new(seed);
    let mut idx: Vec<usize> = (0..len).collect();
    for i in 0..k {
        let j = i + rng.below((len - i) as u64) as usize;
        idx.swap(i, j);
    }
    let mut out = idx[..k].to_vec();
    out.sort_unstable();
    out
}

/// Ascending indices into a corpus of `len` items for `subset`.
pub fn pick(subset: Subset, seed: u64, corpus: Corpus, len: usize) -> Vec<usize> {
    match subset {
        Subset::Full => (0..len).collect(),
        Subset::Smoke => (0..len.min(corpus.smoke())).collect(),
        Subset::Reduced => seeded_sample(seed ^ corpus.salt(), len, corpus.reduced()),
    }
}
