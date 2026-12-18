//! The parity probe's output format (needs `FLUENTIM_TEST_MITSUME`): the
//! header lines, exactly one `== compared ==` line, the ten readings of
//! `PROBE_READINGS` in order, each followed by its numbered candidates,
//! `\n` only, no BOM and no score. The binary is not spawned; the test calls
//! the library that `fluentim-parity-probe` prints.

use std::path::PathBuf;

use fluentim_mitsume::PROBE_READINGS;
use fluentim_parity::{COMPARED, K, MXCSR, render};

/// The Mitsume bundle directory named by `FLUENTIM_TEST_MITSUME`
/// (`nix build .#mitsume-v1-nano --no-link --print-out-paths`). Panics when
/// it is unset.
fn mitsume_bundle() -> PathBuf {
    match std::env::var_os("FLUENTIM_TEST_MITSUME") {
        Some(p) => PathBuf::from(p),
        None => panic!(
            "FLUENTIM_TEST_MITSUME is not set: set it to the Mitsume bundle \
             ($(nix build .#mitsume-v1-nano --no-link --print-out-paths))"
        ),
    }
}

#[test]
fn output_has_the_parity_format() {
    let out = render(&mitsume_bundle()).expect("render");
    assert!(!out.starts_with('\u{feff}'), "output starts with a BOM");
    assert!(!out.contains('\r'), "output has a carriage return");
    assert!(!out.to_lowercase().contains("score"), "output mentions a score");
    assert!(out.ends_with('\n'), "output does not end with a newline");
    for line in out.lines() {
        assert_eq!(line, line.trim_end(), "trailing whitespace in {line:?}");
    }

    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[0], "tool: fluentim-parity-probe");
    assert!(lines[1].starts_with("cpu features: "), "{:?}", lines[1]);
    assert!(lines[2].starts_with("backend: "), "{:?}", lines[2]);
    assert_eq!(lines[3], "threads: 1");
    assert_eq!(lines[4], format!("k: {K}"));
    assert_eq!(lines[5], COMPARED);
    assert_eq!(lines.iter().filter(|l| **l == COMPARED).count(), 1, "exactly one {COMPARED} line");

    // The compared section: every byte after "== compared ==\n".
    let marker = format!("{COMPARED}\n");
    let at = out.find(&marker).expect("compared marker") + marker.len();
    let compared = &out[at..];
    // Candidate counts per reading, in reading order.
    let mut counts: Vec<usize> = Vec::new();
    for line in compared.lines() {
        if let Some(rest) = line.strip_prefix("reading ") {
            let n = counts.len();
            assert!(n < PROBE_READINGS.len(), "more readings than PROBE_READINGS: {line:?}");
            let (context, reading) = PROBE_READINGS[n];
            assert_eq!(rest, format!("{n}: context {context:?} reading {reading:?}"));
            counts.push(0);
        } else {
            let last = counts.last_mut().unwrap_or_else(|| panic!("candidate before the first reading: {line:?}"));
            let want = format!("  candidate {last}: ");
            assert!(line.starts_with(&want), "{line:?} is not {want:?}...");
            assert!(line.len() > want.len(), "empty candidate surface: {line:?}");
            *last += 1;
        }
    }
    assert_eq!(counts.len(), 10, "ten readings");
    assert_eq!(counts.len(), PROBE_READINGS.len());
    // At most K candidates; a reading with none is compared like any other
    // (INTENT E5).
    for (n, c) in counts.iter().enumerate() {
        assert!(*c <= K, "reading {n} has {c} candidates");
    }

    // The control bits the probe set stay on this thread (the low six bits
    // are sticky exception flags that conversion sets).
    assert_eq!(fluentim_parity::fp_state().map(|c| c & !0x3F), Some(MXCSR));

    // Deterministic: a second run gives the same bytes.
    assert_eq!(render(&mitsume_bundle()).expect("render again"), out);
}

#[test]
fn a_missing_bundle_is_an_error() {
    let dir = std::env::temp_dir().join("fluentim-parity-no-such-bundle");
    let err = render(&dir).expect_err("render of a missing bundle");
    assert!(format!("{err:#}").contains("lacks"), "{err:#}");
}
