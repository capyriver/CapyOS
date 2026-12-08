// ---- q6.c (1/3): geometry, collapsed island, toast, header, tab bar ----

pub unsafe fn orient() -> i32 { if gDragging != 0 { gDockPrev } else { gDock } }
pub unsafe fn live_music() -> bool { gPlaying != 0 && !gTrack.is_empty() }
/// paused: player still open with a known track -> island stays compact, hover reveals controls
pub unsafe fn paused_music() -> bool { gPlaying == 0 && !gTrack.is_empty() && (gSpot != 0 || gDemo != 0 || gMediaAvailable != 0) && gRecOn.load(SeqCst) == 0 }
pub unsafe fn collapsed_dims(d: i32, w: &mut f32, h: &mut f32) {
    let hvx = spHover.x; let rec = gRecOn.load(SeqCst) != 0; let ai = false; let big = rec || live_music() || ai;
    let mus = live_music() && !rec && !ai; let pz = paused_music() && !ai; let ext = if mus || pz { spHover.x } else { 0.0 };
    if pz { if d == 0 { *w = 168.0 + 14.0 * hvx + 270.0 * ext; *h = 36.0 + 4.0 * hvx + 14.0 * ext; } else { *w = 38.0 + 4.0 * hvx + 8.0 * ext; *h = 150.0 + 14.0 * hvx + 210.0 * ext; } }
    else if d == 0 { *w = (if big { 318.0 } else { 168.0 }) + 14.0 * hvx + if mus { 120.0 * ext } else { 0.0 }; *h = 36.0 + 4.0 * hvx + if mus { 14.0 * ext } else { 0.0 }; }
    else { *w = 38.0 + 4.0 * hvx + if mus { 8.0 * ext } else { 0.0 }; *h = (if big { 210.0 } else { 150.0 }) + 14.0 * hvx + if mus { 150.0 * ext } else { 0.0 }; }
    if ai && d == 0 { *w = 336.0 + 14.0 * hvx; }
    if gToastOn != 0 && gOpen == 0 && gDragging == 0 { if d == 0 { if *w < 420.0 { *w = 420.0; } *h = 50.0; } else { *w = 330.0; *h = 60.0; } }
    nf_dims(d, w, h);
}
pub unsafe fn shape_rect(d: i32, w: f32, h: f32, x: &mut f32, y: &mut f32) {
    let off = if gIslandMode != 0 { 10.0 } else { 8.0 * spDrag.x };
    if d == 0 { *x = (WW as f32 - w) / 2.0; *y = off; } else if d == 1 { *x = off; *y = (WH as f32 - h) / 2.0; } else { *x = WW as f32 - w - off; *y = (WH as f32 - h) / 2.0; }
}
pub unsafe fn notch_path(d: i32, x: f32, y: f32, w: f32, h: f32, r: f32, e: f32) -> *mut GpPath {
    if gIslandMode != 0 { return rr_path(x, y, w, h, r); }
    let (l, dd, a0) = if d == 0 { (w, h, x) } else { (h, w, y) };
    let mut r = r; if r > dd / 2.0 { r = dd / 2.0; } if r > l / 2.0 { r = l / 2.0; } let a1 = a0 + l;
    let mut p = null_mut(); GdipCreatePath(FillModeAlternate, &mut p);
    GdipAddPathArc(p, a0 - 2.0 * e, 0.0, 2.0 * e, 2.0 * e, 270.0, 90.0);
    GdipAddPathLine(p, a0, e, a0, dd - r);
    GdipAddPathArc(p, a0, dd - 2.0 * r, 2.0 * r, 2.0 * r, 180.0, -90.0);
    GdipAddPathLine(p, a0 + r, dd, a1 - r, dd);
    GdipAddPathArc(p, a1 - 2.0 * r, dd - 2.0 * r, 2.0 * r, 2.0 * r, 90.0, -90.0);
    GdipAddPathLine(p, a1, dd - r, a1, e);
    GdipAddPathArc(p, a1, 0.0, 2.0 * e, 2.0 * e, 180.0, 90.0);
    GdipClosePathFigure(p);
    if d != 0 { let mut m = null_mut(); if d == 1 { GdipCreateMatrix2(0.0, 1.0, 1.0, 0.0, 0.0, 0.0, &mut m); } else { GdipCreateMatrix2(0.0, 1.0, -1.0, 0.0, WW as f32, 0.0, &mut m); } GdipTransformPath(p, m); GdipDeleteMatrix(m); }
    p
}
pub unsafe fn dock_pos(d: i32, along: f32, open: i32, ox: &mut f32, oy: &mut f32) {
    let m = gMon;
    if d == 0 { let lim = if open != 0 { PW as f32 / 2.0 } else { 170.0 * S }; let a = clampf(along, m.left as f32 + lim, m.right as f32 - lim); *ox = a - PW as f32 / 2.0; *oy = m.top as f32; }
    else { let lim = if open != 0 { PH as f32 / 2.0 } else { 150.0 * S }; let a = clampf(along, m.top as f32 + lim, m.bottom as f32 - lim); *oy = a - PH as f32 / 2.0; *ox = if d == 1 { m.left as f32 } else { (m.right - PW) as f32 }; }
}
pub unsafe fn upd_win_target() { let (mut x, mut y) = (0.0, 0.0); dock_pos(gDock, gAlong, gOpen, &mut x, &mut y); spWX.t = x; spWY.t = y; }

