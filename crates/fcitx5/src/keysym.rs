//! X keysym -> what the input machine sees (sekkai M001 key behaviour).

use sekkai_input::Key;

use crate::{MOD_ALT, MOD_CTRL};

/// The frontend's view of a key event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// The application gets the key.
    Pass,
    /// The IME takes the key and does nothing (a key M001 has no action for
    /// while the preedit is not empty: nothing flushes, nothing is lost).
    Swallow,
    /// Switch direct input off or on (`None` toggles).
    Toggle(Option<bool>),
    Key(Key),
}

const SPACE: u32 = 0x20;
const KP_SPACE: u32 = 0xff80;
const BACKSPACE: u32 = 0xff08;
const RETURN: u32 = 0xff0d;
const KP_ENTER: u32 = 0xff8d;
const MUHENKAN: u32 = 0xff22;
const HENKAN_MODE: u32 = 0xff23;

/// Maps a key press. `active`: the preedit is not empty.
pub fn translate(sym: u32, unicode: u32, mods: u32, active: bool) -> Input {
    if mods & (MOD_CTRL | MOD_ALT) != 0 {
        return Input::Pass;
    }
    match sym {
        // Kanji, Zenkaku, Hankaku, Zenkaku_Hankaku.
        0xff21 | 0xff28 | 0xff29 | 0xff2a => return Input::Toggle(None),
        HENKAN_MODE => return Input::Toggle(Some(true)),
        MUHENKAN => return Input::Toggle(Some(false)),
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
    use crate::MOD_SHIFT;

    #[test]
    fn maps_m001_keys() {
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
        // Arrows, Tab, Delete: the application's when the preedit is empty,
        // swallowed otherwise.
        for sym in [0xff51, 0xff09, 0xffff, 0xff50, 0xff57] {
            assert_eq!(translate(sym, 0, 0, false), Input::Pass, "{sym:#x}");
            assert_eq!(translate(sym, 0, 0, true), Input::Swallow, "{sym:#x}");
        }
    }
}
