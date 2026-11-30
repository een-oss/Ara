//! Putting text on the system clipboard.
//!
//! The phone's message menu has Copy. On Windows that is the Win32 clipboard:
//! open it, empty it, hand it one CF_UNICODETEXT block, close it. There is no
//! clipboard backend for the other systems this crate is built on, so the copy
//! reports that instead of pretending it worked.
//!
//! The clipboard is shared with every other program on the machine: whatever is
//! copied replaces what was there, which is what the user asked for.

/// Put `text` on the system clipboard, replacing what was there.
#[cfg(windows)]
pub fn copy_text(text: &str) -> Result<(), String> {
    use std::ptr;
    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows_sys::Win32::System::Ole::CF_UNICODETEXT;
    use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

    // Closed even if a step in the middle fails: a clipboard left open locks
    // every other program out of it.
    struct CloseOnDrop;
    impl Drop for CloseOnDrop {
        fn drop(&mut self) {
            unsafe {
                CloseClipboard();
            }
        }
    }

    unsafe {
        if OpenClipboard(ptr::null_mut()) == 0 {
            return Err("another program is using the clipboard".into());
        }
        let _close = CloseOnDrop;
        if EmptyClipboard() == 0 {
            return Err("the clipboard could not be emptied".into());
        }
        // UTF-16 with the terminator: the format Win32 callers expect.
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let block = GlobalAlloc(GMEM_MOVEABLE, wide.len() * std::mem::size_of::<u16>());
        if block.is_null() {
            return Err("there was not enough memory to copy".into());
        }
        let dest = GlobalLock(block) as *mut u16;
        if dest.is_null() {
            return Err("the clipboard block could not be locked".into());
        }
        ptr::copy_nonoverlapping(wide.as_ptr(), dest, wide.len());
        GlobalUnlock(block);
        if SetClipboardData(CF_UNICODETEXT as u32, block as HANDLE).is_null() {
            return Err("the clipboard refused the text".into());
        }
    }
    Ok(())
}

/// The most the app will take from the clipboard in one read, in bytes of
/// UTF-16 text. A huge copied block is cut here, before it is turned into a
/// Rust string.
pub const MAX_READ_BYTES: usize = 4 * 1024 * 1024;

/// Read the clipboard's text once, only when the user asks. Nothing watches
/// the clipboard in the background. `Ok(None)` means it holds no text.
#[cfg(windows)]
pub fn read_text() -> Result<Option<String>, String> {
    use std::ptr;
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    };
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    use windows_sys::Win32::System::Ole::CF_UNICODETEXT;

    struct CloseOnDrop;
    impl Drop for CloseOnDrop {
        fn drop(&mut self) {
            unsafe {
                CloseClipboard();
            }
        }
    }

    unsafe {
        if IsClipboardFormatAvailable(CF_UNICODETEXT as u32) == 0 {
            return Ok(None);
        }
        if OpenClipboard(ptr::null_mut()) == 0 {
            return Err("another program is using the clipboard".into());
        }
        let _close = CloseOnDrop;
        let handle = GetClipboardData(CF_UNICODETEXT as u32);
        if handle.is_null() {
            return Ok(None);
        }
        let size = GlobalSize(handle as _).min(MAX_READ_BYTES);
        let src = GlobalLock(handle as _) as *const u16;
        if src.is_null() {
            return Err("the clipboard block could not be locked".into());
        }
        let units = size / 2;
        let slice = std::slice::from_raw_parts(src, units);
        let end = slice.iter().position(|&c| c == 0).unwrap_or(units);
        let text = String::from_utf16_lossy(&slice[..end]);
        GlobalUnlock(handle as _);
        Ok(Some(text))
    }
}

#[cfg(not(windows))]
pub fn read_text() -> Result<Option<String>, String> {
    Err("reading the clipboard is only built for Windows".into())
}

/// Nothing to copy with on this system: say so rather than silently do nothing.
#[cfg(not(windows))]
pub fn copy_text(_text: &str) -> Result<(), String> {
    Err("copying to the clipboard is only built for Windows".into())
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(not(windows))]
    fn the_stub_says_why_it_cannot_copy() {
        let err = super::copy_text("hello").unwrap_err();
        assert!(err.contains("Windows"), "{err}");
    }
}
