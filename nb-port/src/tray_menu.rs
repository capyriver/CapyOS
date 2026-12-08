// ---- custom tray menu: dark glass card, hover rows, iOS-style switches, fade-in ----
pub struct TmItem { pub id: i32, pub label: String, pub kind: u8, pub key: &'static str } // kind: 0 action, 1 switch, 2 separator, 3 exit
pub static mut TM_ITEMS: Vec<TmItem> = Vec::new();
pub static mut TM_W: HWND = 0; pub static mut TM_RES: i32 = 0; pub static mut TM_T0: u32 = 0; pub static mut TM_X: i32 = 0; pub static mut TM_Y: i32 = 0;
pub static mut TM_HV: [f32; 32] = [0.0; 32]; pub static mut TM_TG: [f32; 32] = [0.0; 32]; pub static mut TM_LAST: u32 = 0;
const TM_WD: f32 = 372.0; const TM_ROW: f32 = 36.0; const TM_SEP: f32 = 11.0; const TM_HEAD: f32 = 58.0; const TM_M: f32 = 16.0;

unsafe fn tm_on(id: i32) -> bool { match id { 2 => optAuto != 0, 3 => optHideFS != 0, 4 => optClipToast != 0, 8 => optHideCap != 0, _ => false } }
unsafe fn tm_height() -> f32 { let mut h = TM_HEAD + 6.0; for it in TM_ITEMS.iter() { h += if it.kind == 2 { TM_SEP } else { TM_ROW }; } h + 8.0 }
unsafe fn tm_row_at(x: f32, y: f32) -> i32 {
    if x < 0.0 || x > TM_WD { return -1; } let mut yy = TM_HEAD + 6.0;
    for (i, it) in TM_ITEMS.iter().enumerate() { let hh = if it.kind == 2 { TM_SEP } else { TM_ROW }; if it.kind != 2 && y >= yy && y < yy + hh { return i as i32; } yy += hh; }
    -1
}
unsafe fn tm_hot() -> i32 {
    if TM_W == 0 { return -1; } let mut p = POINT { x: 0, y: 0 }; GetCursorPos(&mut p); let mut r: RECT = zeroed(); GetWindowRect(TM_W, &mut r);
    tm_row_at((p.x - r.left) as f32 / S - TM_M, (p.y - r.top) as f32 / S - TM_M)
}
unsafe fn tm_render() {
    if TM_W == 0 { return; }
    let (lw, lh) = (TM_WD + 2.0 * TM_M, tm_height() + 2.0 * TM_M); let (pw, ph) = ((lw * S).ceil() as i32, (lh * S).ceil() as i32);
    let n = now(); let dt = (n.wrapping_sub(TM_LAST).min(50)) as f32 / 1000.0; TM_LAST = n; let k = 1.0 - (-dt * 18.0).exp();
    let hot = tm_hot();
    for (i, it) in TM_ITEMS.iter().enumerate().take(32) { let t = if i as i32 == hot { 1.0 } else { 0.0 }; TM_HV[i] += (t - TM_HV[i]) * k; let o = if tm_on(it.id) { 1.0 } else { 0.0 }; TM_TG[i] += (o - TM_TG[i]) * k; }
    let fade = c01(n.wrapping_sub(TM_T0) as f32 / 140.0); let ease = 1.0 - (1.0 - fade) * (1.0 - fade);
    let sdc = GetDC(0); let mdc = CreateCompatibleDC(sdc);
    let mut bi: BITMAPINFO = zeroed(); bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32; bi.bmiHeader.biWidth = pw; bi.bmiHeader.biHeight = -ph; bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32;
    let mut bits: *mut c_void = null_mut(); let dib = CreateDIBSection(mdc, &bi, DIB_RGB_COLORS, &mut bits, 0, 0);
    if dib == 0 || bits.is_null() { app_log("menu: no dib"); DeleteDC(mdc); ReleaseDC(0, sdc); return; }
    let old = SelectObject(mdc, dib);
    let mut bmp: *mut GpBitmap = null_mut(); let mut g: *mut GpGraphics = null_mut();
    if GdipCreateBitmapFromScan0(pw, ph, pw * 4, PixelFormat32bppPARGB, bits as *mut u8, &mut bmp) == 0 && GdipGetImageGraphicsContext(bmp as *mut GpImage, &mut g) == 0 {
        let (sg, sa, sox, soy, sgl) = (G, gA, gOX, gOY, gGlassActive); G = g; gA = 1.0; gOX = 0.0; gOY = 0.0; gGlassActive = 0;
        GdipSetSmoothingMode(G, SmoothingModeAntiAlias8x4); GdipSetTextRenderingHint(G, TextRenderingHintAntiAliasGridFit); GdipSetPixelOffsetMode(G, PixelOffsetModeHalf);
        GdipScaleWorldTransform(G, S, S, MatrixOrderPrepend); GdipTranslateWorldTransform(G, TM_M, TM_M, MatrixOrderPrepend);
        let (w, h) = (TM_WD, tm_height());
        for s in 1..9 { let f = s as f32 * 1.6; fill_rr(-f, -f + 5.0, w + 2.0 * f, h + 2.0 * f, 20.0 + f, ((12 - s) as ARGB) << 24); }
        fill_rr(0.0, 0.0, w, h, 20.0, 0xF6141418);
        { let a = pf(0.0, 0.0); let b = pf(0.0, 70.0); let mut lg = null_mut(); if GdipCreateLineBrush(&a, &b, AC(0x12FFFFFF), AC(0x00FFFFFF), WrapModeTileFlipXY, &mut lg) == 0 { let p = rr_path(0.0, 0.0, w, 70.0, 20.0); GdipFillPath(G, lg as *mut GpBrush, p); GdipDeletePath(p); GdipDeleteBrush(lg as *mut GpBrush); } }
        stroke_rr(0.5, 0.5, w - 1.0, h - 1.0, 20.0, 0x26FFFFFF, 1.0);
        // header: name, edition pill, hotkey
        txt("CapyOS", 18.0, 10.0, 160.0, 22.0, 15.5, 1, C_TXT, 0, 1, 1);
        txt("5.0.0.0 \u{00B7} Ctrl+Alt+N", 18.0, 31.0, 200.0, 16.0, 10.5, 0, C_TXT3, 0, 1, 1);
        { let ed = ed_name(EDITION).to_uppercase(); let pw2 = 22.0 + ed.chars().count() as f32 * 7.0; let px = w - 16.0 - pw2;
          fill_rr(px, 17.0, pw2, 22.0, 11.0, 0x1FFFFFFF); stroke_rr(px + 0.5, 17.5, pw2 - 1.0, 21.0, 11.0, 0x30FFFFFF, 1.0); txt(&ed, px, 17.0, pw2, 22.0, 10.0, 1, C_TXT, 1, 1, 1); }
        fill_rr(14.0, TM_HEAD, w - 28.0, 1.0, 0.0, 0x16FFFFFF);
        let mut y = TM_HEAD + 6.0;
        for (i, it) in TM_ITEMS.iter().enumerate().take(32) {
            if it.kind == 2 { fill_rr(18.0, y + TM_SEP / 2.0 - 0.5, w - 36.0, 1.0, 0.0, 0x12FFFFFF); y += TM_SEP; continue; }
            let hv = c01(TM_HV[i]); let danger = it.kind == 3;
            if hv > 0.01 { let base: ARGB = if danger { 0xFF453A } else { 0xFFFFFF }; fill_rr(7.0, y + 2.0, w - 14.0, TM_ROW - 4.0, 11.0, base | (((hv * if danger { 52.0 } else { 26.0 }) as ARGB) << 24)); }
            let col = if danger { lerpc(C_TXT, 0xFFFF6B60, hv) } else { lerpc(lerpc(C_TXT2, C_TXT, 0.75), C_TXT, hv) };
            txt(&it.label, 18.0, y, w - if it.kind == 1 { 78.0 } else if it.key.is_empty() { 36.0 } else { 124.0 }, TM_ROW, 13.0, 0, col, 0, 1, 1);
            if it.kind == 1 { let t = c01(TM_TG[i]); let (sx, sy) = (w - 18.0 - 38.0, y + (TM_ROW - 22.0) / 2.0);
                fill_rr(sx, sy, 38.0, 22.0, 11.0, lerpc(0xFF3A3A42, 0xFFEDEDF2, t)); circle(sx + 11.0 + 16.0 * t, sy + 12.0, 9.0, 0x40000000); circle(sx + 11.0 + 16.0 * t, sy + 11.0, 9.0, lerpc(0xFFFFFFFF, 0xFF1C1C22, t)); }
            else if !it.key.is_empty() { txt(it.key, w - 18.0 - 110.0, y, 110.0, TM_ROW, 11.0, 0, C_TXT3, 2, 1, 1); }
            y += TM_ROW;
        }
        GdipFlush(G, FlushIntentionSync);
        if gDev != 0 && cmd_has("--menu-dump") { app_log(&format!("menu: render fade {:.2} clsid {}", fade, png_clsid().is_some())); }
        if gDev != 0 && cmd_has("--menu-dump") && fade >= 1.0 { if let Some(c) = png_clsid() { let f = zs(&format!("{}/tm.png", std::env::temp_dir().display())); GdipSaveImageToFile(bmp as *mut GpImage, f.as_ptr(), &c, null()); } DestroyWindow(TM_W); }
        GdipDeleteGraphics(g); G = sg; gA = sa; gOX = sox; gOY = soy; gGlassActive = sgl;
    }
    if !bmp.is_null() { dispose_img(bmp as *mut GpImage); }
    let pos = POINT { x: TM_X, y: TM_Y + ((1.0 - ease) * 8.0 * S) as i32 }; let sz = SIZE { cx: pw, cy: ph }; let src = POINT { x: 0, y: 0 };
    let bf = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (ease * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
    UpdateLayeredWindow(TM_W, sdc, &pos, &sz, mdc, &src, 0, &bf, ULW_ALPHA);
    SelectObject(mdc, old); DeleteObject(dib); DeleteDC(mdc); ReleaseDC(0, sdc);
}
unsafe extern "system" fn tm_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_TIMER => { tm_render(); 0 }
        WM_LBUTTONUP => { let hot = tm_hot(); if hot >= 0 { let (id, kind) = (TM_ITEMS[hot as usize].id, TM_ITEMS[hot as usize].kind);
                if kind == 1 { tray_do(id); tm_render(); } else { TM_RES = id; DestroyWindow(h); } } 0 }
        WM_RBUTTONUP => { let hot = tm_hot(); if hot < 0 { DestroyWindow(h); } 0 }
        WM_KEYDOWN => { if wp == VK_ESCAPE as usize { DestroyWindow(h); } 0 }
        WM_ACTIVATE => { if (wp & 0xFFFF) as u32 == WA_INACTIVE && !(gDev != 0 && cmd_has("--menu-dump")) { DestroyWindow(h); } 0 }
        WM_MOUSEACTIVATE => MA_ACTIVATE as isize,
        WM_DESTROY => { app_log("menu: destroyed"); KillTimer(h, 1); TM_W = 0; 0 }
        _ => DefWindowProcW(h, m, wp, lp),
    }
}
/// shows the menu at the cursor and returns the chosen action (0 = closed); switches apply right away and keep it open
pub unsafe fn tm_show() -> i32 {
    static mut REG: bool = false; let cls = zs("CapyOSTrayMenu");
    if !REG { let mut wc: WNDCLASSEXW = zeroed(); wc.cbSize = size_of::<WNDCLASSEXW>() as u32; wc.lpfnWndProc = Some(tm_proc); wc.hInstance = gInst; wc.lpszClassName = cls.as_ptr(); wc.hCursor = LoadCursorW(0, IDC_ARROW); RegisterClassExW(&wc); REG = true; }
    if TM_W != 0 { DestroyWindow(TM_W); }
    let (pw, ph) = (((TM_WD + 2.0 * TM_M) * S).ceil() as i32, ((tm_height() + 2.0 * TM_M) * S).ceil() as i32);
    let mut p = POINT { x: 0, y: 0 }; GetCursorPos(&mut p);
    let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), &mut mi); let wa = mi.rcWork;
    let m = (TM_M * S) as i32; let mut x = p.x - pw + m + (12.0 * S) as i32; let mut y = p.y - ph + m - (6.0 * S) as i32;
    if y < wa.top - m { y = p.y - m + (6.0 * S) as i32; } if x < wa.left - m { x = wa.left - m; } if x + pw > wa.right + m { x = wa.right + m - pw; } if y + ph > wa.bottom + m { y = wa.bottom + m - ph; }
    if gDev != 0 && cmd_has("--menu-dump") { x = -20000; y = -20000; }
    TM_X = x; TM_Y = y; TM_RES = 0; TM_T0 = now(); TM_LAST = now(); TM_HV = [0.0; 32];
    for (i, it) in TM_ITEMS.iter().enumerate().take(32) { TM_TG[i] = if tm_on(it.id) { 1.0 } else { 0.0 }; }
    TM_W = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW, cls.as_ptr(), null(), WS_POPUP, x, y, pw, ph, 0, 0, gInst, null());
    if TM_W == 0 { app_log("menu: window failed"); return 0; } app_log("menu: shown");
    tm_render(); ShowWindow(TM_W, SW_SHOW); SetForegroundWindow(TM_W); SetFocus(TM_W); SetTimer(TM_W, 1, 15, None);
    let mut msg: MSG = zeroed(); let mut quit = false;
    while TM_W != 0 { if GetMessageW(&mut msg, 0, 0, 0) <= 0 { quit = true; break; } TranslateMessage(&msg); DispatchMessageW(&msg); }
    app_log(&format!("menu: loop end quit={} msg={:x}", quit, msg.message)); if quit { PostQuitMessage(msg.wParam as i32); }
    TM_RES
}
