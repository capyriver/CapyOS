pub static mut DUMP_MS: u32 = 400;
// ---- q7.c (1/2): render, present, frame timing, tick, frosted glass, open/close ----

pub static mut gBWp: i32 = 0; pub static mut gBHp: i32 = 0;
pub unsafe fn present() {
    let dst = POINT { x: spWX.x.round() as i32 + gBXp, y: spWY.x.round() as i32 + gBYp }; let sz = SIZE { cx: gBWp, cy: gBHp }; let src = POINT { x: gBXp, y: gBYp };
    let bf = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 }; let sdc = GetDC(0);
    UpdateLayeredWindow(gW, sdc, &dst, &sz, gMemDC, &src, 0, &bf, ULW_ALPHA); ReleaseDC(0, sdc);
}
/// 8-bit coverage of the open shape / of its 1 px edge, device pixels
#[derive(Default)] pub struct GlassMask { pub cov: Vec<u8>, pub sc: Vec<u8> }
pub static mut gMask: [Option<GlassMask>; 3] = [None, None, None];
pub static mut gGcCache: Option<Vec<u8>> = None; pub static mut gGcOld: Option<Vec<u8>> = None; pub static mut gGcD: i32 = -1; pub static mut gGcFadeT0: u32 = 0;
pub unsafe fn open_geom(d: i32, x: &mut f32, y: &mut f32) { let g = if gIslandMode != 0 { 10.0 } else { 0.0 }; if d == 0 { *x = (WW - EXW) as f32 / 2.0; *y = g; } else if d == 1 { *x = g; *y = (WH - EXH) as f32 / 2.0; } else { *x = (WW - EXW) as f32 - g; *y = (WH - EXH) as f32 / 2.0; } }
/// built once per dock side with the exact same GDI+ calls the frame uses, then reused by every snapshot
pub unsafe fn glass_mask(d: i32) -> Option<*const GlassMask> {
    if !(0..=2).contains(&d) { return None; } if let Some(m) = &gMask[d as usize] { return Some(m as *const GlassMask); }
    let n = (PW * PH) as usize; let mut tmp = vec![0u8; n * 4]; let mut bm: *mut GpBitmap = null_mut(); let mut g = null_mut();
    if GdipCreateBitmapFromScan0(PW, PH, PW * 4, PixelFormat32bppPARGB, tmp.as_mut_ptr(), &mut bm) == 0 && !bm.is_null() && GdipGetImageGraphicsContext(bm as *mut GpImage, &mut g) == 0 && !g.is_null() {
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); GdipScaleWorldTransform(g, S, S, MatrixOrderPrepend);
        let (mut x, mut y) = (0.0, 0.0); open_geom(d, &mut x, &mut y); let p = notch_path(d, x, y, EXW as f32, EXH as f32, 30.0, 11.0);
        let sv = G; let sa = gA; G = g; gA = 1.0;
        fill_path(p, 0xFFFFFFFF); GdipFlush(g, FlushIntentionSync); let cov: Vec<u8> = (0..n).map(|i| tmp[i * 4 + 3]).collect();
        GdipGraphicsClear(g, 0); stroke_rr(x + 0.5, y + 0.5, (EXW - 1) as f32, (EXH - 1) as f32, 30.0, 0xFFFFFFFF, 1.0); GdipFlush(g, FlushIntentionSync); let sc: Vec<u8> = (0..n).map(|i| tmp[i * 4 + 3]).collect();
        G = sv; gA = sa; GdipDeletePath(p);
        gMask[d as usize] = Some(GlassMask { cov, sc });
    }
    if !g.is_null() { GdipDeleteGraphics(g); } if !bm.is_null() { dispose_img(bm as *mut GpImage); }
    gMask[d as usize].as_ref().map(|m| m as *const GlassMask)
}
/// a + (b-a)*t/256 on premultiplied BGRA, two channels per multiply
fn blend_px(dst: &mut [u32], a: &[u32], b: &[u32], t: u32) { let it = 256 - t;
    for i in 0..dst.len() { let (x, y) = (a[i], b[i]);
        dst[i] = ((((x & 0x00FF00FF).wrapping_mul(it).wrapping_add((y & 0x00FF00FF).wrapping_mul(t))) >> 8) & 0x00FF00FF) | ((((x >> 8) & 0x00FF00FF).wrapping_mul(it).wrapping_add(((y >> 8) & 0x00FF00FF).wrapping_mul(t))) & 0xFF00FF00); } }
