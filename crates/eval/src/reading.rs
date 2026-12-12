//! UD Japanese GSD: CoNLL-U parsing and the typed-reading rebuild.
//!
//! Each token's MISC column carries `UnidicInfo`, a comma-separated record
//! whose first five fields are lForm, lemma, orth, orthBase and pron. The
//! reading the user types is rebuilt by rule:
//!
//! - a token written only in kana is typed as written (normalised to hiragana);
//! - a token whose surface equals its base form (uninflected) is typed as its
//!   lForm;
//! - an inflected token is typed as the lForm stem (lForm without the
//!   base form's trailing kana) plus the surface's trailing kana;
//! - a token made only of typable punctuation is typed as that punctuation.
//!
//! The rebuilt reading is cross-checked against pron, which writes ー for
//! long vowels and ワ/エ/オ for the particles は/へ/を. A sentence with any token
//! that fails is excluded whole and counted under the first failing reason.

use crate::keys;

/// Why a sentence was excluded. The order is the report order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Exclusion {
    /// A token without `UnidicInfo`, lForm or pron.
    MissingReading,
    /// A token containing digits.
    Digits,
    /// A token containing Latin letters.
    Latin,
    /// A token containing a symbol the composer cannot type.
    Symbol,
    /// A rebuilt reading containing something other than kana.
    NonKanaReading,
    /// An inflected token whose lForm does not end with its base form's kana.
    StemMismatch,
    /// A rebuilt reading that disagrees with pron.
    PronMismatch,
    /// A reading character the keystroke generator cannot type.
    Untypable,
}

impl Exclusion {
    pub const ALL: [Exclusion; 8] = [
        Exclusion::MissingReading,
        Exclusion::Digits,
        Exclusion::Latin,
        Exclusion::Symbol,
        Exclusion::NonKanaReading,
        Exclusion::StemMismatch,
        Exclusion::PronMismatch,
        Exclusion::Untypable,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Exclusion::MissingReading => "missing-reading",
            Exclusion::Digits => "digits",
            Exclusion::Latin => "latin",
            Exclusion::Symbol => "symbol",
            Exclusion::NonKanaReading => "non-kana-reading",
            Exclusion::StemMismatch => "stem-mismatch",
            Exclusion::PronMismatch => "pron-mismatch",
            Exclusion::Untypable => "untypable",
        }
    }

    pub fn index(self) -> usize {
        Exclusion::ALL.iter().position(|e| *e == self).unwrap_or(0)
    }
}

/// The UniDic fields used by the rebuild.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unidic {
    pub lform: String,
    pub lemma: String,
    pub orth: String,
    pub orth_base: String,
    pub pron: String,
}

/// One syntactic word of a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub form: String,
    pub unidic: Option<Unidic>,
    /// `BunsetuBILabel=B`: the token starts a bunsetsu.
    pub bunsetsu_begin: bool,
}

/// One sentence of a CoNLL-U file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence {
    pub sent_id: String,
    pub text: String,
    pub tokens: Vec<Token>,
}

impl Sentence {
    /// Gold text: the concatenation of the token forms.
    pub fn gold(&self) -> String {
        self.tokens.iter().map(|t| t.form.as_str()).collect()
    }

    pub fn bunsetsu(&self) -> usize {
        self.tokens.iter().filter(|t| t.bunsetsu_begin).count()
    }
}

/// Splits one comma-separated record; a field in double quotes may contain
/// commas, and `""` inside quotes is one quote.
pub fn split_csv(s: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut chars = s.chars().peekable();
    let mut quoted = false;
    let mut at_start = true;
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    quoted = false;
                }
            } else {
                cur.push(c);
            }
            continue;
        }
        match c {
            '"' if at_start => {
                quoted = true;
                at_start = false;
            }
            ',' => {
                fields.push(std::mem::take(&mut cur));
                at_start = true;
            }
            _ => {
                cur.push(c);
                at_start = false;
            }
        }
    }
    fields.push(cur);
    fields
}

fn parse_unidic(value: &str) -> Option<Unidic> {
    let f = split_csv(value);
    if f.len() < 5 {
        return None;
    }
    Some(Unidic {
        lform: f[0].clone(),
        lemma: f[1].clone(),
        orth: f[2].clone(),
        orth_base: f[3].clone(),
        pron: f[4].clone(),
    })
}

