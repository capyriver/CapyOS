// ---- q7.c (2/2): clicks, editor keys, typed characters, fullscreen check ----

pub unsafe fn on_click(id: i32) {
    if id == ID_PILL { set_open(1); return; }
    if nf_click(id) || nf_toggle(id) || nf_sound_click(id) || agent_click(id) { return; }
    if id == ID_AI_LIVE { let i = ai_task_live(); if i >= 0 { ai_open_task(i); } return; }
    if id == ID_WALL_ON {
        if gWall.enabled != 0 { gWall.restore = 0; wall_save(); wall_disable(); }
        else if !wall_enable() { wall_report_error(); }
        else { gWall.restore = 1; wall_save(); if optAuto == 0 { autostart_set(1); optAuto = autostart_get(); if optAuto == 0 { toast(&w(WL("Could not enable Windows startup", "Не удалось включить автозапуск", "无法启用开机启动")), 3); } } }
        kick(); return;
    }
    if id == ID_WALL_ALBUM { wall_cancel_search(); wall_stop_decoder(); if !gAutoPath.is_empty() { let zp = z(&gAutoPath); windows_sys::Win32::Storage::FileSystem::DeleteFileW(zp.as_ptr()); gAutoPath.clear(); } gWall.mode = 0; wall_save(); kick(); return; }
    if id == ID_WALL_VIDEO { wall_cancel_search(); if gWall.path.is_empty() { wall_choose(); } else { gWall.mode = 1; wall_save(); if gWall.enabled != 0 { wall_start_decoder(); } } kick(); return; }
    if id == ID_WALL_FILE { wall_choose(); kick(); return; }
    if id == ID_WALL_AUTO { wall_cancel_search(); wall_stop_decoder(); gWall.mode = 2; wall_save(); ws_state(true); kick(); return; }   // album cover
    if id == ID_RGB_AUTO || id == ID_RGB_FIXED || id == ID_RGB_OFF || id == ID_RGB_MUSIC { gEdgeMode = if id == ID_RGB_AUTO { 1 } else if id == ID_RGB_FIXED { 2 } else if id == ID_RGB_MUSIC { 3 } else { 0 }; wall_save(); kick(); return; }
    if id == ID_RGB_PICK { rgb_open(); return; }
    if id == ID_RGB_DONE { gRgbOpen = 0; wall_save(); kick(); return; }
    if id >= ID_RGB_PRE0 && id < ID_RGB_PRE0 + 16 { let c = RGB_PRESETS[(id - ID_RGB_PRE0) as usize]; rgb_hsv(c); rgb_apply(c); wall_save(); return; }
    if id == ID_RGB_WIDTH { gEdgeWidth = (gEdgeWidth + 1) % 3; wall_save(); kick(); return; }
    if id == ID_RGB_POWER { gEdgePower = (gEdgePower + 1) % 3; wall_save(); kick(); return; }
    if id == ID_ST_CAR { gSt.carousel = (gSt.carousel == 0) as i32; wall_save(); kick(); return; }
    if id == ID_ST_LYR { gLyrStyle = (gLyrStyle + 1) % LYR_STYLES; wall_save(); ws_state(true); kick(); return; }
    if id == ID_ST_AUTO { optAuto = (optAuto == 0) as i32; autostart_set(optAuto); save_settings(); kick(); return; }
    if id == ID_ST_BLUR { gStBlur = (gStBlur == 0) as i32; wall_save(); gSt.stillValid = 0; ws_state(true); kick(); return; }
    if id == ID_ST_LIST { gSt.hideList = (gSt.hideList == 0) as i32; wall_save(); kick(); return; }
    if id >= ID_SET_LANG0 && id < ID_SET_LANG0 + NUI { gUiLang = id - ID_SET_LANG0; save_settings(); kick(); return; }
    if id >= ID_SET_ISL0 && id < ID_SET_ISL0 + 2 { island_set(id - ID_SET_ISL0); return; }
    if id == ID_AI_IC0 || id == ID_AI_IC0 + 1 { ai_toggle(id - ID_AI_IC0); return; }
    if id == ID_AI_CLOSE { gAiOpen = 0; kick(); return; }
    if id == ID_AI_NEW { ai_new_chat(); return; } if id == ID_AI_RELOAD { ai_reload(); return; } if id == ID_AI_EXT { ai_external(); return; }
    if id >= ID_UILANG0 && id < ID_UILANG0 + 3 { gUiLang = id - ID_UILANG0; save_settings(); kick(); return; }
    if id >= ID_TAB0 && id < ID_TAB0 + NT { set_tab(id - ID_TAB0); return; }
    if id >= ID_M_PREV && id <= ID_M_NEXT { music_cmd(id - ID_M_PREV); return; }
    let shift = (GetKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0; let ctrl = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
    if id == ID_TR_IN { gFocus = addr_of_mut!(edTr); }
    else if id == ID_NOTE { gFocus = addr_of_mut!(edNote); }
    else if id == ID_SRCH_MODE_WEB || id == ID_SRCH_MODE_MUSIC {
        let mode = (id == ID_SRCH_MODE_MUSIC) as i32; if mode != gSearchMusic { gSearchMusic = mode; gResId += 1; gSugId += 1; KillTimer(gW, 12); gSrchLoading = 0; gMusicState = 0; srch_clear_res(); srch_clear_sug(); gResQuery.clear(); gScrollRes = 0; gFocus = addr_of_mut!(edSrch); } }
    else if id == ID_SRCH_IN { gFocus = addr_of_mut!(edSrch); }
    else if id == ID_SRCH_GO { srch_submit(); }
    else if id == ID_SRCH_WEB { if !gResQuery.is_empty() { srch_open_browser(&gResQuery.clone()); } else if edSrch.n() != 0 { srch_open_browser(&edSrch.b.clone()); } }
    else if id == ID_SRCH_BACK { gResId += 1; gSrchLoading = 0; gMusicState = 0; srch_clear_res(); gResQuery.clear(); gFocus = addr_of_mut!(edSrch); }
    else if id >= ID_MUSIC_YT0 && id < ID_MUSIC_YT0 + 8 { let i = id - ID_MUSIC_YT0; if gSearchMusic != 0 && i < gNRes { let r = gRes[i as usize].clone(); music_open_youtube(&r.title, &r.snip); } }
    else if id >= ID_SSUG0 && id < ID_SSUG0 + 8 { let i = id - ID_SSUG0; if i < gNSug { let s = gSug[i as usize].clone(); ed_set(&mut edSrch, Some(&s)); srch_submit(); } }
    else if id >= ID_SRES0 && id < ID_SRES0 + 8 && gSearchMusic != 0 { let i = id - ID_SRES0; if i < gNRes { let r = gRes[i as usize].clone(); st_open_search(&r.title, &r.snip); } }
    else if id >= ID_SRES0 && id < ID_SRES0 + 8 { let i = id - ID_SRES0; if i < gNRes && !gRes[i as usize].url.is_empty() { let u = gRes[i as usize].url.clone();
        let ok = if gSearchMusic != 0 { music_safe_url_pub(&u) } else { u.starts_with(&w("https://")) || u.starts_with(&w("http://")) };
        if ok { let o = zs("open"); let zu = z(&u); if ShellExecuteW(0, o.as_ptr(), zu.as_ptr(), null(), null(), SW_SHOW as i32) as isize <= 32 { toast(&w(WL("Could not open browser", "Не удалось открыть браузер", "无法打开浏览器")), 3); } } } }
    else if id == ID_REC_HIDE { optHideCap = (optHideCap == 0) as i32; save_settings(); apply_capture_hide(); toast(&w(if optHideCap != 0 { UI(131) } else { UI(132) }), 0); }
    else if id >= ID_GLASS0 && id < ID_GLASS0 + 4 { let was = gGlass; gGlass = id - ID_GLASS0; save_settings(); if gGlass == was {} else if gGlass == 0 { glass_free_all(); } else if was != 0 && gGlassSmall.is_some() { glass_capture_x(2); } else { glass_capture(); } }
    else if id == ID_GLASST { gGlassTint = (gGlassTint + 1) % 4; save_settings(); glass_rebake(); }
    else if id == ID_VOL_MUTE { vol_mute_toggle(); }
    else if id == ID_TR_PASTE { if let Some(c) = clip_get() { ed_set(&mut edTr, Some(&c)); start_translate(); } gFocus = addr_of_mut!(edTr); }
    else if id == ID_TR_CLEAR { ed_set(&mut edTr, Some(&[])); gTrOut = None; gTrLang.clear(); gTrId += 1; gSpId.fetch_add(1, SeqCst); gTrLoading = 0; gSpLoading = 0; gSpFix = None; gSpChecked = 0; gFocus = addr_of_mut!(edTr); }
    else if id == ID_TR_SWAP { if let Some(o) = gTrOut.clone().filter(|o| !o.is_empty()) { let mut nl = 0; let lc: String = String::from_utf16_lossy(&gTrLang).chars().take(7).collect(); for i in 1..NLANG { if lc.eq_ignore_ascii_case(LANGC[i as usize]) { nl = i; } } ed_set(&mut edTr, Some(&o)); gLang = nl; start_translate(); } }
    else if id == ID_TR_COPY { if let Some(o) = gTrOut.clone().filter(|o| !o.is_empty()) { clip_set(&o); toast(&w(UI(133)), 0); } }
    else if id == ID_TR_FIX { if let Some(f) = gSpFix.clone() { ed_set(&mut edTr, Some(&f)); toast(&w(UI(134)), 0); start_translate(); gSpChecked = 1; } }
    else if id == ID_LANG_MORE { gLangGrid = (gLangGrid == 0) as i32; kick(); }
    else if id >= ID_LANG0 && id < ID_LANG0 + NLANG { gLang = id - ID_LANG0; gLangGrid = 0; save_settings(); start_translate(); }
    else if id >= ID_WIN0 && id < ID_WIN0 + 64 { let i = id - ID_WIN0; if i < gNWin { let h = gWins[i as usize].h; set_open(0); if IsIconic(h) != 0 { ShowWindow(h, SW_RESTORE); } SetForegroundWindow(h); } }
    else if id >= ID_WINX0 && id < ID_WINX0 + 64 { let i = id - ID_WINX0; if i < gNWin { PostMessageW(gWins[i as usize].h, WM_CLOSE, 0, 0); SetTimer(gW, 8, 400, None); } }
    else if id >= ID_CLIPS0 && id < ID_CLIPS0 + 30 { let i = id - ID_CLIPS0; if i < gNClip { if shift && gClip[i as usize].sel == 0 { clip_sel_range(i); } else { clip_sel_toggle(i); } } }
    else if id >= ID_CLIP0 && id < ID_CLIP0 + 30 { let i = id - ID_CLIP0; if i < gNClip {
            if shift && gClip[i as usize].sel == 0 { clip_sel_range(i); } else if shift || ctrl || clip_nsel() != 0 { clip_sel_toggle(i); }
            else { gIgnoreUntil.store(now().wrapping_add(700), SeqCst); let img = gClip[i as usize].img != 0; if img { set_clip_image(&gClip[i as usize]); } else { let t = gClip[i as usize].t.clone().unwrap_or_default(); clip_set(&t); } toast(&w(if img { UI(135) } else { UI(136) }), 0); } } }
    else if id == ID_CLIP_ALL { clip_sel_all(); }
    else if id == ID_CLIP_NONE { clip_sel_none(); }
    else if id == ID_CLIP_DEL { let n = clip_nsel(); clip_del_sel(); if n != 0 { toast(&wcap(&cf!(UI(137), n), 48), 0); } }
    else if id >= ID_CLIPX0 && id < ID_CLIPX0 + 30 { clip_hist_del(id - ID_CLIPX0); if gScrollClip > 0 && gScrollClip > gNClip - 6 { gScrollClip -= 1; } }
    else if id == ID_CLIP_CLEAR { while gNClip != 0 { clip_hist_del(0); } gScrollClip = 0; }
    else if id == ID_REC_MAIN { if gRecOn.load(SeqCst) != 0 { rec_stop(); } else if gRecBusy == 0 { set_open(0); SetTimer(gW, 10, 450, None); } }
    else if id == ID_REC_PAUSE { rec_pause(); }
    else if id == ID_REC_STOP { rec_stop(); }
    else if id == ID_REC_FOLDER { rec_dir(); let o = zs("open"); let d = z(&gRecDir); ShellExecuteW(0, o.as_ptr(), d.as_ptr(), null(), null(), SW_SHOW as i32); set_open(0); }
    else if id >= ID_REC_Q0 && id < ID_REC_Q0 + RQ.len() as i32 { if gRecOn.load(SeqCst) == 0 { gRecQ = id - ID_REC_Q0; save_settings(); } }
    else if id == ID_REC_AUD { if gRecOn.load(SeqCst) == 0 { optRecAudio = (optRecAudio == 0) as i32; save_settings(); } }
    else if id == ID_REC_CUR { optRecCursor = (optRecCursor == 0) as i32; save_settings(); }
    else if id >= ID_CALC0 && id < ID_CALC0 + 19 { calc_press(CKV[(id - ID_CALC0) as usize]); }
    else if id == ID_CALCH0 + 9 { calc_press(8); }
    else if id >= ID_CALCH0 && id < ID_CALCH0 + 6 { let hst = gCalcHist.get((id - ID_CALCH0) as usize).cloned().unwrap_or_default(); if let Some(e) = wfinds(&hst, " = ") { gCalc = hst[e + 3..].iter().copied().filter(|&c| c != 0xA0).take(120).collect(); gCalcN = gCalc.len() as i32; gCalcJust = 1; } }
    else if id >= ID_SYS0 && id < ID_SYS0 + 9 { let i = id - ID_SYS0; if i == 0 || i == 2 || i == 3 { gPendingSys = i; set_open(0); SetTimer(gW, 5, if i == 2 { 700 } else { 400 }, None); } else { if i != 8 { set_open(0); } sys_action(i); } }
    else if id == ID_VOLD { vol_nudge(-0.06); } else if id == ID_VOLM { vol_mute_toggle(); } else if id == ID_VOLU { vol_nudge(0.06); }
    else if id == ID_TOG0 { optAuto = (optAuto == 0) as i32; autostart_set(optAuto); }
    else if id == ID_TOG0 + 1 { optHideFS = (optHideFS == 0) as i32; save_settings(); }
    else if id == ID_TOG0 + 2 { optClipToast = (optClipToast == 0) as i32; save_settings(); }
    else if id == ID_FACE { optFaceId = (optFaceId == 0) as i32; save_settings(); if optFaceId != 0 { face_anim(); } }
    else if id == ID_HELLO { set_open(0); let o = zs("open"); let u = zs("ms-settings:signinoptions"); ShellExecuteW(0, o.as_ptr(), u.as_ptr(), null(), null(), SW_SHOWNORMAL as i32); }
    kick();
}
pub fn music_safe_url_pub(u: &[u16]) -> bool { u.starts_with(&w("https://music.apple.com/")) || u.starts_with(&w("https://itunes.apple.com/")) }
pub unsafe fn ed_changed() {
    if !gFocus.is_null() { (*gFocus).multi = 0; }
    if gFocus == addr_of_mut!(edSrch) { gResId += 1; gSugId += 1; gSrchLoading = 0; gMusicState = 0; srch_clear_res(); srch_clear_sug(); gResQuery.clear(); }
    if gFocus == addr_of_mut!(edTr) { SetTimer(gW, 4, 600, None); gSpFix = None; gSpChecked = 0; }
    if gFocus == addr_of_mut!(edNote) { gNotesDirty = 1; }
    if gFocus == addr_of_mut!(edSrch) && gSearchMusic == 0 { SetTimer(gW, 12, 220, None); }
    gBlink = 1;
}
/// caret navigation (arrows/home/end/delete)
pub unsafe fn ed_key(ep: *mut Ed, vk: u16) -> bool {
    if ep.is_null() { return false; } let e = &mut *ep;
    let sh = (GetKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0; let ct = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0; let (a, b) = ed_sel(e);
    if e.all != 0 { e.all = 0; e.anc = 0; e.cur = e.n(); }
    let mut c = e.cur; let n = e.n(); let ch = |e: &Ed, i: i32| e.b[i as usize];
    if vk == VK_LEFT { if !sh && b > a { c = a; } else if c > 0 { c -= 1; if ct { while c > 0 && ch(e, c - 1) == 32 { c -= 1; } while c > 0 && ch(e, c - 1) != 32 && ch(e, c - 1) != 10 { c -= 1; } } } }
    else if vk == VK_RIGHT { if !sh && b > a { c = b; } else if c < n { c += 1; if ct { while c < n && ch(e, c) != 32 && ch(e, c) != 10 { c += 1; } while c < n && ch(e, c) == 32 { c += 1; } } } }
    else if vk == VK_HOME { if ct { c = 0; } else { let l = ed_line_of(c); if gLayEd == ep { c = gLayStart[l as usize]; } else { while c > 0 && ch(e, c - 1) != 10 { c -= 1; } } } }
    else if vk == VK_END { if ct { c = n; } else { if gLayEd == ep { let l = ed_line_of(c); let mut le = if l + 1 < gLayNL { gLayStart[(l + 1) as usize] } else { n }; if le > gLayStart[l as usize] && le <= n && le > 0 && (ch(e, le - 1) == 10 || (l + 1 < gLayNL && ch(e, le - 1) == 32)) { le -= 1; } c = le; } else { while c < n && ch(e, c) != 10 { c += 1; } } } }
    else if vk == VK_UP || vk == VK_DOWN { if gLayEd == ep { let l = ed_line_of(c); let nl2 = l + if vk == VK_UP { -1 } else { 1 }; if nl2 < 0 { c = 0; } else if nl2 >= gLayNL { c = n; } else { let cx = gLayIx + ed_measure(e, gLayStart[l as usize], c, gLayFs); let cy = gLayIy - gLayScroll + nl2 as f32 * gLayLineH + gLayLineH / 2.0; c = ed_hit(cx, cy); } } }
    else if vk == VK_DELETE { if !ed_del_sel(e) { if c < e.n() { ed_del_range(e, c, c + 1); } } ed_changed(); redraw(); return true; }
    else { return false; }
    e.cur = c; if !sh { e.anc = c; } e.multi = 0; gBlink = 1; redraw(); true
}
pub unsafe fn on_char(c: u16) {
    if gFocus == addr_of_mut!(edNf) && c == 13 { nf_send(); redraw(); return; }
    if gFocus == addr_of_mut!(edNf) && c == 27 { return; }
    if gOpen != 0 && gTab == T_CALC && gFocus != addr_of_mut!(edNf) {
        if c == 3 { let mut v = 0.0; if gCalcN != 0 && calc_eval(&gCalc, &mut v) == 1 { let r = calc_fmt(v, 64); clip_set(&r); toast(&w(UI(138)), 0); } return; }
        if c == 0x16 { if let Some(s) = clip_get() { for &p in s.iter() { if (48..=57).contains(&p) || p == ',' as u16 || p == '.' as u16 || c_isop(p) || p == '(' as u16 || p == ')' as u16 || p == '%' as u16 { calc_press(p); } } } redraw(); return; }
        if c == 13 || c == '=' as u16 { calc_press('=' as u16); } else if c == 8 { calc_press(8); }
        else if (48..=57).contains(&c) || "+-*/.,%()".encode_utf16().any(|x| x == c) { calc_press(c); }
        else if c == 'c' as u16 || c == 'C' as u16 || c == 0x441 || c == 0x421 { calc_press('C' as u16); }
        redraw(); return;
    }
    let ep = gFocus; if ep.is_null() { return; } let e = &mut *ep;
    if c == 1 { e.all = 0; e.anc = 0; e.cur = e.n(); }
    else if c == 3 { let (a, b) = ed_sel(e); if e.n() != 0 { ed_copy_sel(e); toast(&w(if b > a { UI(139) } else { UI(140) }), 0); } }
    else if c == 0x18 { let (a, b) = ed_sel(e); if b > a { ed_copy_sel(e); ed_del_sel(e); ed_changed(); toast(&w(UI(141)), 0); } else if e.n() != 0 { clip_set(&e.b.clone()); ed_set(e, Some(&[])); ed_changed(); } }
    else if c == 0x16 { if let Some(s) = clip_get() { ed_ins(e, &s); ed_changed(); if ep == addr_of_mut!(edTr) { KillTimer(gW, 4); start_translate(); } } }
    else if c == 8 { if !ed_del_sel(e) { if e.cur > 0 { let k = e.cur; ed_del_range(e, k - 1, k); } } ed_changed(); }
    else if c == 0x7F { if !ed_del_sel(e) { let mut k = e.cur; while k > 0 && e.b[(k - 1) as usize] == 32 { k -= 1; } while k > 0 && e.b[(k - 1) as usize] != 32 && e.b[(k - 1) as usize] != 10 { k -= 1; } let cur = e.cur; ed_del_range(e, k, cur); } ed_changed(); }
    else if c == 13 { if ep == addr_of_mut!(edSrch) { srch_submit(); } else if ep == addr_of_mut!(edTr) && (GetKeyState(VK_SHIFT as i32) as u16 & 0x8000) == 0 { KillTimer(gW, 4); start_translate(); } else { ed_ins(e, &[10]); ed_changed(); } }
    else if c == 27 {}
    else if c >= 32 || c == 9 { if ep == addr_of_mut!(edSrch) && c == 9 { return; } ed_ins(e, &[c]); ed_changed(); }
    redraw();
}
pub unsafe fn is_fullscreen_fg() -> bool {
    let f = GetForegroundWindow(); if f == 0 || f == gW { return false; } let mut c = [0u16; 64]; GetClassNameW(f, c.as_mut_ptr(), 64); let cn = cut0(&c);
    if cn == w("Progman").as_slice() || cn == w("WorkerW").as_slice() || cn == w("Shell_TrayWnd").as_slice() { return false; }
    let mut r: RECT = zeroed(); GetWindowRect(f, &mut r); let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; GetMonitorInfoW(MonitorFromWindow(f, MONITOR_DEFAULTTONEAREST), &mut mi);
    r.left <= mi.rcMonitor.left && r.top <= mi.rcMonitor.top && r.right >= mi.rcMonitor.right && r.bottom >= mi.rcMonitor.bottom
}
