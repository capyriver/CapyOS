// ---- q2.c: drawing helpers, vector icons, widgets, rich text editor ----

impl Ed { #[inline] pub fn n(&self) -> i32 { self.b.len() as i32 } }

pub unsafe fn AC(c: ARGB) -> ARGB { let mut a = ((c >> 24) & 255) as f32 * gA; if a > 255.0 { a = 255.0; } if a < 0.0 { a = 0.0; } (c & 0xFFFFFF) | (((a + 0.5) as ARGB) << 24) }
pub fn lerpc(a: ARGB, b: ARGB, t: f32) -> ARGB { let mut r: ARGB = 0; let mut s = 0; while s < 32 { let x = ((a >> s) & 255) as f32 * (1.0 - t) + ((b >> s) & 255) as f32 * t; r |= (((x + 0.5) as ARGB) & 255) << s; s += 8; } r }
pub unsafe fn glass_bg() -> ARGB { const AL: [u8; 4] = [255, 228, 192, 150]; let a = AL[(gGlass & 3) as usize]; let tint: ARGB = if gGlassTint == 1 { 0x0E1424 } else if gGlassTint == 2 { 0x24180E } else if gGlassTint == 3 { 0x1C1C1E } else { 0 }; ((a as ARGB) << 24) | tint }
pub unsafe fn reg(id: i32, x: f32, y: f32, w: f32, h: f32) -> bool {
    if gNH < 400 && gA > 0.4 { gHits[gNH as usize] = Hit { id, x: x + gOX, y: y + gOY, w, h }; gNH += 1; }
    let hot = gHot == id;
    if id > 0 && id < 800 { let t = if hot { 1.0 } else { 0.0 }; let v = gHv[id as usize]; if (t - v).abs() > 0.004 { gHv[id as usize] = v + (t - v) * (1.0 - (-gUiDt * if hot { 30.0 } else { 45.0 }).exp()); gSysAnim = 1; } else { gHv[id as usize] = t; } }
    hot
}
pub unsafe fn hv(id: i32) -> f32 { if id > 0 && id < 800 { gHv[id as usize] } else { 0.0 } }
pub unsafe fn acc_a(a: i32) -> ARGB { (gAcc & 0xFFFFFF) | (((a & 255) as ARGB) << 24) }
pub unsafe fn acc_ink() -> ARGB { let r = ((gAcc >> 16) & 255) as f32; let g = ((gAcc >> 8) & 255) as f32; let b = (gAcc & 255) as f32; if 0.299 * r + 0.587 * g + 0.114 * b > 168.0 { 0xFF111114 } else { 0xFFFFFFFF } }
pub unsafe fn hit_find(id: i32) -> Option<Hit> { let mut i = gNH - 1; while i >= 0 { if gHits[i as usize].id == id { return Some(gHits[i as usize]); } i -= 1; } None }
pub unsafe fn hit_at(x: f32, y: f32) -> i32 { let mut i = gNH - 1; while i >= 0 { let h = &gHits[i as usize]; if x >= h.x && x < h.x + h.w && y >= h.y && y < h.y + h.h { return h.id; } i -= 1; } 0 }
pub unsafe fn rr_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut GpPath {
    let mut p = null_mut(); GdipCreatePath(FillModeAlternate, &mut p);
    let mut r = r; if r > w / 2.0 { r = w / 2.0; } if r > h / 2.0 { r = h / 2.0; } let d = r * 2.0;
    if d < 0.5 { GdipAddPathRectangle(p, x, y, w, h); return p; }
    GdipAddPathArc(p, x, y, d, d, 180.0, 90.0); GdipAddPathArc(p, x + w - d, y, d, d, 270.0, 90.0);
    GdipAddPathArc(p, x + w - d, y + h - d, d, d, 0.0, 90.0); GdipAddPathArc(p, x, y + h - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(p); p
}
pub unsafe fn fill_path(p: *mut GpPath, c: ARGB) { let mut b = null_mut(); GdipCreateSolidFill(AC(c), &mut b); GdipFillPath(G, b as *mut GpBrush, p); GdipDeleteBrush(b as *mut GpBrush); }
pub unsafe fn glass_map(c: ARGB) -> ARGB { if gGlassActive == 0 { return c; } match c { C_CARD => 0x24FFFFFF, C_CARD2 => 0x36FFFFFF, C_CARD3 => 0x4AFFFFFF, 0xFF242426 => 0x2CFFFFFF, 0xFF39393D => 0x40FFFFFF, _ => c } }
pub unsafe fn fill_rr(x: f32, y: f32, w: f32, h: f32, r: f32, c: ARGB) { if w <= 0.0 || h <= 0.0 { return; } let p = rr_path(x, y, w, h, r); fill_path(p, glass_map(c)); GdipDeletePath(p); }
pub unsafe fn stroke_rr(x: f32, y: f32, w: f32, h: f32, r: f32, c: ARGB, pw: f32) { let p = rr_path(x, y, w, h, r); let mut pen = null_mut(); GdipCreatePen1(AC(c), pw, UnitPixel, &mut pen); GdipDrawPath(G, pen, p); GdipDeletePen(pen); GdipDeletePath(p); }
pub unsafe fn fill_grad_rr(x: f32, y: f32, w: f32, h: f32, r: f32, c1: ARGB, c2: ARGB) {
    if w <= 0.0 || h <= 0.0 { return; } let p = rr_path(x, y, w, h, r); let a = PointF { X: x, Y: y }; let b = PointF { X: x + w, Y: y + h }; let mut lg = null_mut();
    if GdipCreateLineBrush(&a, &b, AC(c1), AC(c2), WrapModeTileFlipXY, &mut lg) == 0 { GdipFillPath(G, lg as *mut GpBrush, p); GdipDeleteBrush(lg as *mut GpBrush); } GdipDeletePath(p);
}
pub unsafe fn circle(cx: f32, cy: f32, r: f32, c: ARGB) { let mut b = null_mut(); GdipCreateSolidFill(AC(glass_map(c)), &mut b); GdipFillEllipse(G, b as *mut GpBrush, cx - r, cy - r, 2.0 * r, 2.0 * r); GdipDeleteBrush(b as *mut GpBrush); }
pub unsafe fn ring(cx: f32, cy: f32, r: f32, c: ARGB, pw: f32) { let mut p = null_mut(); GdipCreatePen1(AC(c), pw, UnitPixel, &mut p); GdipDrawEllipse(G, p, cx - r, cy - r, 2.0 * r, 2.0 * r); GdipDeletePen(p); }
pub unsafe fn line(x1: f32, y1: f32, x2: f32, y2: f32, c: ARGB, pw: f32) { let mut p = null_mut(); GdipCreatePen1(AC(c), pw, UnitPixel, &mut p); GdipSetPenStartCap(p, LineCapRound); GdipSetPenEndCap(p, LineCapRound); GdipDrawLine(G, p, x1, y1, x2, y2); GdipDeletePen(p); }
pub unsafe fn arc(cx: f32, cy: f32, r: f32, a0: f32, sw: f32, c: ARGB, pw: f32) { if sw.abs() < 0.1 { return; } let mut p = null_mut(); GdipCreatePen1(AC(c), pw, UnitPixel, &mut p); GdipSetPenStartCap(p, LineCapRound); GdipSetPenEndCap(p, LineCapRound); GdipDrawArc(G, p, cx - r, cy - r, 2.0 * r, 2.0 * r, a0, sw); GdipDeletePen(p); }
pub unsafe fn poly(pts: &[PointF], c: ARGB) { let mut p = null_mut(); GdipCreatePath(FillModeAlternate, &mut p); GdipAddPathPolygon(p, pts.as_ptr(), pts.len() as i32); fill_path(p, c); GdipDeletePath(p); }
pub fn pf(x: f32, y: f32) -> PointF { PointF { X: x, Y: y } }
pub struct ImgC { pub src: *mut GpBitmap, pub w: i32, pub h: i32, pub bmp: *mut GpBitmap, pub used: u32 }
pub static mut gImgC: Vec<ImgC> = Vec::new();
/// pre-scaled copy of an image at its on-screen pixel size (12 most recent kept; dropped when the source image is replaced)
pub unsafe fn img_scaled(b: *mut GpBitmap, w: f32, h: f32) -> *mut GpBitmap {
    let (pw, ph) = ((w * S).round() as i32, (h * S).round() as i32); if pw <= 0 || ph <= 0 || pw > 1600 || ph > 1600 { return null_mut(); }
    let n = now();
    for c in gImgC.iter_mut() { if c.src == b && c.w == pw && c.h == ph { c.used = n; return c.bmp; } }
    let (mut iw, mut ih) = (0u32, 0u32); GdipGetImageWidth(b as *mut GpImage, &mut iw); GdipGetImageHeight(b as *mut GpImage, &mut ih); if iw == 0 || ih == 0 { return null_mut(); }
    let mut d = null_mut(); if GdipCreateBitmapFromScan0(pw, ph, 0, PixelFormat32bppPARGB, null_mut(), &mut d) != 0 || d.is_null() { return null_mut(); }
    let mut g = null_mut(); if GdipGetImageGraphicsContext(d as *mut GpImage, &mut g) != 0 { dispose_img(d as *mut GpImage); return null_mut(); }
    GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); GdipGraphicsClear(g, 0);
    GdipDrawImageRectRectI(g, b as *mut GpImage, 0, 0, pw, ph, 0, 0, iw as i32, ih as i32, UnitPixel, null_mut(), 0, null_mut()); GdipDeleteGraphics(g);
    if gImgC.len() >= 12 { let (mut oi, mut ou) = (0usize, u32::MAX); for (i, c) in gImgC.iter().enumerate() { if c.used < ou { ou = c.used; oi = i; } } let c = gImgC.remove(oi); GdipDisposeImage(c.bmp as *mut GpImage); }
    gImgC.push(ImgC { src: b, w: pw, h: ph, bmp: d, used: n }); d
}
/// call before an image passed to image_rr is disposed
/// every image is freed through here, so a pre-scaled copy can never outlive (or be mistaken for) its source
pub unsafe fn dispose_img(p: *mut GpImage) -> windows_sys::Win32::Graphics::GdiPlus::Status { if !p.is_null() && !gImgC.is_empty() { img_forget(p as *mut GpBitmap); } GdipDisposeImage(p) }
pub unsafe fn img_forget(b: *mut GpBitmap) { gImgC.retain(|c| { if c.src == b { GdipDisposeImage(c.bmp as *mut GpImage); false } else { true } }); }
pub unsafe fn image_rr(b: *mut GpBitmap, x: f32, y: f32, w: f32, h: f32, r: f32) {
    if b.is_null() { return; } let mut st: u32 = 0; GdipSaveGraphics(G, &mut st); let p = rr_path(x, y, w, h, r); GdipSetClipPath(G, p, CombineModeIntersect); GdipDeletePath(p);
    let mut ia = null_mut();
    if gA < 0.99 { let mut cm = ColorMatrix { m: [0.0; 25] }; cm.m[0] = 1.0; cm.m[6] = 1.0; cm.m[12] = 1.0; cm.m[18] = gA; cm.m[24] = 1.0; GdipCreateImageAttributes(&mut ia); GdipSetImageAttributesColorMatrix(ia, ColorAdjustTypeDefault, 1, &cm, null(), ColorMatrixFlagsDefault); }
    let (mut iw, mut ih) = (0u32, 0u32); GdipGetImageWidth(b as *mut GpImage, &mut iw); GdipGetImageHeight(b as *mut GpImage, &mut ih);
    let scaled = if ia.is_null() { img_scaled(b, w, h) } else { null_mut() };
    if !scaled.is_null() { GdipSetInterpolationMode(G, InterpolationModeNearestNeighbor); GdipDrawImageRect(G, scaled as *mut GpImage, x, y, w, h); }
    else { GdipSetInterpolationMode(G, InterpolationModeHighQualityBicubic);
    GdipDrawImageRectRect(G, b as *mut GpImage, x, y, w, h, 0.0, 0.0, iw as f32, ih as f32, UnitPixel, ia, 0, null_mut()); }
    if !ia.is_null() { GdipDisposeImageAttributes(ia); } GdipRestoreGraphics(G, st);
}

#[derive(Clone, Copy)] pub struct FC { pub sz: f32, pub st: i32, pub lang: i32, pub f: *mut GpFont }
pub static mut gFC: Vec<FC> = Vec::new();
/// st: 0 regular, 1 semibold, 2 symbol, 3 light; 4/5 Chinese, 6 Japanese, 7 Korean
pub unsafe fn font(sz: f32, st: i32) -> *mut GpFont {
    for fc in gFC.iter() { if fc.sz == sz && fc.st == st && fc.lang == gUiLang { return fc.f; } }
    let mut f = null_mut();
    let mut fam = if st == 1 { famSemi } else if st == 2 { famSym } else if st == 3 { famLight } else if st >= 6 { if st == 6 { famJa } else { famKo } } else if st >= 4 { famCn } else { famUI };
    if st < 4 && st != 2 { if gUiLang == 2 && !famCn.is_null() { fam = famCn; } else if gUiLang == 13 && !famJa.is_null() { fam = famJa; } else if gUiLang == 14 && !famKo.is_null() { fam = famKo; } }
    let style = if (st == 1 || st == 4 || st == 6 || st == 7) && (fam == famUI || fam == famCn || fam == famJa || fam == famKo) { FontStyleBold } else { FontStyleRegular };
    GdipCreateFont(fam, sz, style, UnitPixel, &mut f);
    if gFC.len() < 192 { gFC.push(FC { sz, st, lang: gUiLang, f }); } f
}
/// fl: 1 nowrap
pub unsafe fn txt<T: AsW + ?Sized>(s: &T, x: f32, y: f32, w: f32, h: f32, sz: f32, st: i32, c: ARGB, al: i32, val: i32, fl: i32) {
    let s = s.as_w(); if s.is_empty() || gA < 0.01 { return; }
    let c = if gGlassActive != 0 && c == C_TXT3 { 0xFFB4B4C0 } else { c };   // dim text is too faint on glass
    GdipSetStringFormatAlign(gFmt, if al == 0 { StringAlignmentNear } else if al == 1 { StringAlignmentCenter } else { StringAlignmentFar });
    GdipSetStringFormatLineAlign(gFmt, if val == 0 { StringAlignmentNear } else if val == 1 { StringAlignmentCenter } else { StringAlignmentFar });
    GdipSetStringFormatFlags(gFmt, (if fl & 1 != 0 { StringFormatFlagsNoWrap } else { 0 }) | StringFormatFlagsMeasureTrailingSpaces | StringFormatFlagsLineLimit);
    // a box lower than the font's line height makes GDI+ drop the whole line (line-limit flag): grow it around its centre
    let hmin = sz * 1.42; let (y, h) = if h < hmin { (if val == 1 { y - (hmin - h) / 2.0 } else if val == 2 { y - (hmin - h) } else { y }, hmin) } else { (y, h) };
    let r = RectF { X: x, Y: y, Width: w, Height: h }; let mut b = null_mut(); GdipCreateSolidFill(AC(c), &mut b);
    // GDI+ silently drops ClearType/grid-fitted text above ~90 px (high-DPI screens, 4K renders): draw big text with plain antialiasing
    let big = sz * S >= 60.0; let mut old = 0; if big { GdipGetTextRenderingHint(G, &mut old); GdipSetTextRenderingHint(G, TextRenderingHintAntiAlias); }
    let zz = z(&s); GdipDrawString(G, zz.as_ptr(), -1, font(sz, st), &r, gFmt, b as *mut GpBrush); GdipDeleteBrush(b as *mut GpBrush);
    if big { GdipSetTextRenderingHint(G, old); }
}
pub unsafe fn txt_h<T: AsW + ?Sized>(s: &T, w: f32, sz: f32) -> f32 {
    GdipSetStringFormatFlags(gFmt, StringFormatFlagsMeasureTrailingSpaces); GdipSetStringFormatAlign(gFmt, StringAlignmentNear); GdipSetStringFormatLineAlign(gFmt, StringAlignmentNear);
    let lay = RectF { X: 0.0, Y: 0.0, Width: w, Height: 100000.0 }; let mut bb = RectF { X: 0.0, Y: 0.0, Width: 0.0, Height: 0.0 }; let zz = z(&s.as_w());
    GdipMeasureString(G, zz.as_ptr(), -1, font(sz, 0), &lay, gFmt, &mut bb, null_mut(), null_mut()); bb.Height
}
pub unsafe fn txt_w<T: AsW + ?Sized>(s: &T, sz: f32, st: i32) -> f32 {
    GdipSetStringFormatFlags(gFmt, StringFormatFlagsNoWrap | StringFormatFlagsMeasureTrailingSpaces); GdipSetStringFormatAlign(gFmt, StringAlignmentNear);
    let lay = RectF { X: 0.0, Y: 0.0, Width: 100000.0, Height: 1000.0 }; let mut bb = RectF { X: 0.0, Y: 0.0, Width: 0.0, Height: 0.0 }; let zz = z(&s.as_w());
    GdipMeasureString(G, zz.as_ptr(), -1, font(sz, st), &lay, gFmt, &mut bb, null_mut(), null_mut()); bb.Width
}
pub unsafe fn save_g() -> u32 { let mut st = 0; GdipSaveGraphics(G, &mut st); st }
pub unsafe fn rest_g(st: u32) { GdipRestoreGraphics(G, st); }
pub unsafe fn clip_rect(x: f32, y: f32, w: f32, h: f32) { GdipSetClipRect(G, x, y, w, h, CombineModeIntersect); }

// ---------- vector icons ----------
pub unsafe fn ic_play(cx: f32, cy: f32, s: f32, c: ARGB) { let mut p = null_mut(); GdipCreatePath(FillModeAlternate, &mut p); let pt = [pf(cx - s * 0.36, cy - s * 0.5), pf(cx - s * 0.36, cy + s * 0.5), pf(cx + s * 0.5, cy)]; GdipAddPathPolygon(p, pt.as_ptr(), 3); fill_path(p, c); let mut pen = null_mut(); GdipCreatePen1(AC(c), s * 0.12, UnitPixel, &mut pen); GdipSetPenLineJoin(pen, LineJoinRound); GdipDrawPath(G, pen, p); GdipDeletePen(pen); GdipDeletePath(p); }
pub unsafe fn ic_pause(cx: f32, cy: f32, s: f32, c: ARGB) { fill_rr(cx - s * 0.4, cy - s * 0.5, s * 0.28, s, s * 0.1, c); fill_rr(cx + s * 0.12, cy - s * 0.5, s * 0.28, s, s * 0.1, c); }
pub unsafe fn ic_stop(cx: f32, cy: f32, s: f32, c: ARGB) { fill_rr(cx - s / 2.0, cy - s / 2.0, s, s, s * 0.2, c); }
pub unsafe fn ic_skip(cx: f32, cy: f32, s: f32, c: ARGB, dir: i32) { let d = if dir != 0 { 1.0 } else { -1.0 }; for k in 0..2 { let bx = cx + (if k != 0 { 0.0 } else { -0.5 }) * s * d; poly(&[pf(bx, cy - s * 0.4), pf(bx, cy + s * 0.4), pf(bx + d * s * 0.5, cy)], c); } }
pub unsafe fn ic_speaker(cx: f32, cy: f32, s: f32, c: ARGB) { poly(&[pf(cx - s * 0.5, cy - s * 0.18), pf(cx - s * 0.22, cy - s * 0.18), pf(cx + s * 0.08, cy - s * 0.45), pf(cx + s * 0.08, cy + s * 0.45), pf(cx - s * 0.22, cy + s * 0.18), pf(cx - s * 0.5, cy + s * 0.18)], c); arc(cx + s * 0.1, cy, s * 0.3, -45.0, 90.0, c, 1.6); }
pub unsafe fn ic_speaker_mute(cx: f32, cy: f32, s: f32, c: ARGB) { poly(&[pf(cx - s * 0.55, cy - s * 0.18), pf(cx - s * 0.27, cy - s * 0.18), pf(cx + s * 0.03, cy - s * 0.45), pf(cx + s * 0.03, cy + s * 0.45), pf(cx - s * 0.27, cy + s * 0.18), pf(cx - s * 0.55, cy + s * 0.18)], c); line(cx + s * 0.2, cy - s * 0.26, cx + s * 0.58, cy + s * 0.26, c, 1.7); line(cx + s * 0.58, cy - s * 0.26, cx + s * 0.2, cy + s * 0.26, c, 1.7); }
pub unsafe fn ic_search(cx: f32, cy: f32, s: f32, c: ARGB) { ring(cx - s * 0.1, cy - s * 0.1, s * 0.32, c, 1.8); line(cx + s * 0.14, cy + s * 0.14, cx + s * 0.42, cy + s * 0.42, c, 2.0); }
pub unsafe fn ic_globe(cx: f32, cy: f32, s: f32, c: ARGB) { ring(cx, cy, s * 0.45, c, 1.5); line(cx - s * 0.45, cy, cx + s * 0.45, cy, c, 1.2); let mut p = null_mut(); GdipCreatePen1(AC(c), 1.2, UnitPixel, &mut p); GdipDrawEllipse(G, p, cx - s * 0.2, cy - s * 0.45, s * 0.4, s * 0.9); GdipDeletePen(p); }
pub unsafe fn ic_lock(cx: f32, cy: f32, s: f32, c: ARGB) { fill_rr(cx - s * 0.4, cy - s * 0.05, s * 0.8, s * 0.55, 3.0, c); arc(cx, cy - s * 0.12, s * 0.24, 180.0, 180.0, c, 2.2); line(cx - s * 0.24, cy - s * 0.12, cx - s * 0.24, cy, c, 2.2); line(cx + s * 0.24, cy - s * 0.12, cx + s * 0.24, cy, c, 2.2); }
pub unsafe fn ic_check(cx: f32, cy: f32, s: f32, c: ARGB) { line(cx - s * 0.35, cy, cx - s * 0.1, cy + s * 0.28, c, 2.2); line(cx - s * 0.1, cy + s * 0.28, cx + s * 0.38, cy - s * 0.3, c, 2.2); }
pub unsafe fn ic_x(cx: f32, cy: f32, s: f32, c: ARGB) { line(cx - s / 2.0, cy - s / 2.0, cx + s / 2.0, cy + s / 2.0, c, 1.6); line(cx + s / 2.0, cy - s / 2.0, cx - s / 2.0, cy + s / 2.0, c, 1.6); }
pub unsafe fn ic_note(cx: f32, cy: f32, s: f32, c: ARGB) { circle(cx - s * 0.18, cy + s * 0.28, s * 0.2, c); line(cx, cy + s * 0.28, cx, cy - s * 0.42, c, 1.8); line(cx, cy - s * 0.42, cx + s * 0.32, cy - s * 0.28, c, 1.8); }
pub unsafe fn ic_folder(cx: f32, cy: f32, s: f32, c: ARGB) { fill_rr(cx - s / 2.0, cy - s * 0.38, s * 0.45, s * 0.3, 2.0, c); fill_rr(cx - s / 2.0, cy - s * 0.25, s, s * 0.65, 2.5, c); }
pub unsafe fn eq_bars(cx: f32, cy: f32, n: i32, bw: f32, gap: f32, mh: f32, c: ARGB, vert: i32) {
    let t = now() as f64 / 1000.0; let tot = n as f32 * bw + (n - 1) as f32 * gap;
    for i in 0..n {
        let k = if gPlaying != 0 { (0.3 + 0.7 * (t * (3.1 + i as f64 * 1.17) + i as f64 * 1.9).sin().abs()) as f32 } else { 0.25 }; let hh = mh * k;
        if vert == 0 { fill_rr(cx - tot / 2.0 + i as f32 * (bw + gap), cy - hh / 2.0, bw, hh, bw / 2.0, c); } else { fill_rr(cx - hh / 2.0, cy - tot / 2.0 + i as f32 * (bw + gap), hh, bw, bw / 2.0, c); }
    }
}
pub unsafe fn spinner(cx: f32, cy: f32, r: f32, c: ARGB) { let a = (now() as f64 * 0.45) % 360.0; arc(cx, cy, r, a as f32, 260.0, c, 2.2); }

// ---------- widgets (mac dark) ----------
pub unsafe fn button<T: AsW + ?Sized>(id: i32, x: f32, y: f32, w: f32, h: f32, label: &T, primary: i32) -> bool {
    let hot = reg(id, x, y, w, h); let t = hv(id);
    if primary != 0 { fill_grad_rr(x, y, w, h, h / 2.0, lerpc(gAcc, 0xFFFFFFFF, 0.12 * t), lerpc(gAcc2, 0xFFFFFFFF, 0.12 * t)); fill_rr(x + 1.0, y + 1.0, w - 2.0, h * 0.48, h / 2.0, 0x16FFFFFF); }
    else { fill_rr(x, y, w, h, h / 2.0, lerpc(C_CARD2, C_CARD3, t)); stroke_rr(x + 0.5, y + 0.5, w - 1.0, h - 1.0, h / 2.0, lerpc(0x12FFFFFF, 0x2AFFFFFF, t), 1.0); }
    txt(label, x, y, w, h, 13.0, 1, if primary != 0 { acc_ink() } else { C_TXT }, 1, 1, 1);
    hot
}
pub unsafe fn chip<T: AsW + ?Sized>(id: i32, x: f32, y: f32, w: f32, h: f32, label: &T, sel: i32) {
    reg(id, x, y, w, h); let t = hv(id);
    if sel != 0 { fill_grad_rr(x, y, w, h, h / 2.0, acc_a(0x52), (gAcc2 & 0xFFFFFF) | 0x52000000); stroke_rr(x + 0.5, y + 0.5, w - 1.0, h - 1.0, h / 2.0, acc_a(0xB4), 1.0); }
    else if t > 0.01 { fill_rr(x, y, w, h, h / 2.0, (C_CARD3 & 0xFFFFFF) | (((t * 255.0) as ARGB) << 24)); }
    txt(label, x, y, w, h, 12.0, 1, if sel != 0 { C_TXT } else { lerpc(C_TXT2, C_TXT, t) }, 1, 1, 1);
}
pub unsafe fn toggle<T: AsW + ?Sized>(id: i32, x: f32, y: f32, w: f32, h: f32, label: &T, t: f32) {
    reg(id, x, y, w, h); let hvv = hv(id);
    fill_rr(x, y, w, h, 12.0, lerpc(C_CARD, C_CARD2, hvv));
    txt(label, x + 14.0, y, w - 70.0, h, 12.5, 0, C_TXT, 0, 1, 1);
    let sx = x + w - 50.0; let sy = y + (h - 22.0) / 2.0;
    fill_rr(sx, sy, 38.0, 22.0, 11.0, lerpc(glass_map(0xFF39393D), gAcc, c01(t)));
    circle(sx + 11.0 + 16.0 * t, sy + 12.0, 9.0, 0x40000000); circle(sx + 11.0 + 16.0 * t, sy + 11.0, 9.0, lerpc(0xFFFFFFFF, 0xFF1C1C22, c01(t)));
}
pub unsafe fn draw_slider(id: i32, x: f32, y: f32, w: f32, v: f32, vert: i32) {
    let v = c01(v);
    if vert == 0 { let hot = reg(id, x - 6.0, y - 12.0, w + 12.0, 24.0); let t = hv(id); fill_rr(x, y - 2.5, w, 5.0, 2.5, 0x33FFFFFF); fill_grad_rr(x, y - 2.5, w * v, 5.0, 2.5, gAcc, gAcc2); circle(x + w * v, y, if hot || gVolDrag == id { 8.0 } else { 6.5 + t }, 0xFFFFFFFF); }
    else { let hot = reg(id, x - 12.0, y - 6.0, 24.0, w + 12.0); let t = hv(id); fill_rr(x - 2.5, y, 5.0, w, 2.5, 0x33FFFFFF); fill_grad_rr(x - 2.5, y + w * (1.0 - v), 5.0, w * v, 2.5, gAcc2, gAcc); circle(x, y + w * (1.0 - v), if hot || gVolDrag == id { 7.5 } else { 6.0 + t }, 0xFFFFFFFF); }
}

// ===== rich text editor: wrap, caret, selection, hit-test =====
pub const ED_MAXL: usize = 4096;
pub static mut gLayNL: i32 = 0; pub static mut gLayStart: [i32; ED_MAXL] = [0; ED_MAXL]; pub static mut gLayEd: *mut Ed = null_mut();
pub static mut gLayIx: f32 = 0.0; pub static mut gLayIy: f32 = 0.0; pub static mut gLayIw: f32 = 0.0; pub static mut gLayLineH: f32 = 0.0; pub static mut gLayFs: f32 = 0.0; pub static mut gLayScroll: f32 = 0.0; pub static mut gLayOX: f32 = 0.0; pub static mut gLayOY: f32 = 0.0;
pub unsafe fn ed_measure(e: &Ed, a: i32, b: i32, fs: f32) -> f32 { if b <= a { return 0.0; } txt_w(&e.b[a as usize..b as usize], fs, 0) }
pub unsafe fn ed_wrap(e: &Ed, w: f32, fs: f32, starts: &mut [i32], max_l: usize) -> i32 {
    let n = e.n(); let mut nl = 0usize; starts[nl] = 0; nl += 1; let (mut line_start, mut i, mut last_space) = (0i32, 0i32, -1i32);
    let ch = |k: i32| e.b[k as usize];
    while i < n && nl < max_l {
        let c = ch(i);
        if c == 10 { i += 1; starts[nl] = i; nl += 1; line_start = i; last_space = -1; continue; }
        if c == 32 { last_space = i; i += 1; continue; }
        let mut we = i; while we < n && ch(we) != 32 && ch(we) != 10 { we += 1; }
        let wd = ed_measure(e, line_start, we, fs);
        if wd > w && line_start < i { let brk = if last_space >= line_start { last_space + 1 } else { i }; starts[nl] = brk; nl += 1; line_start = brk; last_space = -1; i = brk; continue; }
        if wd > w && line_start == i { let mut k = i + 1; while k < we { if ed_measure(e, line_start, k, fs) > w { let b2 = if k - 1 > line_start { k - 1 } else { k }; starts[nl] = b2; nl += 1; line_start = b2; break; } k += 1; } if line_start != i { i = line_start; continue; } i = we; continue; }
        i = we;
    }
    nl as i32
}
pub unsafe fn ed_line_of(idx: i32) -> i32 { let mut lo = 0; for i in 0..gLayNL { if gLayStart[i as usize] <= idx { lo = i; } else { break; } } lo }
pub fn ed_sel(e: &Ed) -> (i32, i32) { let c = if e.all != 0 { e.n() } else { e.cur }; let an = if e.all != 0 { 0 } else { e.anc }; (c.min(an), c.max(an)) }
pub fn ed_caret(e: &Ed) -> i32 { if e.all != 0 { e.n() } else { e.cur } }
pub unsafe fn ed_hit(px: f32, py: f32) -> i32 {
    if gLayEd.is_null() { return 0; } let e = &*gLayEd; let fs = gLayFs;
    let mut line = ((py - (gLayIy - gLayScroll)) / gLayLineH) as i32; if line < 0 { line = 0; } if line >= gLayNL { line = gLayNL - 1; }
    let ls = gLayStart[line as usize]; let mut le = if line + 1 < gLayNL { gLayStart[(line + 1) as usize] } else { e.n() };
    if le > ls && e.b[(le - 1) as usize] == 10 { le -= 1; }
    let mut best = ls; let mut bestdx = 1e9f32;
    for k in ls..=le { let cx = gLayIx + ed_measure(e, ls, k, fs); let dx = (px - cx).abs(); if dx < bestdx { bestdx = dx; best = k; } }
    best
}
pub unsafe fn ed_draw<T: AsW + ?Sized>(e: *mut Ed, id: i32, x: f32, y: f32, w: f32, h: f32, ph: &T, fs: f32) {
    let hot = reg(id, x, y, w, h); let foc = gFocus == e; let ed = &mut *e;
    let (sa, sb) = ed_sel(ed); let hassel = sb > sa;
    fill_rr(x, y, w, h, 16.0, if ed.all != 0 && ed.n() != 0 { 0xFF26324A } else { C_CARD });
    if foc { stroke_rr(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 16.0, acc_a(0xA0), 1.2); } else if hot { stroke_rr(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 16.0, 0x1CFFFFFF, 1.0); }
    let (ix, iy, iw, ih) = (x + 16.0, y + 13.0, w - 32.0, h - 26.0);
    if ed.n() == 0 {
        txt(ph, ix, iy, iw, ih, fs, 0, C_TXT3, 0, 0, 0); if foc && gBlink != 0 { fill_rr(ix, iy + 2.0, 1.6, fs + 4.0, 0.8, 0xFFFFFFFF); }
        gLayEd = e; gLayNL = 1; gLayStart[0] = 0; gLayIx = ix; gLayIy = iy; gLayIw = iw; gLayFs = fs; gLayLineH = fs + 4.0; gLayScroll = 0.0; gLayOX = gOX; gLayOY = gOY; return;
    }
    let nl = ed_wrap(ed, iw, fs, &mut *addr_of_mut!(gLayStart), ED_MAXL); gLayNL = nl;
    let mut line_h = txt_h("Ag", iw, fs); if line_h < fs + 2.0 { line_h = fs + 2.0; }
    let cl = ed_line_of(ed_caret(ed));
    let caret_y = cl as f32 * line_h; let total = nl as f32 * line_h;
    if total <= ih { ed.scroll = 0.0; } else { if ed.multi == 0 { if caret_y - ed.scroll < 0.0 { ed.scroll = caret_y; } if caret_y + line_h - ed.scroll > ih { ed.scroll = caret_y + line_h - ih; } } if ed.scroll > total - ih { ed.scroll = total - ih; } if ed.scroll < 0.0 { ed.scroll = 0.0; } }
    if total > ih { let th = ih * ih / total; let ty = iy + (ih - th) * (ed.scroll / (total - ih)); fill_rr(x + w - 7.0, ty, 3.0, th, 1.5, 0x40FFFFFF); }
    gLayEd = e; gLayNL = nl; gLayIx = ix; gLayIy = iy; gLayIw = iw; gLayFs = fs; gLayLineH = line_h; gLayScroll = ed.scroll; gLayOX = gOX; gLayOY = gOY;
    let st = save_g(); clip_rect(ix - 2.0, iy - 1.0, iw + 6.0, ih + 2.0);
    let n = ed.n(); let lsx = |i: i32| gLayStart[i as usize];
    if hassel { for i in 0..nl { let ls = lsx(i); let le = if i + 1 < nl { lsx(i + 1) } else { n }; let a = sa.max(ls); let b = sb.min(le); if b <= a { continue; } let mut lend = le; if lend > ls && ed.b[(lend - 1) as usize] == 10 { lend -= 1; } let bb = if b > lend { lend } else { b }; let x1 = ix + ed_measure(ed, ls, a, fs); let x2 = ix + ed_measure(ed, ls, bb, fs); let ly = iy + i as f32 * line_h - ed.scroll; let nlsel = b > lend; fill_rr(x1, ly, (x2 - x1) + if nlsel { 6.0 } else { 0.0 }, line_h, 3.0, 0x553A74C6); } }
    for i in 0..nl { let ls = lsx(i); let le = if i + 1 < nl { lsx(i + 1) } else { n }; let ly = iy + i as f32 * line_h - ed.scroll; if ly > iy + ih || ly + line_h < iy { continue; } let mut lend = le; while lend > ls && ed.b[(lend - 1) as usize] == 10 { lend -= 1; } if lend > ls { txt(&ed.b[ls as usize..lend as usize], ix, ly, iw + 4.0, line_h + 4.0, fs, 0, C_TXT, 0, 0, 1); } }
    if foc && gBlink != 0 && !(ed.all != 0 && n != 0) { let c = ed_caret(ed); let cline = ed_line_of(c); let ls = lsx(cline); let cx = ix + ed_measure(ed, ls, c, fs); let cy = iy + cline as f32 * line_h - ed.scroll; fill_rr(cx, cy + 1.0, 1.7, fs + 3.0, 0.8, 0xFFFFFFFF); }
    rest_g(st);
}
pub fn ed_set(e: &mut Ed, s: Option<&[u16]>) { e.b.clear(); if let Some(s) = s { e.b.extend(cut0(s).iter().copied().filter(|&c| c != 13)); } e.all = 0; e.cur = e.n(); e.anc = e.cur; e.scroll = 0.0; }
pub fn ed_del_range(e: &mut Ed, a: i32, b: i32) { if b <= a { return; } e.b.drain(a as usize..b as usize); e.cur = a; e.anc = a; e.all = 0; }
pub fn ed_del_sel(e: &mut Ed) -> bool { let (a, b) = ed_sel(e); if b > a { ed_del_range(e, a, b); return true; } false }
pub fn ed_ins(e: &mut Ed, s: &[u16]) {
    ed_del_sel(e); e.all = 0;
    let ins: Vec<u16> = s.iter().copied().filter(|&c| c != 13).collect(); let cnt = ins.len() as i32;
    let mut c = e.cur; if c < 0 || c > e.n() { c = e.n(); }
    e.b.splice(c as usize..c as usize, ins); e.cur = c + cnt; e.anc = e.cur;
}
pub unsafe fn ed_copy_sel(e: &Ed) { let (a, b) = ed_sel(e); if b <= a { if e.n() != 0 { clip_set(&e.b); } return; } clip_set(&e.b[a as usize..b as usize]); }
