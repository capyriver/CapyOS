// ---- q6.c (3/3): System tab glyphs, wallpaper tab, settings tab, system tab ----

pub unsafe fn gpen(c: ARGB, w: f32) -> *mut GpPen { let mut p = null_mut(); GdipCreatePen1(AC(c), w, UnitWorld, &mut p); GdipSetPenStartCap(p, LineCapRound); GdipSetPenEndCap(p, LineCapRound); GdipSetPenLineJoin(p, LineJoinRound); p }
pub unsafe fn g_stroke(p: *mut GpPath, c: ARGB, w: f32) { let pen = gpen(c, w); if !pen.is_null() { GdipDrawPath(G, pen, p); GdipDeletePen(pen); } }
pub fn amul(c: ARGB, k: f32) -> ARGB { ((((((c >> 24) & 255) as f32 * k + 0.5) as u32) as u8 as ARGB) << 24) | (c & 0xFFFFFF) }
pub unsafe fn g_add(p: *mut GpPath, q: *mut GpPath) { GdipAddPathPath(p, q, 0); GdipDeletePath(q); }
fn g_deg(y: f32, x: f32) -> f32 { y.atan2(x) * 57.2957795 }
fn fmodf(a: f32, b: f32) -> f32 { a % b }
fn g_sweep_via(a0: f32, a1: f32, av: f32) -> f32 { let s = fmodf(a1 - a0 + 720.0, 360.0); let v = fmodf(av - a0 + 720.0, 360.0); if v <= s { s } else { s - 360.0 } }
unsafe fn g_crescent(p: *mut GpPath, ax: f32, ay: f32, R: f32, bx: f32, by: f32, r: f32) {
    let (dx, dy) = (bx - ax, by - ay); let d = (dx * dx + dy * dy).sqrt(); if d < 1e-3 { return; }
    let (ex, ey) = (dx / d, dy / d); let xa = (d * d + R * R - r * r) / (2.0 * d); let hh = R * R - xa * xa; if hh <= 0.0 { return; } let h = hh.sqrt();
    let (mx, my) = (ax + ex * xa, ay + ey * xa); let (p1x, p1y, p2x, p2y) = (mx - ey * h, my + ex * h, mx + ey * h, my - ex * h);
    let (t1, t2, fa) = (g_deg(p1y - ay, p1x - ax), g_deg(p2y - ay, p2x - ax), g_deg(-ey, -ex));
    let (u2, u1) = (g_deg(p2y - by, p2x - bx), g_deg(p1y - by, p1x - bx));
    GdipStartPathFigure(p);
    GdipAddPathArc(p, ax - R, ay - R, 2.0 * R, 2.0 * R, t1, g_sweep_via(t1, t2, fa));
    GdipAddPathArc(p, bx - r, by - r, 2.0 * r, 2.0 * r, u2, g_sweep_via(u2, u1, fa));
    GdipClosePathFigure(p);
}
unsafe fn g_sparkle(p: *mut GpPath, cx: f32, cy: f32, s: f32) {
    let k = s * 0.17; let q = [pf(cx, cy - s), pf(cx + k, cy - k), pf(cx + k, cy - k), pf(cx + s, cy), pf(cx + k, cy + k), pf(cx + k, cy + k), pf(cx, cy + s), pf(cx - k, cy + k), pf(cx - k, cy + k), pf(cx - s, cy), pf(cx - k, cy - k), pf(cx - k, cy - k), pf(cx, cy - s)];
    GdipStartPathFigure(p); GdipAddPathBeziers(p, q.as_ptr(), 13); GdipClosePathFigure(p);
}
unsafe fn g_keyhole(p: *mut GpPath, cx: f32, cy: f32, R: f32, hw: f32, bot: f32) {
    let ph = (hw / R).acos() * 57.2957795;
    GdipStartPathFigure(p);
    GdipAddPathArc(p, cx - R, cy - R, 2.0 * R, 2.0 * R, 180.0 - ph, 180.0 + 2.0 * ph);
    GdipAddPathLine(p, cx + hw, cy + (R * R - hw * hw).sqrt(), cx + hw, bot - hw);
    GdipAddPathArc(p, cx - hw, bot - 2.0 * hw, 2.0 * hw, 2.0 * hw, 0.0, 180.0);
    GdipClosePathFigure(p);
}
unsafe fn new_path(mode: i32) -> *mut GpPath { let mut p = null_mut(); GdipCreatePath(mode, &mut p); p }
/// glyphs are designed on a 24-unit grid around (cx,cy); u = size of one unit in px
pub unsafe fn sys_glyph(i: i32, cx: f32, cy: f32, u: f32, c: ARGB) {
    let mut p: *mut GpPath = null_mut();
    match i {
        0 => { let (a, l, rc) = (7.0 * u, 3.5 * u, 2.3 * u); let (x0, y0, x1, y1) = (cx - a, cy - a, cx + a, cy + a); p = new_path(FillModeWinding);
            GdipStartPathFigure(p); GdipAddPathLine(p, x0, y0 + l, x0, y0 + rc); GdipAddPathArc(p, x0, y0, 2.0 * rc, 2.0 * rc, 180.0, 90.0); GdipAddPathLine(p, x0 + rc, y0, x0 + l, y0);
            GdipStartPathFigure(p); GdipAddPathLine(p, x1 - l, y0, x1 - rc, y0); GdipAddPathArc(p, x1 - 2.0 * rc, y0, 2.0 * rc, 2.0 * rc, 270.0, 90.0); GdipAddPathLine(p, x1, y0 + rc, x1, y0 + l);
            GdipStartPathFigure(p); GdipAddPathLine(p, x1, y1 - l, x1, y1 - rc); GdipAddPathArc(p, x1 - 2.0 * rc, y1 - 2.0 * rc, 2.0 * rc, 2.0 * rc, 0.0, 90.0); GdipAddPathLine(p, x1 - rc, y1, x1 - l, y1);
            GdipStartPathFigure(p); GdipAddPathLine(p, x0 + l, y1, x0 + rc, y1); GdipAddPathArc(p, x0, y1 - 2.0 * rc, 2.0 * rc, 2.0 * rc, 90.0, 90.0); GdipAddPathLine(p, x0, y1 - rc, x0, y1 - l);
            g_stroke(p, c, 1.8 * u); GdipDeletePath(p);
            p = new_path(FillModeWinding); GdipAddPathEllipse(p, cx - 2.7 * u, cy - 2.7 * u, 5.4 * u, 5.4 * u); fill_path(p, c); }
        1 => { let (sr, sy) = (3.8 * u, cy - 3.0 * u); p = new_path(FillModeWinding);
            GdipAddPathLine(p, cx - sr, cy - 0.6 * u, cx - sr, sy); GdipAddPathArc(p, cx - sr, sy - sr, 2.0 * sr, 2.0 * sr, 180.0, 180.0); GdipAddPathLine(p, cx + sr, sy, cx + sr, cy - 0.6 * u);
            g_stroke(p, c, 2.0 * u); GdipDeletePath(p);
            p = new_path(FillModeAlternate); g_add(p, rr_path(cx - 6.4 * u, cy - 1.4 * u, 12.8 * u, 9.4 * u, 2.5 * u));
            g_keyhole(p, cx, cy + 2.4 * u, 1.55 * u, 0.62 * u, cy + 5.5 * u); fill_path(p, c); }
        2 => { p = new_path(FillModeWinding); g_add(p, rr_path(cx - 7.6 * u, cy - 6.8 * u, 15.2 * u, 10.9 * u, 2.3 * u));
            GdipStartPathFigure(p); GdipAddPathLine(p, cx, cy + 4.1 * u, cx, cy + 6.9 * u);
            GdipStartPathFigure(p); GdipAddPathLine(p, cx - 3.7 * u, cy + 6.9 * u, cx + 3.7 * u, cy + 6.9 * u);
            g_stroke(p, c, 1.7 * u); GdipDeletePath(p);
            { let (pr, py) = (2.5 * u, cy - 1.2 * u); p = new_path(FillModeWinding); GdipAddPathArc(p, cx - pr, py - pr, 2.0 * pr, 2.0 * pr, -50.0, 280.0);
              GdipStartPathFigure(p); GdipAddPathLine(p, cx, py - pr - 0.6 * u, cx, py - 0.5 * u); g_stroke(p, c, 1.5 * u); } }
        3 => { p = new_path(FillModeWinding); g_add(p, rr_path(cx - 7.2 * u, cy - 7.4 * u, 14.4 * u, 10.4 * u, 2.3 * u));
            GdipStartPathFigure(p); GdipAddPathLine(p, cx, cy - 4.6 * u, cx, cy + 0.2 * u);
            GdipStartPathFigure(p); GdipAddPathLine(p, cx - 2.7 * u, cy - 2.4 * u, cx, cy + 0.3 * u); GdipAddPathLine(p, cx, cy + 0.3 * u, cx + 2.7 * u, cy - 2.4 * u);
            g_stroke(p, c, 1.7 * u); GdipDeletePath(p);
            p = new_path(FillModeWinding); g_add(p, rr_path(cx - 7.2 * u, cy + 5.0 * u, 14.4 * u, 2.5 * u, 1.25 * u)); fill_path(p, c); }
        4 => { let q = [pf(cx - 7.7 * u, cy + 0.6 * u), pf(cx - 4.3 * u, cy + 0.6 * u), pf(cx - 2.0 * u, cy - 5.8 * u), pf(cx + 1.3 * u, cy + 6.1 * u), pf(cx + 3.6 * u, cy - 1.7 * u), pf(cx + 5.1 * u, cy + 0.6 * u), pf(cx + 7.7 * u, cy + 0.6 * u)];
            p = new_path(FillModeWinding); GdipAddPathLine2(p, q.as_ptr(), 7); g_stroke(p, c, 1.9 * u); }
        5 => { p = new_path(FillModeWinding); g_add(p, rr_path(cx - 7.6 * u, cy - 6.8 * u, 6.8 * u, 4.0 * u, 1.5 * u)); g_add(p, rr_path(cx - 7.6 * u, cy - 5.2 * u, 15.2 * u, 11.8 * u, 2.3 * u));
            fill_path(p, amul(c, 0.58)); GdipDeletePath(p);
            p = new_path(FillModeWinding); g_add(p, rr_path(cx - 7.6 * u, cy - 2.5 * u, 15.2 * u, 9.1 * u, 2.3 * u)); fill_path(p, c); }
        6 => { let mut q: Vec<PointF> = Vec::with_capacity(48); let (ro, ri, to, ti) = (7.6 * u, 5.7 * u, 0.19f32, 0.26f32);
            for k in 0..8 { let a = k as f32 * 0.7853982 - 0.3926991; let b1 = a + 0.7853982 - ti;
                q.push(pf(cx + ri * (a - ti).cos(), cy + ri * (a - ti).sin())); q.push(pf(cx + ro * (a - to).cos(), cy + ro * (a - to).sin()));
                q.push(pf(cx + ro * (a + to).cos(), cy + ro * (a + to).sin())); q.push(pf(cx + ri * (a + ti).cos(), cy + ri * (a + ti).sin()));
                let m1 = (a + ti) * 0.67 + b1 * 0.33; let m2 = (a + ti) * 0.33 + b1 * 0.67; q.push(pf(cx + ri * m1.cos(), cy + ri * m1.sin())); q.push(pf(cx + ri * m2.cos(), cy + ri * m2.sin())); }
            p = new_path(FillModeAlternate); GdipAddPathPolygon(p, q.as_ptr(), q.len() as i32); GdipAddPathEllipse(p, cx - 2.8 * u, cy - 2.8 * u, 5.6 * u, 5.6 * u); fill_path(p, c); }
        7 => { p = new_path(FillModeWinding); g_crescent(p, cx - 1.6 * u, cy + 1.3 * u, 6.5 * u, cx + 1.9 * u, cy - 1.8 * u, 6.0 * u);
            g_sparkle(p, cx + 4.6 * u, cy - 5.3 * u, 2.6 * u); g_sparkle(p, cx + 6.9 * u, cy + 0.5 * u, 1.5 * u); fill_path(p, c); }
        8 => { let hq = [pf(cx - 2.9 * u, cy - 4.6 * u), pf(cx - 2.4 * u, cy - 7.1 * u), pf(cx + 2.4 * u, cy - 7.1 * u), pf(cx + 2.9 * u, cy - 4.6 * u)];
            p = new_path(FillModeWinding); GdipAddPathLine(p, cx - 7.4 * u, cy - 4.5 * u, cx + 7.4 * u, cy - 4.5 * u); GdipStartPathFigure(p); GdipAddPathLine2(p, hq.as_ptr(), 4);
            g_stroke(p, c, 1.7 * u); GdipDeletePath(p);
            { let (t, bt, xt, xb, rb) = (cy - 2.6 * u, cy + 7.6 * u, 6.0 * u, 4.8 * u, 2.3 * u); p = new_path(FillModeAlternate); GdipStartPathFigure(p);
              GdipAddPathLine(p, cx - xt, t, cx + xt, t); GdipAddPathLine(p, cx + xt, t, cx + xb, bt - rb);
              GdipAddPathBezier(p, cx + xb, bt - rb, cx + xb, bt - 0.45 * rb, cx + xb - 0.45 * rb, bt, cx + xb - rb, bt);
              GdipAddPathLine(p, cx + xb - rb, bt, cx - xb + rb, bt);
              GdipAddPathBezier(p, cx - xb + rb, bt, cx - xb + 0.45 * rb, bt, cx - xb, bt - 0.45 * rb, cx - xb, bt - rb);
              GdipClosePathFigure(p);
              for k in -1..=1 { g_add(p, rr_path(cx + k as f32 * 2.75 * u - 0.65 * u, cy - 0.3 * u, 1.3 * u, 5.7 * u, 0.65 * u)); }
              fill_path(p, c); } }
        _ => {}
    }
    if !p.is_null() { GdipDeletePath(p); }
}
/// squircle (superellipse, n~4.8) like modern app icons
pub unsafe fn squircle_path(x: f32, y: f32, s: f32) -> *mut GpPath {
    let a = s * 0.5; let (cx, cy) = (x + a, y + a); let mut q = [pf(0.0, 0.0); 64];
    for k in 0..64 { let t = k as f32 * (6.2831853 / 64.0); let (c, sn) = (t.cos(), t.sin()); q[k] = pf(cx + a * c.abs().powf(0.42).copysign(c), cy + a * sn.abs().powf(0.42).copysign(sn)); }
    let p = new_path(FillModeWinding); GdipAddPathPolygon(p, q.as_ptr(), 64); p
}
pub static SYS_C0: [ARGB; 9] = [0xFF56A8FF, 0xFF8785F6, 0xFFC384F7, 0xFF52D5EA, 0xFF55DE7B, 0xFFFFCD4D, 0xFFA9A9B2, 0xFFFFA64D, 0xFFFF7369];
pub static SYS_C1: [ARGB; 9] = [0xFF0F6FE8, 0xFF5452D8, 0xFF9245DA, 0xFF139FC1, 0xFF1FAB48, 0xFFF29A10, 0xFF6D6D76, 0xFFF26A14, 0xFFDD3328];
pub unsafe fn sys_badge(i: i32, x: f32, y: f32, s: f32, hvv: f32) {
    let (cx, cy) = (x + s / 2.0, y + s / 2.0); let st = save_g();
    if hvv > 0.001 { let k = 1.0 + 0.06 * hvv; GdipTranslateWorldTransform(G, cx, cy, MatrixOrderPrepend); GdipScaleWorldTransform(G, k, k, MatrixOrderPrepend); GdipTranslateWorldTransform(G, -cx, -cy, MatrixOrderPrepend); }
    let sq = squircle_path(x, y, s);
    { let a = pf(0.0, y); let b = pf(0.0, y + s); let mut lg = null_mut(); GdipCreateLineBrush(&a, &b, AC(SYS_C0[i as usize]), AC(SYS_C1[i as usize]), WrapModeTileFlipXY, &mut lg); if !lg.is_null() { GdipFillPath(G, lg as *mut GpBrush, sq); GdipDeleteBrush(lg as *mut GpBrush); } }
    { let a = pf(0.0, y); let b = pf(0.0, y + s); let mut lg = null_mut(); GdipCreateLineBrush(&a, &b, AC(0x30FFFFFF), 0x00FFFFFF, WrapModeTileFlipXY, &mut lg);
      if !lg.is_null() { let bc = [AC(0x30FFFFFF), 0x00FFFFFF, 0x00FFFFFF]; let bp = [0.0f32, 0.55, 1.0]; GdipSetLinePresetBlend(lg, bc.as_ptr(), bp.as_ptr(), 3); GdipFillPath(G, lg as *mut GpBrush, sq); GdipDeleteBrush(lg as *mut GpBrush); } }
    { let mut pen = null_mut(); GdipCreatePen1(AC(0x26FFFFFF), 1.0, UnitPixel, &mut pen); if !pen.is_null() { GdipDrawPath(G, pen, sq); GdipDeletePen(pen); } }
    GdipDeletePath(sq);
    { let u = s / 24.0; if hvv > 0.001 { let hp = squircle_path(x, y, s); fill_path(hp, amul(0x1AFFFFFF, hvv)); GdipDeletePath(hp); }
      sys_glyph(i, cx, cy + 0.6 * u, u, 0x2E000000); sys_glyph(i, cx, cy, u, 0xFFFFFFFF); }
    rest_g(st);
}

