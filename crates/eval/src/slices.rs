//! `--slices` (INTENT E3, E4, N6): context-bearing accuracy and the item
//! slices of the sweet-engine lattice extras and dropped tables.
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
//! Membership is by expected output only ([`member`]):
//!
//! - `numbers`: an ASCII digit, a full-width digit (０-９) or a kanji numeral
//!   (〇一二三四五六七八九十百千万億兆);
//! - `english-spellings`: an ASCII or full-width Latin letter;
//! - `long-vowels`: the long-vowel mark ー;
//! - `release-phrases`: the release phrase surface of
//!   `crates/engine/src/converter/release_phrase.rs` (`SURFACE`, 出たね);
//! - `greeting-phrases`: a standard greeting surface of `greeting_extra` in
//!   `crates/engine/src/converter/extras.rs` (こんにちは, こんばんは);
//! - `casual-phrases`: a casual reading `casual_phrase` keeps as typed
//!   (`crates/engine/src/converter/extras.rs`: もうそろ, あーね, りょ);
//! - `katakana`: a katakana letter (U+30A1–U+30FA);
//! - `katakana-names`: a katakana name of `crates/engine/src/english.tsv`
//!   (a row's non-empty kana candidate, アマゾン);
//! - `width`: a full-width ASCII letter or digit (０-９, Ａ-Ｚ, ａ-ｚ);
//! - `compounds.tsv` (`crates/dictc/src/compounds.tsv`): a row's compound
//!   surface (its surfaces concatenated, 変換精度);
//! - `cost_adjustments.tsv` (`crates/dictc/src/cost_adjustments.tsv`),
//!   `vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv`
//!   (`crates/engine/src/`): a row's surface (second column);
//! - `emoji.tsv` (`crates/engine/src/emoji.tsv`): one of a row's emoji or
//!   kaomoji (second column, space-separated).
//!
//! "Contains" is a substring test; `#` lines and empty lines of the tables
//! are skipped. The tables and lists are the pinned files read at build time
//! (`include_str!`); these reads exist only for the M008 measurement runs and
//! are removed with the old converter (INTENT E8).

use std::sync::OnceLock;

use crate::corpus::ajimee::AjimeeItem;
use crate::corpus::mozc::MozcRow;
use crate::report::{self, Section};

/// The slices, in report order.
pub const SLICES: [&str; 15] = [
    "numbers",
    "english-spellings",
    "long-vowels",
    "release-phrases",
    "greeting-phrases",
    "casual-phrases",
    "katakana",
    "katakana-names",
    "width",
    "compounds.tsv",
    "cost_adjustments.tsv",
    "vrchat.tsv",
    "tech_terms.tsv",
    "net_slang.tsv",
    "emoji.tsv",
];

const EXTRAS_RS: &str = include_str!("../../engine/src/converter/extras.rs");
const RELEASE_PHRASE_RS: &str = include_str!("../../engine/src/converter/release_phrase.rs");
const ENGLISH_TSV: &str = include_str!("../../engine/src/english.tsv");
const COMPOUNDS_TSV: &str = include_str!("../../dictc/src/compounds.tsv");
const COST_ADJUSTMENTS_TSV: &str = include_str!("../../dictc/src/cost_adjustments.tsv");
const VRCHAT_TSV: &str = include_str!("../../engine/src/vrchat.tsv");
const TECH_TERMS_TSV: &str = include_str!("../../engine/src/tech_terms.tsv");
const NET_SLANG_TSV: &str = include_str!("../../engine/src/net_slang.tsv");
const EMOJI_TSV: &str = include_str!("../../engine/src/emoji.tsv");

/// The `("a", "b")` pairs of the Rust source `src` from the first `marker` to
/// the next `.into_iter()`.
fn quoted_pairs(src: &str, marker: &str) -> Vec<(String, String)> {
    let Some(at) = src.find(marker) else {
        return Vec::new();
    };
    let rest = &src[at..];
    let body = &rest[..rest.find(".into_iter()").unwrap_or(rest.len())];
    let quoted: Vec<&str> = body.split('"').skip(1).step_by(2).collect();
    quoted.chunks_exact(2).map(|p| (p[0].to_string(), p[1].to_string())).collect()
}

