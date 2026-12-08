// ---- ai.inc: Claude and ChatGPT inside CapyOS (owned WebView2 popup over the tab content) ----
use webview2_com::Microsoft::Web::WebView2::Win32 as wv2;

pub struct AiState { pub wnd: HWND, pub env: Option<wv2::ICoreWebView2Environment>, pub ctl: [Option<wv2::ICoreWebView2Controller>; 2], pub wv: [Option<wv2::ICoreWebView2>; 2],
    pub envBusy: i32, pub busy: [i32; 2], pub failed: i32, pub shown: i32, pub suspended: i32, pub rc: RECT, pub ox: f32, pub oy: f32, pub hiddenAt: u32 }
pub static mut gAi: AiState = AiState { wnd: 0, env: None, ctl: [None, None], wv: [None, None], envBusy: 0, busy: [0, 0], failed: 0, shown: 0, suspended: 0, rc: RECT { left: 0, top: 0, right: 0, bottom: 0 }, ox: 0.0, oy: 0.0, hiddenAt: 0 };
pub static AI_HOME: [&str; 2] = ["https://claude.ai/recents", "https://chatgpt.com/"];
pub static AI_NEW: [&str; 2] = ["https://claude.ai/new", "https://chatgpt.com/"];
pub const AI_TOP: f32 = 162.0; pub const AI_H: f32 = 600.0;
fn hs(s: &str) -> windows::core::HSTRING { windows::core::HSTRING::from(s) }
fn whwnd(h: HWND) -> windows::Win32::Foundation::HWND { windows::Win32::Foundation::HWND(h as *mut c_void) }

