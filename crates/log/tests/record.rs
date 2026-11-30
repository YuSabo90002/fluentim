//! sekkai M008 SC1・E2 (held-out): one record per line, round trip through the
//! same types, keys and values as in the interface contract, no normalization.

use sekkai_log::{
    Cause, EditAction, Event, FORMAT_VERSION, ParseError, Record, Trigger, parse_line, to_line,
};

fn rec(event: Event) -> Record {
    Record {
        v: FORMAT_VERSION,
        t: 1_796_000_000_000,
        ctx: 1_796_000_000_000_001,
        event,
    }
}

fn all_events() -> Vec<Event> {
    let mut v = Vec::new();
    for cause in [
        Cause::Focus,
        Cause::Click,
        Cause::ImeOff,
        Cause::Enter,
        Cause::Move,
        Cause::Gate,
    ] {
        v.push(Event::Boundary { cause });
    }
    for trigger in [
        Trigger::Judgment,
        Trigger::Period,
        Trigger::Punct,
        Trigger::EnglishSpace,
        Trigger::Enter,
        Trigger::Move,
        Trigger::Focus,
        Trigger::Click,
        Trigger::ImeOff,
        Trigger::Approve,
        Trigger::Candidate,
        Trigger::Limit,
    ] {
        v.push(Event::Flush {
            surface: Some("今日は".into()),
            reading: Some("きょうは".into()),
            keys: Some("kyouha".into()),
            chars: 3,
            english: false,
            forced: trigger.forced(),
            trigger,
        });
    }
    v.push(Event::Flush {
        surface: None,
        reading: None,
        keys: None,
        chars: 5,
        english: true,
        forced: false,
        trigger: Trigger::EnglishSpace,
    });
    v.push(Event::Reselect {
        before: Some("気".into()),
        after: Some("木".into()),
        english: false,
    });
    v.push(Event::Reselect {
        before: None,
        after: None,
        english: true,
    });
    for action in [EditAction::Enter, EditAction::End, EditAction::Cancel] {
        v.push(Event::Edit { action });
    }
    v.push(Event::Backspace);
    v
}

#[test]
fn round_trip_every_event() {
    for event in all_events() {
        let r = rec(event);
        let line = to_line(&r);
        assert!(line.ends_with('\n'));
        assert_eq!(line.matches('\n').count(), 1, "{line}");
        assert_eq!(parse_line(&line).unwrap(), r);
        // Without the newline and with CRLF too.
        assert_eq!(parse_line(line.trim_end_matches('\n')).unwrap(), r);
        assert_eq!(
            parse_line(&format!("{}\r\n", line.trim_end_matches('\n'))).unwrap(),
            r
        );
    }
}

#[test]
fn newline_inside_strings_is_escaped() {
    let r = rec(Event::Flush {
        surface: Some("一行目\n二行目\r\n".into()),
        reading: Some("\n".into()),
        keys: Some("a\nb".into()),
        chars: 8,
        english: false,
        forced: true,
        trigger: Trigger::Enter,
    });
    let line = to_line(&r);
    assert!(line.ends_with('\n'));
    assert_eq!(line.matches('\n').count(), 1);
    assert!(!line.contains('\r'));
    assert_eq!(parse_line(&line).unwrap(), r);
}

fn json(r: &Record) -> serde_json::Value {
    serde_json::from_str(to_line(r).trim_end()).unwrap()
}

#[test]
fn keys_and_values_match_the_contract() {
    let t = 1_796_000_000_000u64;
    let ctx = 1_796_000_000_000_001u64;
    let cases: Vec<(Event, serde_json::Value)> = vec![
        (
            Event::Boundary {
                cause: Cause::Focus,
            },
            serde_json::json!({"v":1,"t":t,"ctx":ctx,"kind":"boundary","cause":"focus"}),
        ),
        (
            Event::Boundary {
                cause: Cause::ImeOff,
            },
            serde_json::json!({"v":1,"t":t,"ctx":ctx,"kind":"boundary","cause":"ime_off"}),
        ),
        (
            Event::Flush {
                surface: Some("今日は".into()),
                reading: Some("きょうは".into()),
                keys: Some("kyouha".into()),
                chars: 3,
                english: false,
                forced: false,
                trigger: Trigger::Judgment,
            },
            serde_json::json!({"v":1,"t":t,"ctx":ctx,"kind":"flush","surface":"今日は","reading":"きょうは","keys":"kyouha","chars":3,"english":false,"forced":false,"trigger":"judgment"}),
        ),
        (
            Event::Flush {
                surface: None,
                reading: None,
                keys: None,
                chars: 5,
                english: true,
                forced: false,
                trigger: Trigger::EnglishSpace,
            },
            serde_json::json!({"v":1,"t":t,"ctx":ctx,"kind":"flush","surface":null,"reading":null,"keys":null,"chars":5,"english":true,"forced":false,"trigger":"english_space"}),
        ),
        (
            Event::Reselect {
                before: Some("気".into()),
                after: Some("木".into()),
                english: false,
            },
            serde_json::json!({"v":1,"t":t,"ctx":ctx,"kind":"reselect","before":"気","after":"木","english":false}),
        ),
        (
            Event::Edit {
                action: EditAction::Enter,
            },
            serde_json::json!({"v":1,"t":t,"ctx":ctx,"kind":"edit","action":"enter"}),
        ),
        (
            Event::Backspace,
            serde_json::json!({"v":1,"t":t,"ctx":ctx,"kind":"backspace"}),
        ),
    ];
    for (event, want) in cases {
        assert_eq!(json(&rec(event)), want);
    }
    // The contract's literal example line reads back.
    let r = parse_line(
        r#"{"v":1,"t":1796000000000,"ctx":1796000000000001,"kind":"boundary","cause":"focus"}"#,
    )
    .unwrap();
    assert_eq!(
        r,
        rec(Event::Boundary {
            cause: Cause::Focus
        })
    );
}