// ---------- collapsed / toast ----------
pub unsafe fn cover(x: f32, y: f32, s: f32, r: f32) {
    if !gArt.is_null() { image_rr(gArt, x, y, s, s, r); return; }
    let mut hsh: u32 = 2166136261; for &c in gTrack.iter() { hsh ^= c as u32; hsh = hsh.wrapping_mul(16777619); }
    const PAL: [[ARGB; 2]; 6] = [[0xFFFF375F, 0xFF7D2AE8], [0xFF0A84FF, 0xFF5E5CE6], [0xFFFF9F0A, 0xFFFF375F], [0xFF30D158, 0xFF0A84FF], [0xFFBF5AF2, 0xFFFF375F], [0xFF64D2FF, 0xFF5E5CE6]];
    let k: i32 = if !gTrack.is_empty() { (hsh % 6) as i32 } else { -1 };
    if k < 0 { fill_rr(x, y, s, s, r, C_CARD3); ic_note(x + s / 2.0, y + s / 2.0, s * 0.5, C_TXT2); return; }
    let pp = rr_path(x, y, s, s, r); let a = pf(x, y); let b2 = pf(x + s, y + s); let mut lg = null_mut(); GdipCreateLineBrush(&a, &b2, AC(PAL[k as usize][0]), AC(PAL[k as usize][1]), WrapModeTile, &mut lg); GdipFillPath(G, lg as *mut GpBrush, pp); GdipDeleteBrush(lg as *mut GpBrush); GdipDeletePath(pp);
    ic_note(x + s / 2.0, y + s / 2.0, s * 0.52, 0xEEFFFFFF);
}
pub unsafe fn rec_time_str() -> WS { let s = rec_secs(); if s >= 3600 { cf!("%u:%02u:%02u", s / 3600, (s / 60) % 60, s % 60) } else { cf!("%02u:%02u", s / 60, s % 60) } }
pub static mut VCLK_ST: Option<SYSTEMTIME> = None;
/// local time; on the video clock it stays at the moment rendering started (a 20 s clip must not show 15 real minutes)
pub unsafe fn local_time() -> SYSTEMTIME { if VCLK_ON { if VCLK_ST.is_none() { let mut st: SYSTEMTIME = zeroed(); GetLocalTime(&mut st); st.wHour = 20; st.wMinute = 24; VCLK_ST = Some(st); } return VCLK_ST.unwrap(); } let mut st: SYSTEMTIME = zeroed(); GetLocalTime(&mut st); st }
pub unsafe fn draw_collapsed(d: i32, x: f32, y: f32, w: f32, h: f32) {
    let st = local_time(); let (hr, mi) = (st.wHour as i32, st.wMinute as i32);
    let blink = (0.55 + 0.45 * (now() as f64 / 260.0).sin()) as f32;
    let rec = gRecOn.load(SeqCst) != 0; let paused = gRecPaused.load(SeqCst) != 0;
    if w >= h {
        if w < 120.0 { return; }
        let cy = y + h / 2.0;
        if rec {
            circle(x + 22.0, cy, 5.0, if paused { C_ORANGE } else { lerpc(0x60FF453A, C_RED, blink) });
            txt(&rec_time_str(), x + 34.0, y, 90.0, h, 13.5, 1, C_TXT, 0, 1, 1);
            if w > 260.0 { txt(if paused { UI(29) } else { UI(3) }, x + 110.0, y, 90.0, h, 12.0, 0, C_TXT2, 0, 1, 1);
                let bx = x + w - 58.0; let h1 = reg(ID_REC_PAUSE, bx - 13.0, cy - 13.0, 26.0, 26.0); circle(bx, cy, 13.0, if h1 { C_CARD3 } else { C_CARD2 });
                if paused { ic_play(bx + 1.0, cy, 9.0, C_TXT); } else { ic_pause(bx, cy, 9.0, C_TXT); }
                let sx = x + w - 26.0; let h2 = reg(ID_REC_STOP, sx - 13.0, cy - 13.0, 26.0, 26.0); circle(sx, cy, 13.0, if h2 { 0xFFFF6961 } else { C_RED }); ic_stop(sx, cy, 8.0, C_TXT); }
        } else if live_music() || paused_music() {
            let ex = c01(spHover.x); let pz = !live_music(); let cs = if pz { 20.0 + 10.0 * ex } else { 24.0 + 6.0 * ex };
            { let a0 = gA; if pz { gA = a0 * (0.82 + 0.18 * ex); } cover(x + 10.0, y + (h - cs) / 2.0, cs, 5.0 + 3.0 * ex); gA = a0; }
            if pz && !(ex > 0.5 && w > 360.0) {
                let a0 = gA; gA = a0 * c01(1.0 - ex * 1.6);
                txt(&cf!("%02d:%02d", hr, mi), x, y, w, h, 13.5, 1, C_TXT, 1, 1, 1);
                fill_rr(x + w - 25.0, cy - 5.5, 3.0, 11.0, 1.5, C_TXT2); fill_rr(x + w - 19.0, cy - 5.5, 3.0, 11.0, 1.5, C_TXT2);
                gA = a0;
            } else if ex > 0.5 && w > 360.0 {
                let bx = x + w - 188.0; let a0 = gA; gA = a0 * c01((ex - 0.5) * 2.0);
                let h0 = reg(ID_M_PREV, bx - 14.0, cy - 14.0, 28.0, 28.0); if h0 { circle(bx, cy, 14.0, C_CARD2); } ic_skip(bx, cy, 11.0, C_TXT, 0);
                let h1 = reg(ID_M_PLAY, bx + 18.0, cy - 15.0, 30.0, 30.0); circle(bx + 33.0, cy, 15.0, if h1 { 0xFFE5E5EA } else { 0xFFFFFFFF }); if gPlaying != 0 { ic_pause(bx + 33.0, cy, 10.0, 0xFF000000); } else { ic_play(bx + 34.0, cy, 11.0, 0xFF000000); }
                let h2 = reg(ID_M_NEXT, bx + 52.0, cy - 14.0, 28.0, 28.0); if h2 { circle(bx + 66.0, cy, 14.0, C_CARD2); } ic_skip(bx + 66.0, cy, 11.0, C_TXT, 1);
                reg(ID_VOL_MUTE, bx + 86.0, cy - 12.0, 22.0, 24.0); if gMute != 0 { ic_speaker_mute(bx + 96.0, cy, 12.0, C_TXT2); } else { ic_speaker(bx + 96.0, cy, 12.0, C_TXT2); }
                draw_slider(ID_VOL_ISL, bx + 112.0, cy, 52.0, if gVol < 0.0 { 0.5 } else if gMute != 0 { 0.0 } else { gVol }, 0);
                txt(&gTrack, x + 18.0 + cs, y, w - (18.0 + cs) - 196.0, h, 12.0, 1, C_TXT, 0, 1, 1);
                gA = a0;
            } else {
                if w > 240.0 { txt(&gTrack, x + 44.0, y, w - 44.0 - 56.0, h, 12.0, 1, C_TXT2, 0, 1, 1); }
                eq_bars(x + w - 28.0, cy, 5, 3.0, 2.5, 15.0, lerpc(gAcc, 0xFFFFFFFF, 0.3), 0);
            }
        } else if now() < gVolShowUntil {
            if gMute != 0 { ic_speaker_mute(x + 24.0, cy, 13.0, C_TXT); } else { ic_speaker(x + 24.0, cy, 13.0, C_TXT); }
            let v = if gMute != 0 { 0.0 } else if gVol < 0.0 { 0.0 } else { gVol }; fill_rr(x + 42.0, cy - 2.5, w - 84.0, 5.0, 2.5, 0x40FFFFFF); fill_rr(x + 42.0, cy - 2.5, (w - 84.0) * v, 5.0, 2.5, 0xFFFFFFFF);
            txt(&cf!("%d", (v * 100.0 + 0.5) as i32), x + w - 40.0, y, 32.0, h, 11.5, 1, C_TXT2, 2, 1, 1);
        } else {
            txt(&cf!("%02d:%02d", hr, mi), x, y, w, h, 13.5, 1, C_TXT, 1, 1, 1);
        }
    } else {
        if h < 110.0 { return; }
        let cx = x + w / 2.0;
        if rec {
            circle(cx, y + 20.0, 5.0, if paused { C_ORANGE } else { lerpc(0x60FF453A, C_RED, blink) });
            let s = rec_secs(); txt(&cf!("%02u", s / 60), x, y + 32.0, w, 18.0, 12.5, 1, C_TXT, 1, 1, 1); txt(&cf!("%02u", s % 60), x, y + 49.0, w, 18.0, 12.5, 1, C_TXT, 1, 1, 1);
            let by = y + h - 60.0; let h1 = reg(ID_REC_PAUSE, cx - 13.0, by - 13.0, 26.0, 26.0); circle(cx, by, 13.0, if h1 { C_CARD3 } else { C_CARD2 }); if paused { ic_play(cx + 1.0, by, 9.0, C_TXT); } else { ic_pause(cx, by, 9.0, C_TXT); }
            let sy = y + h - 28.0; let h2 = reg(ID_REC_STOP, cx - 13.0, sy - 13.0, 26.0, 26.0); circle(cx, sy, 13.0, if h2 { 0xFFFF6961 } else { C_RED }); ic_stop(cx, sy, 8.0, C_TXT);
        } else if live_music() || paused_music() {
            let ex = c01(spHover.x); let pz = !live_music();
            { let a0 = gA; if pz { gA = a0 * (0.82 + 0.18 * ex); } let cs = if pz { 20.0 + 8.0 * ex } else { 24.0 + 4.0 * ex }; cover(cx - cs / 2.0, y + 10.0, cs, 5.0 + 3.0 * ex); gA = a0; }
            if pz && !(ex > 0.5 && h > 250.0) {
                let a0 = gA; gA = a0 * c01(1.0 - ex * 1.6);
                txt(&cf!("%02d", hr), x, y + h / 2.0 - 12.0, w, 18.0, 13.0, 1, C_TXT, 1, 1, 1);
                txt(&cf!("%02d", mi), x, y + h / 2.0 + 8.0, w, 18.0, 13.0, 1, C_TXT2, 1, 1, 1);
                fill_rr(cx - 4.5, y + h - 24.0, 3.0, 11.0, 1.5, C_TXT2); fill_rr(cx + 1.5, y + h - 24.0, 3.0, 11.0, 1.5, C_TXT2);
                gA = a0;
            } else if ex > 0.5 && h > 250.0 {
                let a0 = gA; gA = a0 * c01((ex - 0.5) * 2.0); let by = y + 52.0;
                let h0 = reg(ID_M_PREV, cx - 14.0, by - 14.0, 28.0, 28.0); if h0 { circle(cx, by, 14.0, C_CARD2); } ic_skip(cx, by, 11.0, C_TXT, 0);
                let h1 = reg(ID_M_PLAY, cx - 15.0, by + 18.0, 30.0, 30.0); circle(cx, by + 33.0, 15.0, if h1 { 0xFFE5E5EA } else { 0xFFFFFFFF }); if gPlaying != 0 { ic_pause(cx, by + 33.0, 10.0, 0xFF000000); } else { ic_play(cx + 1.0, by + 33.0, 11.0, 0xFF000000); }
                let h2 = reg(ID_M_NEXT, cx - 14.0, by + 52.0, 28.0, 28.0); if h2 { circle(cx, by + 66.0, 14.0, C_CARD2); } ic_skip(cx, by + 66.0, 11.0, C_TXT, 1);
                draw_slider(ID_VOL_ISL, cx, by + 92.0, h - (by + 92.0 - y) - 60.0, if gVol < 0.0 { 0.5 } else if gMute != 0 { 0.0 } else { gVol }, 1);
                reg(ID_VOL_MUTE, cx - 12.0, y + h - 50.0, 24.0, 22.0); if gMute != 0 { ic_speaker_mute(cx, y + h - 39.0, 12.0, C_TXT2); } else { ic_speaker(cx, y + h - 39.0, 12.0, C_TXT2); }
                txt(&cf!("%02d:%02d", hr, mi), x - 4.0, y + h - 26.0, w + 8.0, 16.0, 11.0, 1, C_TXT2, 1, 1, 1);
                gA = a0;
            } else {
                eq_bars(cx, y + h / 2.0 + 10.0, 5, 3.0, 2.5, 16.0, lerpc(gAcc, 0xFFFFFFFF, 0.3), 1);
                txt(&cf!("%02d", hr), x, y + h - 46.0, w, 16.0, 12.0, 1, C_TXT2, 1, 1, 1); txt(&cf!("%02d", mi), x, y + h - 30.0, w, 16.0, 12.0, 1, C_TXT2, 1, 1, 1);
            }
        } else {
            txt(&cf!("%02d", hr), x, y + h / 2.0 - 19.0, w, 18.0, 13.0, 1, C_TXT, 1, 1, 1);
            txt(&cf!("%02d", mi), x, y + h / 2.0 + 1.0, w, 18.0, 13.0, 1, C_TXT2, 1, 1, 1);
        }
    }
}
pub unsafe fn face_glyph(cx: f32, cy: f32) {
    let t = now().wrapping_sub(gFaceT0) as f32 / 1000.0; let c: ARGB = 0xFFFFFFFF;
    if t < 0.9 { let s = 13.0 * (1.0 + 0.05 * (t * 13.0).sin()); let k = s * 0.42;
        line(cx - s, cy - s + k, cx - s, cy - s, c, 2.2); line(cx - s, cy - s, cx - s + k, cy - s, c, 2.2); line(cx + s - k, cy - s, cx + s, cy - s, c, 2.2); line(cx + s, cy - s, cx + s, cy - s + k, c, 2.2);
        line(cx - s, cy + s - k, cx - s, cy + s, c, 2.2); line(cx - s, cy + s, cx - s + k, cy + s, c, 2.2); line(cx + s - k, cy + s, cx + s, cy + s, c, 2.2); line(cx + s, cy + s - k, cx + s, cy + s, c, 2.2);
        line(cx - s * 0.38, cy - s * 0.34, cx - s * 0.38, cy - s * 0.12, c, 2.2); line(cx + s * 0.38, cy - s * 0.34, cx + s * 0.38, cy - s * 0.12, c, 2.2);
        line(cx + s * 0.04, cy - s * 0.3, cx + s * 0.04, cy + s * 0.12, c, 2.0); line(cx + s * 0.04, cy + s * 0.12, cx - s * 0.1, cy + s * 0.12, c, 2.0);
        { let mut p = null_mut(); GdipCreatePen1(AC(c), 2.2, UnitPixel, &mut p); GdipSetPenStartCap(p, LineCapRound); GdipSetPenEndCap(p, LineCapRound); GdipDrawArc(G, p, cx - s * 0.42, cy - s * 0.15, s * 0.84, s * 0.55, 30.0, 120.0); GdipDeletePen(p); }
        let sy = cy - s + (t * 2.2) % 1.0 * 2.0 * s; fill_rr(cx - s * 0.85, sy - 1.0, s * 1.7, 2.0, 1.0, 0x9930D158);
    } else { let mut u = c01((t - 0.9) / 0.22); u = 1.0 - (1.0 - u) * (1.0 - u); circle(cx, cy, 15.0 * (0.55 + 0.45 * u), lerpc(0x0030D158, C_GREEN, u)); let sa = gA; gA *= u; ic_check(cx, cy, 13.0, C_TXT); gA = sa; }
}
pub unsafe fn draw_toast_content(x: f32, y: f32, w: f32, h: f32) {
    if w < 200.0 || gToastText.is_none() { return; }
    let (cx, cy) = (x + 31.0, y + h / 2.0);
    if gToastKind == 1 { cover(cx - 15.0, cy - 15.0, 30.0, 8.0); }
    else if gToastKind == 3 { circle(cx, cy, 15.0, C_RED); txt("!", cx - 10.0, cy - 11.0, 20.0, 22.0, 15.0, 1, C_TXT, 1, 1, 1); }
    else if gToastKind == 4 { circle(cx, cy, 15.0, C_CARD2); circle(cx, cy, 6.0, if gRecPaused.load(SeqCst) != 0 { C_ORANGE } else { C_RED }); }
    else if gToastKind == 5 { face_glyph(cx, cy); }
    else { circle(cx, cy, 15.0, C_CARD2); ic_check(cx, cy, 13.0, C_GREEN); }
    txt(gToastText.as_ref().unwrap(), x + 56.0, y, w - 72.0, h, 13.0, 1, C_TXT, 0, 1, 1);
}