/// The data rows of a table: neither empty nor a `#` comment, split on tabs.
fn rows(tsv: &str) -> impl Iterator<Item = Vec<&str>> {
    tsv.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(|l| l.split('\t').collect())
}

/// Second column of every row.
fn second_column(tsv: &str) -> Vec<String> {
    rows(tsv).filter_map(|r| r.get(1).map(|s| s.to_string())).filter(|s| !s.is_empty()).collect()
}

/// The strings whose occurrence makes an expected output a member of the
/// string-list slice `name`; `None` for a character-class slice.
pub fn entries(name: &str) -> Option<&'static [String]> {
    static LISTS: OnceLock<Vec<(&'static str, Vec<String>)>> = OnceLock::new();
    let lists = LISTS.get_or_init(|| {
        let release = RELEASE_PHRASE_RS
            .split_once("SURFACE: &str = \"")
            .and_then(|(_, r)| r.split_once('"'))
            .map(|(s, _)| vec![s.to_string()])
            .unwrap_or_default();
        let greetings = quoted_pairs(EXTRAS_RS, "fn greeting_extra").into_iter().map(|(_, s)| s).collect();
        let casual = quoted_pairs(EXTRAS_RS, "fn casual_phrase(").into_iter().map(|(r, _)| r).collect();
        let names = rows(ENGLISH_TSV).filter_map(|r| r.get(1).map(|s| s.to_string())).filter(|s| !s.is_empty()).collect();
        let compounds = rows(COMPOUNDS_TSV)
            .filter(|r| r.len() >= 3)
            .map(|r| r[..r.len() - 1].iter().skip(1).step_by(2).copied().collect::<String>())
            .filter(|s| !s.is_empty())
            .collect();
        let emoji = rows(EMOJI_TSV)
            .filter_map(|r| r.get(1).map(|s| s.split(' ').filter(|e| !e.is_empty()).map(str::to_string).collect::<Vec<_>>()))
            .flatten()
            .collect();
        vec![
            ("release-phrases", release),
            ("greeting-phrases", greetings),
            ("casual-phrases", casual),
            ("katakana-names", names),
            ("compounds.tsv", compounds),
            ("cost_adjustments.tsv", second_column(COST_ADJUSTMENTS_TSV)),
            ("vrchat.tsv", second_column(VRCHAT_TSV)),
            ("tech_terms.tsv", second_column(TECH_TERMS_TSV)),
            ("net_slang.tsv", second_column(NET_SLANG_TSV)),
            ("emoji.tsv", emoji),
        ]
    });
    lists.iter().find(|(n, _)| *n == name).map(|(_, v)| v.as_slice())
}

fn is_kanji_numeral(c: char) -> bool {
    "〇一二三四五六七八九十百千万億兆".contains(c)
}

fn is_fullwidth_alnum(c: char) -> bool {
    matches!(c, '０'..='９' | 'Ａ'..='Ｚ' | 'ａ'..='ｚ')
}

/// Whether the expected output `expected` is a member of slice `name`
/// ([`SLICES`]; the rules in the module documentation).
pub fn member(name: &str, expected: &str) -> bool {
    match name {
        "numbers" => expected.chars().any(|c| c.is_ascii_digit() || matches!(c, '０'..='９') || is_kanji_numeral(c)),
        "english-spellings" => expected.chars().any(|c| c.is_ascii_alphabetic() || matches!(c, 'Ａ'..='Ｚ' | 'ａ'..='ｚ')),
        "long-vowels" => expected.contains('ー'),
        "katakana" => expected.chars().any(|c| ('\u{30A1}'..='\u{30FA}').contains(&c)),
        "width" => expected.chars().any(is_fullwidth_alnum),
        _ => entries(name).is_some_and(|list| list.iter().any(|e| expected.contains(e.as_str()))),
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
