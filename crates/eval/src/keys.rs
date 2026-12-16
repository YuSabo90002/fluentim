//! Kana normalisation and the kana → romaji keystroke generator.
//!
//! Readings are first normalised to what the user would see in the preedit:
//! half-width forms are widened, katakana become hiragana (the long-vowel mark
//! ー is kept), and ASCII punctuation becomes the character the composer
//! produces for that key (`,` → 、, `.` → 。, `-` → ー, ...). The generator then
//! spells each kana unit with romaji keys: ん is `nn` unless a consonant key
//! follows, っ doubles the next consonant (or is `xtu` when no consonant
//! follows), small kana that do not combine are typed with an `x` prefix.
//! Every generated line is checked by feeding it through the composer the IME
//! uses, fluentim's own [`fluentim_input::kana::Composer`] ([`round_trip`]).

use fluentim_input::kana::Composer;

/// Half-width katakana U+FF66..=U+FF9D, widened, in code point order.
const HALF_KATAKANA: &str = "ヲァィゥェォャュョッーアイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワン";

/// Punctuation and symbols: (character found in text, character the composer
/// produces, keys that produce it). The first column may repeat; the second
/// column is what a normalised reading contains.
const SYMBOLS: &[(char, char, &str)] = &[
    ('、', '、', ","),
    (',', '、', ","),
    ('，', '、', ","),
    ('。', '。', "."),
    ('.', '。', "."),
    ('．', '。', "."),
    ('「', '「', "["),
    ('[', '「', "["),
    ('」', '」', "]"),
    (']', '」', "]"),
    ('『', '『', "z["),
    ('』', '』', "z]"),
    ('！', '！', "!"),
    ('!', '！', "!"),
    ('？', '？', "?"),
    ('?', '？', "?"),
    ('〜', '〜', "~"),
    ('~', '〜', "~"),
    ('～', '〜', "~"),
    ('・', '・', "/"),
    ('/', '・', "/"),
    ('ー', 'ー', "-"),
    ('-', 'ー', "-"),
    ('…', '…', "z."),
    ('‥', '‥', "z,"),
];

/// Two-kana units typed with one romaji syllable.
const COMBINED: &[(&str, &str)] = &[
    ("きゃ", "kya"), ("きゅ", "kyu"), ("きょ", "kyo"), ("きぇ", "kye"), ("きぃ", "kyi"),
    ("ぎゃ", "gya"), ("ぎゅ", "gyu"), ("ぎょ", "gyo"), ("ぎぇ", "gye"), ("ぎぃ", "gyi"),
    ("しゃ", "sha"), ("しゅ", "shu"), ("しょ", "sho"), ("しぇ", "she"), ("しぃ", "syi"),
    ("じゃ", "ja"), ("じゅ", "ju"), ("じょ", "jo"), ("じぇ", "je"), ("じぃ", "zyi"),
    ("ちゃ", "cha"), ("ちゅ", "chu"), ("ちょ", "cho"), ("ちぇ", "che"), ("ちぃ", "tyi"),
    ("ぢゃ", "dya"), ("ぢゅ", "dyu"), ("ぢょ", "dyo"), ("ぢぇ", "dye"), ("ぢぃ", "dyi"),
    ("にゃ", "nya"), ("にゅ", "nyu"), ("にょ", "nyo"), ("にぇ", "nye"), ("にぃ", "nyi"),
    ("ひゃ", "hya"), ("ひゅ", "hyu"), ("ひょ", "hyo"), ("ひぇ", "hye"), ("ひぃ", "hyi"),
    ("びゃ", "bya"), ("びゅ", "byu"), ("びょ", "byo"), ("びぇ", "bye"), ("びぃ", "byi"),
    ("ぴゃ", "pya"), ("ぴゅ", "pyu"), ("ぴょ", "pyo"), ("ぴぇ", "pye"), ("ぴぃ", "pyi"),
    ("みゃ", "mya"), ("みゅ", "myu"), ("みょ", "myo"), ("みぇ", "mye"), ("みぃ", "myi"),
    ("りゃ", "rya"), ("りゅ", "ryu"), ("りょ", "ryo"), ("りぇ", "rye"), ("りぃ", "ryi"),
    ("ふぁ", "fa"), ("ふぃ", "fi"), ("ふぇ", "fe"), ("ふぉ", "fo"), ("ふゅ", "fyu"),
    ("ゔぁ", "va"), ("ゔぃ", "vi"), ("ゔぇ", "ve"), ("ゔぉ", "vo"),
    ("てぃ", "thi"), ("てゅ", "thu"), ("でぃ", "dhi"), ("でゅ", "dhu"),
    ("とぅ", "twu"), ("どぅ", "dwu"),
    ("うぃ", "whi"), ("うぇ", "whe"), ("うぉ", "who"), ("いぇ", "ye"),
    ("つぁ", "tsa"), ("つぃ", "tsi"), ("つぇ", "tse"), ("つぉ", "tso"),
    ("くぁ", "kwa"), ("ぐぁ", "gwa"),
];

