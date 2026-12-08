//! Desktop mouse for the scene: a low-level hook takes clicks and the wheel only inside the rectangles the page
//! publishes, and only when the desktop itself is under the cursor. Everything else reaches Windows as usual.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering};
use std::sync::Mutex;
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;

pub const WM_STAGE_IN: u32 = WM_APP + 30;

static RECTS: Mutex<Vec<RECT>> = Mutex::new(Vec::new());
static WHEEL: Mutex<RECT> = Mutex::new(RECT { left: 0, top: 0, right: 0, bottom: 0 });
static MAIN: AtomicIsize = AtomicIsize::new(0);
static OX: AtomicI32 = AtomicI32::new(0);
static OY: AtomicI32 = AtomicI32::new(0);
static DOWN: AtomicBool = AtomicBool::new(false);
pub static ENABLED: AtomicBool = AtomicBool::new(false);

/// "x,y,w,h;Wx,y,w,h;..." from the page (W = the wheel area).
pub fn set_rects(s: &str) {
    let mut v = Vec::new();
    let mut wheel = RECT::default();
    for part in s.split(';') {
        let (is_w, p) = match part.strip_prefix('W') { Some(r) => (true, r), None => (false, part) };
        let n: Vec<i32> = p.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if n.len() == 4 {
            let r = RECT { left: n[0], top: n[1], right: n[0] + n[2], bottom: n[1] + n[3] };
            if is_w { wheel = r } else { v.push(r) }
        }
    }
    *RECTS.lock().unwrap() = v;
    *WHEEL.lock().unwrap() = wheel;
}

/// Is the desktop (or the test window) the thing under this point?
pub fn on_desktop(pt: POINT) -> bool {
    unsafe {
        let h = WindowFromPoint(pt);
        if h.is_invalid() { return false; }
        let root = GetAncestor(h, GA_ROOT);
        let mut c = [0u16; 64];
        let n = GetClassNameW(if root.is_invalid() { h } else { root }, &mut c) as usize;
        let cls = String::from_utf16_lossy(&c[..n]);
        cls == "Progman" || cls == "WorkerW" || cls == "NotchBarRsStage"
    }
}

fn inside(x: i32, y: i32, wheel: bool) -> bool {
    let p = |r: &RECT| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
    RECTS.lock().map(|v| v.iter().any(p)).unwrap_or(false) || (wheel && WHEEL.lock().map(|r| p(&r)).unwrap_or(false))
}

unsafe extern "system" fn hook(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 && ENABLED.load(Ordering::Relaxed) {
        let m = &*(lp.0 as *const MSLLHOOKSTRUCT);
        let (x, y) = (m.pt.x - OX.load(Ordering::Relaxed), m.pt.y - OY.load(Ordering::Relaxed));
        let main = HWND(MAIN.load(Ordering::Relaxed) as _);
        let pack = LPARAM(((y as u16 as isize) << 16) | (x as u16 as isize));
        match wp.0 as u32 {
            WM_LBUTTONDOWN if on_desktop(m.pt) && inside(x, y, false) => { DOWN.store(true, Ordering::Relaxed); let _ = PostMessageW(main, WM_STAGE_IN, WPARAM(1), pack); return LRESULT(1); }
            WM_LBUTTONUP if DOWN.swap(false, Ordering::Relaxed) => { let _ = PostMessageW(main, WM_STAGE_IN, WPARAM(2), pack); return LRESULT(1); }
            WM_MOUSEWHEEL if on_desktop(m.pt) && inside(x, y, true) => {
                let d = (m.mouseData >> 16) as i16 as isize;
                let _ = PostMessageW(main, WM_STAGE_IN, WPARAM(3 | ((d as usize) << 8)), pack);
                return LRESULT(1);
            }
            _ => {}
        }
    }
    CallNextHookEx(None, code, wp, lp)
}

/// Starts the hook on its own thread (it needs a message loop that is never busy).
pub fn start(main: HWND, origin: (i32, i32)) {
    MAIN.store(main.0 as isize, Ordering::Relaxed);
    OX.store(origin.0, Ordering::Relaxed);
    OY.store(origin.1, Ordering::Relaxed);
    std::thread::spawn(|| unsafe {
        let h = SetWindowsHookExW(WH_MOUSE_LL, Some(hook), None, 0);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {}
        if let Ok(h) = h { let _ = UnhookWindowsHookEx(h); }
        let _ = w!("");
    });
}
