//! The keysym table of sekkai M006 (T002 Interface contract "keysym の対応"):
//! every row of the table maps to the key the input machine expects.

use sekkai_input::Key;
use sweet_fcitx5::{Input, MOD_ALT, MOD_CTRL, MOD_SHIFT, translate};

/// Both preedit states: the table's keys do not depend on it.
const BOTH: [bool; 2] = [false, true];

#[test]
fn ctrl_j_and_ctrl_k() {
    for active in BOTH {
        for sym in [0x6a, 0x4a] {
            assert_eq!(translate(sym, sym, MOD_CTRL, active), Input::Key(Key::Convert), "{sym:#x}");
        }
        for sym in [0x6b, 0x4b] {
            assert_eq!(translate(sym, sym, MOD_CTRL, active), Input::Key(Key::Approve), "{sym:#x}");
        }
    }
}

#[test]
fn ctrl_j_k_with_other_modifiers_pass() {
    for active in BOTH {
        for sym in [0x6a, 0x4a, 0x6b, 0x4b] {
            for mods in [MOD_CTRL | MOD_SHIFT, MOD_CTRL | MOD_ALT, MOD_ALT, MOD_ALT | MOD_SHIFT] {
                assert_eq!(translate(sym, sym, mods, active), Input::Pass, "{sym:#x} mods {mods}");
            }
        }
    }
}

#[test]
fn other_ctrl_and_alt_keys_pass() {
    for active in BOTH {
        for sym in ['a' as u32, 'c' as u32, 'v' as u32, 'z' as u32, 'm' as u32, 'h' as u32] {
            assert_eq!(translate(sym, sym, MOD_CTRL, active), Input::Pass, "Ctrl+{sym:#x}");
            assert_eq!(translate(sym, sym, MOD_ALT, active), Input::Pass, "Alt+{sym:#x}");
        }
        // Ctrl or Alt with a table key is still the application's.
        for sym in [0xff51, 0xff53, 0xff1b, 0xff23, 0xff09, 0xff0d, 0x20] {
            assert_eq!(translate(sym, 0, MOD_CTRL, active), Input::Pass, "Ctrl+{sym:#x}");
            assert_eq!(translate(sym, 0, MOD_ALT, active), Input::Pass, "Alt+{sym:#x}");
        }
    }
}

#[test]
fn henkan_converts_and_no_longer_switches_on() {
    for active in BOTH {
        for mods in [0, MOD_SHIFT] {
            assert_eq!(translate(0xff23, 0, mods, active), Input::Key(Key::Convert));
            assert_ne!(translate(0xff23, 0, mods, active), Input::Toggle(Some(true)));
        }
    }
}

#[test]
fn escape_arrows_and_keypad_arrows() {
    let table = [
        (0xff1b, Key::Escape),
        (0xff51, Key::Left),
        (0xff96, Key::Left),
        (0xff53, Key::Right),
        (0xff98, Key::Right),
        (0xff52, Key::Up),
        (0xff97, Key::Up),
        (0xff54, Key::Down),
        (0xff99, Key::Down),
    ];
    for active in BOTH {
        for mods in [0, MOD_SHIFT] {
            for (sym, want) in table {
                assert_eq!(translate(sym, 0, mods, active), Input::Key(want), "{sym:#x} mods {mods}");
            }
        }
    }
    // Escape carries its control character as unicode; it is still Escape.
    assert_eq!(translate(0xff1b, 0x1b, 0, true), Input::Key(Key::Escape));
}

#[test]
fn moving_keys() {
    // Home, End, Tab, ISO_Left_Tab, Delete, Prior, Next, KP_Home, KP_End,
    // KP_Prior, KP_Next, KP_Delete.
    let syms = [0xff50, 0xff57, 0xff09, 0xfe20, 0xffff, 0xff55, 0xff56, 0xff95, 0xff9c, 0xff9a, 0xff9b, 0xff9f];
    for active in BOTH {
        for mods in [0, MOD_SHIFT] {
            for sym in syms {
                assert_eq!(translate(sym, 0, mods, active), Input::Key(Key::Move), "{sym:#x} mods {mods}");
            }
        }
    }
    // Tab and Delete with their control characters.
    assert_eq!(translate(0xff09, 0x09, 0, true), Input::Key(Key::Move));
    assert_eq!(translate(0xffff, 0x7f, 0, true), Input::Key(Key::Move));
}

#[test]
fn switching_keys_unchanged() {
    for active in BOTH {
        assert_eq!(translate(0xff22, 0, 0, active), Input::Toggle(Some(false)));
        for sym in [0xff21, 0xff28, 0xff29, 0xff2a] {
            assert_eq!(translate(sym, 0, 0, active), Input::Toggle(None), "{sym:#x}");
        }
    }
}

#[test]
fn space_return_backspace_and_printable_unchanged() {
    for active in BOTH {
        assert_eq!(translate(0x20, 0x20, 0, active), Input::Key(Key::Space));
        assert_eq!(translate(0xff80, 0x20, 0, active), Input::Key(Key::Space));
        assert_eq!(translate(0xff0d, 0x0d, 0, active), Input::Key(Key::Enter));
        assert_eq!(translate(0xff8d, 0x0d, 0, active), Input::Key(Key::Enter));
        assert_eq!(translate(0xff08, 0x08, 0, active), Input::Key(Key::Backspace));
        assert_eq!(translate('a' as u32, 'a' as u32, 0, active), Input::Key(Key::Char('a')));
        assert_eq!(translate('J' as u32, 'J' as u32, MOD_SHIFT, active), Input::Key(Key::Char('J')));
        assert_eq!(translate('1' as u32, '1' as u32, 0, active), Input::Key(Key::Char('1')));
        assert_eq!(translate(',' as u32, ',' as u32, 0, active), Input::Key(Key::Char(',')));
    }
}

#[test]
fn keys_outside_the_table_are_swallowed_only_with_a_preedit() {
    // Shift_L, Control_L, Alt_L, Super_L, Caps_Lock, F1, Insert, Print.
    for sym in [0xffe1, 0xffe3, 0xffe9, 0xffeb, 0xffe5, 0xffbe, 0xff63, 0xff61] {
        assert_eq!(translate(sym, 0, 0, true), Input::Swallow, "{sym:#x}");
        assert_eq!(translate(sym, 0, 0, false), Input::Pass, "{sym:#x}");
    }
    // A modifier pressed alone while Shift is held.
    assert_eq!(translate(0xffe1, 0, MOD_SHIFT, true), Input::Swallow);
    assert_eq!(translate(0xffe2, 0, MOD_SHIFT, false), Input::Pass);
}
