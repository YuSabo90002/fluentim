//! The display attributes of the preedit: every span underlined; the target of
//! candidate mode also highlighted (the system's selection colours).

use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Foundation::{E_INVALIDARG, E_NOTIMPL, S_FALSE};
use windows::Win32::UI::TextServices::{
    IEnumTfDisplayAttributeInfo, IEnumTfDisplayAttributeInfo_Impl, ITfDisplayAttributeInfo, ITfDisplayAttributeInfo_Impl,
    TF_ATTR_INPUT, TF_ATTR_TARGET_CONVERTED, TF_CT_NONE, TF_CT_SYSCOLOR, TF_DA_COLOR, TF_DA_COLOR_0, TF_DISPLAYATTRIBUTE,
    TF_LS_SOLID,
};
use windows_core::{BOOL, BSTR, GUID, Result, implement};

use super::guard::guarded;
use crate::guids::{ATTR_FOCUSED, ATTR_INPUT};
use crate::text::Look;

/// `COLOR_HIGHLIGHT` and `COLOR_HIGHLIGHTTEXT`.
const COLOR_HIGHLIGHT: i32 = 13;
const COLOR_HIGHLIGHTTEXT: i32 = 14;

const LOOKS: [Look; 2] = [Look::Input, Look::Focused];

pub fn guid(look: Look) -> GUID {
    match look {
        Look::Input => ATTR_INPUT,
        Look::Focused => ATTR_FOCUSED,
    }
}

fn none() -> TF_DA_COLOR {
    TF_DA_COLOR { r#type: TF_CT_NONE, Anonymous: TF_DA_COLOR_0 { nIndex: 0 } }
}

fn system(index: i32) -> TF_DA_COLOR {
    TF_DA_COLOR { r#type: TF_CT_SYSCOLOR, Anonymous: TF_DA_COLOR_0 { nIndex: index } }
}

fn attribute(look: Look) -> TF_DISPLAYATTRIBUTE {
    match look {
        Look::Input => TF_DISPLAYATTRIBUTE {
            crText: none(),
            crBk: none(),
            lsStyle: TF_LS_SOLID,
            fBoldLine: BOOL(0),
            crLine: none(),
            bAttr: TF_ATTR_INPUT,
        },
        Look::Focused => TF_DISPLAYATTRIBUTE {
            crText: system(COLOR_HIGHLIGHTTEXT),
            crBk: system(COLOR_HIGHLIGHT),
            lsStyle: TF_LS_SOLID,
            fBoldLine: BOOL(1),
            crLine: none(),
            bAttr: TF_ATTR_TARGET_CONVERTED,
        },
    }
}

#[implement(ITfDisplayAttributeInfo)]
pub struct AttributeInfo {
    look: Look,
}

impl AttributeInfo {
    pub fn of(guid: &GUID) -> Option<ITfDisplayAttributeInfo> {
        LOOKS
            .into_iter()
            .find(|&l| self::guid(l) == *guid)
            .map(|look| AttributeInfo { look }.into())
    }
}

impl ITfDisplayAttributeInfo_Impl for AttributeInfo_Impl {
    fn GetGUID(&self) -> Result<GUID> {
        Ok(guid(self.look))
    }

    fn GetDescription(&self) -> Result<BSTR> {
        Ok(BSTR::from(match self.look {
            Look::Input => "fluentim preedit",
            Look::Focused => "fluentim candidate target",
        }))
    }

    fn GetAttributeInfo(&self, pda: *mut TF_DISPLAYATTRIBUTE) -> Result<()> {
        guarded(|| {
            if pda.is_null() {
                return Err(E_INVALIDARG.into());
            }
            // SAFETY: the caller passes a writable TF_DISPLAYATTRIBUTE.
            unsafe { *pda = attribute(self.look) };
            Ok(())
        })
    }

    fn SetAttributeInfo(&self, _pda: *const TF_DISPLAYATTRIBUTE) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn Reset(&self) -> Result<()> {
        Ok(())
    }
}

#[implement(IEnumTfDisplayAttributeInfo)]
pub struct AttributeEnum {
    pos: AtomicUsize,
}

impl AttributeEnum {
    pub fn new() -> IEnumTfDisplayAttributeInfo {
        AttributeEnum { pos: AtomicUsize::new(0) }.into()
    }
}

impl IEnumTfDisplayAttributeInfo_Impl for AttributeEnum_Impl {
    fn Clone(&self) -> Result<IEnumTfDisplayAttributeInfo> {
        Ok(AttributeEnum { pos: AtomicUsize::new(self.pos.load(Ordering::Relaxed)) }.into())
    }

    fn Next(&self, ulcount: u32, rginfo: *mut Option<ITfDisplayAttributeInfo>, pcfetched: *mut u32) -> Result<()> {
        guarded(|| {
            if rginfo.is_null() {
                return Err(E_INVALIDARG.into());
            }
            let mut n = 0usize;
            while n < ulcount as usize && self.pos.load(Ordering::Relaxed) < LOOKS.len() {
                let look = LOOKS[self.pos.load(Ordering::Relaxed)];
                // SAFETY: the caller passes an array of `ulcount` entries.
                unsafe { rginfo.add(n).write(Some(AttributeInfo { look }.into())) };
                self.pos.store(self.pos.load(Ordering::Relaxed) + 1, Ordering::Relaxed);
                n += 1;
            }
            if !pcfetched.is_null() {
                // SAFETY: a writable count when not null.
                unsafe { *pcfetched = n as u32 };
            }
            if n < ulcount as usize { Err(S_FALSE.into()) } else { Ok(()) }
        })
    }

    fn Reset(&self) -> Result<()> {
        self.pos.store(0, Ordering::Relaxed);
        Ok(())
    }

    fn Skip(&self, ulcount: u32) -> Result<()> {
        let to = self.pos.load(Ordering::Relaxed) + ulcount as usize;
        self.pos.store(to.min(LOOKS.len()), Ordering::Relaxed);
        if to > LOOKS.len() { Err(S_FALSE.into()) } else { Ok(()) }
    }
}
