//! Judges a short reading with real assets (sekkai M001 SC7). Needs `SEKKAI_DICT` (a
//! system dictionary) and `SEKKAI_ZENZ` (a zenz model directory or `.swz`); run with
//! `cargo test -- --ignored`.

use std::path::PathBuf;

use sekkai_rule::{Engine, EngineOptions, Judge, Request};

#[test]
#[ignore = "needs assets"]
fn segments_cover_the_reading() {
    let dict = PathBuf::from(std::env::var("SEKKAI_DICT").expect("SEKKAI_DICT"));
    let model = PathBuf::from(std::env::var("SEKKAI_ZENZ").expect("SEKKAI_ZENZ"));
    let mut engine = Engine::load(&dict, &model, EngineOptions::default()).expect("load");
    let reading = "きょうはいいてんきです";
    let req = Request { left_context: "", reading, fixed: &[], right_context: 3, detect: false, cut: None };
    let resp = engine.judge(&req).expect("judge");
    assert!(!resp.segments.is_empty());
    let mut pos = 0;
    for s in &resp.segments {
        assert_eq!(s.start, pos);
        assert!(s.end > s.start);
        assert_eq!(s.reading, reading[s.start..s.end]);
        pos = s.end;
    }
    assert_eq!(pos, reading.len());
}
