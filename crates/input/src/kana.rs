//! fluentim's own romaji -> hiragana composer.
//!
//! The table is data: [`ROWS`] holds the rows of the common default romaji table
//! (Hepburn and Kunrei spellings, `x`/`l` small kana, `nn`/`n'`/`xn` for ん, the
//! symbol rows), and [`table`] adds the generated rows: a lone `n` (ん), a doubled
//! consonant (っ, carrying the consonant) and `n` + consonant (ん, carrying the
//! consonant). A later row with the same input replaces an earlier one.
//!
//! Composition rules, applied after every key (keys are lowercased first and collect
//! in [`Composer::pending`]):
//!
//! - `pending` that some row's input continues (a proper prefix) waits for more keys;
//! - `pending` equal to a row's input emits the row's output and becomes the row's
//!   carried keys (`tt` -> っ, carrying `t`);
//! - otherwise the longest leading part of `pending` that is a row's input emits its
//!   output, and its carry plus the rest stay (`n1` -> ん, `1`); with no such part the
//!   first character is emitted as typed (digits, `'`, letters without a row).
//!
//! The case of the keys counts in one place only: a capital that marks an English
//! letter does not take the consonant of the Japanese after it. After a capital `X`, a
//! lowercase consonant starts anew (`Xni` -> `x` + に, not んい; `Xkara` -> `x` + から),
//! and a capital `N` before a lowercase `n` is ん alone, as before other consonants
//! (`Nni` -> んに, not んい). `xn`, `XN` and `nn` are ん as in the table.
//!
//! [`Composer::flush`] resolves the same way, except that a `pending` that only waits
//! is emitted as typed (`ky`). After a digit key, a 。 or 、 between two digits
//! becomes `.` or `,` (`5.5`, `1,000`); elsewhere they stay (`5。`).

use std::collections::BTreeMap;
use std::ops::Bound;
use std::sync::OnceLock;

