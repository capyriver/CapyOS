//! Claude and ChatGPT inside NotchBar (same idea as 3.13): WebView2 cannot draw into the layered panel, so each
//! chat lives in a popup owned by the panel that sits exactly over the panel's content area and reaches below it.
//! Each service keeps its own page, so switching keeps the open chat. Sign-ins persist in %LOCALAPPDATA%\NotchBar\AI.
//! Pages hidden for a minute are suspended, so closed chats cost nothing.

use std::cell::RefCell;
use std::sync::mpsc;
use std::time::Instant;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler, NewWindowRequestedEventHandler, TrySuspendCompletedHandler};
use windows::core::{w, Interface, HSTRING, PWSTR};
use windows::Win32::Foundation::{COLORREF, E_POINTER, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE};
use windows::Win32::Graphics::Gdi::{CreateSolidBrush, DeleteObject, FillRect, HDC};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::EventRegistrationToken;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const NAMES: [&str; 2] = ["Claude", "ChatGPT"];
const HOME: [&str; 2] = ["https://claude.ai/recents", "https://chatgpt.com/"];
const NEW: [&str; 2] = ["https://claude.ai/new", "https://chatgpt.com/"];
/// Posted to the main window when the chat loses activation; lParam = the window that got it.
pub const WM_AI_DEACT: u32 = WM_APP + 41;
/// Sign-in pages stay inside the chat; every other new window opens in the normal browser.
const AUTH: [&str; 11] = ["accounts.google.com", "appleid.apple.com", "login.microsoftonline.com", "login.live.com", "auth.openai.com", "auth0.openai.com", "claude.ai", "anthropic.com", "chatgpt.com", "openai.com", "challenges.cloudflare.com"];

thread_local! {
    static WND: std::cell::Cell<isize> = std::cell::Cell::new(0);
    static FOCUS: RefCell<Option<ICoreWebView2Controller>> = RefCell::new(None);
}

/// Is `h` the chat popup or one of its WebView windows?
pub fn is(h: HWND) -> bool {
    let a = WND.with(|w| w.get());
    if a == 0 || h.is_invalid() { return false; }
    unsafe { h.0 as isize == a || GetAncestor(h, GA_ROOT).0 as isize == a }
}

unsafe extern "system" fn ai_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => {
            let mut r = RECT::default();
            let _ = GetClientRect(h, &mut r);
            let b = CreateSolidBrush(COLORREF(0x001C171A));
            FillRect(HDC(wp.0 as _), &r, b);
            let _ = DeleteObject(b);
            LRESULT(1)
        }
        WM_SETFOCUS => { FOCUS.with(|f| if let Some(c) = f.borrow().as_ref() { let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); }); LRESULT(0) }
        WM_MOUSEACTIVATE => LRESULT(MA_ACTIVATE as isize),
        WM_ACTIVATE => {
            if wp.0 & 0xFFFF == 0 { if let Ok(o) = GetWindow(h, GW_OWNER) { if let Ok(main) = GetWindow(o, GW_OWNER) { let _ = PostMessageW(main, WM_AI_DEACT, WPARAM(0), lp); } } }
            LRESULT(0)
        }
        _ => DefWindowProcW(h, m, wp, lp),
    }
}

pub struct Ai {
    pub hwnd: HWND,
    env: Option<ICoreWebView2Environment>,
    ctl: [Option<ICoreWebView2Controller>; 2],
    wv: [Option<ICoreWebView2>; 2],
    which: usize,
    shown: bool,
    pub failed: bool,
    rc: RECT,
    hidden_at: Option<Instant>,
    suspended: bool,
}

