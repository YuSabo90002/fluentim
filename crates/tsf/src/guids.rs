//! The fixed identities of the text service.

use windows_core::GUID;

/// The COM class of the text service.
pub const CLSID: GUID = GUID::from_u128(0x8e94b71f_b0a3_4403_9e50_304ea1e45bc4);
/// The input processor profile (Japanese).
pub const PROFILE: GUID = GUID::from_u128(0x7f5d71c5_964b_4342_9dd1_84d25e62765a);
/// Display attribute of the preedit.
pub const ATTR_INPUT: GUID = GUID::from_u128(0x3de8b5d4_8493_4798_971b_9f2ebdd96a7a);
/// Display attribute of the target of candidate mode.
pub const ATTR_FOCUSED: GUID = GUID::from_u128(0xdd0bdca8_a6f9_4080_8651_984f8a42f715);
/// Display attribute of the held and not yet judged parts (`pending = color`).
pub const ATTR_PENDING: GUID = GUID::from_u128(0xb91b9e57_db1c_4e14_a19d_cf015541ed0b);
/// The candidate list UI element (`ITfUIElement::GetGUID`).
pub const CANDIDATE_UI: GUID = GUID::from_u128(0xcc70c5df_2176_4acc_9d17_bd2f48c48b8a);
/// Japanese (Japan).
pub const LANGID: u16 = 0x0411;
/// The name shown in the language settings.
pub const NAME: &str = "fluentim";

/// `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}` in upper case.
pub fn braced(g: &GUID) -> String {
    format!("{{{}}}", format!("{g:?}").to_uppercase())
}
