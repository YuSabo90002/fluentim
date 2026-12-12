//! AJIMEE-Bench `evaluation_items.json` (JWTD_v2/v1). The evaluation data
//! JSON is read only here.

use std::path::Path;

use anyhow::Context;
use serde_json::Value;

use crate::keys;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AjimeeItem {
    pub index: String,
    pub context: String,
    /// The katakana `input`, normalised to hiragana.
    pub reading: String,
    pub expected: Vec<String>,
}

fn text_field(item: &Value, key: &str, n: usize) -> anyhow::Result<String> {
    match item.get(key) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(Value::Number(x)) => Ok(x.to_string()),
        Some(Value::Null) | None if key == "context_text" => Ok(String::new()),
        _ => anyhow::bail!("AJIMEE item {n}: field {key} missing or not text"),
    }
}

pub fn parse(json: &str) -> anyhow::Result<Vec<AjimeeItem>> {
    let v: Value = serde_json::from_str(json).context("parsing AJIMEE JSON")?;
    let items = v.as_array().context("AJIMEE JSON is not an array")?;
    let mut out = Vec::with_capacity(items.len());
    for (n, item) in items.iter().enumerate() {
        let expected = item
            .get("expected_output")
            .and_then(Value::as_array)
            .with_context(|| format!("AJIMEE item {n}: no expected_output list"))?
            .iter()
            .map(|e| e.as_str().map(str::to_string))
            .collect::<Option<Vec<_>>>()
            .with_context(|| format!("AJIMEE item {n}: expected_output is not text"))?;
        out.push(AjimeeItem {
            index: text_field(item, "index", n)?,
            context: text_field(item, "context_text", n)?,
            reading: keys::normalize(&text_field(item, "input", n)?),
            expected,
        });
    }
    Ok(out)
}

pub fn load(data: &Path) -> anyhow::Result<Vec<AjimeeItem>> {
    let p = data.join("ajimee").join("evaluation_items.json");
    let text = std::fs::read_to_string(&p).context("reading AJIMEE items")?;
    parse(&text)
}