pub unsafe fn glass_cache_blit(d: i32) -> bool {
    if gGcCache.is_none() || gGcD != d { return false; }
    GdipFlush(G, FlushIntentionSync);
    let mut t: u32 = 256; if gGcOld.is_some() { let mut f = now().wrapping_sub(gGcFadeT0) as f32 / 280.0; if f >= 1.0 { gGcOld = None; } else { f = c01(f); f = f * f * (3.0 - 2.0 * f); t = (f * 256.0) as u32; gSysAnim = 1; } }
    let cache = gGcCache.as_ref().unwrap(); let bits = gBits as *mut u8;
    for yy in gBYp..gBYp + gBHp { let o = ((yy * PW + gBXp) * 4) as usize; let n = gBWp as usize;
        let dst = std::slice::from_raw_parts_mut(bits.add(o) as *mut u32, n);
        if let Some(old) = &gGcOld { let a = std::slice::from_raw_parts(old.as_ptr().add(o) as *const u32, n); let b = std::slice::from_raw_parts(cache.as_ptr().add(o) as *const u32, n); blend_px(dst, a, b, t); }
        else { std::ptr::copy_nonoverlapping(cache.as_ptr().add(o), bits.add(o), n * 4); } }
    true
}
pub static mut render_ar: f32 = -1.0; pub static mut render_ag: f32 = 0.0; pub static mut render_ab: f32 = 0.0;
pub static mut fps_t0: i64 = 0; pub static mut fps_fc: i32 = 0; pub static mut fps_val: f32 = 0.0;
pub static mut dump_dir: WS = Vec::new(); pub static mut dump_init: bool = false; pub static mut dump_n: i32 = 0; pub static mut dump_last: u32 = 0; pub static mut dump_png: Option<GUID> = None;
pub fn qpc() -> i64 { unsafe { if VCLK_ON { return VCLK_Q + (VCLK_MS * gQpf as f64 / 1000.0) as i64; } } let mut q = 0i64; unsafe { windows_sys::Win32::System::Performance::QueryPerformanceCounter(&mut q); } q }
/// panel background: base fill, vertical gradient and the accent glow
pub unsafe fn panel_bg(p: *mut GpPath, x: f32, y: f32, w: f32, h: f32, o: f32, glass_on: bool) {
    fill_path(p, C_BG);
        if o > 0.02 && !glass_on {
            let sg = save_g(); GdipSetClipPath(G, p, CombineModeIntersect); let sa = gA; gA = o;
            { let a = pf(0.0, y); let b = pf(0.0, y + h); let mut lg = null_mut(); if GdipCreateLineBrush(&a, &b, AC(0xFF16161D), AC(0xFF0A0A0D), WrapModeTileFlipXY, &mut lg) == 0 { GdipFillRectangle(G, lg as *mut GpBrush, x, y, w, h); GdipDeleteBrush(lg as *mut GpBrush); } }
            { let mut el = null_mut(); GdipCreatePath(FillModeAlternate, &mut el); GdipAddPathEllipse(el, x - w * 0.15, y - h * 0.55, w * 0.75, h * 1.0); let mut pg = null_mut();
              if GdipCreatePathGradientFromPath(el, &mut pg) == 0 { let c = AC(acc_a(0x30)); let zc: ARGB = 0; let mut one = 1i32; GdipSetPathGradientCenterColor(pg, c); GdipSetPathGradientSurroundColorsWithCount(pg, &zc, &mut one); GdipFillPath(G, pg as *mut GpBrush, el); GdipDeleteBrush(pg as *mut GpBrush); } GdipDeletePath(el); }
            gA = sa; rest_g(sg); }
}
pub static mut BGC_BMP: *mut GpBitmap = null_mut(); pub static mut BGC_KEY: u64 = 0; pub static mut BGC_REBUILDS: u32 = 0; pub static mut BGC_HITS: u32 = 0;
/// At rest the background never changes: draw it once into a bitmap, then copy it 1:1 (saves ~10 ms a frame).
pub unsafe fn panel_bg_cached(p: *mut GpPath, x: f32, y: f32, w: f32, h: f32, o: f32) -> bool {
    let bx = (x * S).floor() as i32 - 1; let by = (y * S).floor() as i32 - 1;
    let bw = ((x + w) * S).ceil() as i32 + 1 - bx; let bh = ((y + h) * S).ceil() as i32 + 1 - by;
    if bw <= 0 || bh <= 0 { return false; }
    let key = (bx as u64 & 0xFFFF) | ((by as u64 & 0xFFFF) << 16) | ((bw as u64 & 0xFFFF) << 32) | ((bh as u64 & 0xFFF) << 48) | ((gIslandMode as u64 & 1) << 60);
    let key = key ^ ((gAcc & 0xF8F8F8) as u64).wrapping_mul(0x9E3779B97F4A7C15);
    if BGC_BMP.is_null() || BGC_KEY != key {
        if !BGC_BMP.is_null() { dispose_img(BGC_BMP as *mut GpImage); BGC_BMP = null_mut(); }
        let mut b = null_mut(); if GdipCreateBitmapFromScan0(bw, bh, 0, PixelFormat32bppPARGB, null_mut(), &mut b) != 0 || b.is_null() { return false; }
        let mut g = null_mut(); if GdipGetImageGraphicsContext(b as *mut GpImage, &mut g) != 0 { dispose_img(b as *mut GpImage); return false; }
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); GdipSetCompositingQuality(g, CompositingQualityHighSpeed); GdipGraphicsClear(g, 0);
        GdipTranslateWorldTransform(g, -bx as f32, -by as f32, MatrixOrderPrepend); GdipScaleWorldTransform(g, S, S, MatrixOrderPrepend);
        let sv = G; G = g; let sa = gA; gA = 1.0; panel_bg(p, x, y, w, h, o, false); gA = sa; G = sv; GdipDeleteGraphics(g);
        BGC_BMP = b; BGC_KEY = key; BGC_REBUILDS += 1;
    }
    BGC_HITS += 1; let st = save_g(); GdipResetWorldTransform(G); GdipSetInterpolationMode(G, InterpolationModeNearestNeighbor);
    GdipSetCompositingMode(G, CompositingModeSourceCopy); GdipDrawImageRectI(G, BGC_BMP as *mut GpImage, bx, by, bw, bh); rest_g(st); true
}
pub static mut PROF: [f64; 4] = [0.0; 4];
pub unsafe fn render() {
    let rq0 = qpc();
    { let mut dd = if gUiLastQ != 0 { ((rq0 - gUiLastQ) as f64 / gQpf as f64) as f32 } else { 0.0 }; gUiLastQ = rq0; if !(dd > 0.0) || dd > 0.25 { dd = 1.0 / (if gFrameHz > 0 { gFrameHz } else { 60 }) as f32; } else if dd > 0.05 { dd = 0.05; } if dd < 0.001 { dd = 0.001; } gUiDt = dd; }
    let d = orient(); let w = clampf(spW.x, 24.0, (WW - 6) as f32); let h = clampf(spH.x, 24.0, (WH - 6) as f32); let (mut x, mut y) = (0.0, 0.0); shape_rect(d, w, h, &mut x, &mut y);
    let m = 16.0; let (mut bx, mut by, mut bx2, mut by2) = (x - m, y - m, x + w + m, y + h + m);
    if bx < 0.0 { bx = 0.0; } if by < 0.0 { by = 0.0; } if bx2 > WW as f32 { bx2 = WW as f32; } if by2 > WH as f32 { by2 = WH as f32; }
    let (nbx, nby) = ((bx * S).floor() as i32, (by * S).floor() as i32); let (mut nbx2, mut nby2) = ((bx2 * S).ceil() as i32, (by2 * S).ceil() as i32);
    if nbx2 > PW { nbx2 = PW; } if nby2 > PH { nby2 = PH; }
    GdipResetClip(G); GdipResetWorldTransform(G);
    let (ux, uy, ux2, uy2) = (nbx.min(gBXp), nby.min(gBYp), nbx2.max(gBXp + gBWp), nby2.max(gBYp + gBHp));
    GdipSetClipRectI(G, ux, uy, ux2 - ux, uy2 - uy, CombineModeReplace); GdipGraphicsClear(G, 0);
    GdipSetClipRectI(G, nbx, nby, nbx2 - nbx, nby2 - nby, CombineModeReplace);
    gBXp = nbx; gBYp = nby; gBWp = nbx2 - nbx; gBHp = nby2 - nby;
    GdipScaleWorldTransform(G, S, S, MatrixOrderPrepend);
    gNH = 0; gA = 1.0; gOX = 0.0; gOY = 0.0;
    /* the panel stays black-and-white glass whatever the cover is (no per-track colour, and no colour fade forcing redraws) */
    gAcc = 0xFFEDEDF2; gAcc2 = 0xFFA9A9B4;
    let o = c01(spOpen.x); let dr = c01(spDrag.x); let r = if gIslandMode != 0 { w.min(h) / 2.0 * (1.0 - o) + 30.0 * o } else { 16.0 + 14.0 * o }; let r = { let k = c01(spNf.x) * (1.0 - o); r + (r.min(if gIslandMode != 0 { 34.0 } else { 22.0 }) - r) * k };
    let p;
    if dr > 0.02 { for k in (1..=3).rev() { let kf = k as f32; let s = rr_path(x - kf * 3.0, y - kf * 3.0 + 4.0, w + kf * 6.0, h + kf * 6.0, r + kf * 3.0); fill_path(s, ((0x16 as f32 * dr) as ARGB) << 24); GdipDeletePath(s); } p = rr_path(x, y, w, h, r); }
    else { if gIslandMode != 0 { for k in (1..=3).rev() { let kf = k as f32; let s = rr_path(x - kf * 2.5, y - kf * 2.5 + 3.0, w + kf * 5.0, h + kf * 5.0, r + kf * 2.5); fill_path(s, 0x12000000); GdipDeletePath(s); } } p = notch_path(d, x, y, w, h, r, 11.0); }
    nf_glow(x, y, w, h, r);
    let glass_on = gGlass != 0 && !gGlassBrush.is_null() && spOpen.x > 0.02;
    let ga = if glass_on { c01(spOpen.x * 1.6) * c01(now().wrapping_sub(gGlassT0) as f32 / 160.0) } else { 0.0 };
    GdipSetTextRenderingHint(G, if glass_on { TextRenderingHintAntiAliasGridFit } else { TextRenderingHintClearTypeGridFit });
    if glass_on && gOpen != 0 && ga < 0.99 { gSysAnim = 1; }
    if gGcOld.is_some() && now().wrapping_sub(gGcFadeT0) >= 280 { gGcOld = None; }
    let at_rest = o >= 1.0 && dr <= 0.0 && w == EXW as f32 && h == EXH as f32;
    let gcached = glass_on && ga >= 0.99 && at_rest && glass_cache_blit(d);
    if !gcached && (!glass_on || ga < 0.99) { if !(!glass_on && at_rest && panel_bg_cached(p, x, y, w, h, o)) { panel_bg(p, x, y, w, h, o, glass_on); } }
    if !gcached && glass_on && ga > 0.01 {
        GdipSetInterpolationMode(G, InterpolationModeNearestNeighbor);
        GdipFillPath(G, gGlassBrush as *mut GpBrush, p); GdipSetInterpolationMode(G, InterpolationModeBilinear);
        if ga < 0.99 { fill_path(p, ((((1.0 - ga) * 255.0 + 0.5) as u32 as u8) as ARGB) << 24); }
        stroke_rr(x + 0.5, y + 0.5, w - 1.0, h - 1.0, r, 0x30FFFFFF, 1.0); }
    let pq1 = qpc(); wall_island_streaks(G, p);
    let st0 = save_g();
    if o > 0.995 && dr < 0.01 && (w - EXW as f32).abs() < 0.5 && (h - EXH as f32).abs() < 0.5 { GdipSetClipRect(G, x, y, w, h, CombineModeIntersect); } else { GdipSetClipPath(G, p, CombineModeIntersect); }
    reg(if gOpen != 0 { ID_BG } else { ID_PILL }, x, y, w, h);
    let ca = 1.0 - c01(o * 2.5); let ta = c01(spToast.x); let na = c01(spNf.x); let rest = c01(1.0 - na * 2.2);
    if ca > 0.01 {
        if ta < 0.99 && rest > 0.01 { gA = ca * (1.0 - ta) * rest; draw_collapsed(d, x, y, w, h); }
        if ta > 0.01 && rest > 0.01 { gA = ca * ta * rest; draw_toast_content(x, y, w, h); }
        if na > 0.3 { gA = ca * c01((na - 0.3) / 0.7); nf_draw(x, y, w, h); }
    }
    if o > 0.3 {
        let al = c01((o - 0.35) / 0.5);
        let (mut ox, mut oy) = if d == 0 { (x + (w - EXW as f32) / 2.0, y) } else if d == 1 { (x, y + (h - EXH as f32) / 2.0) } else { (x + w - EXW as f32, y + (h - EXH as f32) / 2.0) };
        oy += (1.0 - al) * if d == 0 { -12.0 } else { 0.0 }; ox += (1.0 - al) * if d == 1 { -12.0 } else if d == 2 { 12.0 } else { 0.0 };
        let st = save_g(); GdipTranslateWorldTransform(G, ox, oy, MatrixOrderPrepend); gOX = ox; gOY = oy; gA = al; ai_origin(ox, oy);
        gGlassActive = glass_on as i32; let pq2 = qpc(); draw_header(); let pq3 = qpc(); draw_tabs(); let pq4 = qpc();
        let f = c01(spFade.x); let st2 = save_g(); GdipTranslateWorldTransform(G, 0.0, (1.0 - f) * 4.0, MatrixOrderPrepend); gOY = oy + (1.0 - f) * 4.0; gA = al * f;
        if gAiOpen != 0 { ai_bar(); gSysAnim = 1; } else {
            match gTab { T_TR => tab_tr(), T_WIN => tab_win(), T_CLIP => tab_clip(), T_REC => tab_rec(), T_CALC => tab_calc(), T_NOTE => tab_note(), T_SRCH => tab_search(), T_SYS => tab_sys(), T_WALL => tab_wall(), T_SET => tab_set(), _ => {} } }
        rest_g(st2); gOY = oy; gA = al; let pq5 = qpc();
        if gShowFps != 0 { let ms = |a: i64, b: i64| (b - a) as f64 * 1000.0 / gQpf as f64; PROF = [ms(rq0, pq1), ms(pq2, pq3), ms(pq3, pq4), ms(pq4, pq5)]; }
        tabs_tip();
        if spToast.x > 0.02 { let t = c01(spToast.x); gA = al * t; let tw = 360.0f32; let ty = EXH as f32 - 48.0 + (1.0 - t) * 14.0; fill_rr((EXW as f32 - tw) / 2.0, ty, tw, 34.0, 17.0, C_CARD3); if let Some(tt) = &gToastText { txt(tt, (EXW as f32 - tw) / 2.0 + 14.0, ty, tw - 28.0, 34.0, 12.5, 1, C_TXT, 1, 1, 1); } }
        rest_g(st); gOX = 0.0; gOY = 0.0; gA = 1.0; gGlassActive = 0;
    }
    ai_sync();
    let rt = now().wrapping_sub(gRipT); if gRipT != 0 && rt < 450 { let t = rt as f32 / 450.0; gA = 1.0; circle(gRipX, gRipY, 8.0 + 60.0 * t, ((((1.0 - t) * 40.0) as ARGB) << 24) | 0xFFFFFF); }
    if gShowFps != 0 { let q = qpc(); fps_fc += 1; if fps_t0 == 0 { fps_t0 = q; }
        if q - fps_t0 >= gQpf / 2 { fps_val = fps_fc as f32 * gQpf as f32 / (q - fps_t0) as f32; fps_fc = 0; fps_t0 = q; app_log(&format!("fps {:.0} render {:.2} ms tab {} open {} | bg {:.1} header {:.1} tabs {:.1} content {:.1} | bg cache hits {} rebuilds {} acc {:06X}", fps_val, gRenderMs, gTab, gOpen, PROF[0], PROF[1], PROF[2], PROF[3], BGC_HITS, BGC_REBUILDS, gAcc & 0xFFFFFF)); }
        let fb = cf!("%.0f fps · %.1f ms · %d Hz", fps_val, gRenderMs, gFrameHz); gA = 1.0; fill_rr(x + w / 2.0 - 75.0, y + h - 20.0, 150.0, 16.0, 8.0, 0xC0000000); txt(&fb, x + w / 2.0 - 75.0, y + h - 20.0, 150.0, 16.0, 10.0, 1, 0xFF30D158, 1, 1, 1); }
    rest_g(st0);
    { let mut pen = null_mut(); GdipCreatePen1((((0x14 + (0x12 as f32 * o) as i32) as ARGB) << 24) | 0xFFFFFF, 1.0, UnitPixel, &mut pen); GdipDrawPath(G, pen, p); GdipDeletePen(pen); }
    GdipDeletePath(p);
    GdipFlush(G, FlushIntentionSync);
    present();
    if gDev != 0 {
        if !dump_init { dump_init = true; let cl = from_pw(GetCommandLineW()); if let Some(v) = wfinds(&cl, "--panel-dump \"") { let v = v + 14; if let Some(e) = cl[v..].iter().position(|&c| c == '"' as u16) { if e < 259 { dump_dir = cl[v..v + e].to_vec(); } } } dump_png = png_clsid(); if dump_png.is_none() { dump_dir.clear(); } }
        if !dump_dir.is_empty() && TOUR_DUMP { let f = cf!("%ls\\t%07d.png", &dump_dir, VFRAME as i32); dump_n += 1; let zf = z(&f); GdipSaveImageToFile(gBmp as *mut GpImage, zf.as_ptr(), dump_png.as_ref().unwrap(), null()); }
        else if !dump_dir.is_empty() && VFPS == 0.0 && now().wrapping_sub(dump_last) >= DUMP_MS && dump_n < 600 { dump_last = now(); let f = cf!("%ls\\p%04d.png", &dump_dir, dump_n); dump_n += 1; let zf = z(&f); GdipSaveImageToFile(gBmp as *mut GpImage, zf.as_ptr(), dump_png.as_ref().unwrap(), null()); }
    }
    { let q2 = qpc(); gRenderMs = gRenderMs * 0.8 + 0.2 * ((q2 - rq0) as f64 * 1000.0 / gQpf as f64) as f32; }
    if gMX >= 0.0 { gHot = hit_at(gMX, gMY); }
}
/// a hover that starts an animation keeps it running
pub unsafe fn redraw() { if gAnimOn == 0 { gSysAnim = 0; render(); if gSysAnim != 0 && gOpen != 0 { kick(); } } }
/// ms==10: fast mode -> frames come from the message loop (high-res waitable timer, vsync-locked); timer 1 stays as a 16 ms backup for modal loops.
pub unsafe fn set_anim(ms: i32) {
    use windows_sys::Win32::Media::{timeBeginPeriod, timeEndPeriod};
    if gAnimMs == ms { return; } if ms == 10 && gHiRes == 0 { timeBeginPeriod(1); gHiRes = 1; } if ms != 10 && gHiRes != 0 { timeEndPeriod(1); gHiRes = 0; } gAnimMs = ms; gFast = (ms == 10) as i32;
    if ms != 0 { SetTimer(gW, 1, if ms == 10 { 16 } else { ms as u32 }, None); } else { KillTimer(gW, 1); }
}
pub unsafe fn kick() { if gAnimOn == 0 { gLastQ = qpc(); gAnimOn = 1; gFrameNext = gLastQ; } set_anim(10); }
pub unsafe fn frame_hz_update() {
    let mut hz = 0; let mon = MonitorFromRect(&gMon, MONITOR_DEFAULTTOPRIMARY); let mut mi: MONITORINFOEXW = zeroed(); mi.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(mon, &mut mi as *mut MONITORINFOEXW as *mut MONITORINFO) != 0 { let mut dm: DEVMODEW = zeroed(); dm.dmSize = size_of::<DEVMODEW>() as u16; if EnumDisplaySettingsW(mi.szDevice.as_ptr(), ENUM_CURRENT_SETTINGS, &mut dm) != 0 { hz = dm.dmDisplayFrequency as i32; } }
    if hz <= 1 { hz = 60; }
    let mut t = if hz < 60 { 60 } else { hz }; if t > 240 { t = 240; }
    gFrameHz = t; gFramePer = gQpf / t as i64; gVsync = (t == hz) as i32;
}
/// next frame time: phase-locked right after the compositor's vblank when the display runs at our rate
pub unsafe fn frame_next(t: i64) -> i64 {
    let per = gFramePer;
    if gVsync != 0 { let mut ti: DWM_TIMING_INFO = zeroed(); ti.cbSize = size_of::<DWM_TIMING_INFO>() as u32;
        if DwmGetCompositionTimingInfo(0, &mut ti) == S_OK && ti.qpcRefreshPeriod > 0 && ti.qpcVBlank > 0 {
            let rp = ti.qpcRefreshPeriod as i64;
            if rp > per * 9 / 10 && rp < per * 11 / 10 { let mut nt = ti.qpcVBlank as i64 + gQpf / 2000; if nt <= t + per / 2 { let k = (t + per / 2 - nt) / rp + 1; nt += k * rp; } return nt; } } }
    t + per
}
pub unsafe fn tick() {
    let q = qpc(); let mut dt = (q - gLastQ) as f32 / gQpf as f32; gLastQ = q; if dt > 0.05 { dt = 0.05; } if dt < 0.001 { dt = 0.001; }
    let n = now(); if gToastOn != 0 && n > gToastUntil { gToastOn = 0; }
    let nf_on = nf_tick();
    let (mut tw, mut th) = (0.0, 0.0); if gOpen != 0 { tw = EXW as f32; th = EXH as f32; } else { collapsed_dims(orient(), &mut tw, &mut th); }
    spW.t = tw; spH.t = th; spOpen.t = if gOpen != 0 { 1.0 } else { 0.0 }; spHover.t = if gInside != 0 && gOpen == 0 && gDragging == 0 { 1.0 } else { 0.0 }; spToast.t = if gToastOn != 0 { 1.0 } else { 0.0 }; spDrag.t = if gDragging != 0 { 1.0 } else { 0.0 }; spTabX.t = tab_vis(gTab); spFade.t = 1.0;
    spTog[0].t = optAuto as f32; spTog[1].t = optHideFS as f32; spTog[2].t = optClipToast as f32; spTog[3].t = optRecAudio as f32; spTog[4].t = optRecCursor as f32; spTog[5].t = optHideCap as f32; spTog[6].t = optFaceId as f32; spTog[7].t = optNf as f32; spTog[8].t = (optNf != 0 && optNfHide != 0) as i32 as f32;
    let mut mv = 0;
    mv |= sp_step(&mut spOpen, dt, 200.0, 20.0, 0.002);
    { let dm = if nf_showing() { 19.0 } else { 33.0 }; mv |= sp_step(&mut spW, dt, 250.0, dm, 0.3); mv |= sp_step(&mut spH, dt, 250.0, dm, 0.3); }
    mv |= sp_step(&mut spHover, dt, 320.0, 28.0, 0.003); mv |= sp_step(&mut spToast, dt, 260.0, 28.0, 0.003); mv |= sp_step(&mut spDrag, dt, 300.0, 30.0, 0.003);
    mv |= sp_step(&mut spTabX, dt, 360.0, 39.0, 0.002); spTabP.t = 1.0; mv |= sp_step(&mut spTabP, dt, 300.0, 36.0, 0.002); mv |= sp_step(&mut spFade, dt, 260.0, 33.0, 0.003);
    for i in 0..9 { mv |= sp_step(&mut spTog[i], dt, 420.0, 34.0, 0.003); }
    mv |= sp_step(&mut spNf, dt, 240.0, 26.0, 0.003);
    if gDragging == 0 { mv |= sp_step(&mut spWX, dt, 170.0, 23.0, 0.4); mv |= sp_step(&mut spWY, dt, 170.0, 23.0, 0.4); }
    gSysAnim = 0; render();
    let rec = gRecOn.load(SeqCst) != 0;
    let fast = mv != 0 || (gSysAnim != 0 && gOpen != 0) || gTrLoading != 0 || gSrchLoading != 0 || (gRipT != 0 && n.wrapping_sub(gRipT) < 450) || gDragging != 0 || gVolDrag != 0
        || (gPlaying != 0 && gHidden == 0) || (nf_on && gHidden == 0);   // music bars and progress move at the display rate, not 15 fps
    let slow = gHidden == 0 && (n < gVolShowUntil.wrapping_add(300) || gPlaying != 0 || (rec && gOpen == 0) || gToastOn != 0 || (gOpen != 0 && gTab == T_REC && rec) || (gSpLoading != 0 && gOpen != 0));
    if fast { set_anim(10); }
    else if gToastOn != 0 && gToastKind == 5 { set_anim(16); }
    else if slow { set_anim(if (gToastOn != 0 && gToastKind == 1) || gPlaying != 0 { 66 } else { 250 }); }
    else { set_anim(0); gAnimOn = 0; }
}

