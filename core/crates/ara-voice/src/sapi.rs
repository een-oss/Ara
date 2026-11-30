//! Windows speech output through SAPI (`ISpVoice`), the speech engine that ships
//! with Windows. No model download and no network: what is spoken comes from the
//! voices installed on this machine, and the languages that can be spoken are
//! exactly the ones those voices cover.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use ara_core_api::{AraError, AraResult};
use windows::core::{GUID, PCWSTR};
use windows::Win32::Media::Speech::ISpVoice;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED};

/// {96749377-3391-11D2-9EE3-00C04F797396}, the SpVoice coclass.
const CLSID_SP_VOICE: GUID = GUID::from_u128(0x96749377_3391_11d2_9ee3_00c04f797396);

const SPF_ASYNC: u32 = 1;
const SPF_PURGEBEFORESPEAK: u32 = 2;
const SPF_IS_NOT_XML: u32 = 8;

thread_local! {
    /// The voice object is COM apartment-bound, so it lives per thread. The UI
    /// thread is the only one that speaks.
    static VOICE: RefCell<Option<ISpVoice>> = const { RefCell::new(None) };
}

static COM_READY: AtomicBool = AtomicBool::new(false);

fn com_ready() -> bool {
    if COM_READY.load(Ordering::Relaxed) {
        return true;
    }
    // S_FALSE (already initialised) and S_OK both mean COM is usable here.
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    if hr.is_ok() {
        COM_READY.store(true, Ordering::Relaxed);
        true
    } else {
        false
    }
}

fn with_voice<T>(f: impl FnOnce(&ISpVoice) -> T) -> Option<T> {
    if !com_ready() {
        return None;
    }
    VOICE.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            let created: windows::core::Result<ISpVoice> =
                unsafe { CoCreateInstance(&CLSID_SP_VOICE, None, CLSCTX_ALL) };
            *slot = created.ok();
        }
        slot.as_ref().map(f)
    })
}

pub(crate) fn available() -> bool {
    with_voice(|_| ()).is_some()
}

pub(crate) fn speak(text: &str) -> AraResult<()> {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let flags = SPF_ASYNC | SPF_PURGEBEFORESPEAK | SPF_IS_NOT_XML;
    let result = with_voice(|voice| unsafe {
        voice
            .Speak(PCWSTR(wide.as_ptr()), flags, None)
            .map_err(|e| e.code().0)
    });
    match result {
        None => Err(AraError::Unsupported("the Windows speech engine could not start".into())),
        Some(Ok(())) => Ok(()),
        Some(Err(code)) => Err(AraError::Internal(format!("speech engine refused (hr {code:#x})"))),
    }
}

pub(crate) fn stop() -> AraResult<()> {
    let result = with_voice(|voice| unsafe {
        // A null string with purge stops whatever is being spoken.
        voice
            .Speak(PCWSTR(std::ptr::null()), SPF_PURGEBEFORESPEAK, None)
            .map_err(|e| e.code().0)
    });
    match result {
        None => Err(AraError::Unsupported("the Windows speech engine could not start".into())),
        Some(Ok(())) => Ok(()),
        Some(Err(code)) => Err(AraError::Internal(format!("speech engine refused (hr {code:#x})"))),
    }
}