impl Ai {
    /// The popup, owned by the panel (so it always stays above it). The browser starts on first use.
    pub fn new(panel: HWND) -> Option<Ai> {
        unsafe {
            let inst = GetModuleHandleW(None).ok()?;
            let wc = WNDCLASSW { lpfnWndProc: Some(ai_proc), hInstance: inst.into(), lpszClassName: w!("NotchBarRsAI"), hCursor: LoadCursorW(None, IDC_ARROW).ok()?, ..Default::default() };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, w!("NotchBarRsAI"), w!("NotchBar AI"), WS_POPUP | WS_CLIPCHILDREN, 0, 0, 10, 10, panel, None, inst, None).ok()?;
            let round = 2i32; let dark = 1i32;
            let _ = DwmSetWindowAttribute(hwnd, DWMWINDOWATTRIBUTE(33), &round as *const _ as _, 4);
            let _ = DwmSetWindowAttribute(hwnd, DWMWINDOWATTRIBUTE(20), &dark as *const _ as _, 4);
            WND.with(|w| w.set(hwnd.0 as isize));
            Some(Ai { hwnd, env: None, ctl: [None, None], wv: [None, None], which: 0, shown: false, failed: false, rc: RECT::default(), hidden_at: None, suspended: false })
        }
    }

    fn env(&mut self) -> Option<ICoreWebView2Environment> {
        if self.env.is_none() && !self.failed {
            // a plain browser: none of the desktop scene's flags (muted audio, autoplay)
            std::env::remove_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS");
            let dev = std::env::args().any(|a| a == "--dev");
            let data = HSTRING::from(std::env::var("LOCALAPPDATA").unwrap_or_default() + if dev { "\\NotchBarDev\\AI" } else { "\\NotchBar\\AI" });
            let (tx, rx) = mpsc::channel();
            let r = CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
                Box::new(move |h| unsafe { CreateCoreWebView2EnvironmentWithOptions(None, &data, None, &h).map_err(webview2_com::Error::WindowsError) }),
                Box::new(move |err, e| { err?; tx.send(e).ok(); Ok(()) }),
            );
            self.env = if r.is_ok() { rx.recv().ok().flatten() } else { None };
            crate::log(&format!("ai env: {}", self.env.is_some()));
            if self.env.is_none() { self.failed = true; }
        }
        self.env.clone()
    }

    fn make(&mut self, i: usize) {
        if self.ctl[i].is_some() { return; }
        let Some(env) = self.env() else { return };
        let hwnd = self.hwnd;
        let (tx, rx) = mpsc::channel();
        let r = CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
            Box::new(move |h| unsafe { env.CreateCoreWebView2Controller(hwnd, &h).map_err(webview2_com::Error::WindowsError) }),
            Box::new(move |err, c| { err?; tx.send(c).ok(); Ok(()) }),
        );
        let Some(c) = r.ok().and_then(|_| rx.recv().ok().flatten()) else { crate::log("ai controller failed"); self.failed = true; return };
        unsafe {
            if let Ok(c2) = c.cast::<ICoreWebView2Controller2>() { let _ = c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 26, G: 23, B: 28 }); }
            let Ok(wv) = c.CoreWebView2() else { self.failed = true; return };
            if let Ok(st) = wv.Settings() { let _ = st.SetIsStatusBarEnabled(false); let _ = st.SetAreDevToolsEnabled(std::env::args().any(|a| a == "--dev")); }
            let mut tok = EventRegistrationToken::default();
            let _ = wv.add_NewWindowRequested(&NewWindowRequestedEventHandler::create(Box::new(|sender, args| {
                let (Some(wv), Some(a)) = (sender, args) else { return Ok(()) };
                let mut u = PWSTR::null();
                if a.Uri(&mut u).is_ok() {
                    let url = webview2_com::take_pwstr(u);
                    let _ = a.SetHandled(true);
                    if AUTH.iter().any(|h| url.contains(h)) { let _ = wv.Navigate(&HSTRING::from(url.as_str())); } else { crate::play::open(&url); }
                }
                Ok(())
            })), &mut tok);
            let _ = wv.Navigate(&HSTRING::from(HOME[i]));
            self.wv[i] = Some(wv);
        }
        self.ctl[i] = Some(c);
        self.bounds();
        self.vis();
    }

    fn bounds(&self) {
        let mut r = RECT::default();
        unsafe { let _ = GetClientRect(self.hwnd, &mut r); }
        for c in self.ctl.iter().flatten() { unsafe { let _ = c.SetBounds(r); } }
    }

    fn vis(&self) {
        for (i, c) in self.ctl.iter().enumerate() { if let Some(c) = c { unsafe { let _ = c.SetIsVisible(self.shown && i == self.which); } } }
        FOCUS.with(|f| *f.borrow_mut() = self.ctl[self.which].clone());
    }

    fn suspend(&mut self, on: bool) {
        for w in self.wv.iter().flatten() {
            if let Ok(w3) = w.cast::<ICoreWebView2_3>() {
                unsafe { if on { let _ = w3.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())))); } else { let _ = w3.Resume(); } }
            }
        }
        self.suspended = on;
    }

    /// Called every frame: `want` = which chat and where (screen pixels), or None to hide it.
    pub fn sync(&mut self, want: Option<(usize, RECT)>, accent: u32) {
        match want {
            Some((i, r)) if !self.failed => {
                if i != self.which { self.which = i; self.vis(); }
                let moved = r != self.rc;
                if !self.shown || moved {
                    self.rc = r;
                    unsafe { let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_SHOWWINDOW); }
                    self.bounds();
                }
                if !self.shown {
                    self.shown = true;
                    if self.suspended { self.suspend(false); }
                    let bc = COLORREF(((accent & 0xFF) << 16) | (accent & 0xFF00) | ((accent >> 16) & 0xFF));
                    unsafe { let _ = DwmSetWindowAttribute(self.hwnd, DWMWINDOWATTRIBUTE(34), &bc as *const _ as _, 4); }
                    self.vis();
                }
                self.make(i);
            }
            Some(_) => {}
            None => {
                self.failed = false; // the next open tries again
                if self.shown {
                    self.shown = false; self.vis();
                    unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); }
                    self.rc = RECT::default(); self.hidden_at = Some(Instant::now());
                } else if !self.suspended && self.hidden_at.map_or(false, |t| t.elapsed().as_secs() > 60) { self.suspend(true); }
            }
        }
    }

    /// 0 new chat, 1 reload, 2 open in the browser.
    pub fn cmd(&mut self, c: u8) {
        let Some(wv) = self.wv[self.which].clone() else { if c == 2 { crate::play::open(HOME[self.which]); } return };
        unsafe {
            match c {
                0 => { let _ = wv.Navigate(&HSTRING::from(NEW[self.which])); }
                1 => { let _ = wv.Reload(); }
                _ => {
                    let mut u = PWSTR::null();
                    let src = if wv.Source(&mut u).is_ok() { webview2_com::take_pwstr(u) } else { String::new() };
                    crate::play::open(if src.starts_with("http") { &src } else { HOME[self.which] });
                }
            }
        }
    }

    /// Test harness: the visible chat as a PNG straight from WebView2.
    pub fn dump(&self, path: &str) {
        let Some(wv) = self.wv[self.which].clone() else { return };
        unsafe {
            use windows::Win32::System::Com::{STGM_CREATE, STGM_WRITE};
            if let Ok(stream) = windows::Win32::UI::Shell::SHCreateStreamOnFileEx(&HSTRING::from(path), (STGM_CREATE | STGM_WRITE).0, 0x80, true, None) {
                let st2 = stream.clone();
                let _ = wv.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &stream, &webview2_com::CapturePreviewCompletedHandler::create(Box::new(move |_| { let _ = &st2; Ok(()) })));
            }
        }
    }
}

impl Drop for Ai {
    fn drop(&mut self) {
        for c in self.ctl.iter().flatten() { unsafe { let _ = c.Close(); } }
        unsafe { let _ = DestroyWindow(self.hwnd); }
        let _ = E_POINTER;
    }
}
