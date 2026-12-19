//! The sensitive-field gate of the text service (`fluentim_tsf::field`):
//! which fields are never learned, and how the learning gate sees a field.

use fluentim_core::config::Settings;
use fluentim_core::logging::should_record;
use fluentim_tsf::field::{Facts, SECRET_SCOPES, TMF_CONSOLE, TMF_SECUREMODE};

fn plain() -> Facts {
    Facts { context: true, scopes: vec![0], ..Facts::default() }
}

#[test]
fn a_plain_field_is_not_sensitive() {
    assert!(!plain().sensitive());
    assert!(!Facts { scopes: vec![], ..plain() }.sensitive(), "no scopes");
    // IS_URL, IS_EMAIL_SMTPEMAILADDRESS, IS_NUMBER: not secrets.
    assert!(!Facts { scopes: vec![1, 5, 29], ..plain() }.sensitive());
}

#[test]
fn every_sensitive_fact_alone_makes_the_field_sensitive() {
    let cases = [
        ("no context", Facts { context: false, ..plain() }),
        ("keyboard disabled", Facts { keyboard_disabled: true, ..plain() }),
        ("empty context", Facts { empty_context: true, ..plain() }),
        ("ES_PASSWORD edit", Facts { password_edit: true, ..plain() }),
        ("secure mode", Facts { thread_flags: TMF_SECUREMODE, ..plain() }),
        ("console", Facts { thread_flags: TMF_CONSOLE, ..plain() }),
    ];
    for (name, f) in cases {
        assert!(f.sensitive(), "{name}");
    }
    // IS_PASSWORD, IS_PRIVATE, IS_NUMERIC_PASSWORD, IS_NUMERIC_PIN,
    // IS_ALPHANUMERIC_PIN, IS_ALPHANUMERIC_PIN_SET; also among other scopes.
    assert_eq!(SECRET_SCOPES, [31, 61, 63, 64, 65, 66]);
    for s in SECRET_SCOPES {
        assert!(Facts { scopes: vec![s], ..plain() }.sensitive(), "scope {s}");
        assert!(Facts { scopes: vec![0, 1, s], ..plain() }.sensitive(), "scope {s} among others");
    }
    // Other activation flags (activated, UI-element-only) are not.
    assert!(!Facts { thread_flags: 0x8000_0004, ..plain() }.sensitive());
}

#[test]
fn the_learning_gate_learns_plain_fields_of_known_apps_only() {
    let gate = Settings::default().learn_gate();
    assert!(gate.log, "learning is on by default");
    let notepad = r"C:\Windows\System32\notepad.exe";
    assert!(should_record(&gate, &plain().info(notepad)));
    assert!(!should_record(&gate, &Facts { scopes: vec![31], ..plain() }.info(notepad)), "password");
    assert!(!should_record(&gate, &plain().info("")), "unknown app");
    for exe in [
        r"C:\Program Files\WindowsApps\Microsoft.WindowsTerminal\WindowsTerminal.exe",
        r"C:\Windows\System32\conhost.exe",
        r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe",
        r"C:\Program Files\PowerShell\7\pwsh.exe",
        r"C:\Program Files\KeePassXC\KeePassXC.exe",
        r"C:\Program Files\Bitwarden\Bitwarden.exe",
        r"C:\Users\u\AppData\Local\1Password\app\8\1Password.exe",
        r"C:\Windows\System32\CredentialUIBroker.exe",
    ] {
        assert!(!should_record(&gate, &plain().info(exe)), "{exe} is excluded");
    }
}

#[test]
fn only_disabled_or_empty_contexts_take_no_input() {
    assert!(!plain().no_input());
    assert!(Facts { keyboard_disabled: true, ..plain() }.no_input());
    assert!(Facts { empty_context: true, ..plain() }.no_input());
    // A password scope alone still composes (and is not learned).
    let password = Facts { scopes: vec![31], ..plain() };
    assert!(!password.no_input() && password.sensitive());
}
