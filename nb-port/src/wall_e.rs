// ---- wall.inc (5): desktop mouse hook, clicks, frame, desktop window, enable/disable ----
pub unsafe fn st_on_desktop(pt: POINT) -> bool {
    let wn = WindowFromPoint(pt); if wn == 0 { return false; } if wn == gWall.window || (gWall.window != 0 && IsChild(gWall.window, wn) != 0) { return true; } if gSt.preview != 0 { return false; }
    let root = GetAncestor(wn, GA_ROOT); let mut c = [0u16; 64]; GetClassNameW(if root != 0 { root } else { wn }, c.as_mut_ptr(), 64); let cn = cut0(&c); cn == w("Progman").as_slice() || cn == w("WorkerW").as_slice()
}
pub unsafe fn st_hit_screen(pt: POINT) -> i32 {
    if gWall.enabled == 0 || gSt.covered != 0 || !st_on_desktop(pt) { return 0; } let x = (pt.x - gSt.sx) as f32 / gSt.k; let y = (pt.y - gSt.sy) as f32 / gSt.k;
    let p = gSt.pubh.lock().unwrap(); for h in p.iter().rev() { if x >= h.x && x < h.x + h.w && y >= h.y && y < h.y + h.h { return h.id; } } 0
}
fn mklp(x: i32, y: i32) -> isize { ((x as u16 as u32) | ((y as u16 as u32) << 16)) as i32 as isize }
unsafe extern "system" fn st_mouse(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let m = &*(lp as *const MSLLHOOKSTRUCT); let wp32 = wp as u32;
    if code == HC_ACTION as i32 && gWall.enabled != 0 && ws_is_on() { let x = m.pt.x - gSt.sx; let y = m.pt.y - gSt.sy;
        if wp32 == WM_LBUTTONDOWN && ws_hit(m.pt, 0) { gSt.downId = 1; PostMessageW(gW, WM_WSIN, 1, mklp(x, y)); return 1; }
        if wp32 == WM_LBUTTONUP && gSt.downId != 0 { gSt.downId = 0; PostMessageW(gW, WM_WSIN, 2, mklp(x, y)); return 1; }
        if wp32 == WM_LBUTTONDBLCLK && ws_hit(m.pt, 0) { return 1; }
        if wp32 == WM_MOUSEWHEEL && ws_hit(m.pt, 1) { PostMessageW(gW, WM_WSIN, 3 | (((m.mouseData >> 16) as u16 as usize) << 8), mklp(x, y)); return 1; }
        return CallNextHookEx(0, code, wp, lp); }
    if code == HC_ACTION as i32 && gWall.enabled != 0 {
        if wp32 == WM_LBUTTONDOWN { let id = st_hit_screen(m.pt); if id != 0 && id != 14 && id != 15 { gSt.downId = id; PostMessageW(gW, WM_WALLCLICK, (0x2000 | id) as usize, 0); return 1; } }
        else if wp32 == WM_LBUTTONUP && gSt.downId != 0 { let id = st_hit_screen(m.pt); let was = gSt.downId; gSt.downId = 0; PostMessageW(gW, WM_WALLCLICK, if id == was { id } else { 0x3000 } as usize, 0); return 1; }
        else if wp32 == WM_MOUSEWHEEL { let id = st_hit_screen(m.pt); if id == 15 || id == 9 || (40..48).contains(&id) { PostMessageW(gW, WM_WALLCLICK, (0x1000 | id) as usize, (m.mouseData >> 16) as u16 as i16 as isize); return 1; } } }
    CallNextHookEx(0, code, wp, lp)
}
unsafe fn st_hook_thread() { let mut m: MSG = zeroed(); PeekMessageW(&mut m, 0, 0, 0, PM_NOREMOVE); gSt.hookTid = GetCurrentThreadId(); gSt.hook = SetWindowsHookExW(WH_MOUSE_LL, Some(st_mouse), gInst, 0); while GetMessageW(&mut m, 0, 0, 0) > 0 {} if gSt.hook != 0 { UnhookWindowsHookEx(gSt.hook); gSt.hook = 0; } }
pub unsafe fn st_open_search(title: &[u16], artist: &[u16]) {
    let q = wcap(&cf!("%ls %ls", artist, title), 420); let e = String::from_utf8_lossy(&logic::url_encode(&to_u8(&q))).to_string();
    if gPlatform == PLATFORM_SPOTIFY { let url = zs(&format!("spotify:search:{}", e)); let o = zs("open"); if ShellExecuteW(0, o.as_ptr(), url.as_ptr(), null(), null(), SW_SHOWNORMAL as i32) as isize > 32 { return; } }
    let url = if gPlatform == PLATFORM_YTMUSIC { format!("https://music.youtube.com/search?q={}", e) } else if gPlatform == PLATFORM_SOUNDCLOUD { format!("https://soundcloud.com/search?q={}", e) } else { format!("https://open.spotify.com/search/{}", e) };
    platform_open(&w(&url));
}
pub unsafe fn wall_click(wp: WPARAM, lp: LPARAM) {
    if gWall.enabled == 0 { return; } let id = (wp & 0xFFF) as i32;
    if wp & 0x2000 != 0 { if id < 64 { gSt.press[id as usize] = 1.0; } return; }
    if wp == 0x3000 { return; }
    if wp & 0x1000 != 0 { let d = lp as i16 as i32; if id == 9 { vol_nudge(if d > 0 { 0.04 } else { -0.04 }); return; }
        if gSt.nCards() != 0 { let st = (d.abs() + 60) / 120; let t = gSt.spPos.t + (if d > 0 { -1.0 } else { 1.0 }) * (if st > 0 { st } else { 1 }) as f32; gSt.spPos.t = clampf(t, 0.0, (gSt.nCards() - 1) as f32); } return; }
    match id {
        1 => { media_send("SHUF"); if gShuffle >= 0 { gShuffle = (gShuffle == 0) as i32; } }
        2 => platform_media(0), 3 => platform_media(1), 4 => platform_media(2),
        5 => { media_send("REP"); if gRepeat >= 0 { gRepeat = (gRepeat + 1) % 3; } }
        6 => platform_show_menu(gW),
        7 => { if !(gSt.lyricState == 3 && gSt.carousel == 0) { gSt.carousel = (gSt.carousel == 0) as i32; wall_save(); } }
        8 => { gSt.hideList = (gSt.hideList == 0) as i32; wall_save(); }
        9 => vol_mute_toggle(),
        10 => { gSearchMusic = 1; set_tab(T_SRCH); set_open(1); force_fg(); }
        11 => { gSt.zen = (gSt.zen == 0) as i32; }
        12 => { set_tab(T_WALL); set_open(1); force_fg(); }
        13 => st_track_changed(),
        16 => { if gMediaDurMs > 0 { let mut pt = POINT { x: 0, y: 0 }; GetCursorPos(&mut pt); let x = (pt.x - gSt.sx) as f32 / gSt.k; let lx = gSt.X0 + 268.0 + 340.0; let f = c01((x - lx) / 356.0); let ms = (f * gMediaDurMs as f32) as i32; media_send(&format!("SEEK {}", ms)); gMediaPosMs = ms as f64; gMediaPosTick = now(); gSt.fallbackMs = ms; } }
        _ => {
            if (20..28).contains(&id) { let r = st_rows(8); if ((id - 20) as usize) < r.len() { let rr = r[(id - 20) as usize].clone(); st_open_search(&rr.title, &rr.sub); } }
            else if (40..47).contains(&id) { let i = gSt.cardIdx[(id - 40) as usize]; if i >= 0 && i < gSt.nCards() { if (gSt.spPos.t - i as f32).abs() < 0.5 && (gSt.spPos.x - i as f32).abs() < 0.3 { let t = gSt.cards[i as usize].title.clone(); let a = gArtist.clone(); st_open_search(&t, &a); } else { gSt.spPos.t = i as f32; } } }
        }
    }
}
pub unsafe fn ws_is_on() -> bool { gWs.on != 0 }
pub static mut sf_nocover: i32 = -1; pub static mut sf_dump_dir: WS = Vec::new(); pub static mut sf_dump_init: bool = false; pub static mut sf_dump_ms: u32 = 1000; pub static mut sf_dump_n: i32 = 0; pub static mut sf_dump_last: u32 = 0;
pub unsafe fn st_frame() {
    if gSt.bits.is_null() || gWall.window == 0 { return; } let t = now();
    if t.wrapping_sub(gSt.coverChk) > 400 { gSt.coverChk = t; let mut cov = false; if sf_nocover < 0 { sf_nocover = (gDev != 0 && cmd_has("--stage-nocover")) as i32; }
        if gSt.preview == 0 && sf_nocover == 0 { let f = GetForegroundWindow(); if f != 0 && f != gW && IsWindowVisible(f) != 0 && IsIconic(f) == 0 { let mut c = [0u16; 64]; GetClassNameW(f, c.as_mut_ptr(), 64); let cn = cut0(&c);
            if cn != w("Progman").as_slice() && cn != w("WorkerW").as_slice() && cn != w("Shell_TrayWnd").as_slice() { let mut r: RECT = zeroed(); let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; if GetWindowRect(f, &mut r) != 0 && GetMonitorInfoW(MonitorFromWindow(f, MONITOR_DEFAULTTONEAREST), &mut mi) != 0 { cov = IsZoomed(f) != 0 || (r.left <= mi.rcWork.left && r.top <= mi.rcWork.top && r.right >= mi.rcWork.right && r.bottom >= mi.rcWork.bottom); } if cov && (mi.rcMonitor.left != gSt.sx || mi.rcMonitor.top != gSt.sy) { cov = false; } } } }
        gSt.covered = cov as i32; }
    let q = qpc(); let mut dt = if gSt.lastQ != 0 { ((q - gSt.lastQ) as f64 / gQpf as f64) as f32 } else { 0.016 }; gSt.lastQ = q; if dt > 0.1 { dt = 0.1; } if dt < 0.001 { dt = 0.001; } gSt.dt = dt;
    if gPlaying != 0 { gSt.fallbackMs += (dt * 1000.0) as i32; }
    { let mut key = gArtist.clone(); key.push(0x1F); key.extend_from_slice(&gTrack); let key = wcap(&key, 520); if key != gSt.key { gSt.key = key; st_track_changed(); } }
    wall_peak(); clip_sync();
    if gSt.covered != 0 { return; }
    gSt.spCar.t = if gSt.carousel != 0 || gSt.lyricState == 3 { 1.0 } else { 0.0 }; gSt.spZen.t = if gSt.zen != 0 { 1.0 } else { 0.0 }; gSt.spList.t = if gSt.hideList != 0 { 1.0 } else { 0.0 };
    let mut moving = sp_step(&mut gSt.spCar, dt, 150.0, 21.0, 0.002); moving |= sp_step(&mut gSt.spPos, dt, 135.0, 19.0, 0.002); moving |= sp_step(&mut gSt.spZen, dt, 170.0, 24.0, 0.003); moving |= sp_step(&mut gSt.spList, dt, 170.0, 24.0, 0.003);
    { let mut pt = POINT { x: 0, y: 0 }; GetCursorPos(&mut pt); gSt.hot = st_hit_screen(pt); let ka = 1.0 - (-dt * 16.0).exp(); let kp = 1.0 - (-dt * 10.0).exp();
      for i in 1..64 { let mut tg = if gSt.hot == i as i32 { 1.0 } else { 0.0 }; if i == 14 && gSt.hot != 0 && gSt.hot < 13 { tg = 1.0; } if (tg - gSt.hv[i]).abs() > 0.004 { gSt.hv[i] += (tg - gSt.hv[i]) * ka; moving = 1; } else { gSt.hv[i] = tg; } if gSt.press[i] > 0.004 && gSt.downId != i as i32 { gSt.press[i] -= gSt.press[i] * kp; moving = 1; } } }
    if moving == 0 && t.wrapping_sub(gSt.lastFrame) < 30 { return; } gSt.lastFrame = t;
    { let rgb = if gEdgeMode == 2 { gEdgeColor & 0xFFFFFF } else { wall_cover_color() }; let ka = 1.0 - (-dt * 4.0).exp(); gSt.accR += (((rgb >> 16) & 255) as f32 - gSt.accR) * ka; gSt.accG += (((rgb >> 8) & 255) as f32 - gSt.accG) * ka; gSt.accB += ((rgb & 255) as f32 - gSt.accB) * ka; gSt.accent = 0xFF000000 | ((gSt.accR as i32 as u32) << 16) | ((gSt.accG as i32 as u32) << 8) | (gSt.accB as i32 as u32); }
    let bytes = (gSt.W * gSt.H * 4) as usize; let mut have = false;
    if gWall.mode != 0 { let f = gWall.frame.lock().unwrap(); if let Some(fr) = f.as_ref() { std::ptr::copy_nonoverlapping(fr.as_ptr(), gSt.bits, bytes.min(fr.len())); have = true; } }
    if !have { if gSt.stillValid == 0 || gSt.stillSrc != gArt || gSt.stillArtId != gArtId { st_still(); } if !gSt.still.is_empty() { std::ptr::copy_nonoverlapping(gSt.still.as_ptr(), gSt.bits, bytes); } else { std::ptr::write_bytes(gSt.bits, 0, bytes); } }
    st_glow();
    let sv = G; let sa = gA; let sox = gOX; let soy = gOY; let sgl = gGlassActive; G = gSt.g; gA = 1.0; gOX = 0.0; gOY = 0.0; gGlassActive = 0; gSt.hits.clear();
    GdipResetWorldTransform(G); GdipScaleWorldTransform(G, gSt.k, gSt.k, MatrixOrderPrepend);
    let car = c01(gSt.spCar.x); let zen = c01(gSt.spZen.x); let ui = 1.0 - zen; let bx = gSt.X0 + 268.0; let mid = bx + 423.0;
    st_draw_list(ui * (1.0 - c01(gSt.spList.x)));
    st_draw_lyrics(c01(1.0 - car * 1.7), mid - 14.0, gSt.Y0 + 540.0);
    st_draw_carousel(car * ui, mid, gSt.Y0 + 505.0);
    st_draw_player(ui, car);
    if zen > 0.5 { st_icon(11, 10, bx + 846.0 - 96.0, gSt.Y0 + 812.0 - 118.0 * car, (zen - 0.5) * 0.9, true); }
    st_draw_clock(1.0);
    st_draw_tip();
    GdipFlush(G, FlushIntentionSync); G = sv; gA = sa; gOX = sox; gOY = soy; gGlassActive = sgl;
    { *gSt.pubh.lock().unwrap() = gSt.hits.clone(); }
    let dc = GetDC(gWall.window); if dc != 0 { BitBlt(dc, 0, 0, gSt.W, gSt.H, gSt.dc, 0, 0, SRCCOPY); ReleaseDC(gWall.window, dc); }
    if gSt.preview != 0 {
        if !sf_dump_init { sf_dump_init = true; if let Some(v) = cmd_after("--stage-dump \"") { if let Some(e) = v.iter().position(|&c| c == '"' as u16) { sf_dump_dir = v[..e].to_vec(); } } if let Some(m) = cmd_after("--stage-dump-ms ") { sf_dump_ms = wtoi(&m).max(15) as u32; } if png_clsid().is_none() { sf_dump_dir.clear(); } }
        if !sf_dump_dir.is_empty() && t.wrapping_sub(sf_dump_last) >= sf_dump_ms && sf_dump_n < 2000 { sf_dump_last = t; let f = z(&cf!("%ls\\f%04d.png", &sf_dump_dir, sf_dump_n)); sf_dump_n += 1; GdipSaveImageToFile(gSt.bmp as *mut GpImage, f.as_ptr(), &png_clsid().unwrap(), null()); } }
}
pub unsafe fn st_free() {
    if let Some(t) = gSt.hookThread.take() { PostThreadMessageW(gSt.hookTid, WM_QUIT, 0, 0); let _ = t.join(); }
    gSt.gen.fetch_add(1, SeqCst);
    if !gSt.g.is_null() { GdipDeleteGraphics(gSt.g); gSt.g = null_mut(); } if !gSt.bmp.is_null() { dispose_img(gSt.bmp as *mut GpImage); gSt.bmp = null_mut(); }
    if gSt.dc != 0 { if gSt.old != 0 { SelectObject(gSt.dc, gSt.old); } if gSt.dib != 0 { DeleteObject(gSt.dib); } DeleteDC(gSt.dc); gSt.dc = 0; gSt.dib = 0; gSt.old = 0; gSt.bits = null_mut(); }
    gSt.still.clear(); gSt.stillValid = 0; if !gSt.clockPath.is_null() { GdipDeletePath(gSt.clockPath); gSt.clockPath = null_mut(); }
    st_thumbs_reset(); st_lyrics_free(); st_cards_free(&mut gSt.cards); st_cards_free(&mut gSt.songs); gSt.key.clear(); gSt.pubh.lock().unwrap().clear(); gSt.hot = 0; gSt.downId = 0;
}
unsafe extern "system" fn wall_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => { if gWs.on != 0 { let mut r: RECT = zeroed(); GetClientRect(h, &mut r); FillRect(wp as HDC, &r, GetStockObject(BLACK_BRUSH) as HBRUSH); } 1 }
        WM_TIMER => { if gWs.on != 0 { ws_tick(); } else { st_frame(); } 0 }
        WM_SIZE => { if let Some(c) = &gWs.ctl { let mut r: RECT = zeroed(); GetClientRect(h, &mut r); let _ = c.SetBounds(windows::Win32::Foundation::RECT { left: r.left, top: r.top, right: r.right, bottom: r.bottom }); } 0 }
        WM_PAINT => { let mut ps: PAINTSTRUCT = zeroed(); let dc = BeginPaint(h, &mut ps); if gSt.dc != 0 && gWs.on == 0 { BitBlt(dc, 0, 0, gSt.W, gSt.H, gSt.dc, 0, 0, SRCCOPY); } EndPaint(h, &ps); 0 }
        WM_SETTINGCHANGE => { gSt.stillValid = 0; 0 }
        WM_CLOSE => { if gSt.preview != 0 { PostMessageW(gW, WM_CLOSE, 0, 0); } 0 }
        WM_DESTROY => { KillTimer(h, 1); if gWs.on != 0 { ws_stop(); } if gWall.window == h { gWall.window = 0; gWall.enabled = 0; wall_stop_decoder(); st_free(); } 0 }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}
