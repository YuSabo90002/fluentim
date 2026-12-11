//! Report text: sections, fixed-format numbers.

/// A rate as a percentage with two decimals (`12.34`), rounded half up with
/// integer arithmetic; `0.00` when the denominator is 0.
pub fn pct(num: u64, den: u64) -> String {
    if den == 0 {
        return "0.00".to_string();
    }
    let num = num as u128;
    let den = den as u128;
    let basis = (num * 20000 + den) / (2 * den);
    format!("{}.{:02}", basis / 100, basis % 100)
}

/// One `== name ==` section and its lines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub lines: Vec<String>,
}

impl Section {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), lines: Vec::new() }
    }

    pub fn line(&mut self, s: impl Into<String>) {
        self.lines.push(s.into());
    }
}

/// Renders sections in order, UTF-8 with LF line ends.
pub fn render(sections: &[Section]) -> String {
    let mut out = String::new();
    for s in sections {
        out.push_str("== ");
        out.push_str(&s.name);
        out.push_str(" ==\n");
        for l in &s.lines {
            out.push_str(l);
            out.push('\n');
        }
    }
    out
}
