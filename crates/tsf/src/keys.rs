//! Windows virtual keys -> what the input machine sees (the key table). The
//! same keys and actions as fcitx5's keysym table (crates/fcitx5/src/keysym.rs).

use fluentim_core::Input;
use fluentim_input::Key;

/// Shift is down.
pub const MOD_SHIFT: u32 = 1;
/// Ctrl is down.
pub const MOD_CTRL: u32 = 2;
/// Alt is down.
pub const MOD_ALT: u32 = 4;

pub const VK_BACK: u16 = 0x08;
pub const VK_TAB: u16 = 0x09;
pub const VK_RETURN: u16 = 0x0D;
pub const VK_KANJI: u16 = 0x19;
pub const VK_ESCAPE: u16 = 0x1B;
pub const VK_CONVERT: u16 = 0x1C;
pub const VK_NONCONVERT: u16 = 0x1D;
pub const VK_SPACE: u16 = 0x20;
pub const VK_PRIOR: u16 = 0x21;
pub const VK_NEXT: u16 = 0x22;
pub const VK_END: u16 = 0x23;
pub const VK_HOME: u16 = 0x24;
pub const VK_LEFT: u16 = 0x25;
pub const VK_UP: u16 = 0x26;
pub const VK_RIGHT: u16 = 0x27;
pub const VK_DOWN: u16 = 0x28;
pub const VK_DELETE: u16 = 0x2E;
/// The Hankaku/Zenkaku key of a Japanese keyboard sends these two in turn.
pub const VK_OEM_AUTO: u16 = 0xF3;
pub const VK_OEM_ENLW: u16 = 0xF4;

/// Maps a key press: `vk` the virtual key, `ch` the character it types with
/// the current keyboard state (none for keys that type nothing), `mods` a
/// combination of `MOD_*`, `active` whether the preedit is not empty.
///
/// The keys of the table (Ctrl+J, Ctrl+K, Henkan, Escape, the arrows and the
/// moving keys) become [`Input::Key`] whether or not the preedit is empty:
/// with an empty preedit the machine returns false and the application gets
/// the key.
pub fn translate(vk: u16, ch: Option<char>, mods: u32, active: bool) -> Input {
    // Kanji and the Hankaku/Zenkaku key, also with Alt: a Japanese layout
    // makes Alt+Hankaku/Zenkaku (where the ` key of a US keyboard is) the
    // Kanji key with Alt still down.
    if mods & MOD_CTRL == 0 && matches!(vk, VK_KANJI | VK_OEM_AUTO | VK_OEM_ENLW) {
        return Input::Toggle(None);
    }
    if mods & (MOD_CTRL | MOD_ALT) != 0 {
        // Ctrl alone (no Shift, no Alt): Ctrl+J converts, Ctrl+K approves.
        if mods & (MOD_CTRL | MOD_ALT | MOD_SHIFT) == MOD_CTRL {
            match vk {
                0x4A => return Input::Key(Key::Convert),
                0x4B => return Input::Key(Key::Approve),
                _ => {}
            }
        }
        return Input::Pass;
    }
    match vk {
        VK_NONCONVERT => return Input::Toggle(Some(false)),
        // The conversion key does what Ctrl+J does.
        VK_CONVERT => return Input::Key(Key::Convert),
        VK_ESCAPE => return Input::Key(Key::Escape),
        // The keypad arrows send the same keys with NumLock off.
        VK_LEFT => return Input::Key(Key::Left),
        VK_RIGHT => return Input::Key(Key::Right),
        VK_UP => return Input::Key(Key::Up),
        VK_DOWN => return Input::Key(Key::Down),
        VK_HOME | VK_END | VK_TAB | VK_DELETE | VK_PRIOR | VK_NEXT => return Input::Key(Key::Move),
        VK_SPACE => return Input::Key(Key::Space),
        VK_RETURN => return Input::Key(Key::Enter),
        VK_BACK => return Input::Key(Key::Backspace),
        _ => {}
    }
    if let Some(c) = ch
        && c.is_ascii_graphic()
    {
        return Input::Key(Key::Char(c));
    }
    if active { Input::Swallow } else { Input::Pass }
}

/// Whether the text service takes a key (`OnTestKeyDown`) that maps to
/// `input`, with the IME `open` (direct input off) and the preedit `active`.
/// With an empty preedit only a character starts one; every other key goes to
/// the application, so nothing is taken that the machine would not use. With
/// a preedit every key of the table is taken: one that the machine handles
/// but does not consume (Enter, the moving keys) is reported as not eaten from
/// `OnKeyDown`, after its commit is written, and reaches the application.
pub fn would_take(input: Input, open: bool, active: bool) -> bool {
    match input {
        Input::Pass => false,
        Input::Swallow | Input::Toggle(_) => true,
        Input::Key(_) if !open => false,
        Input::Key(_) if active => true,
        Input::Key(k) => matches!(k, Key::Char(_)),
    }
}
