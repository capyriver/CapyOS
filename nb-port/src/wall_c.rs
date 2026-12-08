// ---- wall.inc (3): scene helpers, fonts, background still, edge glow, card warp, thumbs, clock ----
pub fn st_a(c: ARGB, a: f32) -> ARGB { let a = c01(a) * ((c >> 24) & 255) as f32; (c & 0xFFFFFF) | ((((a + 0.5) as u32) as u8 as ARGB) << 24) }
pub unsafe fn st_acc(a: f32) -> ARGB { st_a(gSt.accent, a) }
pub fn st_mix(a: ARGB, b: ARGB, t: f32) -> ARGB { lerpc(a, b, c01(t)) }
pub unsafe fn st_reg(id: i32, x: f32, y: f32, w: f32, h: f32) -> bool { if gSt.hits.len() < 64 { gSt.hits.push(StHit { id, x, y, w, h }); } gSt.hot == id }
pub unsafe fn st_hv(id: i32) -> f32 { if id > 0 && id < 64 { gSt.hv[id as usize] } else { 0.0 } }
pub unsafe fn st_ms() -> i32 {
    if gMediaDurMs > 0 && gMediaPosMs >= 0.0 { let mut p = gMediaPosMs + if gPlaying != 0 { now().wrapping_sub(gMediaPosTick) as f64 } else { 0.0 }; if p > gMediaDurMs as f64 { p = gMediaDurMs as f64; } return p as i32; }
    gSt.fallbackMs
}
pub static RES_FONTS: [&[u8]; 2] = [include_bytes!("../../nb/src/fonts/SixCaps.ttf"), include_bytes!("../../nb/src/fonts/Caprasimo-Regular.ttf")];
pub unsafe fn st_fonts() {
    if !gSt.fc.is_null() { return; } GdipNewPrivateFontCollection(&mut gSt.fc);
    if !gSt.fc.is_null() { for f in RES_FONTS.iter() { GdipPrivateAddMemoryFont(gSt.fc, f.as_ptr() as *const c_void, f.len() as i32); } }
    let mut fam: [*mut GpFontFamily; 4] = [null_mut(); 4]; let mut found = 0i32; if !gSt.fc.is_null() { GdipGetFontCollectionFamilyList(gSt.fc, 4, fam.as_mut_ptr(), &mut found); }
    for i in 0..found as usize { let mut nm = [0u16; 32]; GdipGetFamilyName(fam[i], nm.as_mut_ptr(), 0); if wcontains(cut0(&nm), "Six") { gSt.famClock = fam[i]; } else { gSt.famLyric = fam[i]; } }
    { let mut bc = null_mut(); let n1 = zs("Bahnschrift SemiBold Condensed"); let n2 = zs("Bahnschrift Condensed"); if GdipCreateFontFamilyFromName(n1.as_ptr(), null_mut(), &mut bc) == 0 && !bc.is_null() { gSt.famClock = bc; } else if GdipCreateFontFamilyFromName(n2.as_ptr(), null_mut(), &mut bc) == 0 && !bc.is_null() { gSt.famClock = bc; } }
    if gSt.famClock.is_null() { let n = zs("Impact"); if GdipCreateFontFamilyFromName(n.as_ptr(), null_mut(), &mut gSt.famClock) != 0 { gSt.famClock = famUI; } }
    { let n1 = zs("Cooper Black"); let n2 = zs("Georgia"); if GdipCreateFontFamilyFromName(n1.as_ptr(), null_mut(), &mut gSt.famLyricAlt) != 0 && GdipCreateFontFamilyFromName(n2.as_ptr(), null_mut(), &mut gSt.famLyricAlt) != 0 { gSt.famLyricAlt = famUI; } }
    if gSt.famLyric.is_null() { gSt.famLyric = gSt.famLyricAlt; }
    GdipCreateFont(gSt.famLyric, 66.0, FontStyleRegular, UnitPixel, &mut gSt.fLyric); GdipCreateFont(gSt.famLyricAlt, 62.0, FontStyleBold, UnitPixel, &mut gSt.fLyricAlt);
    if gSt.fLyric.is_null() { gSt.fLyric = gSt.fLyricAlt; }
}
/// background still: blurred cover (or the user's wallpaper, read-only) scaled to the scene
pub unsafe fn st_still() {
    let (W, H) = (gSt.W, gSt.H); if gSt.still.is_empty() { gSt.still = vec![0u8; (W * H * 4) as usize]; } if gWall.vig.is_none() { return; }
    let mut src = gArt; let (mut blur, mut sw, mut sh) = (true, 160i32, 90i32); let mut wp: *mut GpBitmap = null_mut();
    if src.is_null() { let mut path = [0u16; 260]; if SystemParametersInfoW(SPI_GETDESKWALLPAPER, 260, path.as_mut_ptr() as *mut c_void, 0) != 0 && path[0] != 0 { GdipCreateBitmapFromFile(path.as_ptr(), &mut wp); } if !wp.is_null() { src = wp; blur = false; sw = 640; sh = 360; } }
    if !gArt.is_null() && src == gArt && gStBlur == 0 { blur = false; sw = W.min(1600).max(160); sh = (sw as i64 * H as i64 / W.max(1) as i64) as i32; }
    let mut px = vec![0u8; (sw * sh * 4) as usize];
    { let mut tmp: *mut GpBitmap = null_mut(); let mut g = null_mut();
      if !src.is_null() && GdipCreateBitmapFromScan0(sw, sh, sw * 4, PixelFormat32bppPARGB, px.as_mut_ptr(), &mut tmp) == 0 && GdipGetImageGraphicsContext(tmp as *mut GpImage, &mut g) == 0 {
          let (iw, ih) = img_size(src);
          if iw != 0 && ih != 0 { let asp = W as f32 / H as f32; let (mut bw, mut bh) = (sw as f32, sw as f32 / asp); if bh > sh as f32 { bh = sh as f32; bw = sh as f32 * asp; } let sc = (bw / iw as f32).max(bh / ih as f32) * if blur { 1.25 } else { 1.0 }; let (dw, dh) = (iw as f32 * sc, ih as f32 * sc);
              GdipSetInterpolationMode(g, InterpolationModeHighQualityBilinear); GdipDrawImageRectRect(g, src as *mut GpImage, (sw as f32 - dw) / 2.0, (sh as f32 - dh) / 2.0, dw, dh, 0.0, 0.0, iw as f32, ih as f32, UnitPixel, null_mut(), 0, null_mut()); GdipFlush(g, FlushIntentionSync); } }
      else { for i in 0..(sw * sh) as usize { px[i * 4] = 30; px[i * 4 + 1] = 22; px[i * 4 + 2] = 26; px[i * 4 + 3] = 255; } }
      if !g.is_null() { GdipDeleteGraphics(g); } if !tmp.is_null() { dispose_img(tmp as *mut GpImage); } }
    if blur && !src.is_null() { let (swu, shu) = (sw as usize, sh as usize); let mut t = vec![0u8; swu * shu * 4]; for _ in 0..3 {
        for y in 0..shu { for x in 0..swu { let (mut s0, mut s1, mut s2) = (0i32, 0i32, 0i32); for k in -4i32..=4 { let xx = (x as i32 + k).clamp(0, sw - 1) as usize; let q = (y * swu + xx) * 4; s0 += px[q] as i32; s1 += px[q + 1] as i32; s2 += px[q + 2] as i32; } let d = (y * swu + x) * 4; t[d] = (s0 / 9) as u8; t[d + 1] = (s1 / 9) as u8; t[d + 2] = (s2 / 9) as u8; } }
        for y in 0..shu { for x in 0..swu { let (mut s0, mut s1, mut s2) = (0i32, 0i32, 0i32); for k in -4i32..=4 { let yy = (y as i32 + k).clamp(0, sh - 1) as usize; let q = (yy * swu + x) * 4; s0 += t[q] as i32; s1 += t[q + 1] as i32; s2 += t[q + 2] as i32; } let d = (y * swu + x) * 4; px[d] = (s0 / 9) as u8; px[d + 1] = (s1 / 9) as u8; px[d + 2] = (s2 / 9) as u8; } } } }
    wall_scale_cover(&px, sw, sh, (sw * 4) as usize, false, &mut gSt.still, W, H, gWall.vig.as_ref().unwrap(), if blur { 250 } else { 200 });
    if !wp.is_null() { dispose_img(wp as *mut GpImage); }
    gSt.stillSrc = gArt; gSt.stillArtId = gArtId; gSt.stillValid = 1;
}
/// additive glow along the screen edges, pulsing with the output level
pub unsafe fn st_glow() {
    if gEdgeMode == 0 { return; } let (W, H) = (gSt.W, gSt.H); let p = gWallPeak; let mut rgb = ((gSt.accR as i32 as u32) << 16) | ((gSt.accG as i32 as u32) << 8) | (gSt.accB as i32 as u32); if gEdgeMode == 1 { rgb = wall_rgb(); }
    let (cr, cg, cb) = (((rgb >> 16) & 255) as f32, ((rgb >> 8) & 255) as f32, (rgb & 255) as f32); let kpx = gSt.k;
    let sig = (10.0 + 11.0 * gEdgeWidth as f32 + 26.0 * p) * kpx; let base = 0.42 + 0.20 * gEdgePower as f32 + 0.75 * p;
    let mut band = (sig * 4.2) as i32; if band > H / 3 { band = H / 3; } if band < 4 { band = 4; }
    let add = |q: *mut u8, ab: i32, ag: i32, ar: i32| { let v = *q as i32 + ab; *q = v.min(255) as u8; let v = *q.add(1) as i32 + ag; *q.add(1) = v.min(255) as u8; let v = *q.add(2) as i32 + ar; *q.add(2) = v.min(255) as u8; };
    for e in 0..2 { for d in 0..band { let mut I = base * ((-(d as f32) / sig).exp() * 0.62 + if d < (2.5 * kpx + 1.0) as i32 { 0.75 } else { 0.0 }); if e != 0 { I *= 1.18; } if I < 0.004 { break; }
        let (ar, ag, ab) = ((cr * I) as i32, (cg * I) as i32, (cb * I) as i32); let row = gSt.bits.add(((if e != 0 { H - 1 - d } else { d }) * W * 4) as usize);
        for x in 0..W { add(row.add((x * 4) as usize), ab, ag, ar); } } }
    let sg2 = sig * 0.55; let mut band2 = (sg2 * 4.0) as i32; if band2 > W / 6 { band2 = W / 6; }
    for e in 0..2 { for d in 0..band2 { let I = base * 0.55 * ((-(d as f32) / sg2).exp() * 0.6 + if d < (2.0 * kpx + 1.0) as i32 { 0.6 } else { 0.0 }); if I < 0.004 { break; } let (ar, ag, ab) = ((cr * I) as i32, (cg * I) as i32, (cb * I) as i32); let x = if e != 0 { W - 1 - d } else { d };
        for y in 0..H { add(gSt.bits.add(((y * W + x) * 4) as usize), ab, ag, ar); } } }
    st_comet(cr, cg, cb, kpx, p);
}
/// bright streak with a fading tail travelling clockwise along the screen border (one lap in about 7 s)
unsafe fn st_comet(cr: f32, cg: f32, cb: f32, kpx: f32, p: f32) {
    let (W, H) = (gSt.W, gSt.H); if W < 8 || H < 8 { return; } let per = 2 * (W + H);
    let lap = 3200u64; let base = ((now() as u64 % lap) as f32 / lap as f32 * per as f32) as i32; let tail = (per as f32 * 0.22) as i32;
    for head in [base, base + per / 2] {
    let th = ((7.0 + 7.0 * p) * kpx).max(4.0) as i32; let lift = 1.0 + 0.6 * p;
    let (wr, wg, wb) = (cr + (255.0 - cr) * 0.55, cg + (255.0 - cg) * 0.55, cb + (255.0 - cb) * 0.55);
    for u in 0..tail { let f = 1.0 - u as f32 / tail as f32; let a = f * f * lift; let hot = if u < (14.0 * kpx) as i32 { 1.0 - u as f32 / (14.0 * kpx) } else { 0.0 };
        let s = ((head - u) % per + per) % per;
        /* point on the border and the inward direction */
        let (x, y, nx, ny) = if s < W { (s, 0, 0, 1) } else if s < W + H { (W - 1, s - W, -1, 0) } else if s < 2 * W + H { (W - 1 - (s - W - H), H - 1, 0, -1) } else { (0, H - 1 - (s - 2 * W - H), 1, 0) };
        for d in 0..th { let k = (1.0 - d as f32 / th as f32).powi(2) * a; if k < 0.01 { break; }
            let (r, g, b) = (cr + (wr - cr) * hot, cg + (wg - cg) * hot, cb + (wb - cb) * hot);
            let (px, py) = (x + nx * d, y + ny * d); let q = gSt.bits.add(((py * W + px) * 4) as usize);
            *q = (*q as f32 + b * k).min(255.0) as u8; *q.add(1) = (*q.add(1) as f32 + g * k).min(255.0) as u8; *q.add(2) = (*q.add(2) as f32 + r * k).min(255.0) as u8; } } }
}
/// perspective card: source (premultiplied BGRA) mapped onto a trapezoid with vertical left/right edges
pub unsafe fn st_warp(c: &mut StCard, src: &[u8], sw: i32, sh: i32, xl: f32, xr: f32, yc: f32, hl: f32, hr: f32, alpha: f32, bright: f32) {
    c.ww = 0; if xr - xl < 2.0 || alpha < 0.004 { return; } let (W, H) = (gSt.W, gSt.H);
    let (mut x0, mut x1) = (xl.floor() as i32, xr.ceil() as i32); let hm = hl.max(hr); let (mut y0, mut y1) = ((yc - hm).floor() as i32, (yc + hm).ceil() as i32);
    if x0 < 0 { x0 = 0; } if x1 > W { x1 = W; } if y0 < 0 { y0 = 0; } if y1 > H { y1 = H; } let (bw, bh) = (x1 - x0, y1 - y0); if bw <= 0 || bh <= 0 { return; }
    let need = (bw * bh * 4) as usize; if c.warp.len() < need { c.warp = vec![0u8; need]; c.wcap = need as i32; }
    for b in c.warp[..need].iter_mut() { *b = 0; } c.wx = x0; c.wy = y0; c.ww = bw; c.wh = bh;
    let am = (alpha * 256.0) as i32; let bm = (alpha * bright * 256.0) as i32;
    for x in x0..x1 { let t = clampf((x as f32 + 0.5 - xl) / (xr - xl), 0.0, 1.0); let hw = hl + (hr - hl) * t; let u = (t * hr) / hw; let cvx = (x as f32 + 1.0 - xl).min(xr - x as f32).min(1.0); if cvx <= 0.0 { continue; }
        let (ya, yb) = (yc - hw, yc + hw); let (mut ya0, mut yb1) = (ya.floor() as i32, yb.ceil() as i32); if ya0 < y0 { ya0 = y0; } if yb1 > y1 { yb1 = y1; }
        let fu = clampf(u * sw as f32 - 0.5, 0.0, (sw - 1) as f32); let ui = fu as i32; let uw = ((fu - ui as f32) * 256.0) as i32; let ui1 = if ui + 1 < sw { ui + 1 } else { ui }; let dv = sh as f32 / (yb - ya);
        for y in ya0..yb1 { let cv = (y as f32 + 1.0 - ya).min(yb - y as f32).min(1.0) * cvx; if cv <= 0.0 { continue; }
            let fv = clampf((y as f32 + 0.5 - ya) * dv - 0.5, 0.0, (sh - 1) as f32); let vi = fv as i32; let vw = ((fv - vi as f32) * 256.0) as i32; let vi1 = if vi + 1 < sh { vi + 1 } else { vi };
            let px = |vv: i32, uu: i32| ((vv * sw + uu) * 4) as usize; let (a, b, cc, d) = (px(vi, ui), px(vi, ui1), px(vi1, ui), px(vi1, ui1)); let (iu, iv) = (256 - uw, 256 - vw);
            let ch = |k: usize| ((src[a + k] as i32 * iu + src[b + k] as i32 * uw) * iv + (src[cc + k] as i32 * iu + src[d + k] as i32 * uw) * vw) >> 16;
            let (sb, sg, sr, sa) = (ch(0), ch(1), ch(2), ch(3));
            let cvi = (cv * 256.0) as i32; let ka = ((sa * am) >> 8) * cvi >> 8; let kc = bm * cvi >> 8; let q = (((y - y0) * bw + (x - x0)) * 4) as usize;
            c.warp[q] = ((sb * kc) >> 8).min(255) as u8; c.warp[q + 1] = ((sg * kc) >> 8).min(255) as u8; c.warp[q + 2] = ((sr * kc) >> 8).min(255) as u8; c.warp[q + 3] = ka.min(255) as u8; } }
}
pub unsafe fn st_blend(c: &StCard) {
    if c.ww == 0 || c.warp.is_empty() { return; } let W = gSt.W;
    for y in 0..c.wh { let s = c.warp.as_ptr().add((y * c.ww * 4) as usize) as *const u32; let d = gSt.bits.add((((c.wy + y) * W + c.wx) * 4) as usize) as *mut u32;
        for x in 0..c.ww as usize { let sv = *s.add(x); let a = sv >> 24; if a == 0 && (sv & 0xFFFFFF) == 0 { continue; } let ia = 255 - a; let dv = *d.add(x);
            let rb = ((dv & 0x00FF00FF) * ia >> 8) & 0x00FF00FF; let g = ((dv & 0x0000FF00) * ia >> 8) & 0x0000FF00; let o0 = (rb & 0xFF) + (sv & 0xFF); let o1 = ((g >> 8) & 0xFF) + ((sv >> 8) & 0xFF); let o2 = ((rb >> 16) & 0xFF) + ((sv >> 16) & 0xFF);
            *d.add(x) = 0xFF000000 | (o2.min(255) << 16) | (o1.min(255) << 8) | o0.min(255); } }
}
pub unsafe fn st_note_ph(x: f32, y: f32, s: f32, r: f32, a: f32) { fill_rr(x, y, s, s, r, st_a(0xFF34303A, a)); ic_note(x + s / 2.0, y + s / 2.0, s * 0.46, st_a(0xCCFFFFFF, a)); }
#[derive(Clone, Copy)] pub struct StThumb { pub src: *mut GpBitmap, pub th: *mut GpBitmap, pub artId: i32 }
pub static mut gStTh: Vec<StThumb> = Vec::new();
pub unsafe fn st_thumbs_reset() { for t in gStTh.iter() { if !t.th.is_null() { dispose_img(t.th as *mut GpImage); } } gStTh.clear(); }
pub unsafe fn st_thumb(b: *mut GpBitmap) -> *mut GpBitmap {
    for t in gStTh.iter() { if t.src == b && t.artId == gArtId { return t.th; } }
    let mut px = (64.0 * gSt.k * 1.5 + 0.5) as i32; if px < 48 { px = 48; } if px > 160 { px = 160; } let mut t: *mut GpBitmap = null_mut(); let mut g = null_mut();
    if GdipCreateBitmapFromScan0(px, px, 0, PixelFormat32bppPARGB, null_mut(), &mut t) != 0 { return b; }
    if GdipGetImageGraphicsContext(t as *mut GpImage, &mut g) == 0 { GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); GdipDrawImageRectI(g, b as *mut GpImage, 0, 0, px, px); GdipDeleteGraphics(g); }
    if gStTh.len() == 24 { st_thumbs_reset(); } gStTh.push(StThumb { src: b, th: t, artId: gArtId }); t
}
pub unsafe fn st_img(b: *mut GpBitmap, x: f32, y: f32, s: f32, r: f32, a: f32) {
    if b.is_null() { st_note_ph(x, y, s, r, a); return; }
    let t = if s < 120.0 { st_thumb(b) } else { b }; let mut st = 0u32; GdipSaveGraphics(G, &mut st); let p = rr_path(x, y, s, s, r); GdipSetClipPath(G, p, CombineModeIntersect); GdipDeletePath(p);
    GdipSetInterpolationMode(G, InterpolationModeBilinear); let (iw, ih) = img_size(t);
    let mut ia = null_mut(); if a < 0.99 { let mut cm = ColorMatrix { m: [0.0; 25] }; cm.m[0] = 1.0; cm.m[6] = 1.0; cm.m[12] = 1.0; cm.m[18] = a; cm.m[24] = 1.0; GdipCreateImageAttributes(&mut ia); GdipSetImageAttributesColorMatrix(ia, ColorAdjustTypeDefault, 1, &cm, null(), ColorMatrixFlagsDefault); }
    GdipDrawImageRectRect(G, t as *mut GpImage, x, y, s, s, 0.0, 0.0, iw as f32, ih as f32, UnitPixel, ia, 0, null_mut()); if !ia.is_null() { GdipDisposeImageAttributes(ia); } GdipRestoreGraphics(G, st);
}
/// card face (cover + title + year), rendered once at 2x and reused by the warp
pub unsafe fn st_face(c: &mut StCard) {
    let n = (ST_FW * ST_FH * 4) as usize; if c.facePx.len() != n { c.facePx = vec![0u8; n]; if !c.face.is_null() { dispose_img(c.face as *mut GpImage); c.face = null_mut(); } } else { for b in c.facePx.iter_mut() { *b = 0; } }
    if c.face.is_null() { GdipCreateBitmapFromScan0(ST_FW, ST_FH, ST_FW * 4, PixelFormat32bppPARGB, c.facePx.as_mut_ptr(), &mut c.face); } if c.face.is_null() { return; }
    let mut g = null_mut(); if GdipGetImageGraphicsContext(c.face as *mut GpImage, &mut g) != 0 { return; }
    GdipSetSmoothingMode(g, SmoothingModeAntiAlias); GdipSetTextRenderingHint(g, TextRenderingHintAntiAlias); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); GdipScaleWorldTransform(g, 2.0, 2.0, MatrixOrderPrepend);
    let sv = G; let sa = gA; let sgl = gGlassActive; G = g; gA = 1.0; gGlassActive = 0;
    fill_rr(1.0, 1.0, 226.0, 280.0, 22.0, 0xD2242428); { let p = rr_path(1.0, 1.0, 226.0, 280.0, 22.0); let a = pf(0.0, 0.0); let b = pf(0.0, 282.0); let mut lg = null_mut(); if GdipCreateLineBrush(&a, &b, 0x30FFFFFF, 0x06FFFFFF, WrapModeTileFlipXY, &mut lg) == 0 { GdipFillPath(G, lg as *mut GpBrush, p); GdipDeleteBrush(lg as *mut GpBrush); } GdipDeletePath(p); }
    st_img(c.art, 11.0, 11.0, 206.0, 15.0, 1.0);
    txt(&c.title, 12.0, 224.0, 204.0, 24.0, 16.0, 1, 0xFFFFFFFF, 1, 1, 1); txt(&c.sub, 12.0, 247.0, 204.0, 20.0, 13.0, 0, 0xB8FFFFFF, 1, 1, 1);
    stroke_rr(1.5, 1.5, 225.0, 279.0, 22.0, 0x66FFFFFF, 1.4);
    GdipFlush(g, FlushIntentionSync); G = sv; gA = sa; gGlassActive = sgl; GdipDeleteGraphics(g); c.faceOk = 1;
}
// ---------- drawing (design units: the scene is 1080 units tall) ----------
pub unsafe fn st_draw_clock(a: f32) {
    use windows_sys::Win32::Globalization::*;
    let st = local_time(); let cx = gSt.X0 + 150.0; let top = gSt.Y0 + 106.0;
    let mut date = [0u16; 64]; let loc = zs(UI_LOCALE[(gUiLang % NUI) as usize]); let fmt = zs(if gUiLang == 2 { "M月d日 ddd" } else if gUiLang == 0 { "ddd MMM d" } else { "ddd, d MMM" });
    GetDateFormatEx(loc.as_ptr(), 0, &st, fmt.as_ptr(), date.as_mut_ptr(), 64, null());
    txt(&date[..], cx - 170.0, gSt.Y0 + 80.0, 340.0, 26.0, 17.0, 1, st_a(st_mix(0xFFFFFFFF, gSt.accent, 0.30), 0.92 * a), 1, 1, 1);
    let minute = st.wHour as i32 * 60 + st.wMinute as i32;
    if gSt.clockPath.is_null() || gSt.clockMin != minute { if !gSt.clockPath.is_null() { GdipDeletePath(gSt.clockPath); gSt.clockPath = null_mut(); }
        let mut tb = [0u16; 32]; let mut t: WS = if GetTimeFormatEx(null(), TIME_NOSECONDS | TIME_NOTIMEMARKER, &st, null(), tb.as_mut_ptr(), 32) == 0 || tb[0] == 0 { cf!("%d:%02d", st.wHour as i32, st.wMinute as i32) } else { cut0(&tb).to_vec() };
        if let Some(i) = t.iter().position(|&c| c == 32) { t.truncate(i); }
        let mut p = null_mut(); let mut f = null_mut(); GdipStringFormatGetGenericTypographic(&mut f); let lay = RectF { X: 0.0, Y: 0.0, Width: 4000.0, Height: 2000.0 }; let zt = z(&t);
        if GdipCreatePath(FillModeWinding, &mut p) == 0 && GdipAddPathString(p, zt.as_ptr(), -1, gSt.famClock, FontStyleRegular, 400.0, &lay, f) == 0 { let mut bb = RectF { X: 0.0, Y: 0.0, Width: 0.0, Height: 0.0 }; GdipGetPathWorldBounds(p, &mut bb, null_mut(), null_mut());
            if bb.Width > 1.0 && bb.Height > 1.0 { let sy = 212.0 / bb.Height; let mut sx = sy * 0.62; if bb.Width * sx > 240.0 { sx = 240.0 / bb.Width; } let mut m = null_mut(); GdipCreateMatrix2(sx, 0.0, 0.0, sy, -(bb.X + bb.Width / 2.0) * sx, -bb.Y * sy, &mut m); if !m.is_null() { GdipTransformPath(p, m); GdipDeleteMatrix(m); } gSt.clockPath = p; p = null_mut(); } }
        if !p.is_null() { GdipDeletePath(p); } gSt.clockMin = minute; }
    if !gSt.clockPath.is_null() { let gs = save_g(); GdipTranslateWorldTransform(G, cx, top, MatrixOrderPrepend);
        { let sh = save_g(); GdipTranslateWorldTransform(G, 0.0, 4.0, MatrixOrderPrepend); let mut b = null_mut(); if GdipCreateSolidFill(st_a(0xFF000000, 0.28 * a), &mut b) == 0 { GdipFillPath(G, b as *mut GpBrush, gSt.clockPath); GdipDeleteBrush(b as *mut GpBrush); } rest_g(sh); }
        { let p0 = pf(0.0, 0.0); let p1 = pf(0.0, 212.0); let mut lg = null_mut(); let c0 = st_a(st_mix(0xFFFFFFFF, gSt.accent, 0.22), 0.95 * a); let c1 = st_a(st_mix(0xFFFFFFFF, gSt.accent, 0.48), 0.90 * a);
          if GdipCreateLineBrush(&p0, &p1, c0, c1, WrapModeTileFlipXY, &mut lg) == 0 { GdipFillPath(G, lg as *mut GpBrush, gSt.clockPath); GdipDeleteBrush(lg as *mut GpBrush); } }
        rest_g(gs); }
}
pub static mut gStTipX: [f32; 64] = [0.0; 64]; pub static mut gStTipY: [f32; 64] = [0.0; 64];
#[derive(Clone)] pub struct StRow { pub title: WS, pub sub: WS, pub art: *mut GpBitmap }
pub unsafe fn st_rows(cap: usize) -> Vec<StRow> {
    let mut r: Vec<StRow> = Vec::new(); if !gTrack.is_empty() { r.push(StRow { title: gTrack.clone(), sub: gArtist.clone(), art: if !gArt.is_null() { gArt } else if wall_current_history() { gWallHistory[0].art } else { null_mut() } }); }
    let mut i = if wall_current_history() { 1 } else { 0 }; while i < gWallHistoryN as usize && r.len() < cap { r.push(StRow { title: gWallHistory[i].track.clone(), sub: gWallHistory[i].artist.clone(), art: gWallHistory[i].art }); i += 1; }
    for s in gSt.songs.iter() { if r.len() >= cap { break; } if r.iter().any(|x| wieq(cut0(&x.title), cut0(&s.title))) { continue; } r.push(StRow { title: s.title.clone(), sub: s.sub.clone(), art: s.art }); }
    r
}
pub unsafe fn st_eq(cx: f32, cy: f32, c: ARGB) { let t = GetTickCount() as f64 / 1000.0; for i in 0..4 { let lv = if gPlaying != 0 { (0.25 + 0.75 * (t * (3.4 + i as f64 * 1.31) + i as f64 * 1.7).sin().abs()) as f32 * (0.55 + 0.45 * c01(gWallPeak * 3.0)) } else { 0.22 }; let hh = 16.0 * lv; fill_rr(cx - 9.0 + i as f32 * 5.0, cy + 8.0 - hh, 3.0, hh, 1.5, c); } }
