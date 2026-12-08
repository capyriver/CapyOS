// ---- rgb.inc: RGB studio (edge-light colour picker inside the panel) ----
pub static mut gRgbOpen: i32 = 0; pub static mut gRgbDrag: i32 = 0; pub static mut gRgbH: f32 = 350.0; pub static mut gRgbS: f32 = 0.78; pub static mut gRgbV: f32 = 0.91;
pub fn hsv_rgb(h: f32, s: f32, v: f32) -> u32 {
    let mut h = h % 360.0; if h < 0.0 { h += 360.0; } let c = v * s; let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs()); let m = v - c; let (mut r, mut g, mut b) = (0.0, 0.0, 0.0); let k = (h / 60.0) as i32;
    match k { 0 => { r = c; g = x; } 1 => { r = x; g = c; } 2 => { g = c; b = x; } 3 => { g = x; b = c; } 4 => { r = x; b = c; } _ => { r = c; b = x; } }
    (((r + m) * 255.0).round() as u32) << 16 | (((g + m) * 255.0).round() as u32) << 8 | ((b + m) * 255.0).round() as u32
}
pub unsafe fn rgb_hsv(c: u32) { let r = ((c >> 16) & 255) as f32 / 255.0; let g = ((c >> 8) & 255) as f32 / 255.0; let b = (c & 255) as f32 / 255.0; let mx = r.max(g.max(b)); let mn = r.min(g.min(b)); let d = mx - mn;
    gRgbV = mx; gRgbS = if mx > 0.0 { d / mx } else { 0.0 }; if d > 0.0001 { let mut h = if mx == r { ((g - b) / d) % 6.0 } else if mx == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 }; h *= 60.0; if h < 0.0 { h += 360.0; } gRgbH = h; } }
pub unsafe fn rgb_apply(c: u32) { gEdgeColor = c & 0xFFFFFF; gEdgeMode = 2; kick(); }
pub unsafe fn rgb_open() { gRgbOpen = 1; rgb_hsv(gEdgeColor); if gEdgeMode != 2 { gEdgeMode = 2; wall_save(); } kick(); }
pub unsafe fn rgb_from_mouse(id: i32, mx: f32, my: f32) { let h = match hit_find(id) { Some(h) => h, None => return };
    if id == ID_RGB_SV { gRgbS = c01((mx - h.x) / h.w); gRgbV = 1.0 - c01((my - h.y) / h.h); rgb_apply(hsv_rgb(gRgbH, gRgbS, gRgbV)); }
    else if id == ID_RGB_HUE { gRgbH = c01((my - h.y) / h.h) * 359.9; rgb_apply(hsv_rgb(gRgbH, gRgbS, gRgbV)); }
    else { let sh = if id == ID_RGB_R { 16 } else if id == ID_RGB_G { 8 } else { 0 }; let v = (c01((mx - h.x) / h.w) * 255.0).round() as u32; let c = (gEdgeColor & !(0xFFu32 << sh)) | (v << sh); let oh = gRgbH; rgb_hsv(c); if gRgbS < 0.001 { gRgbH = oh; } rgb_apply(c); } }
