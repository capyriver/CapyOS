//! Windows tab: the open app windows (like Alt+Tab), switch to one or close it.

use windows::Win32::Foundation::{BOOL, HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone)]
pub struct Win { pub hwnd: isize, pub title: String, pub app: String, pub minimized: bool }

pub fn list(skip_own: u32) -> Vec<Win> {
    unsafe extern "system" fn each(h: HWND, lp: LPARAM) -> BOOL {
        let (v, own) = &mut *(lp.0 as *mut (Vec<Win>, u32));
        if !IsWindowVisible(h).as_bool() || GetWindow(h, GW_OWNER).map_or(false, |o| !o.is_invalid()) { return true.into(); }
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        if ex & WS_EX_TOOLWINDOW.0 != 0 && ex & WS_EX_APPWINDOW.0 == 0 { return true.into(); }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut u32 as _, 4);
        if cloaked != 0 { return true.into(); }
        let mut t = [0u16; 256];
        let n = GetWindowTextW(h, &mut t) as usize;
        if n == 0 { return true.into(); }
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if pid == *own { return true.into(); }
        let mut app = String::new();
        if let Ok(ph) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut b = [0u16; 400]; let mut len = b.len() as u32;
            if QueryFullProcessImageNameW(ph, PROCESS_NAME_WIN32, windows::core::PWSTR(b.as_mut_ptr()), &mut len).is_ok() {
                let p = String::from_utf16_lossy(&b[..len as usize]);
                app = p.rsplit('\\').next().unwrap_or("").trim_end_matches(".exe").to_string();
            }
            let _ = windows::Win32::Foundation::CloseHandle(ph);
        }
        let title = String::from_utf16_lossy(&t[..n]);
        if app.eq_ignore_ascii_case("explorer") && (title == "Program Manager" || title.is_empty()) { return true.into(); }
        v.push(Win { hwnd: h.0 as isize, title, app, minimized: IsIconic(h).as_bool() });
        true.into()
    }
    let mut st: (Vec<Win>, u32) = (vec![], skip_own);
    unsafe { let _ = EnumWindows(Some(each), LPARAM(&mut st as *mut _ as isize)); }
    st.0
}

pub fn activate(h: isize) {
    unsafe {
        let h = HWND(h as _);
        if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); }
        let _ = SetForegroundWindow(h);
    }
}

pub fn close(h: isize) { unsafe { let _ = PostMessageW(HWND(h as _), WM_CLOSE, WPARAM(0), LPARAM(0)); } }
