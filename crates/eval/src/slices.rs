//! `--slices` (INTENT E3, E4, N6): context-bearing accuracy and the
//! character-class item slices.
//!
//! Every count comes from the quality pass's own judgments
//! ([`crate::conversion::judge_ajimee_items`],
//! [`crate::conversion::judge_mozc_rows`]): nothing is converted again.
//!
//! - `context-bearing exact match: <a>/<b> (<p>%)`: the judged (typable)
//!   AJIMEE items with a non-empty `context_text`, and of those the ones
//!   counted in `ajimee exact match`.
//! - `slice <name>: ajimee <a>/<b>, mozc <c>/<d>`: `<b>` judged AJIMEE items
//!   of which one `expected_output` is a member, `<a>` of those with an exact
//!   match; `<d>` judged Mozc `Conversion Expected` rows whose `value` is a
//!   member (the other commands have no expected output: `Conversion Match`
//!   has a pattern, `Conversion Not Match` a forbidden one), `<c>` of those
//!   that pass. `slice <name>: not exercised (0 items)` when `<b>` and `<d>`
//!   are both 0.
//!
//! Membership is by expected output only ([`member`]), by character class:
//!
//! - `numbers`: an ASCII digit, a full-width digit (０-９) or a kanji numeral
//!   (〇一二三四五六七八九十百千万億兆);
//! - `english-spellings`: an ASCII or full-width Latin letter;
//! - `long-vowels`: the long-vowel mark ー;
//! - `katakana`: a katakana letter (U+30A1–U+30FA);
//! - `width`: a full-width ASCII letter or digit (０-９, Ａ-Ｚ, ａ-ｚ).
//!
//! The slices that read the earlier dictionary's data (`release-phrases`,
//! `greeting-phrases`, `casual-phrases`, `katakana-names` and one slice per
//! dropped table of INTENT E4) existed only for the M008 measurement runs
//! and were removed with the old converter in M008 T011 (INTENT E8); the
//! reports that print them (`eval/baseline/m008-previous.txt`,
//! `eval/baseline/m008-mitsume.txt`) are read-only records.

use crate::corpus::ajimee::AjimeeItem;
use crate::corpus::mozc::MozcRow;
use crate::report::{self, Section};

/// The slices, in report order.
pub const SLICES: [&str; 5] = ["numbers", "english-spellings", "long-vowels", "katakana", "width"];

fn is_kanji_numeral(c: char) -> bool {
    "〇一二三四五六七八九十百千万億兆".contains(c)
}

fn is_fullwidth_alnum(c: char) -> bool {
    matches!(c, '０'..='９' | 'Ａ'..='Ｚ' | 'ａ'..='ｚ')
}

/// Whether the expected output `expected` is a member of slice `name`
/// ([`SLICES`]; the rules in the module documentation); false for any other
/// name.
pub fn member(name: &str, expected: &str) -> bool {
    match name {
        "numbers" => expected.chars().any(|c| c.is_ascii_digit() || matches!(c, '０'..='９') || is_kanji_numeral(c)),
        "english-spellings" => expected.chars().any(|c| c.is_ascii_alphabetic() || matches!(c, 'Ａ'..='Ｚ' | 'ａ'..='ｚ')),
        "long-vowels" => expected.contains('ー'),
        "katakana" => expected.chars().any(|c| ('\u{30A1}'..='\u{30FA}').contains(&c)),
        "width" => expected.chars().any(is_fullwidth_alnum),
        _ => false,
    }
}

/// `context-bearing exact match: <a>/<b> (<p>%)` over `items` and their
/// verdicts (`None` untypable, `Some(exact)`).
pub fn context_line(items: &[AjimeeItem], verdicts: &[Option<bool>]) -> String {
    let (mut a, mut b) = (0u64, 0u64);
    for (item, v) in items.iter().zip(verdicts) {
        if let Some(exact) = v
            && !item.context.is_empty()
        {
            b += 1;
            a += u64::from(*exact);
        }
    }
    format!("context-bearing exact match: {a}/{b} ({}%)", report::pct(a, b))
}

/// The line of slice `name`.
pub fn slice_line(
    name: &str,
    items: &[AjimeeItem],
    ajimee: &[Option<bool>],
    rows: &[MozcRow],
    mozc: &[Option<bool>],
) -> String {
    let (mut a, mut b, mut c, mut d) = (0u64, 0u64, 0u64, 0u64);
    for (item, v) in items.iter().zip(ajimee) {
        if let Some(exact) = v
            && item.expected.iter().any(|e| member(name, e))
        {
            b += 1;
            a += u64::from(*exact);
        }
    }
    for (row, v) in rows.iter().zip(mozc) {
        if let Some(pass) = v
            && row.command == "Conversion Expected"
            && member(name, &row.value)
        {
            d += 1;
            c += u64::from(*pass);
        }
    }
    if b == 0 && d == 0 {
        format!("slice {name}: not exercised (0 items)")
    } else {
        format!("slice {name}: ajimee {a}/{b}, mozc {c}/{d}")
    }
}

/// The `== slices ==` section: the context-bearing line, then one line per
/// slice of [`SLICES`], in order.
pub fn section(items: &[AjimeeItem], ajimee: &[Option<bool>], rows: &[MozcRow], mozc: &[Option<bool>]) -> Section {
    let mut s = Section::new("slices");
    s.line(context_line(items, ajimee));
    for name in SLICES {
        s.line(slice_line(name, items, ajimee, rows, mozc));
    }
    s
}