/// Single kana (other than ん and っ).
const SINGLE: &[(char, &str)] = &[
    ('あ', "a"), ('い', "i"), ('う', "u"), ('え', "e"), ('お', "o"),
    ('か', "ka"), ('き', "ki"), ('く', "ku"), ('け', "ke"), ('こ', "ko"),
    ('さ', "sa"), ('し', "shi"), ('す', "su"), ('せ', "se"), ('そ', "so"),
    ('た', "ta"), ('ち', "chi"), ('つ', "tsu"), ('て', "te"), ('と', "to"),
    ('な', "na"), ('に', "ni"), ('ぬ', "nu"), ('ね', "ne"), ('の', "no"),
    ('は', "ha"), ('ひ', "hi"), ('ふ', "fu"), ('へ', "he"), ('ほ', "ho"),
    ('ま', "ma"), ('み', "mi"), ('む', "mu"), ('め', "me"), ('も', "mo"),
    ('や', "ya"), ('ゆ', "yu"), ('よ', "yo"),
    ('ら', "ra"), ('り', "ri"), ('る', "ru"), ('れ', "re"), ('ろ', "ro"),
    ('わ', "wa"), ('を', "wo"),
    ('が', "ga"), ('ぎ', "gi"), ('ぐ', "gu"), ('げ', "ge"), ('ご', "go"),
    ('ざ', "za"), ('じ', "ji"), ('ず', "zu"), ('ぜ', "ze"), ('ぞ', "zo"),
    ('だ', "da"), ('ぢ', "di"), ('づ', "du"), ('で', "de"), ('ど', "do"),
    ('ば', "ba"), ('び', "bi"), ('ぶ', "bu"), ('べ', "be"), ('ぼ', "bo"),
    ('ぱ', "pa"), ('ぴ', "pi"), ('ぷ', "pu"), ('ぺ', "pe"), ('ぽ', "po"),
    ('ゔ', "vu"),
    ('ぁ', "xa"), ('ぃ', "xi"), ('ぅ', "xu"), ('ぇ', "xe"), ('ぉ', "xo"),
    ('ゃ', "xya"), ('ゅ', "xyu"), ('ょ', "xyo"), ('ゎ', "xwa"), ('ゕ', "xka"), ('ゖ', "xke"),
];

/// Consonant keys after which a single `n` still reads as ん
/// (`n` followed by a vowel, `y` or `n` would start another syllable).
const N_SAFE_BEFORE: &str = "bcdfghjklmpqrstvwxz";

/// Consonant keys the composer doubles into っ.
const DOUBLABLE: &str = "bcdfghjklmpqrstvwxyz";

/// Widens half-width katakana and punctuation (U+FF61..=U+FF9F), combining
/// the half-width voiced and semi-voiced marks with the preceding kana.
pub fn widen(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let code = c as u32;
        match code {
            0xFF61 => out.push('。'),
            0xFF62 => out.push('「'),
            0xFF63 => out.push('」'),
            0xFF64 => out.push('、'),
            0xFF65 => out.push('・'),
            0xFF66..=0xFF9D => {
                let idx = (code - 0xFF66) as usize;
                out.push(HALF_KATAKANA.chars().nth(idx).unwrap_or(c));
            }
            0xFF9E | 0xFF9F => {
                let voiced = code == 0xFF9E;
                match out.pop() {
                    Some(prev) => match add_mark(prev, voiced) {
                        Some(m) => out.push(m),
                        None => {
                            out.push(prev);
                            out.push(if voiced { '゛' } else { '゜' });
                        }
                    },
                    None => out.push(if voiced { '゛' } else { '゜' }),
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// The voiced (゛) or semi-voiced (゜) form of a full-width katakana.
fn add_mark(c: char, voiced: bool) -> Option<char> {
    const VOICEABLE: &str = "カキクケコサシスセソタチツテト";
    const HALF_VOICEABLE: &str = "ハヒフヘホ";
    if voiced {
        if c == 'ウ' {
            return Some('ヴ');
        }
        if VOICEABLE.contains(c) || HALF_VOICEABLE.contains(c) {
            return char::from_u32(c as u32 + 1);
        }
    } else if HALF_VOICEABLE.contains(c) {
        return char::from_u32(c as u32 + 2);
    }
    None
}

/// Katakana ァ..ヶ to hiragana ぁ..ゖ; everything else (including ー) unchanged.
pub fn to_hiragana(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
            _ => c,
        })
        .collect()
}

/// The character the composer produces for a punctuation or symbol found in
/// text, if it can be typed.
pub fn typed_symbol(c: char) -> Option<char> {
    SYMBOLS.iter().find(|(from, _, _)| *from == c).map(|(_, to, _)| *to)
}

/// Whether `c` is a hiragana the generator can type, ー, or a typed symbol.
pub fn is_typable(c: char) -> bool {
    c == 'ん'
        || c == 'っ'
        || SINGLE.iter().any(|(k, _)| *k == c)
        || SYMBOLS.iter().any(|(_, to, _)| *to == c)
}

/// Normalises text to the hiragana reading a user would type: widen
/// half-width forms, katakana → hiragana (ー kept), punctuation → the
/// composer's output for its key. Characters that cannot be typed are kept
/// as they are (the generator then rejects them).
pub fn normalize(s: &str) -> String {
    to_hiragana(&widen(s))
        .chars()
        .map(|c| typed_symbol(c).unwrap_or(c))
        .collect()
}

/// One kana unit and the token it belongs to.
struct Unit {
    text: String,
    token: usize,
}

/// A character the generator cannot type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Untypable(pub char);

impl std::fmt::Display for Untypable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "cannot type {:?} (U+{:04X})", self.0, self.0 as u32)
    }
}

