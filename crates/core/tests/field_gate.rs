//! The log and learning gate over neutral field information
//! ([`fluentim_core::logging::FieldInfo`]): what a frontend that is not fcitx5
//! (the Windows text service) relies on.

use fluentim_core::LogSettings;
use fluentim_core::logging::{FieldInfo, app_name, is_excluded, should_record};

fn on() -> LogSettings {
    LogSettings { log: true, ..LogSettings::default() }
}

fn field(program: &str) -> FieldInfo {
    FieldInfo { program: program.into(), ..FieldInfo::default() }
}

#[test]
fn app_name_takes_the_last_part_of_either_separator_without_exe() {
    assert_eq!(app_name("/usr/bin/KeePassXC"), "keepassxc");
    assert_eq!(app_name(r"C:\Program Files\KeePassXC\KeePassXC.exe"), "keepassxc");
    assert_eq!(app_name("notepad.EXE"), "notepad");
    assert_eq!(app_name("gedit"), "gedit");
    // `.exe` alone is a name, not an empty one.
    assert_eq!(app_name(".exe"), ".exe");
    assert_eq!(app_name(r"C:\dir\"), "");
}

#[test]
fn windows_paths_match_the_exclusion_list() {
    assert!(is_excluded(r"C:\Program Files\KeePassXC\KeePassXC.exe", &[]));
    assert!(is_excluded(r"C:\Users\u\AppData\Local\Bitwarden\Bitwarden.exe", &[]));
    assert!(is_excluded(r"C:\Apps\Slack.exe", &["slack".into()]));
    assert!(is_excluded(r"C:\Apps\slack.exe", &["Slack.exe".into()]));
    assert!(!is_excluded(r"C:\Windows\System32\notepad.exe", &[]));
    assert!(!is_excluded(r"C:\dir\", &[]));
}

#[test]
fn a_sensitive_field_is_never_recorded() {
    let all = LogSettings { log: true, xim: true, unknown_apps: true, english: true, exclude: Vec::new() };
    let f = FieldInfo { program: "notepad.exe".into(), sensitive: true, xim: false };
    assert!(!should_record(&all, &f));
    assert!(should_record(&all, &field("notepad.exe")));
}

#[test]
fn log_off_records_nothing() {
    assert!(!should_record(&LogSettings::default(), &field("notepad.exe")));
}

#[test]
fn the_legacy_frontend_and_unknown_apps_need_their_keys() {
    let xim = FieldInfo { program: "gedit".into(), sensitive: false, xim: true };
    assert!(!should_record(&on(), &xim));
    assert!(should_record(&LogSettings { xim: true, ..on() }, &xim));
    assert!(!should_record(&on(), &field("")));
    assert!(should_record(&LogSettings { unknown_apps: true, ..on() }, &field("")));
}

#[test]
fn learning_uses_the_same_gate() {
    let s = fluentim_core::Settings::default();
    let gate = s.learn_gate();
    assert!(should_record(&gate, &field(r"C:\Windows\System32\notepad.exe")));
    assert!(!should_record(&gate, &FieldInfo { sensitive: true, ..field("notepad.exe") }));
    assert!(!should_record(&gate, &field(r"C:\Program Files\KeePassXC\KeePassXC.exe")));
}
