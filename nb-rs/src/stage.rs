//! Desktop scene: a WebView2 page (the same stage.js as 3.13) on the desktop layer, behind the icons.

use std::cell::RefCell;
use std::sync::mpsc::{self, Sender};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler, NavigationStartingEventHandler,
    WebMessageReceivedEventHandler, WebResourceRequestedEventHandler,
};
use windows::core::{w, Interface, HSTRING, PWSTR};
use windows::Win32::Foundation::{E_POINTER, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, ScreenToClient, MONITORINFO, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::EventRegistrationToken;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const STAGE_JS: &str = include_str!("../../nb/src/stage/stage.js");
const FONT_CAP: &[u8] = include_bytes!("../../nb/src/fonts/Caprasimo-Regular.ttf");
const FONT_SIX: &[u8] = include_bytes!("../../nb/src/fonts/SixCaps.ttf");

/// Ad and tracking hosts the scene never loads (same list as 3.13).
const ADBLOCK: &[&str] = &[
    "*doubleclick.net*", "*googlesyndication.com*", "*googleadservices.com*", "*googletagservices.com*", "*imasdk.googleapis.com*",
    "*://*.youtube.com/pagead/*", "*://www.youtube.com/api/stats/ads*", "*://www.youtube.com/get_midroll_info*", "*://www.youtube.com/ptracking*",
    "*://www.youtube.com/pcs/activeview*", "*://*.youtube.com/youtubei/v1/log_event*", "*://www.youtube.com/generate_204*", "*google-analytics.com*",
];

/// What the page asks for.
pub enum PageMsg {
    Ready,
    Action(String, String),
    Rects(String),
    Other(String),
}

pub struct Stage {
    pub hwnd: HWND,
    controller: ICoreWebView2Controller,
    webview: ICoreWebView2,
    pub origin: (i32, i32),
}

thread_local! { static PAGE: RefCell<Option<Sender<PageMsg>>> = RefCell::new(None); }

pub fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len() * 4 / 3 + 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

/// The page script: fonts as data URLs, then stage.js.
fn script() -> String {
    format!(
        "window.__nbFontCap=\"data:font/ttf;base64,{}\";window.__nbFontSix=\"data:font/ttf;base64,{}\";\n{}",
        b64(FONT_CAP), b64(FONT_SIX), STAGE_JS
    )
}

/// The window behind the desktop icons (port of wall_host from 3.13: classic WorkerW and the raised Progman of 24H2).
unsafe fn desktop_host() -> Option<(HWND, Option<HWND>, bool)> {
    let prog = FindWindowW(w!("Progman"), None).ok()?;
    let raised = (GetWindowLongPtrW(prog, GWL_EXSTYLE) & 0x0020_0000) != 0;
    let mut res = 0usize;
    let _ = SendMessageTimeoutW(prog, 0x052C, WPARAM(0xD), LPARAM(1), SMTO_ABORTIFHUNG, 1000, Some(&mut res));
    for i in 0..8 {
        if raised {
            let shell = FindWindowExW(prog, None, w!("SHELLDLL_DefView"), None).ok();
            let worker = FindWindowExW(prog, None, w!("WorkerW"), None).ok();
            if let (Some(s), Some(wk)) = (shell, worker) {
                let _ = wk;
                return Some((prog, Some(s), true));
            }
        } else {
            let mut found: HWND = HWND::default();
            unsafe extern "system" fn each(top: HWND, lp: LPARAM) -> windows::Win32::Foundation::BOOL {
                if FindWindowExW(top, None, w!("SHELLDLL_DefView"), None).is_ok() {
                    if let Ok(b) = FindWindowExW(None, top, w!("WorkerW"), None) {
                        *(lp.0 as *mut HWND) = b;
                        return false.into();
                    }
                }
                true.into()
            }
            let _ = EnumWindows(Some(each), LPARAM(&mut found as *mut HWND as isize));
            if !found.is_invalid() {
                return Some((found, None, false));
            }
        }
        if i == 1 {
            let _ = SendMessageTimeoutW(prog, 0x052C, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 1000, Some(&mut res));
        }
        std::thread::sleep(std::time::Duration::from_millis(120));
    }
    None
}

unsafe extern "system" fn stage_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> windows::Win32::Foundation::LRESULT {
    match m {
        WM_ERASEBKGND => {
            let mut r = RECT::default();
            let _ = GetClientRect(h, &mut r);
            windows::Win32::Graphics::Gdi::FillRect(windows::Win32::Graphics::Gdi::HDC(wp.0 as _), &r, windows::Win32::Graphics::Gdi::HBRUSH(windows::Win32::Graphics::Gdi::GetStockObject(windows::Win32::Graphics::Gdi::BLACK_BRUSH).0));
            windows::Win32::Foundation::LRESULT(1)
        }
        _ => DefWindowProcW(h, m, wp, lp),
    }
}

impl Stage {
    /// `preview`: an ordinary window (for testing) instead of the desktop layer.
    pub fn create(preview: Option<(i32, i32)>, page: Sender<PageMsg>) -> windows::core::Result<Stage> {
        unsafe {
            let inst = GetModuleHandleW(None)?;
            let wc = WNDCLASSW { lpfnWndProc: Some(stage_proc), hInstance: inst.into(), lpszClassName: w!("NotchBarRsStage"), hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() };
            RegisterClassW(&wc);
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromPoint(Default::default(), MONITOR_DEFAULTTOPRIMARY), &mut mi);
            let mr = mi.rcMonitor;
            let (hwnd, origin) = if let Some((pw, ph)) = preview {
                let off = std::env::args().any(|a| a == "--offscreen");
                let (px, py) = if off { (-pw - 4000, 0) } else { (mr.left + 40, mr.top + 40) };
                let h = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("NotchBarRsStage"), w!("NotchBar Stage (Rust)"), WS_POPUP | WS_VISIBLE, px, py, pw, ph, None, None, inst, None)?;
                (h, (px, py))
            } else {
                let (host, shell, raised) = desktop_host().ok_or_else(|| windows::core::Error::from(E_POINTER))?;
                let mut p = windows::Win32::Foundation::POINT { x: mr.left, y: mr.top };
                let _ = ScreenToClient(host, &mut p);
                let (w, hgt) = (mr.right - mr.left, mr.bottom - mr.top);
                let h = CreateWindowExW(WS_EX_NOACTIVATE, w!("NotchBarRsStage"), w!(""), WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN, p.x, p.y, w, hgt, host, None, inst, None)?;
                let after = if raised { shell.unwrap_or(HWND_BOTTOM) } else { HWND_BOTTOM };
                SetWindowPos(h, after, p.x, p.y, w, hgt, SWP_NOACTIVATE | SWP_SHOWWINDOW)?;
                if raised {
                    if let Ok(wk) = FindWindowExW(host, None, w!("WorkerW"), None) {
                        let _ = SetWindowPos(wk, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                    }
                }
                (h, (mr.left, mr.top))
            };

            // same Chromium flags as 3.13: muted, autoplay, no media keys / media session of its own, never throttled
            std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--mute-audio --autoplay-policy=no-user-gesture-required --disable-features=CalculateNativeWinOcclusion,HardwareMediaKeyHandling,MediaSessionService --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-background-timer-throttling --enable-gpu-rasterization --ignore-gpu-blocklist");
            let data = std::env::var("LOCALAPPDATA").unwrap_or_default() + if std::env::args().any(|a| a == "--dev") { "\\NotchBarDev\\StageRs" } else { "\\NotchBar\\StageRs" };
            let env = {
                let (tx, rx) = mpsc::channel();
                let data_h = HSTRING::from(data);
                CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
                    Box::new(move |handler| CreateCoreWebView2EnvironmentWithOptions(None, &data_h, None, &handler).map_err(webview2_com::Error::WindowsError)),
                    Box::new(move |err, env| { err?; tx.send(env.ok_or_else(|| windows::core::Error::from(E_POINTER))).ok(); Ok(()) }),
                ).map_err(|e| windows::core::Error::new(E_POINTER, format!("{e:?}")))?;
                rx.recv().map_err(|_| windows::core::Error::from(E_POINTER))??
            };
            let controller = {
                let (tx, rx) = mpsc::channel();
                let env2 = env.clone();
                CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
                    Box::new(move |handler| env2.CreateCoreWebView2Controller(hwnd, &handler).map_err(webview2_com::Error::WindowsError)),
                    Box::new(move |err, c| { err?; tx.send(c.ok_or_else(|| windows::core::Error::from(E_POINTER))).ok(); Ok(()) }),
                ).map_err(|e| windows::core::Error::new(E_POINTER, format!("{e:?}")))?;
                rx.recv().map_err(|_| windows::core::Error::from(E_POINTER))??
            };
            let mut r = RECT::default();
            GetClientRect(hwnd, &mut r)?;
            controller.SetBounds(r)?;
            controller.SetIsVisible(true)?;
            if let Ok(c2) = controller.cast::<ICoreWebView2Controller2>() {
                let _ = c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 0, G: 0, B: 0 });
            }
            let webview = controller.CoreWebView2()?;
            let st = webview.Settings()?;
            st.SetAreDefaultContextMenusEnabled(false)?;
            st.SetIsStatusBarEnabled(false)?;
            st.SetIsZoomControlEnabled(false)?;
            st.SetAreDevToolsEnabled(std::env::args().any(|a| a == "--dev"))?;

            PAGE.with(|p| *p.borrow_mut() = Some(page));
            let mut tok = EventRegistrationToken::default();
            webview.add_WebMessageReceived(
                &WebMessageReceivedEventHandler::create(Box::new(|_, args| {
                    if let Some(a) = args {
                        let mut s = PWSTR::null();
                        if a.TryGetWebMessageAsString(&mut s).is_ok() {
                            let m = webview2_com::take_pwstr(s);
                            PAGE.with(|p| if let Some(tx) = p.borrow().as_ref() { let _ = tx.send(parse(&m)); });
                        }
                    }
                    Ok(())
                })),
                &mut tok,
            )?;
            // the video page stays hidden while it loads: nothing of the site is ever on screen
            let ctl2 = controller.clone();
            webview.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(move |_, _| { let _ = ctl2.SetIsVisible(false); Ok(()) })), &mut tok)?;
            for f in ADBLOCK {
                webview.AddWebResourceRequestedFilter(&HSTRING::from(*f), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
            }
            let env3 = env.clone();
            webview.add_WebResourceRequested(
                &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                    if let Some(a) = args {
                        if let Ok(resp) = env3.CreateWebResourceResponse(None, 403, w!("Blocked"), w!("")) {
                            let _ = a.SetResponse(&resp);
                        }
                    }
                    Ok(())
                })),
                &mut tok,
            )?;
            webview.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(script()), None)?;
            webview.NavigateToString(w!("<!doctype html><html><head><meta charset='utf-8'><title>NotchBar</title></head><body style='margin:0;background:#000'></body></html>"))?;
            Ok(Stage { hwnd, controller, webview, origin })
        }
    }

    pub fn post(&self, json: &str) {
        unsafe { let _ = self.webview.PostWebMessageAsJson(&HSTRING::from(json)); }
    }

    pub fn show(&self, on: bool) {
        unsafe { let _ = self.controller.SetIsVisible(on); }
    }

    /// Test harness: the page as a PNG file, straight from WebView2 (no screen capture).
    pub fn dump(&self, path: &str) {
        unsafe {
            use windows::Win32::UI::Shell::SHCreateStreamOnFileEx;
            use windows::Win32::System::Com::{STGM_CREATE, STGM_WRITE};
            if let Ok(stream) = SHCreateStreamOnFileEx(&HSTRING::from(path), (STGM_CREATE | STGM_WRITE).0, 0x80, true, None) {
                let st2 = stream.clone();
                let _ = self.webview.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &stream,
                    &webview2_com::CapturePreviewCompletedHandler::create(Box::new(move |_| { let _ = &st2; Ok(()) })));
            }
        }
    }

    pub fn navigate(&self, url: &str) {
        unsafe { let _ = self.webview.Navigate(&HSTRING::from(url)); }
    }
}

fn parse(m: &str) -> PageMsg {
    if m == "READY" {
        PageMsg::Ready
    } else if let Some(r) = m.strip_prefix("R|") {
        PageMsg::Rects(r.to_string())
    } else if let Some(a) = m.strip_prefix("A|") {
        let mut it = a.splitn(2, '|');
        PageMsg::Action(it.next().unwrap_or("").to_string(), it.next().unwrap_or("").to_string())
    } else {
        PageMsg::Other(m.to_string())
    }
}

/// JSON string literal.
pub fn js(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 32 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
