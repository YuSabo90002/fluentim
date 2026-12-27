//! X keysym -> what the input machine sees (the key table).

use fluentim_input::Key;

use crate::{MOD_ALT, MOD_CTRL, MOD_SHIFT};

pub use fluentim_core::Input;

const SPACE: u32 = 0x20;
const KP_SPACE: u32 = 0xff80;
const BACKSPACE: u32 = 0xff08;
const RETURN: u32 = 0xff0d;
const KP_ENTER: u32 = 0xff8d;
const MUHENKAN: u32 = 0xff22;
const HENKAN_MODE: u32 = 0xff23;
const ESCAPE: u32 = 0xff1b;
const GRAVE: u32 = 0x60;

/// Kanji, Zenkaku, Hankaku, Zenkaku_Hankaku.
fn is_toggle(sym: u32) -> bool {
    matches!(sym, 0xff21 | 0xff28 | 0xff29 | 0xff2a)
}

/// Maps a key press. `active`: the preedit is not empty.
///
/// The keys of the table (Ctrl+J, Ctrl+K, Henkan, Escape, the
/// arrows and the moving keys) become [`Input::Key`] whether or not the
/// preedit is empty: with an empty preedit the machine returns false and the
/// application gets the key.
pub fn translate(sym: u32, unicode: u32, mods: u32, active: bool) -> Input {
    // Alt+` (US layout) and Alt with a toggle key switch direct input off or
    // on, as on Windows, where Windows makes both the Kanji key.
    if mods & (MOD_CTRL | MOD_ALT | MOD_SHIFT) == MOD_ALT && (sym == GRAVE || is_toggle(sym)) {
        return Input::Toggle(None);
    }
    if mods & (MOD_CTRL | MOD_ALT) != 0 {
        // Ctrl alone (no Shift, no Alt): Ctrl+J converts, Ctrl+K approves.
        if mods & (MOD_CTRL | MOD_ALT | MOD_SHIFT) == MOD_CTRL {
            match sym {
                0x6a | 0x4a => return Input::Key(Key::Convert),
                0x6b | 0x4b => return Input::Key(Key::Approve),
                _ => {}
            }
        }
        return Input::Pass;
    }
    match sym {
        s if is_toggle(s) => return Input::Toggle(None),
        MUHENKAN => return Input::Toggle(Some(false)),
        // The conversion key does what Ctrl+J does.
        HENKAN_MODE => return Input::Key(Key::Convert),
        ESCAPE => return Input::Key(Key::Escape),
        // Left, Right, Up, Down and their keypad forms.
        0xff51 | 0xff96 => return Input::Key(Key::Left),
        0xff53 | 0xff98 => return Input::Key(Key::Right),
        0xff52 | 0xff97 => return Input::Key(Key::Up),
        0xff54 | 0xff99 => return Input::Key(Key::Down),
        // Home, End, Tab, ISO_Left_Tab, Delete, Prior, Next, and the keypad
        // Home, End, Prior, Next, Delete.
        0xff50 | 0xff57 | 0xff09 | 0xfe20 | 0xffff | 0xff55 | 0xff56 | 0xff95 | 0xff9c | 0xff9a | 0xff9b
        | 0xff9f => return Input::Key(Key::Move),
        SPACE | KP_SPACE => return Input::Key(Key::Space),
        RETURN | KP_ENTER => return Input::Key(Key::Enter),
        BACKSPACE => return Input::Key(Key::Backspace),
        _ => {}
    }
    if let Some(c) = char::from_u32(unicode)
        && c.is_ascii_graphic()
    {
        return Input::Key(Key::Char(c));
    }
    if active { Input::Swallow } else { Input::Pass }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_m006_keys() {
        assert_eq!(translate('a' as u32, 'a' as u32, 0, false), Input::Key(Key::Char('a')));
        assert_eq!(translate('A' as u32, 'A' as u32, MOD_SHIFT, false), Input::Key(Key::Char('A')));
        assert_eq!(translate('.' as u32, '.' as u32, 0, true), Input::Key(Key::Char('.')));
        assert_eq!(translate(0x20, 0x20, 0, false), Input::Key(Key::Space));
        assert_eq!(translate(RETURN, 0x0d, 0, false), Input::Key(Key::Enter));
        assert_eq!(translate(KP_ENTER, 0x0d, 0, true), Input::Key(Key::Enter));
        assert_eq!(translate(BACKSPACE, 0x08, 0, true), Input::Key(Key::Backspace));
        assert_eq!(translate('a' as u32, 'a' as u32, MOD_CTRL, true), Input::Pass);
        assert_eq!(translate('a' as u32, 'a' as u32, MOD_ALT, true), Input::Pass);
        assert_eq!(translate(0xff2a, 0, 0, true), Input::Toggle(None));
        assert_eq!(translate(MUHENKAN, 0, 0, true), Input::Toggle(Some(false)));
        // Alt+` and Alt with a toggle key toggle; with Ctrl or Shift too, or
        // ` without Alt, they do not.
        for active in [false, true] {
            assert_eq!(translate(GRAVE, GRAVE, MOD_ALT, active), Input::Toggle(None));
            assert_eq!(translate(0xff2a, 0, MOD_ALT, active), Input::Toggle(None));
        }
        assert_eq!(translate(GRAVE, GRAVE, MOD_ALT | MOD_CTRL, true), Input::Pass);
        assert_eq!(translate(0x7e, 0x7e, MOD_ALT | MOD_SHIFT, true), Input::Pass);
        assert_eq!(translate(GRAVE, GRAVE, MOD_CTRL, true), Input::Pass);
        assert_eq!(translate(GRAVE, GRAVE, 0, false), Input::Key(Key::Char('`')));
        // Ctrl+J, Ctrl+K and the table's keys reach the machine with or
        // without a preedit (the machine passes them on).
        for active in [false, true] {
            assert_eq!(translate('j' as u32, 'j' as u32, MOD_CTRL, active), Input::Key(Key::Convert));
            assert_eq!(translate('k' as u32, 'k' as u32, MOD_CTRL, active), Input::Key(Key::Approve));
            assert_eq!(translate(HENKAN_MODE, 0, 0, active), Input::Key(Key::Convert));
            assert_eq!(translate(ESCAPE, 0x1b, 0, active), Input::Key(Key::Escape));
            assert_eq!(translate(0xff51, 0, 0, active), Input::Key(Key::Left));
            for sym in [0xff50, 0xff57, 0xff09, 0xffff] {
                assert_eq!(translate(sym, 0, 0, active), Input::Key(Key::Move), "{sym:#x}");
            }
        }
        // Keys outside the table: swallowed while the preedit is not empty.
        assert_eq!(translate(0xffe1, 0, MOD_SHIFT, true), Input::Swallow);
        assert_eq!(translate(0xffe1, 0, MOD_SHIFT, false), Input::Pass);
    }
}
