// ---- wall.inc (4): list, lyrics, carousel, player bar, tooltips (GDI scene) ----
pub unsafe fn st_draw_list(a: f32) {
    if a < 0.01 { return; } let (x, y) = (gSt.X0, gSt.Y0); let r = st_rows(8); let n = r.len();
    for i in 0..4 { let b = if i < n { r[i].art } else { null_mut() }; let cxx = x + (i % 2) as f32 * 24.0; let cyy = y + 326.0 + (i / 2) as f32 * 24.0; if !b.is_null() { st_img(b, cxx, cyy, 22.0, 5.0, a); } else { fill_rr(cxx, cyy, 22.0, 22.0, 5.0, st_a(if i % 3 == 0 { st_acc(0.75) } else { 0xFF3A3640 }, a)); } }
    let hd = WL("Continue Playing", "Продолжить слушать", "继续播放"); txt(hd, x + 60.0, y + 324.0, 240.0, 26.0, 17.5, 1, st_a(0xFFFFFFFF, a), 0, 1, 1);
    { let tw = txt_w(hd, 17.5, 1); let ax = x + 60.0 + tw + 9.0; let ay = y + 338.0; line(ax - 4.0, ay - 2.0, ax, ay + 2.0, st_a(0xD0FFFFFF, a), 1.6); line(ax, ay + 2.0, ax + 4.0, ay - 2.0, st_a(0xD0FFFFFF, a), 1.6); }
    let sb = if n != 0 { wcap(&cf!(WL("Songs like %ls", "Похоже на %ls", "类似 %ls 的歌曲"), &r[0].title), 220) } else { w(WL("Play something to begin", "Включите музыку", "播放音乐以开始")) };
    txt(&sb, x + 60.0, y + 349.0, 196.0, 20.0, 13.0, 0, st_a(0xB4FFFFFF, a), 0, 1, 1);
    { gStTipX[13] = x + 265.0; gStTipY[13] = y + 359.0; st_reg(13, x + 252.0, y + 346.0, 26.0, 26.0); let h = st_hv(13); let (cx, cy) = (x + 265.0, y + 359.0); if h > 0.01 { circle(cx, cy, 13.0, st_a(0x26FFFFFF, a * h)); } let c = st_a(0xFFFFFFFF, a * (0.55 + 0.45 * h)); arc(cx, cy, 6.5, -60.0, 280.0, c, 1.6); line(cx + 2.2, cy - 9.5, cx + 3.6, cy - 5.4, c, 1.6); line(cx + 3.6, cy - 5.4, cx + 7.6, cy - 6.6, c, 1.6); }
    if n != 0 { let (cx, cy, cw, ch) = (x - 8.0, y + 384.0, 292.0f32, 92.0f32); st_reg(20, cx, cy, cw, ch); let h = st_hv(20);
        for k in (1..=3).rev() { let kf = k as f32; stroke_rr(cx - kf * 1.6, cy - kf * 1.6, cw + kf * 3.2, ch + kf * 3.2, 18.0 + kf * 1.6, st_acc(a * (0.10 + 0.05 * gWallPeak * 4.0) / kf), 2.2); }
        fill_rr(cx, cy, cw, ch, 18.0, st_a(0x8C26242A, a)); { let p = rr_path(cx, cy, cw, ch, 18.0); let p0 = pf(0.0, cy); let p1 = pf(0.0, cy + ch); let mut lg = null_mut(); if GdipCreateLineBrush(&p0, &p1, st_a(0x38FFFFFF, a * (1.0 + 0.5 * h)), st_a(0x08FFFFFF, a), WrapModeTileFlipXY, &mut lg) == 0 { GdipFillPath(G, lg as *mut GpBrush, p); GdipDeleteBrush(lg as *mut GpBrush); } GdipDeletePath(p); }
        stroke_rr(cx + 0.8, cy + 0.8, cw - 1.6, ch - 1.6, 17.5, st_mix(st_acc(a * 0.95), st_a(0xFFFFFFFF, a), 0.42), 1.8);
        st_img(r[0].art, cx + 16.0, cy + 19.0, 54.0, 9.0, a);
        txt(&r[0].title, cx + 84.0, cy + 21.0, cw - 84.0 - 44.0, 24.0, 16.5, 1, st_mix(st_acc(a), st_a(0xFFFFFFFF, a), 0.08), 0, 1, 1);
        txt(&r[0].sub, cx + 84.0, cy + 46.0, cw - 84.0 - 44.0, 22.0, 14.0, 0, st_a(0xEBFFFFFF, a), 0, 1, 1);
        st_eq(cx + cw - 26.0, cy + ch / 2.0, st_acc(a)); }
    for i in 1..n.min(8) { let ry = y + 492.0 + (i - 1) as f32 * 66.0; let f = a * (1.0 - (i - 1) as f32 * 0.115); if f < 0.05 { break; }
        st_reg(20 + i as i32, x - 6.0, ry - 6.0, 288.0, 58.0); let h = st_hv(20 + i as i32); if h > 0.01 { fill_rr(x - 6.0, ry - 6.0, 288.0, 58.0, 12.0, st_a(0x1CFFFFFF, a * h)); }
        st_img(r[i].art, x + 2.0, ry, 46.0, 8.0, f);
        txt(&r[i].title, x + 60.0, ry + 1.0, 220.0, 22.0, 15.5, 1, st_a(0xFFFFFFFF, f * 0.96), 0, 1, 1); txt(&r[i].sub, x + 60.0, ry + 24.0, 220.0, 20.0, 12.5, 0, st_a(0xFFFFFFFF, f * 0.58), 0, 1, 1); }
}
pub fn st_cyr(s: &[u16]) -> bool { cut0(s).iter().any(|&c| c >= 0x250) }
pub unsafe fn st_lyric_block(line: i32, a: i32, b: i32, ms: i32, alpha: f32, all: bool, cx: f32, cy: f32) {
    if line < 0 || line >= gSt.nLines() || alpha < 0.01 { return; } let L = gSt.lines[line as usize]; let next = if line + 1 < gSt.nLines() { gSt.lines[(line + 1) as usize].ms } else { L.ms + L.nw * 500 + 800 };
    let mut dur = (next - L.ms) as f32; dur -= 250.0; let cap = L.nw as f32 * 900.0 + 600.0; if dur > cap { dur = cap; } if dur < 300.0 { dur = 300.0; }
    let wd = |i: i32| &gSt.words[(L.w0 + i) as usize];
    let mut rows: Vec<(i32, i32)> = Vec::new(); let mut i = a; while i < b && rows.len() < 6 { let len = wd(i).len(); let mut take = 1; if i + 1 < b { let l2 = wd(i + 1).len(); if len + l2 <= 8 && len <= 4 { take = 2; } } rows.push((i, take)); i += take; }
    let pitch = 74.0f32; let y0 = cy - (rows.len() as f32 - 1.0) * pitch / 2.0;
    GdipSetStringFormatFlags(gFmt, StringFormatFlagsNoWrap | StringFormatFlagsMeasureTrailingSpaces); GdipSetStringFormatAlign(gFmt, StringAlignmentNear); GdipSetStringFormatLineAlign(gFmt, StringAlignmentNear);
    let fresh = st_mix(gSt.accent, 0xFFFFFFFF, 0.68); let deep = st_mix(gSt.accent, 0xFFFF2A3C, 0.25);
    for (r, &(rw0, rnw)) in rows.iter().enumerate() { let mut ww = [0f32; 2]; let mut tot = 0.0; let gap = 18.0; let mut fnt = [null_mut(); 2];
        for k in 0..rnw as usize { let wz = z(wd(rw0 + k as i32)); fnt[k] = if st_cyr(wd(rw0 + k as i32)) { gSt.fLyricAlt } else { gSt.fLyric }; let lay = RectF { X: 0.0, Y: 0.0, Width: 4000.0, Height: 200.0 }; let mut bb = RectF { X: 0.0, Y: 0.0, Width: 0.0, Height: 0.0 }; GdipMeasureString(G, wz.as_ptr(), -1, fnt[k], &lay, gFmt, &mut bb, null_mut(), null_mut()); ww[k] = bb.Width; tot += bb.Width; }
        if rnw == 2 { tot += gap; } let mut px = cx - tot / 2.0;
        for k in 0..rnw as usize { let wi = rw0 + k as i32; let wz = z(wd(wi)); let tw = L.ms as f32 + dur * (wi as f32 / L.nw as f32); let age = if all { 2000.0 } else { ms as f32 - tw };
            if age >= 0.0 { let t = age / 1000.0; let wa = c01(age / 110.0) * alpha; let sc = 1.0 - 0.24 * (-t * 11.0).exp() * (t * 17.0).cos(); let rot = (if wi & 1 != 0 { -1.0 } else { 1.0 }) * 7.0 * (-t * 7.5).exp() * (t * 9.0).cos(); let dy = 14.0 * (-t * 12.0).exp();
                let col = st_a(st_mix(fresh, deep, (age - 180.0) / 820.0), wa); let wx = px + ww[k] / 2.0; let wy = y0 + r as f32 * pitch + dy;
                let gs = save_g(); GdipTranslateWorldTransform(G, wx, wy, MatrixOrderPrepend); GdipRotateWorldTransform(G, rot, MatrixOrderPrepend); GdipScaleWorldTransform(G, sc, sc, MatrixOrderPrepend);
                let rc = RectF { X: -ww[k] / 2.0, Y: -42.0, Width: ww[k] + 40.0, Height: 96.0 }; let mut sh = null_mut(); if GdipCreateSolidFill(st_a(0x70000000, wa), &mut sh) == 0 { let mut r2 = rc; r2.Y += 3.0; GdipDrawString(G, wz.as_ptr(), -1, fnt[k], &r2, gFmt, sh as *mut GpBrush); GdipDeleteBrush(sh as *mut GpBrush); }
                let mut br = null_mut(); if GdipCreateSolidFill(col, &mut br) == 0 { GdipDrawString(G, wz.as_ptr(), -1, fnt[k], &rc, gFmt, br as *mut GpBrush); GdipDeleteBrush(br as *mut GpBrush); }
                rest_g(gs); }
            px += ww[k] + gap; } }
}
pub unsafe fn st_draw_lyrics(a: f32, cx: f32, cy: f32) {
    if a < 0.01 || gSt.lyricState != 2 || gSt.nLines() == 0 { return; } let ms = st_ms(); let mut li = -1; for i in 0..gSt.nLines() { if gSt.lines[i as usize].ms <= ms { li = i; } else { break; } }
    let (mut ca, mut cb) = (0, 0);
    if li >= 0 { let L = gSt.lines[li as usize]; let next = if li + 1 < gSt.nLines() { gSt.lines[(li + 1) as usize].ms } else { L.ms + L.nw * 500 + 800 }; let mut dur = (next - L.ms) as f32; dur -= 250.0; let cap = L.nw as f32 * 900.0 + 600.0; if dur > cap { dur = cap; } if dur < 300.0 { dur = 300.0; }
        if ms as f32 > L.ms as f32 + dur + 2600.0 && next - ms > 600 { li = -1; }
        else { let mut cur = (((ms - L.ms) as f32 / dur) * L.nw as f32) as i32; if cur >= L.nw { cur = L.nw - 1; } if cur < 0 { cur = 0; } let per = 6; ca = (cur / per) * per; cb = ca + per; if cb > L.nw { cb = L.nw; } } }
    if li != gSt.chunkLine || ca != gSt.chunkA { gSt.prevLine = gSt.chunkLine; gSt.prevA = gSt.chunkA; gSt.prevB = gSt.chunkB; gSt.prevT = now(); gSt.chunkLine = li; gSt.chunkA = ca; gSt.chunkB = cb; }
    let pt = now().wrapping_sub(gSt.prevT); if gSt.prevLine >= 0 && pt < 240 { st_lyric_block(gSt.prevLine, gSt.prevA, gSt.prevB, ms, a * (1.0 - pt as f32 / 240.0), true, cx, cy - pt as f32 * 0.06); }
    if li >= 0 { st_lyric_block(li, ca, cb, ms, a, false, cx, cy); }
}
pub fn st_cardgeo(d: f32, spread: f32) -> (f32, f32, f32, f32, f32) {
    let mut a = d.abs(); const O: [f32; 5] = [0.0, 0.80, 1.33, 1.70, 1.95]; const S2: [f32; 5] = [1.0, 0.90, 0.77, 0.66, 0.58]; const WF: [f32; 5] = [1.0, 0.70, 0.60, 0.54, 0.5]; const A: [f32; 5] = [1.0, 1.0, 0.74, 0.30, 0.0];
    if a > 4.0 { a = 4.0; } let i = a as usize; let f = a - i as f32; let j = if i < 4 { i + 1 } else { 4 }; let mut e = f * f * (3.0 - 2.0 * f); if i == 0 { e = f; }
    let off = (O[i] + (O[j] - O[i]) * f) * if d < 0.0 { -1.0 } else { 1.0 } * spread; let sc = S2[i] + (S2[j] - S2[i]) * f; let wf = 1.0 - (1.0 - (WF[i] + (WF[j] - WF[i]) * e)) * c01(spread * 1.2);
    let al = (A[i] + (A[j] - A[i]) * f) * if a < 0.5 { 1.0 } else { c01(spread * 1.5 - 0.25) }; let persp = 0.105 * c01(a) * spread;
    (off, sc, wf, al, persp)
}
pub unsafe fn st_draw_carousel(car: f32, cx: f32, cy: f32) {
    if car < 0.01 { return; } let k = gSt.k; let n = gSt.nCards(); st_reg(15, cx - 470.0, cy - 170.0, 940.0, 340.0);
    let ca = c01(car * 2.2); let ease = 1.0 - (1.0 - c01(car)) * (1.0 - c01(car)); let mut spread = c01((car - 0.22) / 0.78); spread = 1.0 - (1.0 - spread) * (1.0 - spread);
    if n == 0 { let m = if !gTrack.is_empty() { WL("Looking for albums…", "Ищу альбомы…", "正在查找专辑…") } else { WL("Play a track to see albums", "Включите трек — появятся альбомы", "播放歌曲以查看专辑") }; txt(m, cx - 300.0, cy - 20.0, 600.0, 40.0, 18.0, 1, st_a(0xC8FFFFFF, ca), 1, 1, 1); return; }
    GdipFlush(G, FlushIntentionSync);
    let pos = gSt.spPos.x; let c0 = (pos + 0.5).floor() as i32; let (CW, CH) = (228.0f32, 282.0f32);
    for i in 0..8 { gSt.cardIdx[i] = -1; }
    for pass in (0..=4).rev() { for side in 0..2 { if pass == 0 && side != 0 { continue; } let i = c0 + if side != 0 { pass } else { -pass }; if i < 0 || i >= n { continue; }
        let d = i as f32 - pos; let (off, sc, wf, al, pe) = st_cardgeo(d, spread); if al < 0.01 { continue; }
        let c = &mut gSt.cards[i as usize] as *mut StCard; if (*c).faceOk == 0 { st_face(&mut *c); (*c).ww = 0; (*c).wkey = [0.0; 6]; } if (*c).facePx.is_empty() { continue; }
        let s = sc * (0.86 + 0.14 * ease); let x = cx + off * CW; let hw = CW * s * wf / 2.0; let hh = CH * s / 2.0; let (mut hl, mut hr) = (hh, hh); if d < 0.0 { hl = hh * (1.0 - pe); } else { hr = hh * (1.0 - pe); }
        let bright = 1.0 - 0.26 * c01(d.abs()); let key = [(x - hw) * k, (x + hw) * k, cy * k, hl * k, hr * k, al * ca * bright + al * ca * 7.0];
        let mut same = !(*c).warp.is_empty() && (*c).ww != 0; for q in 0..6 { if same && (key[q] - (*c).wkey[q]).abs() > 0.05 { same = false; } }
        if !same { let src = std::slice::from_raw_parts((*c).facePx.as_ptr(), (*c).facePx.len()); st_warp(&mut *c, src, ST_FW, ST_FH, key[0], key[1], key[2], key[3], key[4], al * ca, bright); (*c).wkey = key; }
        st_blend(&*c);
        let slot = i - c0 + 3; if (0..7).contains(&slot) { gSt.cardIdx[slot as usize] = i; } } }
    for pass in (0..=3).rev() { for side in 0..2 { if pass == 0 && side != 0 { continue; } let i = c0 + if side != 0 { pass } else { -pass }; if i < 0 || i >= n { continue; } let d = i as f32 - pos; let (off, sc, wf, al, _pe) = st_cardgeo(d, spread); if al < 0.2 { continue; } let hw = CW * sc * wf / 2.0; let hh = CH * sc / 2.0; st_reg(40 + (i - c0 + 3), cx + off * CW - hw, cy - hh, hw * 2.0, hh * 2.0); } }
}
pub unsafe fn st_icon(id: i32, kind: i32, cx: f32, cy: f32, a: f32, active: bool) {
    if id > 0 && id < 64 { gStTipX[id as usize] = cx; gStTipY[id as usize] = cy; }
    st_reg(id, cx - 18.0, cy - 18.0, 36.0, 36.0); let h = st_hv(id); let pr = if id < 64 { gSt.press[id as usize] } else { 0.0 }; if h > 0.01 { circle(cx, cy, 17.0, st_a(0x30FFFFFF, a * h)); }
    let c = if active { st_acc(a) } else { st_a(0xFFFFFFFF, a * (0.80 + 0.20 * h)) }; let s = 1.0 - 0.12 * pr; let gs = save_g(); GdipTranslateWorldTransform(G, cx, cy, MatrixOrderPrepend); GdipScaleWorldTransform(G, s, s, MatrixOrderPrepend);
    match kind {
        0 => { line(-8.0, -4.0, -3.0, -4.0, c, 1.7); line(-3.0, -4.0, 3.0, 4.0, c, 1.7); line(3.0, 4.0, 8.0, 4.0, c, 1.7); line(-8.0, 4.0, -3.0, 4.0, c, 1.7); line(-3.0, 4.0, -1.0, 1.0, c, 1.7); line(1.0, -1.0, 3.0, -4.0, c, 1.7); line(3.0, -4.0, 8.0, -4.0, c, 1.7); line(5.5, -6.5, 8.0, -4.0, c, 1.7); line(5.5, -1.5, 8.0, -4.0, c, 1.7); line(5.5, 1.5, 8.0, 4.0, c, 1.7); line(5.5, 6.5, 8.0, 4.0, c, 1.7); }
        1 => ic_skip(2.0, 0.0, 17.0, c, 0),
        2 => { if gPlaying != 0 { ic_pause(0.0, 0.0, 19.0, c); } else { ic_play(1.5, 0.0, 19.0, c); } }
        3 => ic_skip(-2.0, 0.0, 17.0, c, 1),
        4 => { if gRepeat == 1 { circle(7.0, -7.0, 4.2, c); } line(-7.0, -4.0, 6.0, -4.0, c, 1.7); arc(5.0, -0.5, 3.5, -90.0, 180.0, c, 1.7); line(6.0, 3.0, -6.0, 3.0, c, 1.7); arc(-5.0, -0.5, 3.5, 90.0, 180.0, c, 1.7); line(3.5, -6.5, 6.0, -4.0, c, 1.7); line(3.5, -1.5, 6.0, -4.0, c, 1.7); line(-3.5, 0.5, -6.0, 3.0, c, 1.7); line(-3.5, 5.5, -6.0, 3.0, c, 1.7); }
        5 => { circle(-6.0, 0.0, 1.7, c); circle(0.0, 0.0, 1.7, c); circle(6.0, 0.0, 1.7, c); }
        6 => { stroke_rr(-8.0, -7.0, 16.0, 12.5, 3.5, c, 1.6); line(-3.0, 5.5, -5.0, 9.0, c, 1.6); line(-5.0, 9.0, 0.5, 5.5, c, 1.6); circle(-3.0, -0.8, 1.3, c); circle(3.0, -0.8, 1.3, c); }
        7 => { for i in -1..=1 { circle(-7.0, i as f32 * 5.0, 1.3, c); line(-3.0, i as f32 * 5.0, 8.0, i as f32 * 5.0, c, 1.7); } }
        8 => { if gMute != 0 { ic_speaker_mute(0.0, 0.0, 17.0, c); } else { ic_speaker(-2.0, 0.0, 17.0, c); if gVol > 0.5 || gVol < 0.0 { arc(-0.3, 0.0, 8.6, -42.0, 84.0, c, 1.5); } } }
        9 => ic_search(0.0, 0.0, 17.0, c),
        10 => { ring(0.0, 0.0, 7.0, c, 1.6); circle(0.0, 0.0, 2.6, c); }
        11 => { ring(0.0, 0.0, 3.0, c, 1.6); for k in 0..8 { let an = k as f32 * 0.785398; line(an.cos() * 5.6, an.sin() * 5.6, an.cos() * 8.2, an.sin() * 8.2, c, 2.2); } ring(0.0, 0.0, 6.0, c, 1.6); }
        _ => {}
    }
    rest_g(gs);
}
pub unsafe fn st_draw_player(a: f32, car: f32) {
    if a < 0.01 { return; } let bx = gSt.X0 + 268.0; let bw = 846.0f32; let cy = gSt.Y0 + 912.0 - 120.0 * car; let sy = gSt.Y0 + 812.0 - 118.0 * car;
    st_reg(14, bx - 14.0, cy - 52.0, bw + 28.0, 104.0); let h = st_hv(14);
    if h > 0.01 { fill_rr(bx, cy - 34.0, bw, 68.0, 34.0, st_a(0xA6121116, a * h)); stroke_rr(bx + 0.5, cy - 33.5, bw - 1.0, 67.0, 33.5, st_a(0x30FFFFFF, a * h), 1.0); }
    st_icon(1, 0, bx + 34.0, cy, a, gShuffle == 1); st_icon(2, 1, bx + 86.0, cy, a, false); st_icon(3, 2, bx + 138.0, cy, a, false); st_icon(4, 3, bx + 190.0, cy, a, false); st_icon(5, 4, bx + 242.0, cy, a, gRepeat > 0);
    st_img(if !gArt.is_null() { gArt } else if wall_current_history() { gWallHistory[0].art } else { null_mut() }, bx + 280.0, cy - 23.0, 46.0, 8.0, a);
    let t1: WS = if !gTrack.is_empty() { gTrack.clone() } else { w(WL("Nothing is playing", "Ничего не играет", "当前没有播放内容")) };
    let t2 = if !gArtist.is_empty() && !gAlbum.is_empty() { wcap(&cf!("%ls — %ls", &gArtist, &gAlbum), 540) } else if !gArtist.is_empty() { wcap(&gArtist, 540) } else { w(WL("Start music in any player", "Включите музыку в любом плеере", "在任意播放器中播放音乐")) };
    txt(&t1, bx + 340.0, cy - 25.0, 352.0, 22.0, 15.5, 1, st_a(0xFFFFFFFF, a), 0, 1, 1); txt(&t2, bx + 340.0, cy - 3.0, 352.0, 20.0, 13.0, 0, st_a(0xC0FFFFFF, a), 0, 1, 1);
    { let (lx, lw, ly) = (bx + 340.0, 356.0f32, cy + 23.0); if gMediaDurMs > 0 { st_reg(16, lx - 4.0, ly - 9.0, lw + 8.0, 20.0); } let hh = st_hv(16); let th = 2.6 + 2.4 * hh; fill_rr(lx, ly + 1.3 - th / 2.0, lw, th, th / 2.0, st_a(0x40FFFFFF, a)); let f = if gMediaDurMs > 0 { c01(st_ms() as f32 / gMediaDurMs as f32) } else { 0.0 };
        if f > 0.0 { fill_rr(lx, ly + 1.3 - th / 2.0, lw * f, th, th / 2.0, st_a(0xF0FFFFFF, a)); } if hh > 0.05 && gMediaDurMs > 0 { circle(lx + lw * f, ly + 1.3, 5.0 * hh, st_a(0xFFFFFFFF, a)); }
        if gMediaDurMs > 0 { let ms = st_ms(); txt(&cf!("%d:%02d", ms / 60000, (ms / 1000) % 60), lx - 56.0, ly - 8.0, 50.0, 18.0, 11.0, 0, st_a(0x99FFFFFF, a * hh), 2, 1, 1); txt(&cf!("%d:%02d", gMediaDurMs / 60000, (gMediaDurMs / 1000) % 60), lx + lw + 6.0, ly - 8.0, 50.0, 18.0, 11.0, 0, st_a(0x99FFFFFF, a * hh), 0, 1, 1); } }
    st_icon(6, 5, bx + 722.0, cy, a, false); st_icon(7, 6, bx + 760.0, cy, a, !(gSt.carousel != 0 || gSt.lyricState == 3)); st_icon(8, 7, bx + 796.0, cy, a, gSt.hideList == 0); st_icon(9, 8, bx + 826.0, cy, a, gMute != 0);
    st_icon(10, 9, bx + bw - 150.0, sy, a, false); st_icon(11, 10, bx + bw - 96.0, sy, a, gSt.zen != 0); st_icon(12, 11, bx + bw - 42.0, sy, a, false);
}
/// label above the hovered control, so every button explains itself
pub unsafe fn st_draw_tip() {
    let id = gSt.hot; if id <= 0 || id >= 64 { return; } let h = st_hv(id); if h < 0.15 { return; } let x = gStTipX[id as usize]; let y = gStTipY[id as usize] - 34.0;
    let t: Option<&str> = match id {
        1 => Some(if gShuffle == 1 { WL("Shuffle: on", "Перемешивание: вкл", "随机播放：开") } else { WL("Shuffle", "Перемешать", "随机播放") }),
        2 => Some(WL("Previous", "Назад", "上一首")),
        3 => Some(if gPlaying != 0 { WL("Pause", "Пауза", "暂停") } else { WL("Play", "Играть", "播放") }),
        4 => Some(WL("Next", "Вперёд", "下一首")),
        5 => Some(if gRepeat == 1 { WL("Repeat: track", "Повтор: трек", "循环：单曲") } else if gRepeat == 2 { WL("Repeat: all", "Повтор: все", "循环：全部") } else { WL("Repeat", "Повтор", "循环") }),
        6 => Some(WL("Player and service", "Плеер и сервис", "播放器与服务")),
        7 => Some(if gSt.carousel != 0 || gSt.lyricState == 3 { if gSt.lyricState == 3 { WL("No lyrics for this track", "Текст не найден", "未找到歌词") } else { WL("Show lyrics", "Показать текст", "显示歌词") } } else { WL("Show albums", "Показать альбомы", "显示专辑") }),
        8 => Some(if gSt.hideList != 0 { WL("Show track list", "Показать список", "显示列表") } else { WL("Hide track list", "Скрыть список", "隐藏列表") }),
        9 => Some(WL("Mute · wheel: volume", "Звук · колесо — громкость", "静音 · 滚轮调音量")),
        10 => Some(WL("Search music", "Поиск музыки", "搜索音乐")),
        11 => Some(if gSt.zen != 0 { WL("Show everything", "Показать всё", "显示全部") } else { WL("Clock only", "Только часы", "仅时钟") }),
        12 => Some(WL("Wallpaper settings", "Настройки обоев", "壁纸设置")),
        13 => Some(WL("Refresh picks", "Обновить подборку", "刷新推荐")),
        16 => Some(WL("Seek", "Перемотать", "跳转")),
        _ => None,
    };
    let Some(t) = t else { return }; let tw = txt_w(t, 12.5, 1) + 22.0; fill_rr(x - tw / 2.0, y - 13.0, tw, 26.0, 13.0, st_a(0xE6141418, h)); stroke_rr(x - tw / 2.0 + 0.5, y - 12.5, tw - 1.0, 25.0, 12.5, st_a(0x30FFFFFF, h), 1.0); txt(t, x - tw / 2.0, y - 13.0, tw, 26.0, 12.5, 1, st_a(0xFFFFFFFF, h), 1, 1, 1);
}