#[test]
fn trigger_forced() {
    for t in [
        Trigger::Judgment,
        Trigger::Period,
        Trigger::Punct,
        Trigger::EnglishSpace,
    ] {
        assert!(!t.forced(), "{t:?}");
    }
    for t in [
        Trigger::Enter,
        Trigger::Move,
        Trigger::Focus,
        Trigger::Click,
        Trigger::ImeOff,
        Trigger::Approve,
        Trigger::Candidate,
        Trigger::Limit,
    ] {
        assert!(t.forced(), "{t:?}");
    }
}

#[test]
fn strings_are_not_normalized() {
    // NFD kana (か + combining dakuten), half-width katakana, U+3000.
    let nfd = "\u{304B}\u{3099}\u{304D}\u{3099}";
    let halfwidth = "ｶﾞｷﾞ";
    let surface = format!("{nfd}\u{3000}{halfwidth}");
    let r = rec(Event::Flush {
        surface: Some(surface.clone()),
        reading: Some(nfd.to_owned()),
        keys: Some(halfwidth.to_owned()),
        chars: surface.chars().count() as u32,
        english: false,
        forced: false,
        trigger: Trigger::Judgment,
    });
    let line = to_line(&r);
    // The raw bytes appear in the line (UTF-8, not escaped, not normalized).
    assert!(
        line.as_bytes()
            .windows(surface.len())
            .any(|w| w == surface.as_bytes())
    );
    let back = parse_line(&line).unwrap();
    let Event::Flush {
        surface: s,
        reading,
        keys,
        ..
    } = &back.event
    else {
        panic!()
    };
    assert_eq!(s.as_deref().unwrap().as_bytes(), surface.as_bytes());
    assert_eq!(reading.as_deref().unwrap().as_bytes(), nfd.as_bytes());
    assert_eq!(keys.as_deref().unwrap().as_bytes(), halfwidth.as_bytes());
}

#[test]
fn other_version_is_rejected() {
    let line = r#"{"v":2,"t":1796000000000,"ctx":1,"kind":"backspace"}"#;
    assert!(matches!(parse_line(line), Err(ParseError::Version(2))));
    // Even when the rest is not a known shape.
    assert!(matches!(
        parse_line(r#"{"v":2,"kind":"future"}"#),
        Err(ParseError::Version(2))
    ));
}

#[test]
fn truncated_and_garbage_lines_are_json_errors() {
    let full = to_line(&rec(Event::Flush {
        surface: Some("今日は".into()),
        reading: Some("きょうは".into()),
        keys: Some("kyouha".into()),
        chars: 3,
        english: false,
        forced: false,
        trigger: Trigger::Judgment,
    }));
    let body = full.trim_end();
    // Every proper prefix on a char boundary is rejected as Json.
    for (i, _) in body.char_indices().skip(1) {
        assert!(
            matches!(parse_line(&body[..i]), Err(ParseError::Json(_))),
            "{i}"
        );
    }
    assert!(matches!(parse_line(""), Err(ParseError::Json(_))));
    assert!(matches!(parse_line("not json"), Err(ParseError::Json(_))));
    assert!(matches!(
        parse_line(r#"{"v":1,"t":1,"ctx":1,"kind":"unknown"}"#),
        Err(ParseError::Json(_))
    ));
    // Display and Error are implemented.
    let e = parse_line("x").unwrap_err();
    assert!(!e.to_string().is_empty());
    let _: &dyn std::error::Error = &e;
}