impl std::error::Error for Untypable {}

/// Splits normalised readings into kana units, longest match first, never
/// across token boundaries.
fn units(readings: &[&str]) -> Result<Vec<Unit>, Untypable> {
    let mut out = Vec::new();
    for (token, reading) in readings.iter().enumerate() {
        let chars: Vec<char> = reading.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if i + 1 < chars.len() {
                let pair: String = chars[i..i + 2].iter().collect();
                if COMBINED.iter().any(|(k, _)| *k == pair) {
                    out.push(Unit { text: pair, token });
                    i += 2;
                    continue;
                }
            }
            if !is_typable(chars[i]) {
                return Err(Untypable(chars[i]));
            }
            out.push(Unit { text: chars[i].to_string(), token });
            i += 1;
        }
    }
    Ok(out)
}

/// The keys of a unit without context (ん and っ are resolved by the caller).
fn base_keys(unit: &str) -> Option<&'static str> {
    if let Some((_, k)) = COMBINED.iter().find(|(kana, _)| *kana == unit) {
        return Some(k);
    }
    let mut chars = unit.chars();
    let c = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    SINGLE
        .iter()
        .find(|(k, _)| *k == c)
        .map(|(_, v)| *v)
        .or_else(|| SYMBOLS.iter().find(|(_, to, _)| *to == c).map(|(_, _, k)| *k))
}

/// Romaji keys for a sequence of token readings (already normalised), with the
/// byte end of each token's keys. Tokens with an empty reading get an empty
/// key range.
pub fn romanize_tokens(readings: &[&str]) -> Result<(String, Vec<usize>), Untypable> {
    let units = units(readings)?;
    // Resolve right to left so ん and っ can look at the following keys.
    let mut keys: Vec<String> = vec![String::new(); units.len()];
    for i in (0..units.len()).rev() {
        let next_first = keys.get(i + 1).and_then(|k| k.chars().next());
        let next_is_kana = units
            .get(i + 1)
            .map(|u| !u.text.chars().any(|c| SYMBOLS.iter().any(|(_, to, _)| *to == c)))
            .unwrap_or(false);
        keys[i] = match units[i].text.as_str() {
            "ん" => match next_first {
                Some(c) if N_SAFE_BEFORE.contains(c) => "n".to_string(),
                _ => "nn".to_string(),
            },
            "っ" => match next_first {
                Some(c) if next_is_kana && DOUBLABLE.contains(c) => c.to_string(),
                _ => "xtu".to_string(),
            },
            u => match base_keys(u) {
                Some(k) => k.to_string(),
                None => return Err(Untypable(u.chars().next().unwrap_or('\u{fffd}'))),
            },
        };
    }
    let mut out = String::new();
    let mut ends = Vec::with_capacity(readings.len());
    let mut next_unit = 0;
    for token in 0..readings.len() {
        while next_unit < units.len() && units[next_unit].token == token {
            out.push_str(&keys[next_unit]);
            next_unit += 1;
        }
        ends.push(out.len());
    }
    Ok((out, ends))
}

/// Romaji keys for one normalised reading.
pub fn romanize(reading: &str) -> Result<String, Untypable> {
    romanize_tokens(&[reading]).map(|(k, _)| k)
}

/// Feeds `keys` through the composer the IME uses (one `push` per key, then
/// `flush`) and returns the composed kana.
pub fn compose(keys: &str) -> String {
    let mut c = Composer::new();
    for ch in keys.chars() {
        c.push(ch);
    }
    c.flush();
    c.kana().to_string()
}

/// Whether `keys` compose back to exactly `reading`.
pub fn round_trip(keys: &str, reading: &str) -> bool {
    compose(keys) == reading
}
