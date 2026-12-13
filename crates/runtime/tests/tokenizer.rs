//! E9 (held-out): the tokenizer reproduces the pinned `vocab.json` +
//! `merges.txt` ids byte for byte, including byte fallback for characters
//! outside the vocabulary. Runs against the Nix-pinned files named by
//! `FLUENTIM_TEST_ASSETS` and fails when they are absent.
//!
//! Reference ids come from the Hugging Face `tokenizers` library (0.22.2 in the
//! flake's pinned nixpkgs), never from this crate's tokenizer. The first four
//! cases are the ids recorded in `crates/zenz/tests/tokenizer.rs`; all cases
//! were produced with:
//!
//! ```text
//! nix shell --impure --expr '(builtins.getFlake "github:NixOS/nixpkgs/0dc498bfe49baeb18b0f9891e800b53bb2603193").legacyPackages.x86_64-linux.python3.withPackages (p: [p.tokenizers])' \
//!   -c python3 -c 'import sys; from tokenizers import ByteLevelBPETokenizer as B; d = sys.argv[1]; t = B(d + "/vocab.json", d + "/merges.txt", add_prefix_space=False); print(t.encode(sys.argv[2]).ids)' \
//!   "$out/share/fluentim/zenz-v3.1-xsmall" '<text>'
//! ```

mod support;

use fluentim_runtime::KernelChoice;

const CASES: &[(&str, &[u32])] = &[
    (
        "\u{EE00}キョウハイイテンキデスネ\u{EE01}今日はいい天気ですね",
        &[
            172, 120, 202, 436, 504, 400, 623, 280, 280, 367, 259, 436, 406, 271, 545, 172, 120,
            203, 490, 304, 253, 242, 242, 865, 442, 246, 255, 529,
        ],
    ),
    (
        "記者の汽車が帰社",
        &[577, 429, 240, 3262, 660, 254, 1138, 487],
    ),
    (
        "介護は本当に大変です",
        &[782, 924, 253, 358, 491, 243, 331, 581, 246, 255],
    ),
    (
        "明日は音楽の公演",
        &[634, 304, 253, 854, 601, 240, 688, 841],
    ),
    // Private-use prompt tags and U+3000 inside a prompt.
    (
        "\u{EE02}前の文\u{3000}です\u{EE00}ア\u{EE01}",
        &[
            172, 120, 204, 480, 240, 679, 567, 246, 255, 172, 120, 202, 298, 172, 120, 203,
        ],
    ),
    // Byte fallback: 𠮷 (U+20BB7) is not in the vocabulary; 鬱 and 蒼 are.
    (
        "鬱蒼とした\u{20BB7}野家",
        &[2877, 3156, 247, 244, 249, 174, 234, 110, 119, 757, 561],
    ),
    // Byte fallback: a regional-indicator flag; 😀 is one token.
    (
        "絵文字😀と🇯🇵",
        &[1490, 679, 1112, 5247, 247, 4786, 111, 4786, 117],
    ),
    // Byte fallback: a supplementary private-use character and U+E000.
    (
        "\u{F0000}私用面\u{E000}",
        &[176, 112, 202, 202, 607, 393, 648, 4040, 202],
    ),
    // Bytes without a vocabulary entry (space, LF, CR) are dropped; TAB is kept.
    ("a b\nc\r\td", &[68, 69, 70, 185, 71]),
    (
        "Hello, World! 123",
        &[43, 72, 79, 79, 82, 15, 58, 82, 85, 79, 71, 4, 20, 21, 22],
    ),
    // Special-token spellings are plain text.
    ("</s><s>", &[31, 18, 86, 33, 31, 86, 33]),
    ("", &[]),
];

#[test]
fn matches_reference_ids() {
    let rt = support::load("xsmall", 1, KernelChoice::Scalar);
    for (text, want) in CASES {
        assert_eq!(rt.encode(text), *want, "{text:?}");
    }
}

#[test]
fn small_shares_the_vocabulary() {
    let rt = support::load("small", 1, KernelChoice::Scalar);
    for (text, want) in CASES {
        assert_eq!(rt.encode(text), *want, "{text:?}");
    }
}