pub static RGB_PRESETS: [u32; 16] = [0xFF2D55, 0xFF375F, 0xFF6B00, 0xFFC300, 0xF5FF3B, 0x7CFF4F, 0x00FF9C, 0x00F0FF, 0x00A2FF, 0x3D5AFE, 0x7C4DFF, 0xB64DFF, 0xFF4DF5, 0xFF85B8, 0xFFFFFF, 0xE8324F];
pub unsafe fn grad_rect(x: f32, y: f32, w: f32, h: f32, r: f32, c1: ARGB, c2: ARGB, vertical: bool) {
    let p = rr_path(x, y, w, h, r); let a = pf(x, y); let b = pf(if vertical { x } else { x + w }, if vertical { y + h } else { y }); let mut lg = null_mut();
    if GdipCreateLineBrush(&a, &b, AC(c1), AC(c2), WrapModeTileFlipXY, &mut lg) == 0 { GdipFillPath(G, lg as *mut GpBrush, p); GdipDeleteBrush(lg as *mut GpBrush); } GdipDeletePath(p);
}
pub unsafe fn rgb_bar(id: i32, x: f32, y: f32, w: f32, lb: &str, sh: u32) {
    let c = gEdgeColor & 0xFFFFFF; let c0 = c & !(0xFFu32 << sh); let c1 = c | (0xFFu32 << sh); reg(id, x - 8.0, y - 9.0, w + 16.0, 18.0); let t = hv(id); let v = ((c >> sh) & 255) as f32 / 255.0;
    txt(lb, x - 24.0, y - 9.0, 18.0, 18.0, 11.5, 1, C_TXT2, 0, 1, 1);
    grad_rect(x, y - 5.0, w, 10.0, 5.0, 0xFF000000 | c0, 0xFF000000 | c1, false); stroke_rr(x + 0.5, y - 4.5, w - 1.0, 9.0, 4.5, 0x22FFFFFF, 1.0);
    let hx = x + v * w; circle(hx, y, 7.5 + 1.5 * t, 0xFFFFFFFF); circle(hx, y, 5.0 + 1.5 * t, 0xFF000000 | c);
    txt(&cf!("%d", ((c >> sh) & 255) as i32), x + w + 8.0, y - 9.0, 34.0, 18.0, 11.5, 1, C_TXT, 2, 1, 1);
}
pub unsafe fn tab_rgb() {
    let c = gEdgeColor & 0xFFFFFF; let ac = 0xFF000000 | c;
    fill_rr(24.0, 124.0, 672.0, 302.0, 20.0, C_CARD); stroke_rr(24.5, 124.5, 671.0, 301.0, 20.0, 0x0EFFFFFF, 1.0);
    txt(WL("RGB studio", "RGB-студия", "RGB 工作室"), 42.0, 132.0, 300.0, 30.0, 17.0, 1, C_TXT, 0, 1, 1);
    txt(WL("Applies to the desktop glow as you drag", "Меняется на рабочем столе прямо во время выбора", "拖动时实时应用到桌面光效"), 200.0, 132.0, 300.0, 30.0, 11.5, 0, C_TXT3, 0, 1, 1);
    button(ID_RGB_DONE, 588.0, 132.0, 92.0, 30.0, WL("Done", "Готово", "完成"), 1);
    { let (x, y, s) = (42.0f32, 172.0f32, 206.0f32); reg(ID_RGB_SV, x, y, s, s); let pure = hsv_rgb(gRgbH, 1.0, 1.0);
      grad_rect(x, y, s, s, 14.0, 0xFFFFFFFF, 0xFF000000 | pure, false); grad_rect(x, y, s, s, 14.0, 0x00000000, 0xFF000000, true); stroke_rr(x + 0.5, y + 0.5, s - 1.0, s - 1.0, 14.0, 0x26FFFFFF, 1.0);
      let cx = x + gRgbS * s; let cy = y + (1.0 - gRgbV) * s; ring(cx, cy, 9.0, 0xFFFFFFFF, 2.5); ring(cx, cy, 11.0, 0x66000000, 1.0); circle(cx, cy, 6.5, ac); }
    { let (x, y, w, h) = (262.0f32, 172.0f32, 22.0f32, 206.0f32); reg(ID_RGB_HUE, x - 4.0, y, w + 8.0, h); let p = rr_path(x, y, w, h, 11.0); let a = pf(x, y); let b = pf(x, y + h); let mut lg = null_mut();
      if GdipCreateLineBrush(&a, &b, 0xFFFF0000, 0xFFFF0000, WrapModeTileFlipXY, &mut lg) == 0 { let cols: [ARGB; 7] = [0xFFFF0000, 0xFFFFFF00, 0xFF00FF00, 0xFF00FFFF, 0xFF0000FF, 0xFFFF00FF, 0xFFFF0000]; let pos = [0.0f32, 1.0 / 6.0, 2.0 / 6.0, 3.0 / 6.0, 4.0 / 6.0, 5.0 / 6.0, 1.0]; GdipSetLinePresetBlend(lg, cols.as_ptr(), pos.as_ptr(), 7); GdipFillPath(G, lg as *mut GpBrush, p); GdipDeleteBrush(lg as *mut GpBrush); }
      GdipDeletePath(p); let hy = y + gRgbH / 360.0 * h; fill_rr(x - 3.0, hy - 5.0, w + 6.0, 10.0, 5.0, 0xFFFFFFFF); fill_rr(x, hy - 3.0, w, 6.0, 3.0, 0xFF000000 | hsv_rgb(gRgbH, 1.0, 1.0)); }
    { let (x, y, w, h) = (304.0f32, 172.0f32, 376.0f32, 70.0f32); fill_rr(x, y, w, h, 18.0, 0xFF0B0B10);
      for k in (1..=5).rev() { let kf = k as f32; stroke_rr(x + 3.0 - kf * 0.5, y + 3.0 - kf * 0.5, w - 6.0 + kf, h - 6.0 + kf, 16.0, (((18 + k * 6) as ARGB) << 24) | c, kf * 3.2); }
      stroke_rr(x + 3.0, y + 3.0, w - 6.0, h - 6.0, 16.0, ac, 2.0); circle(x + 40.0, y + h / 2.0, 17.0, ac); ring(x + 40.0, y + h / 2.0, 17.0, 0x55FFFFFF, 1.5);
      txt(&cf!("#%06X", c), x + 68.0, y + 10.0, 200.0, 30.0, 20.0, 1, C_TXT, 0, 1, 1);
      txt(&cf!("H %d°  S %d%%  B %d%%", gRgbH as i32, (gRgbS * 100.0 + 0.5) as i32, (gRgbV * 100.0 + 0.5) as i32), x + 68.0, y + 38.0, 300.0, 20.0, 11.5, 0, C_TXT2, 0, 1, 1); }
    rgb_bar(ID_RGB_R, 330.0, 262.0, 300.0, "R", 16); rgb_bar(ID_RGB_G, 330.0, 290.0, 300.0, "G", 8); rgb_bar(ID_RGB_B, 330.0, 318.0, 300.0, "B", 0);
    for i in 0..16 { let cx = 316.0 + (i % 8) as f32 * 47.5; let cy = 350.0 + (i / 8) as f32 * 30.0; let id = ID_RGB_PRE0 + i; reg(id, cx - 13.0, cy - 13.0, 26.0, 26.0); let t = hv(id); let pc = RGB_PRESETS[i as usize];
        if (pc & 0xFFFFFF) == c { ring(cx, cy, 13.0, 0xFFFFFFFF, 2.0); } circle(cx, cy, 9.5 + 1.5 * t, 0xFF000000 | pc); }
    txt(WL("Tip: “Music” mode takes the colour from the album cover.", "Совет: режим «Музыка» берёт цвет из обложки.", "提示：“音乐”模式取专辑封面颜色。"), 42.0, 392.0, 240.0, 32.0, 10.5, 0, C_TXT3, 0, 0, 0);
}