pub unsafe fn wall_enable() -> bool {
    if gWall.enabled != 0 && IsWindow(gWall.window) != 0 { return true; } gWallError = 0; gWallStage = "desktop discovery";
    gSt.preview = cmd_has("--stage-window") as i32; let host = if gSt.preview != 0 { 0 } else { wall_host() }; if host == 0 && gSt.preview == 0 { return false; }
    let web = ws_available();
    let cls = zs("CapyOSDesktopSkin"); let mut wc: WNDCLASSW = zeroed(); wc.lpfnWndProc = Some(wall_proc); wc.hInstance = gInst; wc.lpszClassName = cls.as_ptr(); wc.hCursor = LoadCursorW(0, IDC_ARROW); RegisterClassW(&wc);
    let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; GetMonitorInfoW(MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY), &mut mi); let mr = mi.rcMonitor; let (mut w, mut h, mut x, mut y) = (mr.right - mr.left, mr.bottom - mr.top, 0, 0);
    if gSt.preview != 0 { w = 1600; h = 900; if let Some(sz) = cmd_after("--stage-size ") { let a = wtoi(&sz); let b = sz.iter().position(|&c| c == 'x' as u16).map(|i| wtoi(&sz[i + 1..])).unwrap_or(0); if a >= 640 && b >= 360 { w = a; h = b; } } x = mr.left + 40; y = mr.top + 40;
        if cmd_has("--offscreen") { x = -20000; y = -20000; }
        let t = zs("CapyOS Stage"); gWall.window = CreateWindowExW(WS_EX_TOOLWINDOW, cls.as_ptr(), t.as_ptr(), WS_POPUP, x, y, w, h, 0, 0, gInst, null()); gSt.sx = x; gSt.sy = y; }
    else { let mut p = POINT { x: mr.left, y: mr.top }; ScreenToClient(host, &mut p); x = p.x; y = p.y; gSt.sx = mr.left; gSt.sy = mr.top;
        let ex = if gWallRaised != 0 && !web { WS_EX_LAYERED | WS_EX_NOACTIVATE } else { WS_EX_NOACTIVATE }; let t = zs("");
        gWall.window = CreateWindowExW(ex, cls.as_ptr(), t.as_ptr(), WS_CHILD | WS_CLIPSIBLINGS | if web { WS_CLIPCHILDREN } else { 0 }, x, y, w, h, host, 0, gInst, null()); }
    if gWall.window == 0 { gWallStage = "CreateWindowEx"; gWallError = GetLastError(); return false; }
    if gSt.preview == 0 {
        if gWallRaised != 0 && !web && SetLayeredWindowAttributes(gWall.window, 0, 255, LWA_ALPHA) == 0 { gWallStage = "SetLayeredWindowAttributes"; gWallError = GetLastError(); DestroyWindow(gWall.window); gWall.window = 0; return false; }
        let after = if gWallRaised != 0 { gWallShell } else { HWND_BOTTOM };
        if SetWindowPos(gWall.window, after, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW) == 0 { gWallStage = "SetWindowPos"; gWallError = GetLastError(); DestroyWindow(gWall.window); gWall.window = 0; return false; }
        if gWallRaised != 0 && gWallWorker != 0 { SetWindowPos(gWallWorker, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
    } else { ShowWindow(gWall.window, SW_SHOWNOACTIVATE); }
    gSt.W = w; gSt.H = h; gSt.k = (h as f32 / 1080.0).min(w as f32 / 1500.0); gSt.Wu = w as f32 / gSt.k; gSt.Hu = h as f32 / gSt.k; gSt.X0 = gSt.Wu / 2.0 - 560.0; gSt.Y0 = (gSt.Hu - 1080.0) / 2.0;
    let mut bi: BITMAPINFO = zeroed(); bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32; bi.bmiHeader.biWidth = w; bi.bmiHeader.biHeight = -h; bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32; bi.bmiHeader.biCompression = BI_RGB as u32;
    gSt.dc = CreateCompatibleDC(0); let mut bits: *mut c_void = null_mut(); gSt.dib = if gSt.dc != 0 { CreateDIBSection(gSt.dc, &bi, DIB_RGB_COLORS, &mut bits, 0, 0) } else { 0 };
    if gSt.dib == 0 || bits.is_null() { gWallStage = "CreateDIBSection"; gWallError = GetLastError(); DestroyWindow(gWall.window); gWall.window = 0; st_free(); return false; }
    gSt.bits = bits as *mut u8; gSt.old = SelectObject(gSt.dc, gSt.dib); std::ptr::write_bytes(gSt.bits, 0, (w * h * 4) as usize);
    GdipCreateBitmapFromScan0(w, h, w * 4, PixelFormat32bppPARGB, gSt.bits, &mut gSt.bmp); if !gSt.bmp.is_null() { GdipGetImageGraphicsContext(gSt.bmp as *mut GpImage, &mut gSt.g); }
    if gSt.g.is_null() { gWallStage = "GDI+ surface"; DestroyWindow(gWall.window); gWall.window = 0; st_free(); return false; }
    GdipSetSmoothingMode(gSt.g, SmoothingModeAntiAlias); GdipSetTextRenderingHint(gSt.g, TextRenderingHintAntiAlias); GdipSetPixelOffsetMode(gSt.g, PixelOffsetModeHalf); GdipSetCompositingQuality(gSt.g, CompositingQualityHighSpeed);
    st_fonts(); wall_build_vig(w, h); gWall.outW = w; gWall.outH = h;
    { let k = open_key(); if k != 0 { gPlatform = platform_clamp(rd_dw(k, "DesktopPlatform", 0) as i32); RegCloseKey(k); } }
    let rgb = if gEdgeMode == 2 { gEdgeColor & 0xFFFFFF } else { wall_cover_color() }; gSt.accR = ((rgb >> 16) & 255) as f32; gSt.accG = ((rgb >> 8) & 255) as f32; gSt.accB = (rgb & 255) as f32; gSt.accent = 0xFF000000 | rgb;
    sp_set(&mut gSt.spCar, if gSt.carousel != 0 { 1.0 } else { 0.0 }); sp_set(&mut gSt.spZen, 0.0); gSt.zen = 0; sp_set(&mut gSt.spList, if gSt.hideList != 0 { 1.0 } else { 0.0 }); gSt.chunkLine = -1; gSt.prevLine = -1; gSt.lastQ = 0; gSt.covered = 0; gSt.coverChk = 0; gSt.lastFrame = 0; gSt.clockMin = -1;
    gWall.enabled = 1;
    if !cmd_has("--offscreen") { gSt.hookThread = std::thread::Builder::new().spawn(|| unsafe { st_hook_thread() }).ok(); }
    if web && !ws_start() { gWs.failed = 1; DestroyWindow(gWall.window); gWall.window = 0; st_free(); return wall_enable(); }
    wall_zfix(gWall.window);
    SetTimer(gWall.window, 1, if web { 33 } else { 15 }, None); if !web { wall_start_decoder(); st_frame(); } true
}
pub unsafe fn wall_disable() { if gWs.on != 0 { ws_stop(); } wall_cancel_search(); if gMv.host != 0 { ShowWindow(gMv.host, SW_HIDE); } wall_stop_decoder(); if !gAutoPath.is_empty() { let zp = z(&gAutoPath); windows_sys::Win32::Storage::FileSystem::DeleteFileW(zp.as_ptr()); gAutoPath.clear(); } if gWall.window != 0 { DestroyWindow(gWall.window); } gWall.window = 0; gWall.enabled = 0; st_free(); }
/// Every 2 s: while the live wallpaper is switched on it must stay on. Windows destroys our window together with the
/// desktop layer it lives in (wallpaper change, display wake, monitor change, Explorer restart); bring it back at once.
pub unsafe fn wall_watchdog() {
    if gWall.restore == 0 || gSt.preview != 0 || gTourT0 != 0 || (gDev != 0 && cmd_has("--offscreen")) { return; }
    let w0 = gWall.window;
    let alive = gWall.enabled != 0 && w0 != 0 && IsWindow(w0) != 0 && { let p = GetParent(w0); (p == 0 || IsWindow(p) != 0) && IsWindowVisible(w0) != 0 };
    if alive {
        // still alive, but Windows may have put the desktop picture layer (WorkerW) above us: then nothing of the
        // live wallpaper is visible although every window exists. Our window must stay above that layer.
        let p = GetParent(w0); let wwc = zs("WorkerW"); let svc = zs("SHELLDLL_DefView");
        if p != 0 { let mut cls = [0u16; 32]; GetClassNameW(p, cls.as_mut_ptr(), 32);
            if rs(&cls) == "Progman" {
                let worker = FindWindowExW(p, 0, wwc.as_ptr(), null());
                if worker != 0 { let mut h = GetWindow(w0, GW_HWNDNEXT); let mut above = false; while h != 0 { if h == worker { above = true; break; } h = GetWindow(h, GW_HWNDNEXT); }
                    if !above { let sv = FindWindowExW(p, 0, svc.as_ptr(), null()); SetWindowPos(w0, if sv != 0 { sv } else { HWND_TOP }, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); st_log("wallpaper was under the desktop picture, raised"); kick(); } } }
            else if IsWindowVisible(p) == 0 { st_log("wallpaper host hidden, restoring"); wall_disable(); if wall_enable() { kick(); } } }
        return;
    }
    st_log("wallpaper lost, restoring"); wall_disable(); if wall_enable() { kick(); }
}
pub unsafe fn wall_cleanup() { wall_disable(); clip_destroy(); wall_history_free(); gWall.vig = None; gWallMeter = None; }
pub unsafe fn wall_choose() {
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let mut path = [0u16; 260]; let mut of: OPENFILENAMEW = zeroed(); of.lStructSize = size_of::<OPENFILENAMEW>() as u32; of.hwndOwner = gW;
    let filt: WS = "Photo or video\0*.jpg;*.jpeg;*.png;*.webp;*.bmp;*.gif;*.mp4;*.wmv;*.m4v;*.mov;*.webm\0All files (*.*)\0*.*\0\0".encode_utf16().collect(); of.lpstrFilter = filt.as_ptr(); of.lpstrFile = path.as_mut_ptr(); of.nMaxFile = 260; of.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
    if GetOpenFileNameW(&mut of) != 0 { wall_cancel_search(); wall_stop_decoder(); if !gAutoPath.is_empty() { let zp = z(&gAutoPath); windows_sys::Win32::Storage::FileSystem::DeleteFileW(zp.as_ptr()); gAutoPath.clear(); } gWall.path = wcap(cut0(&path), 260); gWall.mode = 1; wall_save(); if gWall.enabled != 0 { wall_start_decoder(); } }
}

/// inside Progman the live wallpaper sits between the desktop icons (SHELLDLL_DefView) and Windows' own picture (WorkerW)
pub unsafe fn wall_zfix(w0: HWND) {
    if w0 == 0 { return; } let p = GetParent(w0); if p == 0 { return; } let mut cls = [0u16; 32]; GetClassNameW(p, cls.as_mut_ptr(), 32); if rs(&cls) != "Progman" { return; }
    let wwc = zs("WorkerW"); let svc = zs("SHELLDLL_DefView"); let sv = FindWindowExW(p, 0, svc.as_ptr(), null());
    SetWindowPos(w0, if sv != 0 { sv } else { HWND_TOP }, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); let _ = wwc;
}