pub unsafe fn ai_is(h: HWND) -> bool { gAi.wnd != 0 && h != 0 && (h == gAi.wnd || GetAncestor(h, GA_ROOTOWNER) == gAi.wnd || GetAncestor(h, GA_ROOT) == gAi.wnd) }
pub unsafe fn ai_owns_fg() -> bool { if gAi.wnd == 0 || gAi.shown == 0 { return false; } if ai_is(GetForegroundWindow()) { return true; } let mut p = POINT { x: 0, y: 0 }; GetCursorPos(&mut p); PtInRect(&gAi.rc, p) != 0 }
unsafe fn ai_bounds() { if gAi.wnd == 0 { return; } let mut r: RECT = zeroed(); GetClientRect(gAi.wnd, &mut r); let wr = windows::Win32::Foundation::RECT { left: r.left, top: r.top, right: r.right, bottom: r.bottom }; for c in gAi.ctl.iter().flatten() { let _ = c.SetBounds(wr); } }
unsafe fn ai_vis() { for i in 0..2 { if let Some(c) = &gAi.ctl[i] { let _ = c.SetIsVisible(gAi.shown != 0 && i as i32 == gAiWhich); } } }
fn ai_auth_host(u: &str) -> bool { ["accounts.google.com", "appleid.apple.com", "login.microsoftonline.com", "login.live.com", "auth.openai.com", "auth0.openai.com", "claude.ai", "anthropic.com", "chatgpt.com", "openai.com", "challenges.cloudflare.com"].iter().any(|h| u.contains(h)) }
unsafe fn ai_ctl_done(i: usize, ok: bool, c: Option<wv2::ICoreWebView2Controller>) {
    gAi.busy[i] = 0; st_log(&format!("ai[{}] controller ok={}", i, ok));
    let c = match c { Some(c) if ok && gAi.wnd != 0 => c, _ => { gAi.failed = 1; kick(); return; } };
    let wv = match c.CoreWebView2() { Ok(w) => w, Err(_) => { gAi.failed = 1; return; } };
    if let Ok(st) = wv.Settings() { let _ = st.SetIsStatusBarEnabled(false); let _ = st.SetAreDevToolsEnabled(gDev != 0); }
    let mut tok = zeroed();
    let _ = wv.add_NewWindowRequested(&webview2_com::NewWindowRequestedEventHandler::create(Box::new(|sender, args| {
        let (Some(wv), Some(a)) = (sender, args) else { return Ok(()) };
        let mut u = windows::core::PWSTR::null();
        if a.Uri(&mut u).is_ok() && !u.is_null() { let url = webview2_com::take_pwstr(u); let _ = a.SetHandled(true); if ai_auth_host(&url) { let _ = wv.Navigate(&hs(&url)); } else { shell_open(&url, None); } }
        Ok(())
    })), &mut tok);
    ai_hook(i, &wv);
    gAi.ctl[i] = Some(c); gAi.wv[i] = Some(wv.clone());
    ai_bounds(); ai_vis(); let _ = wv.Navigate(&hs(AI_HOME[i])); kick();
}
unsafe fn ai_make(i: usize) {
    if gAi.ctl[i].is_some() || gAi.busy[i] != 0 || gAi.env.is_none() || gAi.wnd == 0 { return; } gAi.busy[i] = 1;
    let env = gAi.env.clone().unwrap();
    let h = webview2_com::CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |r, c| { ai_ctl_done(i, r.is_ok(), c); Ok(()) }));
    if env.CreateCoreWebView2Controller(whwnd(gAi.wnd), &h).is_err() { gAi.busy[i] = 0; gAi.failed = 1; }
}
unsafe fn ai_env_done(ok: bool, e: Option<wv2::ICoreWebView2Environment>) {
    gAi.envBusy = 0; st_log(&format!("ai env ok={}", ok));
    match e { Some(e) if ok => { gAi.env = Some(e); ai_make(gAiWhich as usize); } _ => { gAi.failed = 1; kick(); } }
}
unsafe extern "system" fn ai_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_SIZE => { ai_bounds(); 0 }
        WM_ERASEBKGND => { let mut r: RECT = zeroed(); GetClientRect(h, &mut r); let b = CreateSolidBrush(24 | (23 << 8) | (28 << 16)); FillRect(wp as HDC, &r, b); DeleteObject(b); 1 }
        WM_SETFOCUS => { if let Some(c) = &gAi.ctl[gAiWhich as usize] { let _ = c.MoveFocus(wv2::COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); } 0 }
        WM_ACTIVATE => { if (wp & 0xFFFF) as u32 == WA_INACTIVE && gOpen != 0 && gDemo == 0 && lp as HWND != gW && !ai_is(lp as HWND) { set_open(0); } 0 }
        WM_MOUSEACTIVATE => MA_ACTIVATE as isize,
        _ => DefWindowProcW(h, m, wp, lp),
    }
}
pub unsafe fn ai_start() -> bool {
    if gAi.wnd != 0 || gAi.failed != 0 { return gAi.wnd != 0; }
    if wv2_module() == 0 { gAi.failed = 1; return false; }
    let cls = zs("CapyOSAI"); let mut wc: WNDCLASSW = zeroed(); wc.lpfnWndProc = Some(ai_proc); wc.hInstance = GetModuleHandleW(null()); wc.lpszClassName = cls.as_ptr(); wc.hCursor = LoadCursorW(0, IDC_ARROW); RegisterClassW(&wc);
    let t = zs("CapyOS AI");
    gAi.wnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, cls.as_ptr(), t.as_ptr(), WS_POPUP | WS_CLIPCHILDREN, 0, 0, 10, 10, gW, 0, wc.hInstance, null());
    if gAi.wnd == 0 { gAi.failed = 1; return false; }
    { let v: i32 = 2; DwmSetWindowAttribute(gAi.wnd, 33, &v as *const i32 as *const c_void, 4); let dk: i32 = 1; DwmSetWindowAttribute(gAi.wnd, 20, &dk as *const i32 as *const c_void, 4); }
    std::env::remove_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS");
    let mut ud = env_var("LOCALAPPDATA"); if ud.is_empty() { let mut b = [0u16; 260]; windows_sys::Win32::Storage::FileSystem::GetTempPathW(220, b.as_mut_ptr()); ud = cut0(&b).to_vec(); } ud.extend(w(if gDev != 0 { "\\CapyOSDev\\AI" } else { "\\CapyOS\\AI" }));
    gAi.envBusy = 1;
    let h = webview2_com::CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(|r, e| { ai_env_done(r.is_ok(), e); Ok(()) }));
    if !wv2_create_env(&ud, &h) { gAi.envBusy = 0; gAi.failed = 1; return false; }
    true
}
unsafe fn ai_suspend(on: bool) {
    use windows::core::Interface;
    for w in gAi.wv.iter().flatten() { if let Ok(w3) = w.cast::<wv2::ICoreWebView2_3>() { if on { let _ = w3.TrySuspend(&webview2_com::TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())))); } else { let _ = w3.Resume(); } } }
    gAi.suspended = on as i32;
}
pub unsafe fn ai_origin(ox: f32, oy: f32) { gAi.ox = ox; gAi.oy = oy; }
pub static mut ai_lw: i32 = -1;
pub unsafe fn ai_sync() {
    let mut want = false && gOpen != 0 && gAiOpen != 0 && gHidden == 0 && gDragging == 0 && spOpen.x >= 0.985 && spW.x == EXW as f32 && spH.x == EXH as f32 && gAi.failed == 0;
    if want as i32 != ai_lw { ai_lw = want as i32; st_log(&format!("ai want={} open={} tab={}", want as i32, gOpen, gTab)); }
    if want && gAi.wnd == 0 && !ai_start() { want = false; }
    if want {
        let mut wr: RECT = zeroed(); GetWindowRect(gW, &mut wr); let x = wr.left + ((gAi.ox + 20.0) * S).round() as i32; let y = wr.top + ((gAi.oy + AI_TOP) * S).round() as i32; let wd = (680.0 * S).round() as i32; let mut hh = (AI_H * S).round() as i32;
        let mo = MonitorFromWindow(gW, MONITOR_DEFAULTTONEAREST); let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; if GetMonitorInfoW(mo, &mut mi) != 0 && y + hh > mi.rcWork.bottom - 8 { hh = mi.rcWork.bottom - 8 - y; } if hh < (200.0 * S) as i32 { hh = (200.0 * S) as i32; }
        let nr = RECT { left: x, top: y, right: x + wd, bottom: y + hh };
        if gAi.shown == 0 || EqualRect(&nr, &gAi.rc) == 0 { gAi.rc = nr; SetWindowPos(gAi.wnd, HWND_TOPMOST, x, y, wd, hh, SWP_NOACTIVATE | SWP_SHOWWINDOW); }
        if gAi.shown == 0 { gAi.shown = 1; if gAi.suspended != 0 { ai_suspend(false); } let bc: u32 = ((gAcc >> 16) & 255) | (((gAcc >> 8) & 255) << 8) | ((gAcc & 255) << 16); DwmSetWindowAttribute(gAi.wnd, 34, &bc as *const u32 as *const c_void, 4); ai_vis(); }
        ai_make(gAiWhich as usize);
    } else if gAi.shown != 0 { gAi.shown = 0; ai_vis(); ShowWindow(gAi.wnd, SW_HIDE); gAi.hiddenAt = now(); gAi.rc = zeroed(); }
    else if gAi.wnd != 0 && gAi.suspended == 0 && gAi.hiddenAt != 0 && now().wrapping_sub(gAi.hiddenAt) > 60000 && gAiTask[0].busy == 0 && gAiTask[1].busy == 0 { ai_suspend(true); }
}
pub unsafe fn ai_select(i: i32) { if !(0..=1).contains(&i) { return; } gAiWhich = i; save_settings(); ai_vis(); ai_make(i as usize); kick(); }
pub unsafe fn ai_new_chat() { if let Some(w) = &gAi.wv[gAiWhich as usize] { let _ = w.Navigate(&hs(AI_NEW[gAiWhich as usize])); } }
pub unsafe fn ai_reload() { if let Some(w) = &gAi.wv[gAiWhich as usize] { let _ = w.Reload(); } }
pub unsafe fn ai_external() { let mut src = String::new(); if let Some(w) = &gAi.wv[gAiWhich as usize] { let mut u = windows::core::PWSTR::null(); if w.Source(&mut u).is_ok() && !u.is_null() { src = webview2_com::take_pwstr(u); } } shell_open(if !src.is_empty() { &src } else { AI_HOME[gAiWhich as usize] }, None); }
pub unsafe fn ai_destroy() {
    for i in 0..2 { if let Some(c) = gAi.ctl[i].take() { let _ = c.Close(); } gAi.wv[i] = None; }
    gAi.env = None; if gAi.wnd != 0 { DestroyWindow(gAi.wnd); gAi.wnd = 0; }
}
pub static RES_AI: [&[u8]; 2] = [include_bytes!("../../nb/src/icons/ai_claude.png"), include_bytes!("../../nb/src/icons/ai_chatgpt.png")];
pub static mut ai_icons: [*mut GpBitmap; 2] = [null_mut(); 2]; pub static mut ai_tried: [bool; 2] = [false; 2];
pub unsafe fn ai_icon(i: i32) -> *mut GpBitmap { if !(0..=1).contains(&i) { return null_mut(); } let i = i as usize; if ai_icons[i].is_null() && !ai_tried[i] { ai_tried[i] = true; ai_icons[i] = bitmap_from_bytes(RES_AI[i]); } ai_icons[i] }
pub unsafe fn ai_tile(i: i32, x: f32, y: f32, s: f32, r: f32) {
    let b = ai_icon(i);
    if i == 1 { fill_rr(x, y, s, s, r, 0xFFFFFFFF); }
    if !b.is_null() { let gs = save_g(); let pp = rr_path(x, y, s, s, r); GdipSetClipPath(G, pp, CombineModeIntersect); GdipDeletePath(pp);
        GdipSetInterpolationMode(G, InterpolationModeHighQualityBicubic); let m = if i == 1 { s * 0.14 } else { 0.0 }; GdipDrawImageRectI(G, b as *mut GpImage, 0, 0, 0, 0);
        GdipDrawImageRect(G, b as *mut GpImage, x + m, y + m, s - 2.0 * m, s - 2.0 * m); rest_g(gs); }
    else { fill_rr(x, y, s, s, r, if i != 0 { 0xFFFFFFFF } else { 0xFFD97757 }); }
}
pub unsafe fn ai_header_icons(x: f32, y: f32) {
    for i in 0..2 { let s = 26.0f32; let ix = x + i as f32 * (s + 7.0); let id = ID_AI_IC0 + i; reg(id, ix - 2.0, y - 2.0, s + 4.0, s + 4.0); let t = hv(id); let on = gAiOpen != 0 && gAiWhich == i;
        let g = s + 3.0 * t; let gx = ix - (g - s) / 2.0; let gy = y - (g - s) / 2.0;
        if on { stroke_rr(gx - 3.0, gy - 3.0, g + 6.0, g + 6.0, 10.0, acc_a(0xE0), 2.0); }
        ai_tile(i, gx, gy, g, 8.0); if !on { stroke_rr(gx + 0.5, gy + 0.5, g - 1.0, g - 1.0, 8.0, 0x22FFFFFF, 1.0); } }
}
pub unsafe fn ai_toggle(i: i32) { if gAiOpen != 0 && gAiWhich == i { gAiOpen = 0; kick(); return; } gAiOpen = 1; ai_select(i); }
pub unsafe fn ai_bar() { agent_panel(gAiWhich); }
