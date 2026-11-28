//! Value checks shared by tacitype and the sekkai config.txt (sekkai M005 E2, E6).

use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::{Error as ValueError, StrDeserializer};

use sekkai_rule::{HOLD_MAX, Punct, check_hold, check_nats, parse_punct, parse_stable_k};

#[test]
fn hold_range() {
    assert_eq!(HOLD_MAX, 4);
    assert!(check_hold(0).is_err());
    assert!(check_hold(5).is_err());
    for h in 1..=4 {
        assert_eq!(check_hold(h), Ok(h));
    }
}

#[test]
fn stable_k_parse() {
    for s in ["0", "-1", "+3", "1.5", "", "x", "3x", " 3", "3 ", "00", "99999999999"] {
        assert!(parse_stable_k(s).is_err(), "{s:?}");
    }
    for (s, v) in [("1", 1), ("3", 3), ("10", 10)] {
        assert_eq!(parse_stable_k(s).map(|k| k.get()), Ok(v));
    }
    let e = parse_stable_k("0").unwrap_err();
    assert!(!e.contains('\n'));
}

#[test]
fn punct_parse_and_serde() {
    assert_eq!(parse_punct("attach"), Ok(Punct::Attach));
    assert_eq!(parse_punct("count"), Ok(Punct::Count));
    for s in ["Attach", "COUNT", "", " attach", "attach ", "x"] {
        assert!(parse_punct(s).is_err(), "{s:?}");
    }
    assert_eq!(Punct::default(), Punct::Attach);
    let de = |s: &'static str| {
        let d: StrDeserializer<'_, ValueError> = s.into_deserializer();
        Punct::deserialize(d)
    };
    assert_eq!(de("attach").unwrap(), Punct::Attach);
    assert_eq!(de("count").unwrap(), Punct::Count);
    assert!(de("Attach").is_err());
    assert!(de("Count").is_err());
}

#[test]
fn nats_range() {
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.5, -1e-9] {
        assert!(check_nats(v).is_err(), "{v}");
    }
    assert_eq!(check_nats(0.0), Ok(0.0));
    assert_eq!(check_nats(3.0), Ok(3.0));
}