pub static mut tab_wall_tblur: f32 = 1.0; pub static mut tab_wall_tcar: f32 = 0.0; pub static mut tab_wall_tlist: f32 = 0.0;
/// The desktop scene is opt-in and leaves the real Windows wallpaper intact.
pub unsafe fn tab_wall() {
    if gRgbOpen != 0 { tab_rgb(); return; }
    { let k = 1.0 - (-gUiDt * 16.0).exp(); let gc = if gSt.carousel != 0 { 1.0 } else { 0.0 }; let gl = if gSt.hideList != 0 { 1.0 } else { 0.0 }; tab_wall_tcar += (gc - tab_wall_tcar) * k; tab_wall_tlist += (gl - tab_wall_tlist) * k; let gb = if gStBlur != 0 { 1.0 } else { 0.0 }; tab_wall_tblur += (gb - tab_wall_tblur) * k; if (gb - tab_wall_tblur).abs() > 0.003 { gSysAnim = 1; } else { tab_wall_tblur = gb; } if (gc - tab_wall_tcar).abs() > 0.003 || (gl - tab_wall_tlist).abs() > 0.003 { gSysAnim = 1; } else { tab_wall_tcar = gc; tab_wall_tlist = gl; } }
    fill_rr(24.0, 124.0, 336.0, 302.0, 20.0, C_CARD); stroke_rr(24.5, 124.5, 335.0, 301.0, 20.0, 0x0EFFFFFF, 1.0);
    txt(WL("Live desktop", "Живые обои", "动态桌面"), 42.0, 138.0, 300.0, 26.0, 17.0, 1, C_TXT, 0, 1, 1);
    circle(47.0, 176.0, 4.0, if gWall.enabled != 0 { C_GREEN } else { C_TXT3 });
    txt(if gWall.enabled != 0 { WL("Running · look at your desktop", "Работает · посмотрите на рабочий стол", "运行中 · 请查看桌面") } else { WL("Off", "Выключено", "已关闭") }, 57.0, 166.0, 290.0, 20.0, 12.0, 0, if gWall.enabled != 0 { C_TXT2 } else { C_TXT3 }, 0, 1, 1);
    txt(WL("BACKGROUND", "ФОН", "背景"), 42.0, 194.0, 300.0, 18.0, 10.5, 1, C_TXT3, 0, 1, 1);
    fill_rr(40.0, 214.0, 304.0, 36.0, 18.0, C_CARD2);
    chip(ID_WALL_ALBUM, 43.0, 217.0, 98.0, 30.0, WL("Wallpaper", "Обои", "壁纸"), (gWall.mode == 0) as i32);
    chip(ID_WALL_AUTO, 143.0, 217.0, 98.0, 30.0, WL("Cover", "Обложка", "封面"), (gWall.mode == 2) as i32);
    chip(ID_WALL_VIDEO, 243.0, 217.0, 98.0, 30.0, WL("Photo or video", "Фото или видео", "照片或视频"), (gWall.mode == 1) as i32);
    button(ID_WALL_FILE, 40.0, 260.0, 304.0, 34.0, WL("Choose photo or video…", "Выбрать фото или видео…", "选择照片或视频…"), 0);
    let status: WS = if gWall.mode == 1 { if !gWall.path.is_empty() { let p = &gWall.path; let i = p.iter().rposition(|&c| c == '\\' as u16 || c == '/' as u16).map(|i| i + 1).unwrap_or(0); p[i..].to_vec() } else { w(WL("No file chosen", "Файл не выбран", "未选择文件")) } }
        else if gWall.mode == 2 { w(WL("The album cover of the playing song", "Обложка играющей песни", "正在播放歌曲的封面")) } else { w(WL("Your Windows wallpaper, as it is", "Ваши обои Windows как есть", "您的 Windows 壁纸")) };
    txt(&status, 42.0, 300.0, 300.0, 18.0, 11.5, 0, C_TXT2, 0, 1, 1);
    txt(WL("A clock, a mini-player and lyrics over your desktop. Your Windows wallpaper is not changed.", "Часы, мини-плеер и субтитры поверх рабочего стола. Обои Windows не меняются.", "桌面上的时钟、迷你播放器和歌词。不会更改 Windows 壁纸。"), 42.0, 322.0, 300.0, 44.0, 10.5, 0, C_TXT3, 0, 0, 0);
    button(ID_WALL_ON, 40.0, 374.0, 304.0, 40.0, if gWall.enabled != 0 { WL("Turn off", "Выключить", "关闭") } else { WL("Enable on desktop", "Включить на рабочем столе", "在桌面启用") }, (gWall.enabled == 0) as i32);
    fill_rr(372.0, 124.0, 324.0, 302.0, 20.0, C_CARD); stroke_rr(372.5, 124.5, 323.0, 301.0, 20.0, 0x0EFFFFFF, 1.0);
    txt(WL("Glow & scene", "Подсветка и сцена", "灯光与场景"), 390.0, 138.0, 290.0, 26.0, 17.0, 1, C_TXT, 0, 1, 1);
    txt(WL("EDGE LIGHT", "ПОДСВЕТКА КРАЁВ", "边缘灯光"), 390.0, 170.0, 290.0, 18.0, 10.5, 1, C_TXT3, 0, 1, 1);
    fill_rr(388.0, 190.0, 292.0, 36.0, 18.0, C_CARD2);
    chip(ID_RGB_MUSIC, 391.0, 193.0, 71.0, 30.0, WL("Music", "Музыка", "音乐"), (gEdgeMode == 3) as i32);
    chip(ID_RGB_AUTO, 463.0, 193.0, 71.0, 30.0, "RGB", (gEdgeMode == 1) as i32);
    chip(ID_RGB_FIXED, 535.0, 193.0, 71.0, 30.0, WL("Color", "Цвет", "颜色"), (gEdgeMode == 2) as i32);
    chip(ID_RGB_OFF, 607.0, 193.0, 70.0, 30.0, WL("Off", "Выкл", "关闭"), (gEdgeMode == 0) as i32);
    { const SML: [&str; 3] = ["S", "M", "L"]; let gw = cf!("%ls %ls", WL("Glow", "Свечение", "光晕"), SML[(gEdgeWidth % 3) as usize]); let bw = cf!("%ls %ls", WL("Bright", "Яркость", "亮度"), SML[(gEdgePower % 3) as usize]);
      button(ID_RGB_PICK, 388.0, 234.0, 92.0, 32.0, WL("Color…", "Цвет…", "颜色…"), 0); button(ID_RGB_WIDTH, 486.0, 234.0, 96.0, 32.0, &gw, 0); button(ID_RGB_POWER, 588.0, 234.0, 92.0, 32.0, &bw, 0);
      if gEdgeMode == 2 { circle(398.0, 250.0, 4.0, 0xFF000000 | gEdgeColor); } }
    { let t = hv(ID_ST_LYR); reg(ID_ST_LYR, 388.0, 280.0, 292.0, 40.0); fill_rr(388.0, 280.0, 292.0, 40.0, 12.0, lerpc(C_CARD, C_CARD2, t));
      txt(WL("Lyrics style", "Стиль субтитров", "歌词样式"), 402.0, 280.0, 200.0, 40.0, 12.5, 0, C_TXT, 0, 1, 1); txt(&format!("{} / {}  \u{203A}", gLyrStyle + 1, LYR_STYLES), 560.0, 280.0, 106.0, 40.0, 12.5, 1, C_TXT2, 2, 1, 1); }
    toggle(ID_ST_AUTO, 388.0, 326.0, 292.0, 40.0, UI(146), optAuto as f32);
    toggle(ID_ST_BLUR, 388.0, 372.0, 292.0, 40.0, WL("Blur the background", "Размывать фон", "模糊背景"), tab_wall_tblur);
}
pub unsafe fn tab_set() {
    { let (x, y, w, h) = (24.0f32, 128.0f32, 670.0f32, 38.0f32); fill_rr(x, y, w, h, 14.0, C_CARD); stroke_rr(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 14.0, 0x14FFFFFF, 1.0);
      txt("CapyOS 5.0.0.0 · Ultra", x + 14.0, y + 3.0, 300.0, 18.0, 12.5, 1, C_TXT, 0, 1, 1);
      txt(WL("All features unlocked · open source", "Все функции доступны · открытый код", "全部功能已开放 · 开源"), x + 14.0, y + 19.0, 500.0, 16.0, 10.5, 1, C_TXT3, 0, 1, 1); }
    txt(WL("INTERFACE LANGUAGE", "ЯЗЫК ИНТЕРФЕЙСА", "界面语言"), 26.0, 170.0, 400.0, 18.0, 10.5, 1, C_TXT3, 0, 1, 1);
    for i in 0..NUI { let (x, y, w, h) = (24.0 + (i % 5) as f32 * 134.4, 190.0 + (i / 5) as f32 * 35.0, 128.0f32, 31.0f32); reg(ID_SET_LANG0 + i, x, y, w, h); let t = hv(ID_SET_LANG0 + i); let sel = gUiLang == i;
        fill_rr(x, y, w, h, 12.0, if sel { lerpc(C_CARD, gAcc, 0.18) } else { lerpc(C_CARD, C_CARD2, t) });
        if sel { stroke_rr(x + 0.75, y + 0.75, w - 1.5, h - 1.5, 12.0, acc_a(0xD0), 1.5); } else { stroke_rr(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 12.0, lerpc(0x10FFFFFF, 0x24FFFFFF, t), 1.0); }
        let fs = if i == 2 { 4 } else if i == 13 { 6 } else if i == 14 { 7 } else { 1 };
        txt(UI_LANG_NAME[i as usize], x + 12.0, y + 0.0, w - 40.0, 20.0, 13.0, fs, C_TXT, 0, 1, 1); txt(UI_LANG_EN[i as usize], x + 12.0, y + 17.0, w - 40.0, 15.0, 10.0, 0, C_TXT3, 0, 1, 1);
        let (cx, cy) = (x + w - 18.0, y + h / 2.0); if sel { circle(cx, cy, 8.0, gAcc); ic_check(cx, cy, 7.0, acc_ink()); } else { ring(cx, cy, 7.0, lerpc(0x30FFFFFF, 0x70FFFFFF, t), 1.3); } }
    txt(WL("ISLAND DISPLAY", "ВИД ОСТРОВКА", "灵动岛样式"), 26.0, 298.0, 400.0, 18.0, 10.5, 1, C_TXT3, 0, 1, 1);
    for i in 0..2 { let (x, y, w, h) = (24.0 + i as f32 * 340.0, 316.0f32, 332.0f32, 52.0f32); reg(ID_SET_ISL0 + i, x, y, w, h); let t = hv(ID_SET_ISL0 + i); let sel = gIslandMode == i;
        fill_rr(x, y, w, h, 18.0, if sel { lerpc(C_CARD, gAcc, 0.12) } else { lerpc(C_CARD, C_CARD2, t) });
        if sel { stroke_rr(x + 0.75, y + 0.75, w - 1.5, h - 1.5, 18.0, acc_a(0xD0), 1.5); } else { stroke_rr(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 18.0, lerpc(0x10FFFFFF, 0x24FFFFFF, t), 1.0); }
        let (px, py, pw, ph) = (x + 8.0, y + 7.0, 72.0f32, 38.0f32); fill_grad_rr(px, py, pw, ph, 12.0, lerpc(0xFF1B1B26, gAcc, 0.30), 0xFF0E0E13); stroke_rr(px + 0.5, py + 0.5, pw - 1.0, ph - 1.0, 12.0, 0x18FFFFFF, 1.0);
        let live = sel || t > 0.01; let e = if live { 0.5 + 0.5 * (now() as f32 * 0.0028 + i as f32 * 1.3).sin() } else { 0.15 }; if live { gSysAnim = 1; }
        let (pwid, phh) = (26.0 + 28.0 * e, 8.0 + 9.0 * e); let rr2 = if phh / 2.0 < 8.0 { phh / 2.0 } else { 8.0 + (phh - 14.0) * 0.3 };
        let gs = save_g(); clip_rect(px, py, pw, ph);
        if i == 0 { fill_rr(px + pw / 2.0 - pwid / 2.0, py - 10.0, pwid, phh + 10.0, 6.0, 0xFF000000); }
        else { fill_rr(px + pw / 2.0 - pwid / 2.0, py + 5.0, pwid, phh, rr2, 0xFF000000); stroke_rr(px + pw / 2.0 - pwid / 2.0 + 0.5, py + 5.5, pwid - 1.0, phh - 1.0, rr2, 0x22FFFFFF, 1.0); }
        rest_g(gs);
        txt(if i != 0 { WL("Dynamic Island", "Островок", "灵动岛") } else { WL("Notch", "Шторка", "刘海") }, x + 94.0, y + 4.0, w - 130.0, 20.0, 13.0, 1, C_TXT, 0, 1, 1);
        txt(if i != 0 { WL("Like iPhone 14 and newer: a floating capsule with a gap from the edge", "Как на iPhone 14 и новее: плавающая капсула с отступом от края", "像 iPhone 14 及更新机型：与边缘有间距的悬浮胶囊") } else { WL("Like iPhone 13: attached to the screen edge, unfolds from it", "Как на iPhone 13: прикреплена к краю экрана и раскрывается из него", "像 iPhone 13：贴住屏幕边缘并从中展开") }, x + 94.0, y + 23.0, w - 104.0, 28.0, 10.0, 0, C_TXT2, 0, 0, 0);
        let (cx, cy) = (x + w - 20.0, y + 15.0); if sel { circle(cx, cy, 9.0, gAcc); ic_check(cx, cy, 8.0, acc_ink()); } else { ring(cx, cy, 8.0, lerpc(0x40FFFFFF, 0x80FFFFFF, t), 1.5); } }
    nf_settings(371.0);
}
pub static mut tab_sys_hv: [f32; 9] = [0.0; 9];
pub unsafe fn tab_sys() {
    const T: [&str; 9] = ["Скриншот", "Блокировка", "Выключить экран", "Свернуть всё", "Диспетчер задач", "Проводник", "Параметры", "Ночной свет", "Корзина"];
    const SB: [&str; 9] = ["Win+Shift+S", "Win+L", "Монитор в сон", "Рабочий стол", "Процессы", "Файлы", "Windows", "Настройки экрана", "Очистить"];
    let sa0 = gA; let fe = c01(spFade.x); let ka = 1.0 - (-gUiDt * 22.0).exp();
    for i in 0..9 { let x = 24.0 + (i % 3) as f32 * 227.0; let mut y = 124.0 + (i / 3) as f32 * 62.0; let (w, h) = (218.0f32, 54.0f32); let hot = reg(ID_SYS0 + i, x, y, w, h);
        { let hvv = &mut tab_sys_hv[i as usize]; let tg = if hot { 1.0 } else { 0.0 }; *hvv += (tg - *hvv) * ka; if (tg - *hvv).abs() > 0.004 { gSysAnim = 1; } else { *hvv = tg; } }
        { let mut st = c01((fe - (i % 3 + i / 3) as f32 * 0.09) / 0.64); st = 1.0 - (1.0 - st) * (1.0 - st) * (1.0 - st); if st < 1.0 { gSysAnim = 1; } gA = sa0 * st; y += (1.0 - st) * 14.0; }
        let hvv = tab_sys_hv[i as usize];
        fill_rr(x, y, w, h, 16.0, lerpc(glass_map(C_CARD), glass_map(C_CARD2), hvv));
        sys_badge(i, x + 12.0, y + 10.0, 34.0, hvv);
        txt(ui_lookup(T[i as usize]), x + 58.0, y + 8.0, w - 64.0, 20.0, 13.0, 1, C_TXT, 0, 1, 1); txt(ui_lookup(SB[i as usize]), x + 58.0, y + 27.0, w - 64.0, 18.0, 12.0, 0, C_TXT2, 0, 1, 1); }
    gA = sa0;
    fill_rr(24.0, 310.0, 330.0, 40.0, 14.0, C_CARD);
    { let hm = reg(ID_VOL_MUTE, 30.0, 314.0, 32.0, 32.0); if hm { circle(46.0, 330.0, 14.0, C_CARD2); } if gMute != 0 { ic_speaker_mute(46.0, 330.0, 14.0, C_TXT); } else { ic_speaker(46.0, 330.0, 14.0, C_TXT2); }
      let v = if gVol < 0.0 { 0.5 } else if gMute != 0 { 0.0 } else { gVol }; draw_slider(ID_VOL_SYS, 72.0, 330.0, 224.0, v, 0); txt(&cf!("%d%%", (v * 100.0 + 0.5) as i32), 300.0, 310.0, 46.0, 40.0, 12.0, 1, C_TXT2, 2, 1, 1); }
    fill_rr(366.0, 310.0, 330.0, 40.0, 14.0, C_CARD); txt(UI(109), 378.0, 310.0, 60.0, 40.0, 12.5, 1, C_TXT, 0, 1, 1);
    { const GN: [&str; 4] = ["Нет", "Лёгкое", "Среднее", "Сильное"]; for i in 0..4 { chip(ID_GLASS0 + i, 434.0 + i as f32 * 65.0, 316.0, 63.0, 28.0, ui_lookup(GN[i as usize]), (gGlass == i) as i32); } }
    toggle(ID_TOG0, 24.0, 358.0, 150.0, 40.0, UI(114), spTog[0].x);
    toggle(ID_TOG0 + 1, 178.0, 358.0, 186.0, 40.0, UI(115), spTog[1].x);
    toggle(ID_TOG0 + 2, 368.0, 358.0, 166.0, 40.0, UI(116), spTog[2].x);
    { const TN: [&str; 4] = ["Тон: чёрный", "Тон: синий", "Тон: тёплый", "Тон: графит"]; const TC: [ARGB; 4] = [0xFF000000, 0xFF2A3A66, 0xFF6A4424, 0xFF4A4A4E];
      let ht = reg(ID_GLASST, 538.0, 358.0, 158.0, 40.0); fill_rr(538.0, 358.0, 158.0, 40.0, 12.0, if ht { C_CARD2 } else { C_CARD }); circle(560.0, 378.0, 9.0, TC[gGlassTint as usize]); ring(560.0, 378.0, 9.0, 0x55FFFFFF, 1.0); txt(ui_lookup(TN[gGlassTint as usize]), 577.0, 358.0, 115.0, 40.0, 12.5, 1, C_TXT, 0, 1, 1); }
    if gHasCam > 0 { toggle(ID_FACE, 24.0, 403.0, 330.0, 32.0, UI(121), spTog[6].x);
        let hh = reg(ID_HELLO, 366.0, 403.0, 330.0, 32.0); fill_rr(366.0, 403.0, 330.0, 32.0, 12.0, if hh { C_CARD2 } else { C_CARD }); txt(UI(122), 380.0, 403.0, 302.0, 32.0, 12.5, 0, C_TXT, 0, 1, 1); }
    else { txt(UI(123), 24.0, 402.0, 672.0, 18.0, 12.0, 0, C_TXT3, 1, 1, 1); }
}
