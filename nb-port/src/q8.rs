// ---- q8.c: tray, window procedure, entry point ----

pub unsafe fn menu_add(m: HMENU, flags: u32, id: usize, s: &str) { let z0 = zs(s); AppendMenuW(m, flags, id, if flags & MF_SEPARATOR != 0 { null() } else { z0.as_ptr() }); }
pub unsafe fn tray_menu() {
    let rec = gRecOn.load(SeqCst) != 0; let mut v: Vec<TmItem> = Vec::new();
    let it = |id: i32, label: &str, kind: u8, key: &'static str| TmItem { id, label: label.split('\t').next().unwrap_or(label).trim().to_string(), kind, key };
    v.push(it(1, UI(142), 0, "Ctrl+Alt+N"));
    if EDITION >= 1 { v.push(it(6, if rec { UI(143) } else { UI(144) }, 0, "Ctrl+Alt+R")); v.push(it(7, UI(145), 0, "")); }
    v.push(it(0, "", 2, ""));
    v.push(it(2, UI(146), 1, "")); v.push(it(3, UI(147), 1, "")); v.push(it(4, UI(148), 1, "")); v.push(it(8, UI(149), 1, ""));
    v.push(it(5, UI(150), 0, ""));
    v.push(it(0, "", 2, ""));
    v.push(it(0, "", 2, ""));
    v.push(it(9, UI(151), 3, ""));
    TM_ITEMS = v; SetForegroundWindow(gW);
    let c = tm_show(); tray_do(c);
}
/// one tray action (switches call this straight from the open menu)
pub unsafe fn tray_do(c: i32) {
    let rec = gRecOn.load(SeqCst) != 0;
    if c == 1 { set_open(1); force_fg(); }
    else if c == 2 { optAuto = (optAuto == 0) as i32; autostart_set(optAuto); }
    else if c == 3 { optHideFS = (optHideFS == 0) as i32; save_settings(); }
    else if c == 4 { optClipToast = (optClipToast == 0) as i32; save_settings(); }
    else if c == 5 { let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; GetMonitorInfoW(MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY), &mut mi); gMon = mi.rcMonitor; gDock = 0; gAlong = (gMon.left + gMon.right) as f32 / 2.0; save_settings(); upd_win_target(); }
    else if c == 6 { if rec { rec_stop(); } else { rec_start(); } }
    else if c == 7 { rec_dir(); let o = zs("open"); let d = z(&gRecDir); ShellExecuteW(0, o.as_ptr(), d.as_ptr(), null(), null(), SW_SHOW as i32); }
    else if c == 8 { optHideCap = (optHideCap == 0) as i32; save_settings(); apply_capture_hide(); }
    else if c == 9 { if gRecOn.load(SeqCst) != 0 { rec_stop(); SetTimer(gW, 11, 300, None); } else { DestroyWindow(gW); } }
    kick();
}
pub unsafe fn add_tray() {
    gNid = zeroed(); gNid.cbSize = size_of::<NOTIFYICONDATAW>() as u32; gNid.hWnd = gW; gNid.uID = 1; gNid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP; gNid.uCallbackMessage = WM_TRAY;
    gNid.hIcon = LoadImageW(gInst, 1 as *const u16, IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), 0) as HICON;
    let tip = w("CapyOS — Ctrl+Alt+N"); gNid.szTip[..tip.len()].copy_from_slice(&tip); Shell_NotifyIconW(NIM_ADD, &gNid);
}
pub unsafe fn drag_update() {
    let mut pt = POINT { x: 0, y: 0 }; GetCursorPos(&mut pt);
    let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mi); gMon = mi.rcMonitor;
    let edge = 150.0 * S;
    gDockPrev = if (pt.x as f32) < gMon.left as f32 + edge { 1 } else if pt.x as f32 > gMon.right as f32 - edge { 2 } else { 0 };
    let (w, h, off) = (spW.x, spH.x, 8.0f32);
    let (cx, cy) = if gDockPrev == 0 { (WW as f32 / 2.0, off + h / 2.0) } else if gDockPrev == 1 { (off + w / 2.0, WH as f32 / 2.0) } else { (WW as f32 - off - w / 2.0, WH as f32 / 2.0) };
    sp_set(&mut spWX, pt.x as f32 - cx * S); sp_set(&mut spWY, pt.y as f32 - cy * S);
}
unsafe extern "system" fn fg_hook(_hk: HWINEVENTHOOK, _ev: u32, h: HWND, _o: i32, _c: i32, _th: u32, _t: u32) {
    if gW == 0 || h == gW { return; }
    if optHideFS != 0 && gOpen == 0 { let fs = is_fullscreen_fg(); if fs && gHidden == 0 { ShowWindow(gW, SW_HIDE); gHidden = 1; return; } if !fs && gHidden != 0 { ShowWindow(gW, SW_SHOWNOACTIVATE); gHidden = 0; kick(); } }
    if gHidden == 0 && gDragging == 0 { SetWindowPos(gW, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER); }
    if gAi.shown != 0 { SetWindowPos(gAi.wnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
}
fn gx(lp: LPARAM) -> i32 { (lp & 0xFFFF) as u16 as i16 as i32 }
fn gy(lp: LPARAM) -> i32 { ((lp >> 16) & 0xFFFF) as u16 as i16 as i32 }
pub static mut wp_vt: u32 = 0; pub static mut wp_tries: i32 = 0; pub static mut wp_stress: i32 = 0; pub static mut lastSource: WS = Vec::new();
unsafe fn ed_for(id: i32) -> *mut Ed { if id == ID_NF_IN { addr_of_mut!(edNf) } else if id == ID_NOTE { addr_of_mut!(edNote) } else if id == ID_TR_IN { addr_of_mut!(edTr) } else if id == ID_SRCH_IN { addr_of_mut!(edSrch) } else { null_mut() } }
unsafe extern "system" fn wndproc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if m == gTaskbarMsg && gTaskbarMsg != 0 { add_tray(); if gWall.restore != 0 { wall_disable(); SetTimer(gW, 22, 3000, None); } return 0; }
    match m {
        WM_TIMER => {
            if wp == 24 { KillTimer(gW, 24); if gWall.restore != 0 && gWall.enabled == 0 { if wall_enable() { kick(); } } return 0; }
            if wp == 1 { if gFast == 0 { tick(); } else { let q = qpc(); if q - gLastQ > gFramePer * 2 { tick(); } } }
            else if wp == 2 {
                let mut ch = if gMediaAvailable != 0 || gDemo != 0 { 0 } else { upd_spotify() }; wall_history_tick(); wall_search_tick();
                if gHidden == 0 && (gOpen != 0 || live_music() || gVol < 0.0) && now().wrapping_sub(wp_vt) > 900 { wp_vt = now(); let ov = gVol; let om = gMute; vol_sync(); if ov != gVol || om != gMute { ch = 1; } }
                if live_music() && gArt.is_null() && gArtTries >= 4 && now() > gArtRetryAt { gArtTries = 2; gArtRetryAt = now().wrapping_add(30000); request_art_now(); }
                let st = local_time();
                if optHideFS == 0 && gHidden != 0 { ShowWindow(gW, SW_SHOWNOACTIVATE); gHidden = 0; }
                ai_sync();
                if gOpen != 0 && gOleDrag == 0 && gDemo == 0 && GetForegroundWindow() != gW && !ai_owns_fg() { let mut p = POINT { x: 0, y: 0 }; GetCursorPos(&mut p); let mut r: RECT = zeroed(); GetWindowRect(gW, &mut r); if PtInRect(&r, p) == 0 { gAway += 1; if gAway >= 2 { set_open(0); } } else { gAway = 0; } }
                if ch != 0 { kick(); } else if st.wMinute as i32 != gLastMin && gAnimOn == 0 { render(); }
                gLastMin = st.wMinute as i32;
            }
            else if wp == 23 { if gWall.enabled == 0 { wall_peak(); } if gEdgeMode != 0 && gHidden == 0 && gAnimOn == 0 && (gWallPeak > 0.005 || gEdgeMode == 1) { render(); } }
            else if wp == 3 { gBlink = (gBlink == 0) as i32; if !gFocus.is_null() { redraw(); } }
            else if wp == 4 { KillTimer(h, 4); start_translate(); }
            else if wp == 5 { KillTimer(h, 5); if gPendingSys >= 0 { sys_action(gPendingSys); } gPendingSys = -1; }
            else if wp == 20 { if gGlassBusy != 0 && now().wrapping_sub(gGlassBusyT) > 4000 { gGlassBusy = 0; }
                if gOpen != 0 && gGlass != 0 && gDragging == 0 && gOleDrag == 0 && gGlassBusy == 0 && spOpen.x >= 1.0 { let age = now().wrapping_sub(gGlassLastCap); let sg = behind_sig(); if (sg != gBehindSig && age >= 3000) || age >= 10000 { glass_capture_x(1); } } }
            else if wp == 21 { KillTimer(h, 21); drop_paste_tick(); }
            else if wp == 22 { if gWall.restore == 0 { KillTimer(h, 22); wp_tries = 0; } else if wall_enable() { KillTimer(h, 22); wp_tries = 0; kick(); } else { wp_tries += 1; if wp_tries >= 5 { KillTimer(h, 22); wp_tries = 0; toast(&w(WL("Desktop layer could not start", "Не удалось включить оформление рабочего стола", "无法启动桌面图层")), 3); } } }
            else if wp == 6 || wp == 7 { KillTimer(h, wp); if gMediaAvailable == 0 && upd_spotify() != 0 { kick(); } }
            else if wp == 8 { KillTimer(h, 8); refresh_wins(); redraw(); }
            else if wp == 9 { KillTimer(h, 9); if gOpen == 0 { glass_drop_shown(); windows_sys::Win32::System::Threading::SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX); } }
            else if wp == 10 { KillTimer(h, 10); rec_start(); }
            else if wp == 11 { if gRecBusy == 0 { KillTimer(h, 11); DestroyWindow(gW); } }
            else if wp == 25 { wall_watchdog(); }
            else if wp == 26 { agent_tick(); }
            else if wp == 77 { tour_step(); }
            else if wp == 78 { tour_vframe(); }
            else if wp == 12 { KillTimer(h, 12); if gTab == T_SRCH && gNRes == 0 { start_suggest(); } }
            else if wp == 13 { KillTimer(h, 13); if !gTrack.is_empty() { request_art_now(); } }
            else if wp == 14 { KillTimer(h, 14); rec_stop(); }
            else if wp == 16 { wp_stress += 1; let st = wp_stress;
                if st % 5 == 0 { set_open((gOpen == 0) as i32); } else if gOpen != 0 { set_tab(next_tab(gTab)); } else { gInside = (gInside == 0) as i32; }
                if st % 7 == 0 { toast(&w(UI(152)), 0); } }
            else if wp == 15 { KillTimer(h, 15); if gRecOn.load(SeqCst) != 0 { rec_stop(); SetTimer(gW, 11, 300, None); } else { DestroyWindow(gW); } }
            0
        }
        WM_HOTKEY => {
            match wp {
                1 => { if gOpen != 0 { set_open(0); } else { set_open(1); force_fg(); } }
                2 => run_inplace(OP_TR),
                4 => run_inplace(OP_SPELL),
                5 => { set_tab(T_CLIP); set_open(1); force_fg(); }
                6 => { set_tab(T_WIN); set_open(1); force_fg(); }
                7 => { if gRecOn.load(SeqCst) != 0 { rec_stop(); } else { rec_start(); } }
                8 => rec_pause(),
                9 => { set_tab(T_SRCH); set_open(1); force_fg(); }
                _ => {}
            }
            0
        }
        WM_CLIPBOARDUPDATE => {
            if now() < gIgnoreUntil.load(SeqCst) { return 0; }
            let rec = gRecOn.load(SeqCst) != 0;
            let s = if IsClipboardFormatAvailable(CF_UNICODETEXT as u32) != 0 { clip_get() } else { None };
            if let Some(s) = s.filter(|s| !s.is_empty()) { let was = gNClip != 0 && gClip[0].img == 0 && gClip[0].t.as_deref() == Some(cut0(&s)); clip_hist_add(&s);
                if !was && optClipToast != 0 && gOpen == 0 && !rec { toast(&wcap(&cf!(UI(153), cut0(&s).len() as i32), 64), 0); } else { redraw(); } }
            else if clipboard_has_image() { let before = gNClip; let tk = if gNClip != 0 { gClip[0].tick } else { 0 }; capture_clip_image(); if gNClip != 0 && gClip[0].img != 0 && (gNClip != before || gClip[0].tick != tk) { if optClipToast != 0 && gOpen == 0 && !rec { toast(&wcap(&cf!(UI(154), gClip[0].iw, gClip[0].ih), 64), 0); } else { redraw(); } } }
            0
        }
        WM_ACTIVATE => { if (wp & 0xFFFF) as u32 == WA_INACTIVE { nf_deactivated(); } if (wp & 0xFFFF) as u32 == WA_INACTIVE && gOpen != 0 && gDragging == 0 && gDemo == 0 && !ai_is(lp as HWND) { set_open(0); } 0 }
        WM_MOUSEMOVE => {
            let x = (gx(lp) + gBXp) as f32 / S; let y = (gy(lp) + gBYp) as f32 / S; gMX = x; gMY = y;
            if gInside == 0 { let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }; TrackMouseEvent(&mut t); gInside = 1; kick(); }
            if gPressed != 0 && gDragging == 0 && (gPressId == ID_PILL || gPressId == ID_BG) {
                let mut p = POINT { x: 0, y: 0 }; GetCursorPos(&mut p); if ((p.x - gPressPt.x).abs() + (p.y - gPressPt.y).abs()) as f32 > 6.0 * S { gDragging = 1; gDockPrev = gDock; if gOpen != 0 { set_open(0); } kick(); } }
            if gDragging != 0 { drag_update(); kick(); return 0; }
            if gVolDrag != 0 { vol_from_mouse(gVolDrag, x, y); kick(); return 0; }
            if gRgbDrag != 0 { rgb_from_mouse(gRgbDrag, x, y); return 0; }
            if gSelDrag != 0 && !gFocus.is_null() && gLayEd == gFocus { let k = ed_hit(x - gLayOX, y - gLayOY); if k != (*gFocus).cur { (*gFocus).cur = k; gBlink = 1; redraw(); } return 0; }
            if gPressed != 0 && ((gPressId >= ID_CLIP0 && gPressId < ID_CLIP0 + 30) || (gPressId >= ID_CLIPS0 && gPressId < ID_CLIPS0 + 30)) { let mut p = POINT { x: 0, y: 0 }; GetCursorPos(&mut p); if ((p.x - gPressPt.x).abs() + (p.y - gPressPt.y).abs()) as f32 > 8.0 * S { let i = if gPressId >= ID_CLIPS0 { gPressId - ID_CLIPS0 } else { gPressId - ID_CLIP0 }; gPressed = 0; gPressId = 0; ReleaseCapture(); gOleDrag = 1; drag_clip_item(i, p.x, p.y); gOleDrag = 0; gHot = 0; kick(); return 0; } }
            let hh = hit_at(x, y); if hh != gHot { gHot = hh; redraw(); }
            0
        }
        WM_MOUSELEAVE => { if gDragging == 0 { gInside = 0; gMX = -1.0; gMY = -1.0; gHot = 0; kick(); } 0 }
        WM_LBUTTONDBLCLK | WM_LBUTTONDOWN => {
            let x = (gx(lp) + gBXp) as f32 / S; let y = (gy(lp) + gBYp) as f32 / S;
            if m == WM_LBUTTONDBLCLK { let id = hit_at(x, y); let e = ed_for(id);
                if !e.is_null() && gLayEd == e && (*e).n() != 0 { let ed = &mut *e; let k = ed_hit(x - gLayOX, y - gLayOY); let (mut a, mut b) = (k, k); while a > 0 && ed.b[(a - 1) as usize] != 32 && ed.b[(a - 1) as usize] != 10 { a -= 1; } while b < ed.n() && ed.b[b as usize] != 32 && ed.b[b as usize] != 10 { b += 1; } ed.all = 0; ed.anc = a; ed.cur = b; gFocus = e; gBlink = 1; redraw(); return 0; } }
            gPressId = hit_at(x, y); gPressed = 1; GetCursorPos(&mut gPressPt); SetCapture(h);
            if gPressId >= ID_RGB_SV && gPressId <= ID_RGB_B { gRgbDrag = gPressId; rgb_from_mouse(gPressId, x, y); return 0; }
            if gPressId == ID_VOL_SYS || gPressId == ID_VOL_ISL || gPressId == ID_NF_VOL { gVolDrag = gPressId; vol_from_mouse(gPressId, x, y); kick(); return 0; }
            { let e = ed_for(gPressId);
              if !e.is_null() { gFocus = e; (*e).multi = 0; if gLayEd == e { let k = ed_hit(x - gLayOX, y - gLayOY); let ed = &mut *e; if ed.all != 0 { ed.all = 0; } if (GetKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0 { ed.cur = k; } else { ed.cur = k; ed.anc = k; } gSelDrag = 1; gBlink = 1; redraw(); } } }
            0
        }
        WM_LBUTTONUP => {
            let x = (gx(lp) + gBXp) as f32 / S; let y = (gy(lp) + gBYp) as f32 / S;
            if gDragging != 0 { let mut p = POINT { x: 0, y: 0 }; GetCursorPos(&mut p); gDragging = 0; gDock = gDockPrev; gAlong = (if gDock == 0 { p.x } else { p.y }) as f32; save_settings(); upd_win_target(); frame_hz_update(); kick(); }
            else if gPressed != 0 { let id = hit_at(x, y); if id != 0 && id == gPressId { if id >= 10 { gRipX = x; gRipY = y; gRipT = now(); } on_click(id); } }
            if gVolDrag != 0 { if gVolDrag == ID_NF_VOL { save_settings(); gNfSndT = now(); nf_play(gNfSound, gNfVol); } gVolDrag = 0; kick(); }
            if gRgbDrag != 0 { gRgbDrag = 0; wall_save(); kick(); }
            gSelDrag = 0; gPressed = 0; ReleaseCapture(); 0
        }
        WM_CAPTURECHANGED => { if gDragging != 0 && lp as HWND != h { gDragging = 0; gDock = gDockPrev; upd_win_target(); kick(); } 0 }
        WM_RBUTTONUP => {
            let e = ed_for(gHot);
            if gOpen != 0 && !e.is_null() { gFocus = e; let (a, b) = ed_sel(&*e); let mm = CreatePopupMenu(); let gr = |c: bool| if c { 0 } else { MF_GRAYED };
                menu_add(mm, MF_STRING | gr(b > a), 1, UI(155)); menu_add(mm, MF_STRING | gr(b > a), 2, UI(156));
                menu_add(mm, MF_STRING | gr(IsClipboardFormatAvailable(CF_UNICODETEXT as u32) != 0), 3, UI(157)); menu_add(mm, MF_SEPARATOR, 0, "");
                menu_add(mm, MF_STRING | gr((*e).n() != 0), 4, UI(158)); menu_add(mm, MF_STRING | gr((*e).n() != 0), 5, UI(159));
                let mut p = POINT { x: 0, y: 0 }; GetCursorPos(&mut p); let c = TrackPopupMenu(mm, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, gW, null()); DestroyMenu(mm);
                if c == 1 { on_char(3); } else if c == 2 { on_char(0x18); } else if c == 3 { on_char(0x16); } else if c == 4 { on_char(1); } else if c == 5 { clip_set(&(*e).b.clone()); toast(&w(UI(160)), 0); }
                redraw(); return 0; }
            tray_menu(); 0
        }
        WM_MOUSEWHEEL => {
            let d = if ((wp >> 16) & 0xFFFF) as u16 as i16 > 0 { -1 } else { 1 };
            if gOpen == 0 { vol_nudge(if d < 0 { 0.04 } else { -0.04 }); kick(); return 0; }
            { let mut pt = POINT { x: gx(lp), y: gy(lp) }; ScreenToClient(h, &mut pt); let mx = (pt.x + gBXp) as f32 / S; let my = (pt.y + gBYp) as f32 / S; let hid = hit_at(mx, my); if hid == ID_VOL_SYS || hid == ID_VOL_MUTE { vol_nudge(if d < 0 { 0.04 } else { -0.04 }); kick(); return 0; } }
            if gTab == T_NOTE && gLayEd == addr_of_mut!(edNote) { edNote.multi = 1; edNote.scroll += d as f32 * gLayLineH * 3.0; if edNote.scroll < 0.0 { edNote.scroll = 0.0; } redraw(); return 0; }
            if gTab == T_SRCH && gNRes > 4 { gScrollRes = clampf((gScrollRes + d) as f32, 0.0, (gNRes - 4) as f32) as i32; redraw(); return 0; }
            if gTab == T_WIN { let rows = (gNWin + 3) / 4; gScrollWin = clampf((gScrollWin + d) as f32, 0.0, (if rows > 4 { rows - 4 } else { 0 }) as f32) as i32; }
            else if gTab == T_CLIP { gScrollClip = clampf((gScrollClip + d) as f32, 0.0, (if gNClip > 6 { gNClip - 6 } else { 0 }) as f32) as i32; }
            redraw(); 0
        }
        WM_SETCURSOR => {
            if (lp & 0xFFFF) as u32 == HTCLIENT { let c = if gDragging != 0 { IDC_SIZEALL } else if gHot == ID_TR_IN || gHot == ID_NOTE || gHot == ID_SRCH_IN || gHot == ID_NF_IN { IDC_IBEAM } else if gHot >= 10 || gHot == ID_PILL { IDC_HAND } else { IDC_ARROW };
                SetCursor(LoadCursorW(0, c)); return 1; }
            DefWindowProcW(h, m, wp, lp)
        }
        WM_KEYDOWN => {
            let vk = wp as u16;
            if vk == VK_ESCAPE && nf_escape() { return 0; }
            if vk == VK_ESCAPE { if gTab == T_CALC && gOpen != 0 && gCalcN != 0 { calc_press('C' as u16); redraw(); } else if !gFocus.is_null() && ((*gFocus).all != 0 || (*gFocus).cur != (*gFocus).anc) { (*gFocus).all = 0; (*gFocus).anc = (*gFocus).cur; redraw(); } else if gTab == T_SRCH && (gNRes != 0 || gNSug != 0) { gResId += 1; gSugId += 1; gSrchLoading = 0; gMusicState = 0; srch_clear_res(); srch_clear_sug(); gResQuery.clear(); redraw(); } else if gTab == T_CLIP && gOpen != 0 && clip_nsel() != 0 { clip_sel_none(); redraw(); } else { set_open(0); } return 0; }
            if !gFocus.is_null() && (gTab != T_CALC || gFocus == addr_of_mut!(edNf)) && ed_key(gFocus, vk) { return 0; }
            if vk == VK_DELETE && gTab == T_CALC { calc_press('C' as u16); redraw(); return 0; }
            if vk == VK_DELETE && gTab == T_CLIP && gOpen != 0 && clip_nsel() != 0 { on_click(ID_CLIP_DEL); return 0; }
            if (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0 {
                if vk == VK_TAB { set_tab(if (GetKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0 { prev_tab(gTab) } else { next_tab(gTab) }); return 0; }
                if vk >= '1' as u16 && vk <= '8' as u16 { set_tab(nth_tab(vk as i32 - '1' as i32)); return 0; }
                if vk == 'A' as u16 && gTab == T_CLIP && gOpen != 0 && gNClip != 0 { clip_sel_all(); redraw(); return 0; }
            }
            0
        }
        WM_CHAR => { on_char(wp as u16); 0 }
        WM_TRAY => {
            let e = (lp & 0xFFFF) as u32;
            if e == WM_RBUTTONUP || e == WM_CONTEXTMENU { tray_menu(); }
            else if e == WM_LBUTTONUP { if gOpen != 0 { set_open(0); } else { set_open(1); force_fg(); } }
            0
        }
        WM_TOGGLE => { if gOpen != 0 { set_open(0); } else { set_open(1); force_fg(); } 0 }
        WM_TRDONE => { let j = Box::from_raw(lp as *mut TrJob);
            if j.id == gTrId { gTrLoading = 0; if let Some(o) = j.out { gTrOut = Some(o); gTrLang = j.lang; } else { gTrOut = Some(w(if j.nf == 429 { WL("Google Translate is refusing requests from your network right now (error 429, “unusual traffic”). It usually helps to wait or switch VPN off/on.", "Google Переводчик сейчас отклоняет запросы с вашей сети (ошибка 429, «необычный трафик»). Обычно помогает подождать или выключить/сменить VPN.", "Google 翻译暂时拒绝来自您网络的请求（429）。请稍后重试或切换 VPN。") } else { UI(161) })); gTrLang.clear(); } kick(); }
            0 }
        WM_SPDONE => { let j = Box::from_raw(lp as *mut TrJob);
            if j.id == gSpId.load(SeqCst) { gSpLoading = 0; if let Some(o) = j.out { gSpChecked = 1; if j.nf > 0 && o != edTr.b { gSpFix = Some(o); gSpN = j.nf; } } kick(); }
            0 }
        WM_MEDIASESSION => { let j = Box::from_raw(lp as *mut MediaMsg); media_session_msg(*j); 0 }
        WM_ARTDONE => { let mut j = Box::from_raw(lp as *mut ArtJob);
            if j.id == gArtId { if !j.bmp.is_null() { if !gArt.is_null() { dispose_img(gArt as *mut GpImage); } gArt = j.bmp; j.bmp = null_mut(); gArtTries = 0; wall_history_cover(); }
                else { gArtTries += 1; if gArtTries < 4 { SetTimer(gW, 13, 1200 * gArtTries as u32, None); } else { gArtRetryAt = now().wrapping_add(30000); if !gArt.is_null() { dispose_img(gArt as *mut GpImage); gArt = null_mut(); } } } }
            if !j.bmp.is_null() { dispose_img(j.bmp as *mut GpImage); } kick(); 0 }
        WM_SUGDONE => { let j = Box::from_raw(lp as *mut SrchJob); if j.id == gSugId && gNRes == 0 && gSearchMusic == 0 && gSrchLoading == 0 { srch_clear_sug(); gNSug = j.sug.len() as i32; gSug = j.sug; } redraw(); 0 }
        WM_SRCHDONE => { let j = Box::from_raw(lp as *mut SrchJob); if j.id == gResId { gSrchLoading = 0; if j.kind != 0 { gMusicState = if j.error != 0 { 2 } else { 1 }; } srch_clear_res(); gScrollRes = 0; gNRes = j.res.len() as i32; gRes = j.res;
                if gNRes == 0 && j.kind == 0 { toast(&w(UI(162)), 3); } }
            kick(); 0 }
        WM_GLASSDONE => { glass_done(Box::from_raw(lp as *mut GlassJob)); 0 }
        WM_GLASSCAP => { if wp as i32 == gGlassCapId && optHideCap == 0 { SetWindowDisplayAffinity(gW, 0); } 0 }
        WM_RECDONE => { rec_done(lp); 0 }
        0x02B1 => { if (wp == 8 || wp == 5) && optFaceId != 0 { face_anim(); } 0 }
        WM_TOASTM => { let s = Box::from_raw(lp as *mut WS); toast(&s, wp as i32); 0 }
        WM_NOTIF => { let it = Box::from_raw(lp as *mut NfItem); nf_push(it); 0 }
        WM_NFSENT => { nf_sent(wp != 0); 0 }
        WM_AGENT => { let e = Box::from_raw(lp as *mut AgentEv); agent_msg(e); 0 }
        WM_SHOWTR => { let s = Box::from_raw(lp as *mut WS); ed_set(&mut edTr, Some(&s)); set_tab(T_TR); set_open(1); force_fg(); start_translate(); 0 }
        WM_DISPLAYCHANGE => { let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; let c = POINT { x: (spWX.x + PW as f32 / 2.0) as i32, y: (spWY.x + PH as f32 / 2.0) as i32 }; GetMonitorInfoW(MonitorFromPoint(c, MONITOR_DEFAULTTOPRIMARY), &mut mi); gMon = mi.rcMonitor; frame_hz_update(); upd_win_target(); kick(); if gWall.enabled != 0 && gSt.preview == 0 { wall_disable(); SetTimer(gW, 22, 1500, None); } 0 }
        WM_QUERYENDSESSION => { notes_save(); save_settings(); if gRecOn.load(SeqCst) != 0 || gRecBusy != 0 { rec_stop(); rec_wait_saved(20000); } 1 }
        WM_ENDSESSION => { if wp != 0 { nf_dnd_sync(true); notes_save(); save_settings(); if gRecOn.load(SeqCst) != 0 || gRecBusy != 0 { rec_stop(); rec_wait_saved(20000); } } 0 }
        WM_WALLDATA => { wall_data(lp); 0 }
        WM_WSIN => { let k = (wp & 0xFF) as i32; let d = ((wp >> 8) & 0xFFFF) as u16 as i16 as i32; ws_in(if k == 1 { "down" } else if k == 2 { "up" } else { "wheel" }, (lp & 0xFFFF) as u16 as i16 as i32, ((lp >> 16) & 0xFFFF) as u16 as i16 as i32, d); 0 }
        WM_UPDATE => { let u = zs("https://github.com/capyriver/CapyOS/releases/latest"); ShellExecuteW(0, null(), u.as_ptr(), null(), null(), SW_SHOWNORMAL as i32); 0 }
        WM_WSFAIL => {
            /* the browser scene is the only scene: after a crash it is started again (spaced out if it keeps failing);
               the built-in scene is used only when this PC has no WebView2 at all */
            static mut CR: [u32; 4] = [0; 4];
            if wp == 1 || webview2_loader_ok() { let t = now(); CR.rotate_left(1); CR[3] = t; let burst = CR[0] != 0 && t.wrapping_sub(CR[0]) < 60000;
                st_log(&format!("web scene stopped, starting it again{}", if burst { " in 5 s" } else { "" }));
                if gWall.enabled != 0 { wall_disable(); if burst { SetTimer(gW, 24, 5000, None); } else { wall_enable(); kick(); } } return 0; }
            st_log("no WebView2 on this PC, using the built-in scene"); gWs.failed = 1; if gWall.enabled != 0 { wall_disable(); wall_enable(); } 0 }
        WM_WALLCLICK => { wall_click(wp, lp); kick(); 0 }
        WM_MEASUREITEM => { platform_menu_measure(lp as *mut MEASUREITEMSTRUCT, h); 1 }
        WM_DRAWITEM => { platform_menu_draw(lp as *mut DRAWITEMSTRUCT, h); 1 }
        WM_WALLERROR => { if gWall.mode == 2 { gAutoState = 3; gAutoWhy = 3; } else { gWall.mode = 0; wall_save(); } toast(&w(WL("Video could not be played; using album art", "Не удалось воспроизвести видео; показана обложка", "无法播放视频，已切换为专辑封面")), 3); kick(); 0 }
        WM_DESTROY => { nf_dnd_sync(true); ai_destroy(); wall_cleanup(); notes_save(); save_settings(); while gNClip != 0 { clip_hist_del(0); } if !gNoTray { Shell_NotifyIconW(NIM_DELETE, &gNid); } RemoveClipboardFormatListener(h); PostQuitMessage(0); 0 }
        _ => DefWindowProcW(h, m, wp, lp),
    }
}
unsafe fn media_session_msg(mut j: MediaMsg) {
    if gTourT0 != 0 { return; }
    st_log(&format!("media valid={} title='{}' playing={} sess={} art={}", j.valid, rs(&j.title), j.playing, j.nsess, j.art.as_ref().map(|a| a.len()).unwrap_or(0)));
    if j.valid == 3 { gSessN = j.nsess; gSessId = j.sessId.clone(); gSessName = j.sessName.clone(); gSessCur = j.cur.clone();
        for i in 0..gSessN as usize { if gSessId[i] == gSessCur { let (a, b) = (gSessCur.clone(), gSessName[i].clone()); platform_auto(&a, &b); } }
        kick(); return; }
    if j.valid == 1 { gShuffle = j.shuffle; gRepeat = j.repeat; }
    gMediaAvailable = 1; gSpot = 0;
    let changed = if j.valid == 2 { !gTrack.is_empty() } else { gTrack != j.title || gArtist != j.artist || lastSource != j.source };
    if j.valid == 1 { lastSource = wcap(&j.source, 256); } else { lastSource.clear(); }
    let play = (j.valid == 1 && j.playing != 0) as i32;
    let mut update = changed || gPlaying != play;
    if changed { gArtId += 1; KillTimer(gW, 13); gArtKey.clear(); gArtTries = 0; gArtRetryAt = 0; if !gArt.is_null() { dispose_img(gArt as *mut GpImage); gArt = null_mut(); }
        if j.valid == 1 { gTrack = wcap(&j.title, 256); gArtist = wcap(&j.artist, 256); } else { gTrack.clear(); gArtist.clear(); } }
    if changed && wall_current_history() && !gWallHistory[0].art.is_null() { dispose_img(gWallHistory[0].art as *mut GpImage); gWallHistory[0].art = null_mut(); gWallHistoryRev += 1; }
    if j.valid == 1 { gAlbum = wcap(&j.album, 256); if j.dur > 0 && j.pos >= 0 { let cur = gMediaPosMs + if gPlaying != 0 { now().wrapping_sub(gMediaPosTick) as f64 } else { 0.0 }; if changed || gMediaDurMs != j.dur || gPlaying != play || (cur - j.pos as f64).abs() > 900.0 { gMediaPosMs = j.pos as f64; gMediaPosTick = now(); } gMediaDurMs = j.dur; } else { gMediaDurMs = 0; gMediaPosMs = -1.0; } }
    else { gAlbum.clear(); gMediaDurMs = 0; gMediaPosMs = -1.0; }
    gPlaying = play; let mut art_updated = false;
    if let Some(art) = j.art.take() { if !art.is_empty() && (!nb_media_is_browser(&j.source) || nb_contains_ci(&j.source, "cinhimbnkk")) { let b = media_art(&art); if !b.is_null() { if !gArt.is_null() { dispose_img(gArt as *mut GpImage); } gArt = b; gWallResolvedArtId = gArtId; update = true; art_updated = true; } } }
    if changed { wall_history_tick(); } if art_updated && !changed { wall_history_cover(); } else if changed && gArt.is_null() && !gTrack.is_empty() { request_art(); }
    if update { kick(); }
}

pub static mut gNoTray: bool = false;
pub unsafe fn cmd_has(s: &str) -> bool { wcontains(&from_pw(GetCommandLineW()), s) }
pub unsafe fn cmd_after(s: &str) -> Option<WS> { let cl = from_pw(GetCommandLineW()); wfinds(&cl, s).map(|i| cl[i + s.encode_utf16().count()..].to_vec()) }
pub unsafe fn win_main() -> i32 {
    use windows_sys::Win32::Storage::FileSystem::*;
    gInst = GetModuleHandleW(null());
    OleInitialize(null_mut());
    gDev = cmd_has("--dev") as i32;
    let mxn = zs(if gDev != 0 && cmd_has("--tour") { "CapyOS_Tour_Mutex" } else if gDev != 0 { "CapyOS_Dev_Mutex" } else { "CapyOS_SingleInstance_Mutex" });
    let mx = CreateMutexW(null(), 1, mxn.as_ptr());
    if GetLastError() == ERROR_ALREADY_EXISTS { let cn = zs(if gDev != 0 { "CapyOSDevWnd" } else { "CapyOSWnd" }); let o = FindWindowW(cn.as_ptr(), null()); if o != 0 { PostMessageW(o, WM_TOGGLE, 0, 0); } return 0; }
    if windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(-4isize as _) == 0 { SetProcessDPIAware(); }
    let sdc = GetDC(0); S = GetDeviceCaps(sdc, LOGPIXELSX as i32) as f32 / 96.0; ReleaseDC(0, sdc); if S < 1.0 { S = 1.0; }
    if gDev != 0 { if let Some(v) = cmd_after("--scale ") { let k = wtoi(&v); if (1..=4).contains(&k) { S = k as f32; } } }
    PW = (WW as f32 * S).ceil() as i32; PH = (WH as f32 * S).ceil() as i32;
    windows_sys::Win32::System::Performance::QueryPerformanceFrequency(&mut gQpf); gFramePer = gQpf / 144;
    let si = GdiplusStartupInput { GdiplusVersion: 1, DebugEventCallback: 0, SuppressBackgroundThread: 0, SuppressExternalCodecs: 0 }; let mut tok: usize = 0; GdiplusStartup(&mut tok, &si, null_mut());
    let mut bi: BITMAPINFO = zeroed(); bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32; bi.bmiHeader.biWidth = PW; bi.bmiHeader.biHeight = -PH; bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32; bi.bmiHeader.biCompression = BI_RGB as u32;
    gMemDC = CreateCompatibleDC(0); gDib = CreateDIBSection(gMemDC, &bi, DIB_RGB_COLORS, &mut gBits, 0, 0); SelectObject(gMemDC, gDib);
    GdipCreateBitmapFromScan0(PW, PH, PW * 4, PixelFormat32bppPARGB, gBits as *mut u8, &mut gBmp);
    GdipGetImageGraphicsContext(gBmp as *mut GpImage, &mut G);
    GdipSetSmoothingMode(G, SmoothingModeAntiAlias); GdipSetTextRenderingHint(G, TextRenderingHintAntiAliasGridFit); GdipSetPixelOffsetMode(G, PixelOffsetModeHalf);
    GdipSetCompositingQuality(G, CompositingQualityHighSpeed);
    let fam = |n: &str, out: &mut *mut GpFontFamily| -> bool { let z0 = zs(n); GdipCreateFontFamilyFromName(z0.as_ptr(), null_mut(), out) == 0 };
    if !fam("Segoe UI", &mut famUI) { GdipGetGenericFontFamilySansSerif(&mut famUI); }
    if !fam("Segoe UI Semibold", &mut famSemi) { famSemi = famUI; }
    if !fam("Segoe UI Light", &mut famLight) { famLight = famUI; }
    if !fam("Segoe UI Symbol", &mut famSym) { famSym = famUI; }
    if !fam("Microsoft YaHei UI", &mut famCn) { famCn = famUI; }
    if !fam("Yu Gothic UI", &mut famJa) && !fam("Meiryo UI", &mut famJa) { famJa = famCn; }
    if !fam("Malgun Gothic", &mut famKo) { famKo = famUI; }
    { let mut gt = null_mut(); GdipStringFormatGetGenericTypographic(&mut gt); GdipCloneStringFormat(gt, &mut gFmt); GdipSetStringFormatTrimming(gFmt, StringTrimmingEllipsisCharacter); }

    load_settings(); optAuto = autostart_get(); wall_load();
    if let Some(v) = cmd_after("--lang ") { gUiLang = wtoi(&v).clamp(0, NUI - 1); }
    ed_set(&mut edTr, Some(&[])); ed_set(&mut edSrch, Some(&[])); notes_load();
    { let cd = clip_dir(); let pat = z(&cf!("%ls\\*.png", &cd)); let mut fd: WIN32_FIND_DATAW = zeroed(); let fh = FindFirstFileW(pat.as_ptr(), &mut fd);
      if fh != INVALID_HANDLE_VALUE { loop { let f = z(&cf!("%ls\\%ls", &cd, &fd.cFileName[..])); DeleteFileW(f.as_ptr()); if FindNextFileW(fh, &mut fd) == 0 { break; } } FindClose(fh); } }
    let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; let mut ap = POINT { x: gAlong as i32, y: 0 };
    if gAlong < -90000.0 { GetMonitorInfoW(MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY), &mut mi); gMon = mi.rcMonitor; gAlong = (gMon.left + gMon.right) as f32 / 2.0; gDock = 0; }
    else { if gDock != 0 { ap.x = if gDock == 2 { 0x7FFF } else { 0 }; ap.y = gAlong as i32; } GetMonitorInfoW(MonitorFromPoint(ap, MONITOR_DEFAULTTOPRIMARY), &mut mi); gMon = mi.rcMonitor; }
    let mut demo_tab = -1; let demo = cmd_has("--demo");
    if let Some(t) = cmd_after("--tab ") { demo_tab = wtoi(&t); }
    if cmd_has("--hover") { gInside = 1; } if cmd_has("--rgb") { rgb_open(); } if cmd_has("--langs") { gLangGrid = 1; } if cmd_has("--spa-cid ") { spa_connect(); }
    if let Some(dk) = cmd_after("--dock ") { gDock = wtoi(&dk) % 3; gAlong = if gDock != 0 { 500.0 } else { 800.0 }; }
    gDemo = demo as i32; if demo { gTrack = w("Blinding Lights"); gArtist = w("The Weeknd"); gPlaying = 1; gSpot = 0; }
    if cmd_has("--fps") { gShowFps = 1; }
    if gDev != 0 && cmd_has("--menu-dump") { SetTimer(0, 0, 1500, Some(menu_dump_tick)); } if demo && cmd_has("--paused") { gPlaying = 0; }
    let offscreen = cmd_has("--offscreen"); gNoTray = offscreen;
    frame_hz_update();
    let (mut cw, mut ch) = (0.0, 0.0); collapsed_dims(gDock, &mut cw, &mut ch); sp_set(&mut spW, cw); sp_set(&mut spH, ch);
    if !tab_on(gTab) { gTab = first_tab(); } sp_set(&mut spTabX, tab_vis(gTab)); sp_set(&mut spTabP, 1.0); sp_set(&mut spFade, 1.0); sp_set(&mut spTog[0], optAuto as f32); sp_set(&mut spTog[1], optHideFS as f32); sp_set(&mut spTog[2], optClipToast as f32); sp_set(&mut spTog[3], optRecAudio as f32); sp_set(&mut spTog[7], optNf as f32); sp_set(&mut spTog[8], (optNf != 0 && optNfHide != 0) as i32 as f32); sp_set(&mut spTog[4], optRecCursor as f32); sp_set(&mut spTog[5], optHideCap as f32); sp_set(&mut spTog[6], optFaceId as f32);
    let (mut wx, mut wy) = (0.0, 0.0); dock_pos(gDock, gAlong, 0, &mut wx, &mut wy); sp_set(&mut spWX, wx); sp_set(&mut spWY, wy - 60.0 * S); spWY.t = wy;
    gBXp = 0; gBYp = 0; gBWp = PW; gBHp = PH;
    if gGlass != 0 { glass_mask(gDock); }

    let cls = zs(if gDev != 0 && cmd_has("--tour") { "CapyOSTourWnd" } else if gDev != 0 { "CapyOSDevWnd" } else { "CapyOSWnd" }); let title = zs("CapyOS");
    let mut wc: WNDCLASSEXW = zeroed(); wc.cbSize = size_of::<WNDCLASSEXW>() as u32; wc.style = CS_DBLCLKS; wc.lpfnWndProc = Some(wndproc); wc.hInstance = gInst; wc.lpszClassName = cls.as_ptr();
    wc.hIcon = LoadIconW(gInst, 1 as *const u16); wc.hCursor = LoadCursorW(0, IDC_ARROW); RegisterClassExW(&wc);
    gW = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW, cls.as_ptr(), title.as_ptr(), WS_POPUP, wx as i32, wy as i32, PW, PH, 0, 0, gInst, null());
    let tm = zs("TaskbarCreated"); gTaskbarMsg = RegisterWindowMessageW(tm.as_ptr());
    apply_capture_hide(); vol_sync();
    render(); if !offscreen { ShowWindow(gW, SW_SHOWNOACTIVATE); add_tray(); AddClipboardFormatListener(gW); }
    nf_start(); agents_start(); nf_dnd_apply(); if gDev != 0 { if let Some(m) = cmd_after("--dump-ms ") { DUMP_MS = wtoi(&m).max(10) as u32; } if let Some(k) = cmd_after("--nf-test ") { nf_test(wtoi(&k)); } if let Some(k) = cmd_after("--ai-test ") { ai_test_task(wtoi(&k)); } if cmd_has("--nf-reply") { NF_DEV_REPLY = 1; } if let Some(k) = cmd_after("--ai-tab ") { AI_TAB_DEV = 10 + wtoi(&k).clamp(0, 1); } }
    SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, 0, Some(fg_hook), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
    if !offscreen { let md = MOD_CONTROL | MOD_ALT | 0x4000;
        for (id, k) in [(1, 'N'), (2, 'T'), (4, 'S'), (5, 'V'), (6, 'W'), (7, 'R'), (8, 'P'), (9, 'F')] { RegisterHotKey(gW, id, md, k as u32); } }
    if !demo { upd_spotify(); media_start(); } else { request_art(); }
    rec_dir();
    SetTimer(gW, 2, 1000, None); SetTimer(gW, 23, 33, None); if gWall.restore != 0 && !demo && !offscreen { SetTimer(gW, 22, 3000, None); }
    if cmd_has("--stage-window") {
        if let Some(v) = cmd_after("--stage-video \"") { if let Some(e) = v.iter().position(|&c| c == '"' as u16) { gWall.path = v[..e].to_vec(); gWall.mode = 1; } } else { gWall.mode = if cmd_has("--stage-clip") { 2 } else { 0 }; }
        gSt.carousel = cmd_has("--stage-carousel") as i32; gEdgeMode = 3; if !wall_enable() { wall_report_error(); } }
    if demo && cmd_has("--stress") { SetTimer(gW, 16, 350, None); }
    if EDITION >= 2 { SetTimer(gW, 25, 2000, None); }   // wallpaper watchdog (its own timer: 23 is the panel edge glow)
    if gDev == 0 { gpu_prefer_fast(); }
    tour_start();
    if demo && cmd_has("--rectest") { let t2 = cmd_has("--rectest2"); SetTimer(gW, 10, 1000, None); SetTimer(gW, if t2 { 15 } else { 14 }, if t2 { 4000 } else { 5000 }, None); }
    if demo_tab >= 0 && tab_on(demo_tab) { gTab = demo_tab; sp_set(&mut spTabX, tab_vis(demo_tab)); set_open(1);
        if demo_tab == T_TR { ed_set(&mut edTr, Some(&w("Превет, как дила? Я хочу перевести этот текст."))); start_translate(); }
        if demo_tab == T_CALC { for c in "128*4=".encode_utf16() { calc_press(c); } for c in "1250+15%".encode_utf16() { calc_press(c); } }
        if demo_tab == T_CLIP { clip_hist_add(&w("https://example.com/notchbar")); clip_hist_add(&w("Привет! Это пример текста в буфере обмена."));
            let mut b: *mut GpBitmap = null_mut(); GdipCreateBitmapFromScan0(320, 200, 0, PixelFormat32bppARGB, null_mut(), &mut b);
            if !b.is_null() { let mut g = null_mut(); GdipGetImageGraphicsContext(b as *mut GpImage, &mut g); let a = pf(0.0, 0.0); let c = pf(320.0, 200.0); let mut lg = null_mut(); GdipCreateLineBrush(&a, &c, 0xFFFF375F, 0xFF5E5CE6, WrapModeTile, &mut lg); GdipFillRectangleI(g, lg as *mut GpBrush, 0, 0, 320, 200); GdipDeleteBrush(lg as *mut GpBrush); GdipDeleteGraphics(g); clip_hist_add_img(b); dispose_img(b as *mut GpImage); } }
        if demo_tab == T_NOTE { ed_set(&mut edNote, Some(&w("Список дел на завтра:\n— купить молоко\n— позвонить Ване насчёт поездки в субботу, уточнить время и место встречи\n— доделать отчёт"))); edNote.anc = 24; edNote.cur = 58; }
        if demo_tab == T_SRCH { ed_set(&mut edSrch, Some(&w("погода в москве"))); srch_submit(); } }
    else if optFaceId != 0 && cmd_has("--autostart") { face_anim(); }
    else { toast(&w(UI(165)), 0); }
    windows_sys::Win32::System::RemoteDesktop::WTSRegisterSessionNotification(gW, 0); gHasCam = detect_cam(); if demo { gHasCam = 1; }
    if gDev != 0 { if let Some(v) = cmd_after("--rec-test ") { let n = wtoi(&v).max(1) as u64; rec_start(); std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_secs(n)); gRecOn.store(0, SeqCst); }); } }
    if let Some(v) = cmd_after("--quit-after ") { SetTimer(gW, 15, (wtoi(&v).max(1) * 1000) as u32, None); }
    gFrameTmr = CreateWaitableTimerExW(null(), null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
    if gFrameTmr == 0 { gFrameTmr = CreateWaitableTimerW(null(), 0, null()); }
    let mut msg: MSG = zeroed();
    loop {
        let mut quit = false;
        while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) != 0 { if msg.message == WM_QUIT { quit = true; break; } TranslateMessage(&msg); DispatchMessageW(&msg); }
        if quit { break; }
        if gFast != 0 && gAnimOn != 0 {
            let q = qpc();
            if q >= gFrameNext { tick(); gFrameNext = frame_next(q); continue; }
            let rem = gFrameNext - q; let mut due: i64 = -((rem as f64 * 10000000.0 / gQpf as f64) as i64); if due > -1 { due = -1; }
            if gFrameTmr != 0 && SetWaitableTimer(gFrameTmr, &due, 0, None, null(), 0) != 0 { MsgWaitForMultipleObjectsEx(1, &gFrameTmr, INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE); }
            else { MsgWaitForMultipleObjectsEx(0, null(), (rem * 1000 / gQpf) as u32, QS_ALLINPUT, MWMO_INPUTAVAILABLE); }
        } else { MsgWaitForMultipleObjectsEx(0, null(), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE); }
    }
    rec_shutdown();
    gEpv = None;
    GdiplusShutdown(tok); OleUninitialize(); if mx != 0 { CloseHandle(mx); }
    0
}

unsafe extern "system" fn menu_dump_tick(_h: HWND, _m: u32, id: usize, _t: u32) { KillTimer(0, id); app_log("menu: tick"); tray_menu(); }

/// Windows "Graphics settings" for this exe: the most powerful video card (on laptops the discrete one); harmless on one-GPU PCs
pub unsafe fn gpu_prefer_fast() {
    let mut p = [0u16; 260]; GetModuleFileNameW(0, p.as_mut_ptr(), 260); let name = z(cut0(&p));
    let key = zs(r"Software\Microsoft\DirectX\UserGpuPreferences"); let mut k: HKEY = 0;
    if RegCreateKeyExW(HKEY_CURRENT_USER, key.as_ptr(), 0, null(), 0, KEY_SET_VALUE, null(), &mut k, null_mut()) == ERROR_SUCCESS {
        let v = zs("GpuPreference=2;"); RegSetValueExW(k, name.as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, (v.len() * 2) as u32); RegCloseKey(k); }
}