// ---------- panel ----------
pub static WDAY: [&str; 7] = ["Воскресенье", "Понедельник", "Вторник", "Среда", "Четверг", "Пятница", "Суббота"];
pub static MON: [&str; 12] = ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"];
pub unsafe fn draw_header() {
    let st = local_time();
    let b = cf!("%02d:%02d", st.wHour as i32, st.wMinute as i32); txt(&b, 24.0, 10.0, 160.0, 40.0, 32.0, 1, C_TXT, 0, 1, 1);
    ai_header_icons(24.0 + txt_w(&b, 32.0, 1) + 14.0, 17.0);
    txt(&cf!("%ls, %d %ls", ui_lookup(WDAY[st.wDayOfWeek as usize]), st.wDay as i32, ui_lookup(MON[(st.wMonth - 1) as usize])), 25.0, 47.0, 170.0, 18.0, 12.0, 0, C_TXT2, 0, 1, 1);
    let (mx, my, mw, mh) = (196.0f32, 10.0f32, 500.0f32, 58.0f32);
    fill_rr(mx, my, mw, mh, 18.0, C_CARD);
    if !gArt.is_null() { let gs = save_g(); let pp = rr_path(mx, my, mw, mh, 18.0); GdipSetClipPath(G, pp, CombineModeIntersect); GdipDeletePath(pp);
        if gA >= 0.999 && art_faded_draw(mx + mw * 0.35, my - mw * 0.3, mw * 0.65) {} else
        { let mut ia = null_mut(); let mut cm = ColorMatrix { m: [0.0; 25] }; cm.m[0] = 1.0; cm.m[6] = 1.0; cm.m[12] = 1.0; cm.m[18] = 0.30 * gA; cm.m[24] = 1.0; GdipCreateImageAttributes(&mut ia); if !ia.is_null() { GdipSetImageAttributesColorMatrix(ia, ColorAdjustTypeDefault, 1, &cm, null(), ColorMatrixFlagsDefault); }
          GdipSetInterpolationMode(G, InterpolationModeBilinear); GdipDrawImageRectRect(G, gArt as *mut GpImage, mx + mw * 0.35, my - mw * 0.3, mw * 0.65, mw * 0.65, 0.0, 0.0, 300.0, 300.0, UnitPixel, ia, 0, null_mut()); if !ia.is_null() { GdipDisposeImageAttributes(ia); } }
        rest_g(gs);
        fill_grad_rr(mx, my, mw, mh, 18.0, 0xF2141419, 0x8C141419); }
    stroke_rr(mx + 0.5, my + 0.5, mw - 1.0, mh - 1.0, 18.0, 0x14FFFFFF, 1.0);
    cover(mx + 7.0, my + 7.0, 44.0, 11.0);
    let t1: WS = if !gTrack.is_empty() { gTrack.clone() } else { w(UI(49)) };
    let t2: WS = if !gArtist.is_empty() { gArtist.clone() } else { w(if gSpot != 0 { "Spotify" } else { UI(50) }) };
    txt(&t1, mx + 63.0, my + 10.0, 300.0, 20.0, 14.0, 1, C_TXT, 0, 1, 1);
    txt(&t2, mx + 63.0, my + 30.0, 300.0, 18.0, 12.0, 0, C_TXT2, 0, 1, 1);
    if gSpot != 0 && !gTrack.is_empty() && gPlaying == 0 { txt(UI(51), mx + 63.0, my + 30.0, 300.0, 18.0, 12.0, 0, C_TXT2, 2, 1, 1); }
    if gMediaDurMs > 0 && gMediaPosMs >= 0.0 { let pos = gMediaPosMs + if gPlaying != 0 { now().wrapping_sub(gMediaPosTick) as f64 } else { 0.0 }; let f = c01((pos / gMediaDurMs as f64) as f32);
        fill_rr(mx + 63.0, my + 50.0, 290.0, 2.5, 1.25, 0x2EFFFFFF); fill_grad_rr(mx + 63.0, my + 50.0, 290.0 * f, 2.5, 1.25, gAcc, gAcc2); }
    let cy = my + mh / 2.0;
    reg(ID_M_PREV, mx + 374.0, cy - 17.0, 34.0, 34.0); if hv(ID_M_PREV) > 0.01 { circle(mx + 391.0, cy, 17.0, (C_CARD3 & 0xFFFFFF) | (((hv(ID_M_PREV) * 255.0) as ARGB) << 24)); } ic_skip(mx + 391.0, cy, 14.0, C_TXT, 0);
    reg(ID_M_PLAY, mx + 414.0, cy - 19.0, 38.0, 38.0); { let t = hv(ID_M_PLAY); circle(mx + 433.0, cy, 19.0 + t, lerpc(gAcc, 0xFFFFFFFF, 0.12 * t)); }
    if gPlaying != 0 { ic_pause(mx + 433.0, cy, 13.0, acc_ink()); } else { ic_play(mx + 435.0, cy, 14.0, acc_ink()); }
    reg(ID_M_NEXT, mx + 458.0, cy - 17.0, 34.0, 34.0); if hv(ID_M_NEXT) > 0.01 { circle(mx + 475.0, cy, 17.0, (C_CARD3 & 0xFFFFFF) | (((hv(ID_M_NEXT) * 255.0) as ARGB) << 24)); } ic_skip(mx + 475.0, cy, 14.0, C_TXT, 1);
}
/// line icons for the tab bar, drawn live so they stay crisp at any DPI
pub unsafe fn tab_glyph(i: i32, cx: f32, cy: f32, c: ARGB) {
    match i {
        T_TR => { ring(cx, cy, 6.5, c, 1.5); line(cx - 6.5, cy, cx + 6.5, cy, c, 1.2); let mut p = null_mut(); GdipCreatePen1(AC(c), 1.2, UnitPixel, &mut p); if !p.is_null() { GdipDrawEllipse(G, p, cx - 3.0, cy - 6.5, 6.0, 13.0); GdipDeletePen(p); } }
        T_WIN => { stroke_rr(cx - 7.0, cy - 6.0, 6.0, 5.5, 1.5, c, 1.4); stroke_rr(cx + 1.0, cy - 6.0, 6.0, 5.5, 1.5, c, 1.4); stroke_rr(cx - 7.0, cy + 0.5, 6.0, 5.5, 1.5, c, 1.4); stroke_rr(cx + 1.0, cy + 0.5, 6.0, 5.5, 1.5, c, 1.4); }
        T_CLIP => { stroke_rr(cx - 5.5, cy - 5.5, 11.0, 13.0, 2.5, c, 1.5); fill_rr(cx - 3.0, cy - 7.5, 6.0, 3.5, 1.5, c); line(cx - 2.5, cy + 0.5, cx + 2.5, cy + 0.5, c, 1.3); line(cx - 2.5, cy + 3.5, cx + 1.5, cy + 3.5, c, 1.3); }
        T_REC => { ring(cx, cy, 6.5, c, 1.5); circle(cx, cy, 3.2, 0xFFFF453A); }
        T_CALC => { stroke_rr(cx - 5.5, cy - 7.0, 11.0, 14.0, 2.5, c, 1.5); fill_rr(cx - 3.5, cy - 5.0, 7.0, 3.0, 1.0, c); for k in 0..2 { for m in 0..2 { circle(cx - 2.0 + m as f32 * 4.0, cy + 1.2 + k as f32 * 3.2, 0.9, c); } } }
        T_NOTE => { stroke_rr(cx - 5.5, cy - 7.0, 11.0, 14.0, 2.5, c, 1.5); line(cx - 2.5, cy - 3.0, cx + 2.5, cy - 3.0, c, 1.3); line(cx - 2.5, cy, cx + 2.5, cy, c, 1.3); line(cx - 2.5, cy + 3.0, cx + 1.0, cy + 3.0, c, 1.3); }
        T_SRCH => ic_search(cx, cy, 15.0, c),
        T_SYS => { ring(cx, cy, 2.6, c, 1.4); for k in 0..8 { let an = k as f32 * 0.785398; line(cx + an.cos() * 4.8, cy + an.sin() * 4.8, cx + an.cos() * 7.0, cy + an.sin() * 7.0, c, 2.0); } ring(cx, cy, 5.2, c, 1.4); }
        T_WALL => { stroke_rr(cx - 7.0, cy - 5.5, 14.0, 11.0, 2.5, c, 1.5); poly(&[pf(cx - 5.0, cy + 4.0), pf(cx - 1.0, cy - 1.0), pf(cx + 3.0, cy + 4.0)], c); circle(cx + 3.5, cy - 2.0, 1.4, c); }
        T_SET => { line(cx - 6.5, cy - 3.5, cx + 6.5, cy - 3.5, c, 1.4); line(cx - 6.5, cy + 3.5, cx + 6.5, cy + 3.5, c, 1.4); circle(cx + 2.5, cy - 3.5, 2.3, c); circle(cx - 2.5, cy + 3.5, 2.3, c); }
        _ => {}
    }
}
pub static mut gTabTip: i32 = -1; pub static mut gTabTipX: f32 = 0.0;
/// the previous tab and how far the switch has gone (0 -> 1): only these two tabs change width, so the row never shakes
pub static mut gTabPrev: i32 = -1; pub static mut spTabP: Spring = SP0;
pub unsafe fn draw_tabs() {
    fill_rr(20.0, 76.0, 680.0, 44.0, 22.0, C_CARD); stroke_rr(20.5, 76.5, 679.0, 43.0, 22.0, 0x10FFFFFF, 1.0);
    let mut wd = [0f32; NT as usize]; let mut tot = 0.0; let mut sel = [0f32; NT as usize]; let mut lb = [""; NT as usize];
    for i in 0..NT as usize { if !tab_on(i as i32) { continue; } sel[i] = if gAiOpen != 0 { 0.0 } else { let p = c01(spTabP.x); if i as i32 == gTab { p } else if i as i32 == gTabPrev { 1.0 - p } else { 0.0 } }; lb[i] = ui_lookup(TABS[i]); let mut lw = txt_w(lb[i], 12.0, 1); if lw > 110.0 { lw = 110.0; } wd[i] = 48.0 + (lw + 12.0) * sel[i]; tot += wd[i] + 4.0; }
    let mut x = 20.0 + (680.0 - tot + 4.0) / 2.0; gTabTip = -1;
    for i in 0..NT { if !tab_on(i) { continue; } let iu = i as usize; let w = wd[iu]; reg(ID_TAB0 + i, x, 80.0, w, 36.0); let t = hv(ID_TAB0 + i); let s = sel[iu];
        if s > 0.02 { let a1 = acc_a((0x5C as f32 * s) as u8 as i32); let a2 = (gAcc2 & 0xFFFFFF) | (((0x5C as f32 * s) as ARGB) << 24); fill_grad_rr(x, 80.0, w, 36.0, 18.0, a1, a2); stroke_rr(x + 0.5, 80.5, w - 1.0, 35.0, 18.0, acc_a((0x9C as f32 * s) as u8 as i32), 1.0); }
        else if t > 0.01 { fill_rr(x, 80.0, w, 36.0, 18.0, (C_CARD2 & 0xFFFFFF) | (((t * 200.0) as ARGB) << 24)); }
        let base = if gGlassActive != 0 { lerpc(C_TXT2, C_TXT, 0.35) } else { C_TXT3 };   // on glass the idle tabs must still be clearly visible
        let col = lerpc(lerpc(base, C_TXT2, t), C_TXT, s);
        tab_glyph(i, x + 24.0, 98.0 - 1.5 * t * (1.0 - s), col);
        if s > 0.05 { let sa = gA; gA *= c01((s - 0.3) / 0.7); txt(lb[iu], x + 42.0, 80.0, w - 48.0, 36.0, 12.0, 1, C_TXT, 0, 1, 1); gA = sa; }
        if t > 0.5 && s < 0.5 { gTabTip = i; gTabTipX = x + w / 2.0; }
        x += w + 4.0; }
}
/// label bubble for the hovered tab (drawn above the tab content)
pub unsafe fn tabs_tip() {
    if gTabTip < 0 { return; } let l = ui_lookup(TABS[gTabTip as usize]); let w = txt_w(l, 11.5, 1) + 20.0; let mut x = gTabTipX - w / 2.0; if x < 24.0 { x = 24.0; } if x + w > 696.0 { x = 696.0 - w; }
    let a = c01(hv(ID_TAB0 + gTabTip) * 2.0 - 1.0); let sa = gA; gA *= a; fill_rr(x, 122.0, w, 24.0, 12.0, C_CARD3); stroke_rr(x + 0.5, 122.5, w - 1.0, 23.0, 12.0, 0x22FFFFFF, 1.0); txt(l, x, 122.0, w, 24.0, 11.5, 1, C_TXT, 1, 1, 1); gA = sa;
}
pub unsafe fn shimmer(x: f32, y: f32, w: f32) {
    let t = ((GetTickCount() as f64 / 1000.0) % 1.0) as f32;
    for i in 0..4 { let lw = w * if i == 3 { 0.55 } else { 0.94 }; let ly = y + i as f32 * 24.0; fill_rr(x, ly, lw, 11.0, 5.5, C_CARD2);
        let st = save_g(); clip_rect(x, ly, lw, 11.0); let sx = x - 140.0 + (w + 280.0) * t;
        let a = pf(sx, 0.0); let b2 = pf(sx + 140.0, 0.0); let mut lg = null_mut(); GdipCreateLineBrush(&a, &b2, AC(0x00FFFFFF), AC(0x00FFFFFF), WrapModeTile, &mut lg);
        let cols = [AC(0x00FFFFFF), AC(0x22FFFFFF), AC(0x00FFFFFF)]; let pos = [0.0f32, 0.5, 1.0]; GdipSetLinePresetBlend(lg, cols.as_ptr(), pos.as_ptr(), 3);
        GdipFillRectangle(G, lg as *mut GpBrush, sx, ly, 140.0, 11.0); GdipDeleteBrush(lg as *mut GpBrush); rest_g(st); }
}