// ---------- state ----------
pub unsafe fn set_focus_for_tab() { gFocus = if gTab == T_TR { addr_of_mut!(edTr) } else if gTab == T_NOTE { addr_of_mut!(edNote) } else if gTab == T_SRCH { addr_of_mut!(edSrch) } else { null_mut() }; }
pub unsafe fn set_tab(t: i32) { if t < 0 || t >= NT || !tab_on(t) { return; } if t != gTab { gRgbOpen = 0; } gAiOpen = 0; if t != gTab { gTabPrev = gTab; gTab = t; spTabP.x = 0.0; spTabP.v = 0.0; spFade.x = 0.45; spFade.v = 0.0; } if t == T_WIN { refresh_wins(); } set_focus_for_tab(); kick(); }

// frosted glass, all heavy work off the UI thread (see q7.c for the full description)
pub struct GlassJob { pub id: i32, pub live: i32, pub bakeonly: bool, pub level: i32, pub tint: i32, pub dock: i32, pub d: i32, pub dw: i32, pub dh: i32, pub pw: i32, pub ph: i32, pub skip: bool, pub s: f32, pub src: RECT, pub px: Option<Vec<u8>>, pub hash: u32, pub prev: u32, pub mask: Option<*const GlassMask>, pub tex: Option<Vec<u8>>, pub cache: Option<Vec<u8>> }
pub static mut gGlassHash: u32 = 0; pub static mut gBehindSig: u32 = 0; pub static mut gGlassBusy: i32 = 0; pub static mut gGlassCapId: i32 = 0; pub static mut gGlassBusyT: u32 = 0; pub static mut gGlassLastCap: u32 = 0;
pub static mut gGlassSmall: Option<Vec<u8>> = None; pub static mut gGlassSmallW: i32 = 0; pub static mut gGlassSmallH: i32 = 0; pub static mut gGlassTexPx: Option<Vec<u8>> = None;
fn glass_blur(px: &mut [u8], dw: i32, dh: i32, level: i32) {
    let (dw, dh) = (dw as usize, dh as usize); let mut tmp = vec![0u8; dw * dh * 4];
    let np = if level == 1 { 2 } else if level == 2 { 3 } else { 4 };
    for _ in 0..np {
        for y in 0..dh { for x in 0..dw { let (mut s0, mut s1, mut s2, mut c) = (0u32, 0u32, 0u32, 0u32); for k in -2i32..=2 { let xx = (x as i32 + k).clamp(0, dw as i32 - 1) as usize; let q = (y * dw + xx) * 4; s0 += px[q] as u32; s1 += px[q + 1] as u32; s2 += px[q + 2] as u32; c += 1; } let d = (y * dw + x) * 4; tmp[d] = (s0 / c) as u8; tmp[d + 1] = (s1 / c) as u8; tmp[d + 2] = (s2 / c) as u8; tmp[d + 3] = 255; } }
        for y in 0..dh { for x in 0..dw { let (mut s0, mut s1, mut s2, mut c) = (0u32, 0u32, 0u32, 0u32); for k in -2i32..=2 { let yy = (y as i32 + k).clamp(0, dh as i32 - 1) as usize; let q = (yy * dw + x) * 4; s0 += tmp[q] as u32; s1 += tmp[q + 1] as u32; s2 += tmp[q + 2] as u32; c += 1; } let d = (y * dw + x) * 4; px[d] = (s0 / c) as u8; px[d + 1] = (s1 / c) as u8; px[d + 2] = (s2 / c) as u8; px[d + 3] = 255; } }
    }
}
/// bilinear upscale of the blurred snapshot to the device-size canvas, then tint + 6% white + top highlight band
fn glass_bake_px(src: &[u8], dw: i32, dh: i32, out: &mut [u8], pw: i32, ph: i32, s: f32, level: i32, tint: i32, dock: i32) {
    const TA: [u8; 4] = [255, 0x40, 0x5C, 0x7A]; const TT: [u32; 4] = [0x000000, 0x0A1430, 0x2A1808, 0x1C1C1E];
    let ta = TA[(level & 3) as usize] as f32 / 255.0; let wa = 16.0 / 255.0; let tc = TT[(tint & 3) as usize]; let tcc = [(tc & 255) as f32, ((tc >> 8) & 255) as f32, ((tc >> 16) & 255) as f32];
    let (dwu, pwu) = (dw as usize, pw as usize); let mut xi = vec![0usize; pwu]; let mut xf = vec![0i32; pwu]; let mut row = vec![0i32; dwu * 3];
    let kx = dw as f32 / (pw as f32 + 8.0 * s); let ky = dh as f32 / (ph as f32 + 8.0 * s);
    for X in 0..pwu { let mut u = (X as f32 + 0.5 + 4.0 * s) * kx - 0.5; if u < 0.0 { u = 0.0; } let mut i0 = u as i32; let mut f = u - i0 as f32; if i0 >= dw - 1 { i0 = dw - 1; f = 0.0; } xi[X] = i0 as usize; xf[X] = (f * 256.0 + 0.5) as i32; }
    let py = (if dock == 0 { 0.0 } else { (WH - EXH) as f32 / 2.0 }) * s; let band = 120.0 * s;
    for Y in 0..ph as usize {
        let mut v = (Y as f32 + 0.5 + 4.0 * s) * ky - 0.5; if v < 0.0 { v = 0.0; } let mut j0 = v as i32; let mut fy = v - j0 as f32; if j0 >= dh - 1 { j0 = dh - 1; fy = 0.0; } let j1 = if j0 + 1 < dh { j0 + 1 } else { j0 }; let wy = (fy * 256.0 + 0.5) as i32;
        let r0 = j0 as usize * dwu * 4; let r1 = j1 as usize * dwu * 4;
        for x in 0..dwu { for c in 0..3 { row[x * 3 + c] = src[r0 + x * 4 + c] as i32 * (256 - wy) + src[r1 + x * 4 + c] as i32 * wy; } }
        let yc = Y as f32 + 0.5; let sa = if yc >= py && yc < py + band { (0x1C as f32 / 255.0) * (1.0 - (yc - py) / band) } else { 0.0 };
        let mm = ((1.0 - ta) * (1.0 - wa) * (1.0 - sa) * 65536.0 + 0.5) as i32; let mut aa = [0i32; 3];
        for c in 0..3 { aa[c] = ((((tcc[c] * ta) * (1.0 - wa) + 255.0 * wa) * (1.0 - sa) + 255.0 * sa) * 65536.0 + 0.5) as i32; }
        let o = Y * pwu * 4;
        for X in 0..pwu { let i0 = xi[X]; let i1 = if i0 + 1 < dwu { i0 + 1 } else { i0 }; let fx = xf[X];
            /* black-and-white glass: the blurred backdrop keeps its light and shade but not its colour */
            let mut cvs = [0i32; 3]; for c in 0..3 { cvs[c] = ((row[i0 * 3 + c] as i64 * (256 - fx) as i64 + row[i1 * 3 + c] as i64 * fx as i64 + 32768) >> 16) as i32; } let lum = (cvs[0] * 29 + cvs[1] * 150 + cvs[2] * 77) >> 8;
            /* bright backdrops (a sunny wallpaper) are toned down so white text and icons stay readable */
            let lum = if lum > 92 { 92 + ((lum - 92) >> 2) } else { lum };
            for c in 0..3 { let cv = lum; let ov = ((cv as i64 * mm as i64 + aa[c] as i64 + 32768) >> 16) as i32; out[o + X * 4 + c] = if ov > 255 { 255 } else { ov as u8 }; }
            out[o + X * 4 + 3] = 255; } }
}
/// resting panel = texture x shape coverage, then the 0x30 white edge line on top (premultiplied)
fn glass_compose(tex: &[u8], m: &GlassMask, out: &mut [u8], n: usize) {
    for i in 0..n { let (c, s) = (m.cov[i] as u32, m.sc[i] as u32); let o = i * 4;
        if (c | s) == 0 { out[o] = 0; out[o + 1] = 0; out[o + 2] = 0; out[o + 3] = 0; continue; }
        let as_ = (s * 0x30 + 127) / 255; let ia = 255 - as_;
        for k in 0..3 { let b = (tex[o + k] as u32 * c + 127) / 255; out[o + k] = (as_ + (b * ia + 127) / 255) as u8; }
        out[o + 3] = (as_ + (c * ia + 127) / 255) as u8; }
}
unsafe fn glass_thread(mut j: Box<GlassJob>) {
    if !j.bakeonly {
        DwmFlush();
        let (sw, sh, dw, dh) = (j.src.right - j.src.left, j.src.bottom - j.src.top, j.dw, j.dh);
        let sdc = GetDC(0); let m1 = CreateCompatibleDC(sdc);
        let mut bi: BITMAPINFO = zeroed(); bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32; bi.bmiHeader.biWidth = sw; bi.bmiHeader.biHeight = -sh; bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32;
        let mut bits: *mut c_void = null_mut(); let hb = CreateDIBSection(m1, &bi, DIB_RGB_COLORS, &mut bits, 0, 0);
        if hb != 0 && !bits.is_null() { let o1 = SelectObject(m1, hb); BitBlt(m1, 0, 0, sw, sh, sdc, j.src.left, j.src.top, SRCCOPY); GdiFlush(); SelectObject(m1, o1); }
        PostMessageW(gW, WM_GLASSCAP, j.id as usize, 0);
        if hb != 0 && !bits.is_null() { let mut px = vec![0u8; (dw * dh * 4) as usize]; let sp = bits as *const u8;
            for y in 0..dh { let y0 = y * sh / dh; let mut y1 = (y + 1) * sh / dh; if y1 <= y0 { y1 = y0 + 1; }
                for x in 0..dw { let x0 = x * sw / dw; let mut x1 = (x + 1) * sw / dw; if x1 <= x0 { x1 = x0 + 1; } let (mut s0, mut s1, mut s2, mut c) = (0u32, 0u32, 0u32, 0u32);
                    let mut yy = y0; while yy < y1 { let mut xx = x0; while xx < x1 { let r = sp.add(((yy * sw + xx) * 4) as usize); s0 += *r as u32; s1 += *r.add(1) as u32; s2 += *r.add(2) as u32; c += 1; xx += 2; } yy += 2; }
                    let d = ((y * dw + x) * 4) as usize; px[d] = (s0 / c) as u8; px[d + 1] = (s1 / c) as u8; px[d + 2] = (s2 / c) as u8; px[d + 3] = 255; } }
            /* tests only: CAPYOS_GLASS_TEST = a raw picture (u32 w, u32 h, BGRA) put behind the glass instead of the screen */
            if gDev != 0 { if let Ok(f) = std::env::var("CAPYOS_GLASS_TEST") { if let Ok(b) = std::fs::read(&f) { if b.len() > 8 {
                let (iw, ih) = (u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as i32, u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as i32);
                if iw > 0 && ih > 0 && b.len() >= 8 + (iw * ih * 4) as usize { for y in 0..dh { for x in 0..dw { let sx = x * iw / dw; let sy = y * ih / dh; let q = 8 + ((sy * iw + sx) * 4) as usize; let d = ((y * dw + x) * 4) as usize; px[d] = b[q]; px[d + 1] = b[q + 1]; px[d + 2] = b[q + 2]; px[d + 3] = 255; } } } } } } }
            glass_blur(&mut px, dw, dh, j.level);
            for i in 0..(dw * dh) as usize { let q = i * 4; let l = 0.114 * px[q] as f32 + 0.587 * px[q + 1] as f32 + 0.299 * px[q + 2] as f32; for c in 0..3 { let v = l + (px[q + c] as f32 - l) * 1.8; px[q + c] = if v < 0.0 { 0 } else if v > 255.0 { 255 } else { v as u8 }; } px[q + 3] = 255; }
            { let mut hh: u32 = 2166136261; let mut i = 0; while i < (dw * dh * 4) as usize { hh = (hh ^ (px[i] >> 2) as u32).wrapping_mul(16777619); hh = (hh ^ (px[i + 1] >> 2) as u32).wrapping_mul(16777619); hh = (hh ^ (px[i + 2] >> 2) as u32).wrapping_mul(16777619); i += 4; } j.hash = hh; }
            j.px = Some(px); }
        if hb != 0 { DeleteObject(hb); } DeleteDC(m1); ReleaseDC(0, sdc);
        if j.px.is_some() && j.live == 1 && j.hash == j.prev { j.skip = true; }
    }
    if j.px.is_some() && !j.skip { let n = (j.pw * j.ph) as usize; let mut tex = vec![0u8; n * 4];
        glass_bake_px(j.px.as_ref().unwrap(), j.dw, j.dh, &mut tex, j.pw, j.ph, j.s, j.level, j.tint, j.dock);
        if let Some(m) = j.mask { let mut cache = vec![0u8; n * 4]; glass_compose(&tex, &*m, &mut cache, n); j.cache = Some(cache); }
        j.tex = Some(tex); }
    let p = Box::into_raw(j); if PostMessageW(gW, WM_GLASSDONE, 0, p as isize) == 0 { drop(Box::from_raw(p)); }
}
/// texture for the animated (non-resting) frames: a GDI+ texture brush over the worker's pixels
pub unsafe fn glass_set_tex(px: Option<Vec<u8>>) {
    if !gGlassBrush.is_null() { GdipDeleteBrush(gGlassBrush as *mut GpBrush); gGlassBrush = null_mut(); }
    if !gGlassTex.is_null() { dispose_img(gGlassTex as *mut GpImage); gGlassTex = null_mut(); }
    gGlassTexPx = None; let px = match px { Some(p) => p, None => return }; gGlassTexPx = Some(px);
    let pp = gGlassTexPx.as_mut().unwrap().as_mut_ptr();
    if GdipCreateBitmapFromScan0(PW, PH, PW * 4, PixelFormat32bppPARGB, pp, &mut gGlassTex) == 0 && !gGlassTex.is_null() {
        if GdipCreateTexture(gGlassTex as *mut GpImage, WrapModeClamp, &mut gGlassBrush) == 0 && !gGlassBrush.is_null() { GdipScaleTextureTransform(gGlassBrush, 1.0 / S, 1.0 / S, MatrixOrderPrepend); } else { gGlassBrush = null_mut(); } }
}
pub unsafe fn glass_drop_shown() { glass_set_tex(None); gGcCache = None; gGcOld = None; gGcD = -1; }
pub unsafe fn glass_free_all() { glass_drop_shown(); gGlassSmall = None; gGlassHash = 0; gGlassJobId += 1; gGlassBusy = 0; }
pub unsafe fn glass_resting() -> bool { gOpen != 0 && spOpen.x >= 1.0 && spDrag.x <= 0.0 && spW.x == EXW as f32 && spH.x == EXH as f32 }
pub unsafe fn glass_done(mut j: Box<GlassJob>) {
    if j.id == gGlassCapId && optHideCap == 0 { SetWindowDisplayAffinity(gW, 0); }
    if j.id == gGlassJobId { gGlassBusy = 0;
        if gGlass != 0 && j.tex.is_some() && !j.skip {
            if !j.bakeonly && j.px.is_some() { gGlassSmall = j.px.take(); gGlassSmallW = j.dw; gGlassSmallH = j.dh; gGlassHash = j.hash; }
            let shown = j.live != 0 && j.cache.is_some() && gGcCache.is_some() && gGcD == j.d && glass_resting() && now().wrapping_sub(gGlassT0) >= 160;
            glass_set_tex(j.tex.take());
            if shown { gGcOld = gGcCache.take(); gGcFadeT0 = now(); } else { gGcCache = None; gGcOld = None; }
            gGcD = if j.cache.is_some() { j.d } else { -1 }; gGcCache = j.cache.take();
            if j.live == 0 { gGlassT0 = now(); }
            kick(); }
    }
}
pub unsafe fn glass_run(j: Box<GlassJob>) {
    gGlassBusy = 1; gGlassBusyT = now();
    let p = SendPtr(Box::into_raw(j)); spawn(move || { let p = p; glass_thread(Box::from_raw(p.0)) });
}
/// cheap signature of the windows behind the open panel: z-order, position, title (InternalGetWindowText sends no messages)
struct BehindCtx { r: RECT, h: u32, n: i32 }
unsafe extern "system" fn behind_cb(wn: HWND, lp: LPARAM) -> BOOL {
    let c = &mut *(lp as *mut BehindCtx); if wn == gW || IsWindowVisible(wn) == 0 || IsIconic(wn) != 0 { return 1; }
    let mut cl: u32 = 0; if DwmGetWindowAttribute(wn, 14, &mut cl as *mut u32 as *mut c_void, 4) == S_OK && cl != 0 { return 1; }
    let mut wr: RECT = zeroed(); let mut ir: RECT = zeroed(); if GetWindowRect(wn, &mut wr) == 0 || IntersectRect(&mut ir, &wr, &c.r) == 0 { return 1; }
    let mut h = c.h; h = (h ^ wn as u32).wrapping_mul(16777619); h = (h ^ wr.left as u32).wrapping_mul(16777619); h = (h ^ wr.top as u32).wrapping_mul(16777619); h = (h ^ wr.right as u32).wrapping_mul(16777619); h = (h ^ wr.bottom as u32).wrapping_mul(16777619);
    let mut t = [0u16; 96]; let n = InternalGetWindowText(wn, t.as_mut_ptr(), 96); for i in 0..n.max(0) as usize { h = (h ^ t[i] as u32).wrapping_mul(16777619); }
    c.h = h; c.n += 1; if c.n >= 24 { return 0; }
    if EqualRect(&ir, &c.r) != 0 && (GetWindowLongW(wn, GWL_EXSTYLE) as u32 & (WS_EX_LAYERED | WS_EX_TRANSPARENT)) == 0 { return 0; }
    1
}
pub unsafe fn behind_sig() -> u32 {
    let (mut wx, mut wy) = (0.0, 0.0); dock_pos(gDock, gAlong, 1, &mut wx, &mut wy); let l = wx as i32; let t = wy as i32;
    let mut c = BehindCtx { r: RECT { left: l, top: t, right: l + PW, bottom: t + PH }, h: 2166136261, n: 0 };
    EnumWindows(Some(behind_cb), &mut c as *mut BehindCtx as isize); c.h
}
pub unsafe fn glass_capture() { glass_capture_x(0); }
/// live: 0 = panel opening, 1 = background refresh, 2 = forced (glass level changed)
pub unsafe fn glass_capture_x(live: i32) {
    if gGlass == 0 || gW == 0 { return; }
    let (mut wx, mut wy) = (0.0, 0.0); dock_pos(gDock, gAlong, 1, &mut wx, &mut wy);
    gGlassJobId += 1; let l = wx as i32; let t = wy as i32;
    let j = Box::new(GlassJob { id: gGlassJobId, live, bakeonly: false, level: gGlass, tint: gGlassTint, dock: gDock, d: gDock, dw: PW / 8, dh: PH / 8, pw: PW, ph: PH, skip: false, s: S, src: RECT { left: l, top: t, right: l + PW, bottom: t + PH }, px: None, hash: 0, prev: gGlassHash, mask: None, tex: None, cache: None });
    if j.dw < 8 || j.dh < 8 { return; }
    let mut j = j; j.mask = glass_mask(j.d);
    if live == 0 { glass_drop_shown(); }
    gBehindSig = behind_sig(); gGlassLastCap = now();
    gGlassCapId = j.id; if optHideCap == 0 { SetWindowDisplayAffinity(gW, 0x11); }
    glass_run(j);
}
/// tint changed: re-bake the last snapshot, no new capture
pub unsafe fn glass_rebake() {
    if gGlass == 0 { return; } let small = match &gGlassSmall { Some(s) => s.clone(), None => { glass_capture_x(if gOpen != 0 { 2 } else { 0 }); return; } };
    gGlassJobId += 1;
    let j = Box::new(GlassJob { id: gGlassJobId, live: 2, bakeonly: true, level: gGlass, tint: gGlassTint, dock: gDock, d: gDock, dw: gGlassSmallW, dh: gGlassSmallH, pw: PW, ph: PH, skip: false, s: S, src: zeroed(), px: Some(small), hash: 0, prev: 0, mask: glass_mask(gDock), tex: None, cache: None });
    glass_run(j);
}
pub unsafe fn island_set(m: i32) { if m == gIslandMode { return; } gIslandMode = m; save_settings(); for i in 0..3 { gMask[i] = None; } glass_drop_shown(); if gGlass != 0 && gOpen != 0 { glass_capture(); } upd_win_target(); kick(); }
pub unsafe fn vol_from_mouse(id: i32, mx: f32, my: f32) { let h = match hit_find(id) { Some(h) => h, None => return }; let v = if h.h > h.w { 1.0 - (my - (h.y + 6.0)) / (h.h - 12.0) } else { (mx - (h.x + 6.0)) / (h.w - 12.0) }; if id == ID_NF_VOL { gNfVol = c01(v); return; } vol_set(c01(v)); }
pub unsafe fn set_open(o: i32) {
    if o == gOpen { return; } gOpen = o; gAway = 0;
    if o != 0 { if gHidden != 0 { ShowWindow(gW, SW_SHOWNOACTIVATE); gHidden = 0; } glass_capture(); SetTimer(gW, 20, 700, None); if gTab == T_WIN { refresh_wins(); } set_focus_for_tab(); gBlink = 1; SetTimer(gW, 3, 530, None); KillTimer(gW, 9); }
    else { gAiOpen = 0; notes_save(); KillTimer(gW, 20); KillTimer(gW, 3); gFocus = null_mut(); SetTimer(gW, 9, 3000, None); }
    upd_win_target(); kick();
}
pub unsafe fn apply_capture_hide() { if gW != 0 { SetWindowDisplayAffinity(gW, if optHideCap != 0 { 0x11 } else { 0 }); } }
#[cfg(feature = "pro")] pub unsafe fn srch_submit() { if edSrch.n() == 0 { return; } let q: WS = edSrch.b[..edSrch.b.len().min(255)].to_vec(); KillTimer(gW, 12); srch_clear_sug(); start_results(&q); }