/// (input, output) rows of the default table.
const ROWS: &[(&str, &str)] = &[
    ("a", "あ"), ("i", "い"), ("u", "う"), ("e", "え"), ("o", "お"),
    ("ka", "か"), ("ki", "き"), ("ku", "く"), ("ke", "け"), ("ko", "こ"),
    ("sa", "さ"), ("si", "し"), ("shi", "し"), ("su", "す"), ("se", "せ"), ("so", "そ"),
    ("ta", "た"), ("ti", "ち"), ("chi", "ち"), ("tu", "つ"), ("tsu", "つ"), ("te", "て"), ("to", "と"),
    ("na", "な"), ("ni", "に"), ("nu", "ぬ"), ("ne", "ね"), ("no", "の"),
    ("ha", "は"), ("hi", "ひ"), ("hu", "ふ"), ("fu", "ふ"), ("he", "へ"), ("ho", "ほ"),
    ("ma", "ま"), ("mi", "み"), ("mu", "む"), ("me", "め"), ("mo", "も"),
    ("ya", "や"), ("yu", "ゆ"), ("yo", "よ"), ("ye", "いぇ"), ("yi", "い"),
    ("ra", "ら"), ("ri", "り"), ("ru", "る"), ("re", "れ"), ("ro", "ろ"),
    ("wa", "わ"), ("wi", "うぃ"), ("wu", "う"), ("we", "うぇ"), ("wo", "を"),
    ("ga", "が"), ("gi", "ぎ"), ("gu", "ぐ"), ("ge", "げ"), ("go", "ご"),
    ("za", "ざ"), ("zi", "じ"), ("ji", "じ"), ("zu", "ず"), ("ze", "ぜ"), ("zo", "ぞ"),
    ("da", "だ"), ("di", "ぢ"), ("du", "づ"), ("de", "で"), ("do", "ど"),
    ("ba", "ば"), ("bi", "び"), ("bu", "ぶ"), ("be", "べ"), ("bo", "ぼ"),
    ("pa", "ぱ"), ("pi", "ぴ"), ("pu", "ぷ"), ("pe", "ぺ"), ("po", "ぽ"),
    ("va", "ゔぁ"), ("vi", "ゔぃ"), ("vu", "ゔ"), ("ve", "ゔぇ"), ("vo", "ゔぉ"),
    // Yōon
    ("kya", "きゃ"), ("kyi", "きぃ"), ("kyu", "きゅ"), ("kye", "きぇ"), ("kyo", "きょ"),
    ("gya", "ぎゃ"), ("gyi", "ぎぃ"), ("gyu", "ぎゅ"), ("gye", "ぎぇ"), ("gyo", "ぎょ"),
    ("sya", "しゃ"), ("syi", "しぃ"), ("syu", "しゅ"), ("sye", "しぇ"), ("syo", "しょ"),
    ("sha", "しゃ"), ("shu", "しゅ"), ("she", "しぇ"), ("sho", "しょ"),
    ("zya", "じゃ"), ("zyi", "じぃ"), ("zyu", "じゅ"), ("zye", "じぇ"), ("zyo", "じょ"),
    ("ja", "じゃ"), ("ju", "じゅ"), ("je", "じぇ"), ("jo", "じょ"),
    ("jya", "じゃ"), ("jyi", "じぃ"), ("jyu", "じゅ"), ("jye", "じぇ"), ("jyo", "じょ"),
    ("tya", "ちゃ"), ("tyi", "ちぃ"), ("tyu", "ちゅ"), ("tye", "ちぇ"), ("tyo", "ちょ"),
    ("cha", "ちゃ"), ("chu", "ちゅ"), ("che", "ちぇ"), ("cho", "ちょ"),
    ("cya", "ちゃ"), ("cyi", "ちぃ"), ("cyu", "ちゅ"), ("cye", "ちぇ"), ("cyo", "ちょ"),
    ("dya", "ぢゃ"), ("dyi", "ぢぃ"), ("dyu", "ぢゅ"), ("dye", "ぢぇ"), ("dyo", "ぢょ"),
    ("nya", "にゃ"), ("nyi", "にぃ"), ("nyu", "にゅ"), ("nye", "にぇ"), ("nyo", "にょ"),
    ("hya", "ひゃ"), ("hyi", "ひぃ"), ("hyu", "ひゅ"), ("hye", "ひぇ"), ("hyo", "ひょ"),
    ("bya", "びゃ"), ("byi", "びぃ"), ("byu", "びゅ"), ("bye", "びぇ"), ("byo", "びょ"),
    ("pya", "ぴゃ"), ("pyi", "ぴぃ"), ("pyu", "ぴゅ"), ("pye", "ぴぇ"), ("pyo", "ぴょ"),
    ("mya", "みゃ"), ("myi", "みぃ"), ("myu", "みゅ"), ("mye", "みぇ"), ("myo", "みょ"),
    ("rya", "りゃ"), ("ryi", "りぃ"), ("ryu", "りゅ"), ("rye", "りぇ"), ("ryo", "りょ"),
    ("fa", "ふぁ"), ("fi", "ふぃ"), ("fe", "ふぇ"), ("fo", "ふぉ"),
    ("fya", "ふゃ"), ("fyu", "ふゅ"), ("fyo", "ふょ"),
    ("tsa", "つぁ"), ("tsi", "つぃ"), ("tse", "つぇ"), ("tso", "つぉ"),
    ("thi", "てぃ"), ("thu", "てゅ"), ("dhi", "でぃ"), ("dhu", "でゅ"),
    ("twu", "とぅ"), ("dwu", "どぅ"), ("whi", "うぃ"), ("whe", "うぇ"), ("who", "うぉ"),
    ("qa", "くぁ"), ("qi", "くぃ"), ("qu", "くぅ"), ("qe", "くぇ"), ("qo", "くぉ"), ("kwa", "くぁ"),
    ("gwa", "ぐぁ"),
    // Small kana
    ("xa", "ぁ"), ("xi", "ぃ"), ("xu", "ぅ"), ("xe", "ぇ"), ("xo", "ぉ"),
    ("la", "ぁ"), ("li", "ぃ"), ("lu", "ぅ"), ("le", "ぇ"), ("lo", "ぉ"),
    ("xya", "ゃ"), ("xyu", "ゅ"), ("xyo", "ょ"), ("lya", "ゃ"), ("lyu", "ゅ"), ("lyo", "ょ"),
    ("xtu", "っ"), ("xtsu", "っ"), ("ltu", "っ"), ("ltsu", "っ"),
    ("xwa", "ゎ"), ("lwa", "ゎ"), ("xka", "ゕ"), ("xke", "ゖ"),
    // ん
    ("nn", "ん"), ("n'", "ん"), ("xn", "ん"),
    // Symbols
    ("-", "ー"), (",", "、"), (".", "。"), ("[", "「"), ("]", "」"),
    ("~", "〜"), ("/", "・"), ("z/", "・"), ("z.", "…"), ("z,", "‥"),
    ("zh", "←"), ("zj", "↓"), ("zk", "↑"), ("zl", "→"), ("z-", "〜"), ("z[", "『"), ("z]", "』"),
    ("!", "！"), ("?", "？"),
];