pub static mut ARTC_BMP: *mut GpBitmap = null_mut(); pub static mut ARTC_KEY: u64 = 0;
/// the big faded cover behind the now-playing card, pre-scaled with its 30% opacity baked in
pub unsafe fn art_faded_draw(x: f32, y: f32, sz: f32) -> bool {
    if gArt.is_null() { return false; }
    let px = (sz * S).round() as i32; if px <= 0 { return false; }
    let key = (gArt as u64).wrapping_mul(31) ^ ((gArtId as u64) << 20) ^ px as u64;
    if ARTC_BMP.is_null() || ARTC_KEY != key {
        if !ARTC_BMP.is_null() { dispose_img(ARTC_BMP as *mut GpImage); ARTC_BMP = null_mut(); }
        let mut b = null_mut(); if GdipCreateBitmapFromScan0(px, px, 0, PixelFormat32bppPARGB, null_mut(), &mut b) != 0 || b.is_null() { return false; }
        let mut g = null_mut(); if GdipGetImageGraphicsContext(b as *mut GpImage, &mut g) != 0 { dispose_img(b as *mut GpImage); return false; }
        let mut ia = null_mut(); let mut cm = ColorMatrix { m: [0.0; 25] }; cm.m[0] = 1.0; cm.m[6] = 1.0; cm.m[12] = 1.0; cm.m[18] = 0.30; cm.m[24] = 1.0;
        GdipCreateImageAttributes(&mut ia); if !ia.is_null() { GdipSetImageAttributesColorMatrix(ia, ColorAdjustTypeDefault, 1, &cm, null(), ColorMatrixFlagsDefault); }
        GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipGraphicsClear(g, 0);
        GdipDrawImageRectRectI(g, gArt as *mut GpImage, 0, 0, px, px, 0, 0, 300, 300, UnitPixel, ia, 0, null_mut());
        if !ia.is_null() { GdipDisposeImageAttributes(ia); } GdipDeleteGraphics(g); ARTC_BMP = b; ARTC_KEY = key;
    }
    let st = save_g(); GdipSetInterpolationMode(G, InterpolationModeNearestNeighbor);
    GdipDrawImageRect(G, ARTC_BMP as *mut GpImage, x, y, sz, sz); rest_g(st); true
}