/// Parses a CoNLL-U document. Multiword-token ranges and empty nodes are
/// skipped; `# sent_id` and `# text` comments name the sentence.
pub fn parse_conllu(text: &str) -> anyhow::Result<Vec<Sentence>> {
    let mut out = Vec::new();
    let mut cur: Option<Sentence> = None;
    let finish = |cur: &mut Option<Sentence>, out: &mut Vec<Sentence>| {
        if let Some(s) = cur.take().filter(|s| !s.tokens.is_empty()) {
            out.push(s);
        }
    };
    for (lineno, line) in text.lines().enumerate() {
        let line = line.strip_prefix('\u{feff}').unwrap_or(line);
        if line.trim().is_empty() {
            finish(&mut cur, &mut out);
            continue;
        }
        if let Some(c) = line.strip_prefix('#') {
            let c = c.trim_start();
            let s = cur.get_or_insert_with(|| Sentence {
                sent_id: String::new(),
                text: String::new(),
                tokens: Vec::new(),
            });
            if let Some(v) = c.strip_prefix("sent_id =") {
                s.sent_id = v.trim().to_string();
            } else if let Some(v) = c.strip_prefix("text =") {
                s.text = v.trim().to_string();
            }
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() != 10 {
            anyhow::bail!("CoNLL-U line {}: expected 10 columns, found {}", lineno + 1, cols.len());
        }
        if cols[0].contains('-') || cols[0].contains('.') {
            continue;
        }
        let mut unidic = None;
        let mut bunsetsu_begin = false;
        for kv in cols[9].split('|') {
            if let Some(v) = kv.strip_prefix("UnidicInfo=") {
                unidic = parse_unidic(v);
            } else if kv == "BunsetuBILabel=B" {
                bunsetsu_begin = true;
            }
        }
        let s = cur.get_or_insert_with(|| Sentence {
            sent_id: String::new(),
            text: String::new(),
            tokens: Vec::new(),
        });
        s.tokens.push(Token { form: cols[1].to_string(), unidic, bunsetsu_begin });
    }
    finish(&mut cur, &mut out);
    Ok(out)
}

fn is_kana(c: char) -> bool {
    matches!(c, 'ぁ'..='ゖ' | 'ァ'..='ヶ' | 'ー')
}

fn is_kanji(c: char) -> bool {
    matches!(c, '\u{4e00}'..='\u{9fff}' | '\u{3400}'..='\u{4dbf}' | '\u{f900}'..='\u{faff}' | '々' | '〆' | 'ヶ')
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit() || ('０'..='９').contains(&c)
}

fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic() || ('Ａ'..='Ｚ').contains(&c) || ('ａ'..='ｚ').contains(&c)
}

fn usable(field: &str) -> bool {
    !field.is_empty() && field != "*"
}

/// The trailing kana of `s` (its okurigana).
fn trailing_kana(s: &str) -> &str {
    let start = s
        .char_indices()
        .rev()
        .take_while(|(_, c)| is_kana(*c))
        .last()
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    &s[start..]
}

/// Whether a rebuilt hiragana reading agrees with UniDic's pron (katakana,
/// ー for long vowels, ワ/エ/オ for the particles は/へ/を, ズ/ジ for づ/ぢ).
pub fn pron_agrees(reading: &str, pron: &str) -> bool {
    let r: Vec<char> = reading.chars().collect();
    let p: Vec<char> = keys::to_hiragana(pron).chars().collect();
    if r.len() != p.len() {
        return false;
    }
    r.iter().zip(p.iter()).all(|(&a, &b)| {
        a == b
            || matches!((a, b), ('は', 'わ') | ('へ', 'え') | ('を', 'お') | ('づ', 'ず') | ('ぢ', 'じ'))
            || (b == 'ー' && matches!(a, 'あ' | 'い' | 'う' | 'え' | 'お' | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ'))
    })
}

/// Rebuilds the normalised (hiragana) reading of one token.
pub fn rebuild_token(token: &Token) -> Result<String, Exclusion> {
    let form = keys::widen(&token.form);
    if form.is_empty() {
        return Err(Exclusion::MissingReading);
    }
    // Punctuation only: typed as the composer maps it.
    if form.chars().all(|c| keys::typed_symbol(c).is_some()) {
        return Ok(keys::normalize(&form));
    }
    if form.chars().any(is_digit) {
        return Err(Exclusion::Digits);
    }
    if form.chars().any(is_latin) {
        return Err(Exclusion::Latin);
    }
    if form.chars().any(|c| !is_kana(c) && !is_kanji(c)) {
        return Err(Exclusion::Symbol);
    }
    let u = token.unidic.as_ref().ok_or(Exclusion::MissingReading)?;
    let reading = if form.chars().all(is_kana) {
        keys::normalize(&form)
    } else {
        if !usable(&u.lform) {
            return Err(Exclusion::MissingReading);
        }
        let lform = keys::to_hiragana(&keys::widen(&u.lform));
        if u.orth == u.orth_base {
            lform
        } else {
            // lForm is the base form's reading: drop the base form's
            // okurigana (from orthBase, else from the lemma) and add the
            // surface's.
            let stem = [u.orth_base.as_str(), u.lemma.as_str()]
                .iter()
                .map(|b| keys::to_hiragana(trailing_kana(b)))
                .find(|tail| lform.ends_with(tail.as_str()))
                .map(|tail| lform[..lform.len() - tail.len()].to_string())
                .ok_or(Exclusion::StemMismatch)?;
            format!("{stem}{}", keys::to_hiragana(trailing_kana(&form)))
        }
    };
    if reading.is_empty() || !reading.chars().all(is_kana) {
        return Err(Exclusion::NonKanaReading);
    }
    if !usable(&u.pron) {
        return Err(Exclusion::MissingReading);
    }
    if !pron_agrees(&reading, &u.pron) {
        return Err(Exclusion::PronMismatch);
    }
    Ok(reading)
}

/// Rebuilds every token's reading, or the first failing token's reason.
pub fn rebuild(sentence: &Sentence) -> Result<Vec<String>, Exclusion> {
    sentence.tokens.iter().map(rebuild_token).collect()
}

/// The sentence's full reading (token readings concatenated).
pub fn rebuild_text(sentence: &Sentence) -> Result<String, Exclusion> {
    rebuild(sentence).map(|r| r.concat())
}