/// Consonants whose doubling types っ and carries the consonant (`kk`).
const DOUBLED: &str = "bcdfghjklmpqrstvwxyz";

/// Consonants after which `n` types ん and carries the consonant (`nk`; not `ny`).
const AFTER_N: &str = "bcdfghjklmpqrstvwxz";

/// The table: input -> (output, carried keys), the default rows plus the generated
/// ones, later rows replacing earlier ones with the same input.
fn table() -> &'static BTreeMap<String, (String, String)> {
    static TABLE: OnceLock<BTreeMap<String, (String, String)>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut rows: Vec<(String, String, String)> =
            ROWS.iter().map(|&(i, o)| (i.to_string(), o.to_string(), String::new())).collect();
        rows.push(("n".into(), "ん".into(), String::new()));
        rows.extend(DOUBLED.chars().map(|c| (format!("{c}{c}"), "っ".into(), c.to_string())));
        rows.extend(AFTER_N.chars().map(|c| (format!("n{c}"), "ん".into(), c.to_string())));
        let mut map = BTreeMap::new();
        for (input, output, carry) in rows {
            map.insert(input, (output, carry));
        }
        map
    })
}

/// Whether some row's input is longer than `keys` and starts with it.
fn continues(keys: &str) -> bool {
    table()
        .range::<str, _>((Bound::Excluded(keys), Bound::Unbounded))
        .next()
        .is_some_and(|(input, _)| input.starts_with(keys))
}

/// Whether the typed `key` starts anew after `pending`, a single key typed as a capital
/// (module docs).
fn splits_after_capital(pending: &str, key: char) -> bool {
    match pending {
        "x" => key.is_ascii_lowercase() && !"aiueo".contains(key),
        "n" => key == 'n',
        _ => false,
    }
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit() || ('０'..='９').contains(&c)
}

/// Incremental composer: feed keys, read the composed hiragana and the keys that do
/// not compose yet.
#[derive(Clone, Debug, Default)]
pub struct Composer {
    kana: String,
    pending: String,
    /// The first pending key was typed as a capital.
    capital: bool,
}

impl Composer {
    pub fn new() -> Composer {
        Composer::default()
    }

    /// Adds one key (lowercased) and composes what it completes.
    pub fn push(&mut self, key: char) {
        let capital = key.is_ascii_uppercase();
        if self.capital && splits_after_capital(&self.pending, key) {
            self.compose(true);
        }
        let key = key.to_ascii_lowercase();
        self.pending.push(key);
        self.compose(false);
        if self.pending.len() <= 1 {
            self.capital = capital && !self.pending.is_empty();
        }
        if is_digit(key) {
            self.digit_separator();
        }
    }

