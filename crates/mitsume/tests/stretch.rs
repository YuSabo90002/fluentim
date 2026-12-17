//! The English path of INTENT E5 as corrected by C9 (needs
//! `FLUENTIM_TEST_MITSUME`): fluentim's SCOWL classification decides the
//! English spellings, each spelling is passed through as its own segment with
//! the typed case, and the kana stretches around it are converted by the
//! pinned engine's public reading `convert` (`Mitsume::convert` over
//! `GgmlRuntime::convert`), stretch by stretch, with left context = the
//! request context + the surfaces before the stretch. Neither `open_keys`
//! nor `english.dat` is used.

use fluentim_mitsume::{Converted, Mitsume};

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

/// Serialises the tests that run Mitsume: two Mitsume runtimes converting at
/// the same time in one process do not give repeatable bits.
static MODEL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn model_lock() -> std::sync::MutexGuard<'static, ()> {
    MODEL.lock().unwrap_or_else(|e| e.into_inner())
}

/// One piece of a typed reading: a kana stretch Mitsume converts, or an
/// English spelling passed through as typed.
enum Piece<'a> {
    Kana(&'a str),
    Spelling(&'a str),
}

/// `c` with every float replaced by its bits, so that equality is bitwise.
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

/// Checks that `c`, the conversion of the stretch `reading`, has a candidate
/// and segments tiling the stretch that spell candidate 0.
fn check_stretch(reading: &str, c: &Converted) {
    assert!(!c.candidates.is_empty(), "{reading:?}: no candidate");
    let mut at = 0;
    for s in &c.segments {
        assert_eq!(s.start, at, "{reading:?}: segments not contiguous: {:?}", c.segments);
        assert!(s.end > s.start, "{reading:?}: empty segment {s:?}");
        at = s.end;
    }
    assert_eq!(at, reading.chars().count(), "{reading:?}: segments do not cover the stretch: {:?}", c.segments);
    let spelled: String = c.segments.iter().map(|s| s.surface.as_str()).collect();
    assert_eq!(spelled, c.candidates[0].0, "{reading:?}: segments do not spell candidate 0");
}

/// Converts `pieces` after `context` as the IME's Mitsume path does: each
/// kana stretch after the request context + the surfaces before it (the
/// previous stretches' candidate 0 and the spellings as typed), each spelling
/// as its own segment with the typed case. Returns the text and, per kana
/// stretch, its (left context, reading, conversion).
fn convert_pieces<'a>(m: &mut Mitsume, context: &str, pieces: &[Piece<'a>]) -> (String, Vec<(String, &'a str, Converted)>) {
    let mut text = String::new();
    let mut stretches = Vec::new();
    for p in pieces {
        match *p {
            Piece::Kana(reading) => {
                let left = format!("{context}{text}");
                let c = m.convert(&left, reading, K).unwrap_or_else(|e| panic!("convert {reading:?} after {left:?}: {e:#}"));
                check_stretch(reading, &c);
                text.push_str(&c.candidates[0].0);
                stretches.push((left, reading, c));
            }
            Piece::Spelling(word) => text.push_str(word),
        }
    }
    (text, stretches)
}

#[test]
fn spelling_at_the_end_is_its_own_segment() {
    let _lock = model_lock();
    let mut m = Mitsume::open(&mitsume_bundle(), 1).expect("open Mitsume");
    // `kyouhatest`: reading きょうはてすと, the spelling `test` over てすと.
    let (text, stretches) = convert_pieces(&mut m, "", &[Piece::Kana("きょうは"), Piece::Spelling("test")]);
    assert_eq!(stretches.len(), 1);
    assert_eq!(stretches[0].0, "", "the first stretch has the request context");
    assert!(text.ends_with("test"), "{text:?}: the spelling is passed through as typed");
    // With a request context.
    let (text, stretches) = convert_pieces(&mut m, "昨日は雨でした。", &[Piece::Kana("きょうは"), Piece::Spelling("test")]);
    assert_eq!(stretches[0].0, "昨日は雨でした。");
    assert!(text.ends_with("test"), "{text:?}");
}

#[test]
fn stretch_after_a_spelling_reads_the_surfaces_before_it() {
    let _lock = model_lock();
    let mut m = Mitsume::open(&mitsume_bundle(), 1).expect("open Mitsume");
    let context = "私は";
    let pieces = [Piece::Kana("あたらしい"), Piece::Spelling("KeyBoard"), Piece::Kana("をかいました")];
    let (text, stretches) = convert_pieces(&mut m, context, &pieces);
    assert_eq!(stretches.len(), 2);
    let first = &stretches[0].2.candidates[0].0;
    assert_eq!(stretches[0].0, context);
    // The later stretch's left context: request context + the surfaces before it.
    let extended = format!("{context}{first}KeyBoard");
    assert_eq!(stretches[1].0, extended);
    assert!(text.contains("KeyBoard"), "{text:?}: the spelling keeps its typed case");
    assert!(text.starts_with(first.as_str()) && text.ends_with(&stretches[1].2.candidates[0].0));
    // The same stretch with the extended context, twice: identical.
    let again = m.convert(&extended, "をかいました", K).expect("convert again");
    let third = m.convert(&extended, "をかいました", K).expect("convert a third time");
    assert_eq!(bits(&again), bits(&stretches[1].2), "the stretch after KeyBoard differs on a second conversion");
    assert_eq!(bits(&third), bits(&again));
    assert_eq!(again, third);
    // A spelling at the start: the stretch after it has the spelling as context.
    let (text, stretches) = convert_pieces(&mut m, "", &[Piece::Spelling("GitHub"), Piece::Kana("でこうかいしました")]);
    assert_eq!(stretches[0].0, "GitHub");
    assert!(text.starts_with("GitHub"), "{text:?}");
}
