//! The Windows key table: the same keys and actions as fcitx5's keysym table.

use fluentim_core::Input;
use fluentim_input::Key;
use fluentim_tsf::keys::*;

fn key(vk: u16) -> Input {
    translate(vk, None, 0, false)
}

#[test]
fn letters_and_symbols_are_characters() {
    assert_eq!(translate(0x41, Some('a'), 0, false), Input::Key(Key::Char('a')));
    assert_eq!(translate(0x41, Some('A'), MOD_SHIFT, false), Input::Key(Key::Char('A')));
    assert_eq!(translate(0xBD, Some('-'), 0, true), Input::Key(Key::Char('-')));
    assert_eq!(translate(0x31, Some('!'), MOD_SHIFT, true), Input::Key(Key::Char('!')));
}

#[test]
fn table_keys() {
    assert_eq!(key(VK_SPACE), Input::Key(Key::Space));
    assert_eq!(key(VK_RETURN), Input::Key(Key::Enter));
    assert_eq!(key(VK_BACK), Input::Key(Key::Backspace));
    assert_eq!(key(VK_ESCAPE), Input::Key(Key::Escape));
    assert_eq!(key(VK_LEFT), Input::Key(Key::Left));
    assert_eq!(key(VK_RIGHT), Input::Key(Key::Right));
    assert_eq!(key(VK_UP), Input::Key(Key::Up));
    assert_eq!(key(VK_DOWN), Input::Key(Key::Down));
    for vk in [VK_HOME, VK_END, VK_TAB, VK_DELETE, VK_PRIOR, VK_NEXT] {
        assert_eq!(key(vk), Input::Key(Key::Move), "vk {vk:#x}");
    }
    assert_eq!(key(VK_CONVERT), Input::Key(Key::Convert));
}

#[test]
fn toggle_keys() {
    for vk in [VK_KANJI, VK_OEM_AUTO, VK_OEM_ENLW] {
        assert_eq!(key(vk), Input::Toggle(None), "vk {vk:#x}");
    }
    assert_eq!(key(VK_NONCONVERT), Input::Toggle(Some(false)));
}

#[test]
fn toggle_keys_with_alt_but_not_ctrl() {
    // Alt+Hankaku/Zenkaku (and Alt+` of a US keyboard on a Japanese layout)
    // arrives as the Kanji key with Alt down.
    for vk in [VK_KANJI, VK_OEM_AUTO, VK_OEM_ENLW] {
        assert_eq!(translate(vk, None, MOD_ALT, false), Input::Toggle(None), "vk {vk:#x}");
        assert_eq!(translate(vk, None, MOD_ALT | MOD_SHIFT, true), Input::Toggle(None), "vk {vk:#x}");
        assert_eq!(translate(vk, None, MOD_CTRL, false), Input::Pass, "vk {vk:#x}");
    }
    assert_eq!(translate(VK_NONCONVERT, None, MOD_ALT, false), Input::Pass);
}

#[test]
fn ctrl_j_and_k_only_with_ctrl_alone() {
    assert_eq!(translate(0x4A, None, MOD_CTRL, false), Input::Key(Key::Convert));
    assert_eq!(translate(0x4B, None, MOD_CTRL, true), Input::Key(Key::Approve));
    assert_eq!(translate(0x4A, None, MOD_CTRL | MOD_SHIFT, true), Input::Pass);
    assert_eq!(translate(0x4B, None, MOD_CTRL | MOD_ALT, true), Input::Pass);
    // Every other Ctrl or Alt combination goes to the application.
    assert_eq!(translate(0x43, Some('c'), MOD_CTRL, true), Input::Pass);
    assert_eq!(translate(0x41, Some('a'), MOD_ALT, true), Input::Pass);
    assert_eq!(translate(VK_RETURN, None, MOD_CTRL, true), Input::Pass);
}

#[test]
fn other_keys_pass_or_are_swallowed_with_a_preedit() {
    // F1 types nothing.
    assert_eq!(translate(0x70, None, 0, false), Input::Pass);
    assert_eq!(translate(0x70, None, 0, true), Input::Swallow);
    // A non-ASCII character is not a key of the machine.
    assert_eq!(translate(0xDE, Some('ä'), 0, false), Input::Pass);
}

#[test]
fn would_take_with_an_empty_preedit_takes_only_characters() {
    let open = true;
    assert!(would_take(Input::Key(Key::Char('a')), open, false));
    for k in [Key::Space, Key::Enter, Key::Backspace, Key::Left, Key::Move, Key::Escape, Key::Convert] {
        assert!(!would_take(Input::Key(k), open, false), "{k:?}");
    }
    assert!(!would_take(Input::Pass, open, false));
    assert!(would_take(Input::Toggle(None), open, false));
}

#[test]
fn would_take_with_a_preedit_takes_every_table_key() {
    for k in [Key::Char('a'), Key::Space, Key::Enter, Key::Backspace, Key::Left, Key::Move, Key::Escape] {
        assert!(would_take(Input::Key(k), true, true), "{k:?}");
    }
    assert!(would_take(Input::Swallow, true, true));
    assert!(!would_take(Input::Pass, true, true));
}

#[test]
fn closed_ime_takes_only_the_toggle() {
    assert!(!would_take(Input::Key(Key::Char('a')), false, false));
    assert!(would_take(Input::Toggle(None), false, false));
}