    pub fn push_str(&mut self, keys: &str) {
        keys.chars().for_each(|k| self.push(k));
    }

    /// Composes the keys still pending as if no key followed (`n` -> ん, `ky` -> `ky`).
    pub fn flush(&mut self) {
        self.compose(true);
    }

    pub fn kana(&self) -> &str {
        &self.kana
    }

    pub fn pending(&self) -> &str {
        &self.pending
    }

    /// Takes the kana composed so far, keeping the pending keys.
    pub fn take_kana(&mut self) -> String {
        std::mem::take(&mut self.kana)
    }

    /// Removes the last pending key; false when none is pending.
    pub fn pop(&mut self) -> bool {
        self.pending.pop().is_some()
    }

    fn compose(&mut self, at_end: bool) {
        let rows = table();
        while !self.pending.is_empty() {
            let waits = continues(&self.pending);
            if waits && !at_end {
                return;
            }
            if let Some((output, carry)) = rows.get(self.pending.as_str()) {
                self.kana.push_str(output);
                self.pending = carry.clone();
                continue;
            }
            if waits {
                // At the end, keys that only begin a row stay as typed.
                self.kana.push_str(&self.pending);
                self.pending.clear();
                return;
            }
            let head = self
                .pending
                .char_indices()
                .map(|(at, _)| at)
                .filter(|&at| at > 0)
                .rev()
                .find_map(|at| rows.get(&self.pending[..at]).map(|row| (at, row)));
            match head {
                Some((at, (output, carry))) => {
                    self.kana.push_str(output);
                    self.pending = format!("{carry}{}", &self.pending[at..]);
                }
                None => {
                    let first = self.pending.remove(0);
                    self.kana.push(first);
                }
            }
        }
    }

    /// Turns the 。 or 、 between the last two digits of `kana` into `.` or `,`.
    fn digit_separator(&mut self) {
        let tail: Vec<(usize, char)> = self.kana.char_indices().rev().take(3).collect();
        let [(_, last), (at, sep), (_, before)] = tail[..] else { return };
        if !is_digit(last) || !is_digit(before) {
            return;
        }
        let ascii = match sep {
            '。' => ".",
            '、' => ",",
            _ => return,
        };
        self.kana.replace_range(at..at + sep.len_utf8(), ascii);
    }
}

/// Keystrokes that compose to `text`, one self-contained group per character: each
/// group composes alone to its character and never joins the next one (ん is `nn`, っ
/// `xtu`, other kana the shortest row, characters without a row as themselves). Every
/// group boundary is a clean cut, so kana can be removed and inserted one at a time.
/// `None` when `text` has ASCII letters (romaji left as typed) or the groups do not
/// compose back to `text`.
pub fn canonical(text: &str) -> Option<String> {
    static REVERSE: OnceLock<BTreeMap<char, &'static str>> = OnceLock::new();
    let reverse = REVERSE.get_or_init(|| {
        let mut map: BTreeMap<char, &'static str> = BTreeMap::new();
        for &(input, output) in ROWS {
            let mut chars = output.chars();
            let (Some(c), None) = (chars.next(), chars.next()) else { continue };
            match map.get(&c) {
                Some(old) if old.len() <= input.len() => {}
                _ => {
                    map.insert(c, input);
                }
            }
        }
        map.insert('ん', "nn");
        map.insert('っ', "xtu");
        map
    });
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            return None;
        }
        match reverse.get(&c) {
            Some(keys) => out.push_str(keys),
            None => out.push(c),
        }
    }
    (to_hiragana(&out) == text).then_some(out)
}

/// The hiragana `keys` compose to, with the pending keys flushed.
pub fn to_hiragana(keys: &str) -> String {
    let mut c = Composer::new();
    c.push_str(keys);
    c.flush();
    c.kana().to_string()
}
