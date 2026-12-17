//! Whether an input context is recorded (E8 held-out, E10, E11).
//!
//! E8 (user ruling, INTENT): 「欄の種類は fcitx5 の capability flags で見る。`Password`・
//! `Sensitive` のどちらか 1 つ（`testAny`。`test(PasswordOrSensitive)` は両方が立つときしか
//! 真にならない）、`Terminal`、`Disable` のどれかがあれば記録しない」.
//!
//! E10: an empty application name is not recorded unless `log_unknown_apps = on`; the
//! XIM frontend is not recorded unless `log_xim = on`. E11: the exclusion list is
//! compared with the name after the last `/` of `program()`, case-insensitively and
//! exactly; `log_exclude` adds names and cannot remove the defaults.

use fluentim_fcitx5::LogSettings;
use fluentim_fcitx5::config::DEFAULT_LOG_EXCLUDE;
use fluentim_fcitx5::logging::{
    CAP_DISABLE, CAP_PASSWORD, CAP_SENSITIVE, CAP_TERMINAL, ContextInfo, is_excluded, should_record,
};

/// `fcitx::CapabilityFlag::Preedit`, `FormattedPreedit`, `ClientSideInputPanel`:
/// flags that never stop recording.
const PREEDIT: u64 = 1 << 1;
const FORMATTED_PREEDIT: u64 = 1 << 4;
const CLIENT_SIDE_INPUT_PANEL: u64 = 1 << 39;
const HARMLESS: u64 = PREEDIT | FORMATTED_PREEDIT | CLIENT_SIDE_INPUT_PANEL;

fn info(program: &str, frontend: &str, capabilities: u64) -> ContextInfo {
    ContextInfo { program: program.into(), frontend: frontend.into(), capabilities }
}

fn app(caps: u64) -> ContextInfo {
    info("firefox", "dbus", caps)
}

#[test]
fn e8_the_flag_values_are_fcitx5s() {
    assert_eq!(CAP_PASSWORD, 1 << 3);
    assert_eq!(CAP_TERMINAL, 1 << 32);
    assert_eq!(CAP_SENSITIVE, 1 << 36);
    assert_eq!(CAP_DISABLE, 1 << 40);
}

#[test]
fn e8_any_one_of_the_flags_stops_recording() {
    let s = on();
    assert!(should_record(&s, &app(0)));
    assert!(should_record(&s, &app(HARMLESS)));
    for (name, flag) in [
        ("Password only", CAP_PASSWORD),
        ("Sensitive only", CAP_SENSITIVE),
        ("Password and Sensitive", CAP_PASSWORD | CAP_SENSITIVE),
        ("Terminal", CAP_TERMINAL),
        ("Disable", CAP_DISABLE),
        ("Terminal and Disable", CAP_TERMINAL | CAP_DISABLE),
    ] {
        assert!(!should_record(&s, &app(flag)), "{name}");
        assert!(!should_record(&s, &app(flag | HARMLESS)), "{name} with Preedit and others");
        // The other settings never let a flagged field through.
        let all_on = LogSettings { xim: true, unknown_apps: true, english: true, ..on() };
        assert!(!should_record(&all_on, &app(flag | PREEDIT)), "{name} with every log_* on");
    }
    // Every other single bit of the 64 does not stop recording.
    for bit in 0..64u32 {
        let flag = 1u64 << bit;
        let stops = [CAP_PASSWORD, CAP_SENSITIVE, CAP_TERMINAL, CAP_DISABLE].contains(&flag);
        assert_eq!(should_record(&s, &app(flag)), !stops, "bit {bit}");
    }
}

#[test]
fn e7_log_off_records_nothing() {
    let off = LogSettings { log: false, xim: true, unknown_apps: true, ..on() };
    for i in [app(0), info("", "dbus", 0), info("firefox", "xim", 0), info("kitty", "dbus", 0)] {
        assert!(!should_record(&off, &i), "{i:?}");
    }
}

#[test]
fn e10_unknown_application_needs_log_unknown_apps() {
    let s = on();
    assert!(!should_record(&s, &info("", "dbus", 0)));
    assert!(!should_record(&s, &info("", "wayland_v2", PREEDIT)));
    let on = LogSettings { unknown_apps: true, ..on() };
    assert!(should_record(&on, &info("", "dbus", 0)));
    // Still never with a flagged field.
    assert!(!should_record(&on, &info("", "dbus", CAP_PASSWORD)));
}

