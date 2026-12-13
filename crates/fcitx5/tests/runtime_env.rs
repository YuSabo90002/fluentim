//! `FLUENTIM_RUNTIME` value parsing: unset or empty gives the default scorer,
//! `own` and `sweet-zenz` select theirs, anything else gives the default and one
//! warning line.

use fluentim_rule::ScorerKind;
use sweet_fcitx5::{RUNTIME_ENV, scorer_from_env};

#[test]
fn runtime_env_values() {
    assert_eq!(RUNTIME_ENV, "FLUENTIM_RUNTIME");
    assert_eq!(ScorerKind::DEFAULT, ScorerKind::Own);
    assert_eq!(scorer_from_env(None), (ScorerKind::DEFAULT, None));
    assert_eq!(scorer_from_env(Some("")), (ScorerKind::DEFAULT, None));
    assert_eq!(scorer_from_env(Some("own")), (ScorerKind::Own, None));
    assert_eq!(scorer_from_env(Some("sweet-zenz")), (ScorerKind::SweetZenz, None));
    for bad in ["candle", "OWN", " own", "sweet_zenz"] {
        let (k, w) = scorer_from_env(Some(bad));
        assert_eq!(k, ScorerKind::DEFAULT, "{bad:?}");
        assert_eq!(
            w.as_deref(),
            Some(format!("fluentim: unknown FLUENTIM_RUNTIME {bad}; using {}", ScorerKind::DEFAULT.key()).as_str())
        );
    }
}
