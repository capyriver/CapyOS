//! Clipboard text: read, write, and the history the Clipboard tab shows.

use windows::Win32::Foundation::{HANDLE, HGLOBAL};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

const CF_UNICODETEXT: u32 = 13;

pub fn get_text() -> Option<String> {
    unsafe {
        for _ in 0..5 { if OpenClipboard(None).is_ok() { break; } std::thread::sleep(std::time::Duration::from_millis(15)); }
        let mut out = None;
        if let Ok(h) = GetClipboardData(CF_UNICODETEXT) {
            let p = GlobalLock(HGLOBAL(h.0)) as *const u16;
            if !p.is_null() {
                let mut n = 0; while *p.add(n) != 0 && n < 1_000_000 { n += 1; }
                out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, n)));
                let _ = GlobalUnlock(HGLOBAL(h.0));
            }
        }
        let _ = CloseClipboard();
        out
    }
}

pub fn set_text(s: &str) {
    unsafe {
        let w: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
        if OpenClipboard(None).is_err() { return; }
        let _ = EmptyClipboard();
        if let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, w.len() * 2) {
            let p = GlobalLock(h) as *mut u16;
            if !p.is_null() { std::ptr::copy_nonoverlapping(w.as_ptr(), p, w.len()); let _ = GlobalUnlock(h); let _ = SetClipboardData(CF_UNICODETEXT, HANDLE(h.0)); }
        }
        let _ = CloseClipboard();
    }
    IGNORE.with(|i| *i.borrow_mut() = Some(s.to_string()));
}

thread_local! { static IGNORE: std::cell::RefCell<Option<String>> = std::cell::RefCell::new(None); }

/// Clipboard history, newest first, no duplicates, at most 30 entries.
#[derive(Default)]
pub struct History { pub items: Vec<(String, std::time::SystemTime)> }

impl History {
    /// Called on WM_CLIPBOARDUPDATE.
    pub fn changed(&mut self) -> bool {
        let Some(t) = get_text() else { return false };
        if t.trim().is_empty() { return false; }
        if IGNORE.with(|i| i.borrow_mut().take()).as_deref() == Some(&t) && self.items.first().map(|x| &x.0) == Some(&t) { return false; }
        self.items.retain(|x| x.0 != t);
        self.items.insert(0, (t, std::time::SystemTime::now()));
        self.items.truncate(30);
        true
    }
}