#[test]
fn e10_xim_needs_log_xim() {
    let s = on();
    assert!(!should_record(&s, &info("gedit", "xim", 0)));
    assert!(should_record(&s, &info("gedit", "dbus", 0)));
    assert!(should_record(&s, &info("gedit", "wayland", 0)));
    let on = LogSettings { xim: true, ..on() };
    assert!(should_record(&on, &info("gedit", "xim", 0)));
    // log_xim does not let an excluded application or an unknown one through.
    assert!(!should_record(&on, &info("xterm", "xim", 0)));
    assert!(!should_record(&on, &info("", "xim", 0)));
}

#[test]
fn e11_exclusion_is_by_name_after_the_last_slash_case_insensitive_exact() {
    let s = on();
    for excluded in [
        "/usr/bin/Alacritty",
        "Kitty",
        "kitty",
        "org.keepassxc.KeePassXC",
        "com.mitchellh.ghostty",
        "/nix/store/abc-foot/bin/foot",
        "XTERM",
    ] {
        assert!(is_excluded(excluded, &[]), "{excluded}");
        assert!(!should_record(&s, &info(excluded, "dbus", 0)), "{excluded}");
    }
    for kept in ["kittyx", "my-foot", "foot2", "kitty.desktop", "firefox", "/usr/bin/kitty/firefox", "org.mozilla.firefox"] {
        assert!(!is_excluded(kept, &[]), "{kept}");
        assert!(should_record(&s, &info(kept, "dbus", 0)), "{kept}");
    }
    // A path whose last part is empty is not an excluded name (and not unknown either).
    assert!(!is_excluded("/usr/bin/", &[]));
}

#[test]
fn e11_log_exclude_adds_and_cannot_remove() {
    let s = LogSettings { exclude: vec!["Slack".into(), "org.telegram.desktop".into()], ..on() };
    assert!(!should_record(&s, &info("slack", "dbus", 0)));
    assert!(!should_record(&s, &info("/opt/Slack/SLACK", "dbus", 0)));
    assert!(!should_record(&s, &info("org.telegram.desktop", "dbus", 0)));
    assert!(should_record(&s, &info("slackx", "dbus", 0)));
    // The defaults stay excluded whatever log_exclude says.
    let only = LogSettings { exclude: vec!["firefox".into()], ..on() };
    assert!(!should_record(&only, &info("kitty", "dbus", 0)));
    assert!(!should_record(&only, &info("keepassxc", "dbus", 0)));
    assert!(!should_record(&only, &info("firefox", "dbus", 0)));
}

#[test]
fn e11_default_list_has_every_name_of_the_contract() {
    let want = [
        "foot",
        "footclient",
        "kitty",
        "alacritty",
        "wezterm",
        "wezterm-gui",
        "org.wezfurlong.wezterm",
        "konsole",
        "org.kde.konsole",
        "gnome-terminal",
        "gnome-terminal-server",
        "org.gnome.terminal",
        "org.gnome.console",
        "kgx",
        "xterm",
        "uxterm",
        "urxvt",
        "ghostty",
        "com.mitchellh.ghostty",
        "xfce4-terminal",
        "tilix",
        "com.gexperts.tilix",
        "terminator",
        "keepassxc",
        "org.keepassxc.keepassxc",
        "keepass",
        "bitwarden",
        "1password",
        "seahorse",
        "org.gnome.seahorse.application",
        "kwalletmanager5",
        "enpass",
    ];
    let have: Vec<String> = DEFAULT_LOG_EXCLUDE.iter().map(|s| s.to_lowercase()).collect();
    for name in want {
        assert!(have.iter().any(|h| h == name), "{name} missing");
        assert!(is_excluded(name, &[]), "{name}");
        assert!(!should_record(&on(), &info(name, "dbus", 0)), "{name}");
    }
    // Every default is lower-case and has no path.
    for d in DEFAULT_LOG_EXCLUDE {
        assert_eq!(*d, d.to_lowercase());
        assert!(!d.contains('/') && !d.is_empty());
    }
}

/// The default settings with `log = on` (the default is off).
fn on() -> LogSettings {
    LogSettings { log: true, ..LogSettings::default() }
}

/// `log` is off by default: nothing is recorded until config.txt says `log = on`.
#[test]
fn the_default_records_nothing() {
    let d = LogSettings::default();
    assert!(!d.log);
    assert!(!should_record(&d, &app(0)));
    assert!(!should_record(&d, &app(HARMLESS)));
}
