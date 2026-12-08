from pathlib import Path
p = Path('src/panel.rs'); s = p.read_text(encoding='utf-8')
def rep(a, b, cnt=1):
    global s
    assert a in s, a[:120]; s = s.replace(a, b, cnt)

# ---- state ----
rep("    pub ai: Option<usize>,", "    hsv: (f32, f32, f32), hsv_of: u32,\n    pub ai: Option<usize>,")
rep("                ai: None, ai_failed: false,", "                hsv: (350.0, 0.78, 0.91), hsv_of: u32::MAX,\n                ai: None, ai_failed: false,")
# ---- drags: volume, seek, the RGB square / hue / R G B ----
rep("if self.press == 600 || self.press == 601 { self.drag = self.press; return self.drag_value(x); }",
    "if self.press == 600 || self.press == 601 || (610..=614).contains(&self.press) { self.drag = self.press; return self.drag_value(x, y); }")
rep("if self.drag != 0 { return self.drag_value(x); }", "if self.drag != 0 { return self.drag_value(x, y); }")
rep("""    fn drag_value(&mut self, x: f32) -> Option<Act> {
        let Some((_, r)) = self.hits.iter().find(|(i, _)| *i == self.drag).cloned() else { return None };
        let f = ((x - r.left - 6.0) / (r.right - r.left - 12.0)).clamp(0.0, 1.0);
        self.animating = true;""", """    fn drag_value(&mut self, x: f32, y: f32) -> Option<Act> {
        let Some((_, r)) = self.hits.iter().find(|(i, _)| *i == self.drag).cloned() else { return None };
        self.animating = true;
        if (610..=614).contains(&self.drag) {
            let fx = ((x - r.left) / (r.right - r.left)).clamp(0.0, 1.0);
            let fy = ((y - r.top) / (r.bottom - r.top)).clamp(0.0, 1.0);
            let (h, sat, v) = self.hsv;
            let col = match self.drag {
                610 => { self.hsv = (h, fx, 1.0 - fy); hsv_rgb(h, fx, 1.0 - fy) }
                611 => { self.hsv = (fx * 359.9, sat, v); hsv_rgb(fx * 359.9, sat, v) }
                d => { let sh = [16, 8, 0][(d - 612) as usize]; let c = (self.view.edge_color & !(0xFF << sh)) | (((fx * 255.0).round() as u32) << sh); let oh = self.hsv.0; self.hsv = rgb_hsv(c); if self.hsv.1 < 0.001 { self.hsv.0 = oh; } c }
            };
            self.view.edge_color = col; self.hsv_of = col; self.view.edge_mode = 2;
            return Some(Act::EdgeColor(col));
        }
        let f = ((x - r.left - 6.0) / (r.right - r.left - 12.0)).clamp(0.0, 1.0);""")
rep("const PRESETS: [u32; 12] = [0xFF2D55, 0xFF6B00, 0xFFC300, 0x7CFF4F, 0x00FF9C, 0x00F0FF, 0x00A2FF, 0x3D5AFE, 0x7C4DFF, 0xFF4DF5, 0xFFFFFF, 0xE8324F];",
    r'''const PRESETS: [u32; 12] = [0xFF2D55, 0xFF6B00, 0xFFC300, 0x7CFF4F, 0x00FF9C, 0x00F0FF, 0x00A2FF, 0x3D5AFE, 0x7C4DFF, 0xFF4DF5, 0xFFFFFF, 0xE8324F];

fn hsv_rgb(h: f32, s: f32, v: f32) -> u32 {
    let h = h.rem_euclid(360.0); let c = v * s; let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs()); let m = v - c;
    let (r, g, b) = match (h / 60.0) as i32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    (((r + m) * 255.0).round() as u32) << 16 | (((g + m) * 255.0).round() as u32) << 8 | ((b + m) * 255.0).round() as u32
}
fn rgb_hsv(c: u32) -> (f32, f32, f32) {
    let (r, g, b) = hex(c); let mx = r.max(g).max(b); let mn = r.min(g).min(b); let d = mx - mn;
    let h = if d < 1e-4 { 0.0 } else if mx == r { 60.0 * ((g - b) / d).rem_euclid(6.0) } else if mx == g { 60.0 * ((b - r) / d + 2.0) } else { 60.0 * ((r - g) / d + 4.0) };
    (h, if mx > 0.0 { d / mx } else { 0.0 }, mx)
}''')
# ---- the Wallpaper tab with the RGB studio ----
i0 = s.index("    fn tab_wall(&mut self) {"); i1 = s.index("    fn tab_system(&mut self) {")
s = s[:i0] + r'''    /// A rounded rectangle filled with a linear gradient.
    fn grad(&self, x: f32, y: f32, w: f32, h: f32, r: f32, stops: &[(f32, D2D1_COLOR_F)], vertical: bool) {
        unsafe {
            let st: Vec<D2D1_GRADIENT_STOP> = stops.iter().map(|(p, c)| { let mut k = *c; k.a *= self.alpha; D2D1_GRADIENT_STOP { position: *p, color: k } }).collect();
            let Ok(col) = self.rt.CreateGradientStopCollection(&st, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
            let (x, y) = (x + self.ox, y + self.oy);
            let lp = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: D2D_POINT_2F { x, y }, endPoint: if vertical { D2D_POINT_2F { x, y: y + h } } else { D2D_POINT_2F { x: x + w, y } } };
            if let Ok(br) = self.rt.CreateLinearGradientBrush(&lp, None, &col) { self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc(x, y, w, h), radiusX: r, radiusY: r }, &br); }
        }
    }
    fn ring(&self, x: f32, y: f32, r: f32, col: D2D1_COLOR_F, t: f32) { if let Some(b) = self.brush(col) { unsafe { self.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: x + self.ox, y: y + self.oy }, radiusX: r, radiusY: r }, &b, t, None); } } }

    fn tab_wall(&mut self) {
        let on = self.view.wall_on;
        self.text(self.tr("Live desktop", "Живые обои"), 26.0, 140.0, 300.0, 28.0, 17.0, true, c(1.0, 1.0, 1.0, 1.0), 0);
        let label = if on { self.tr("Turn off", "Выключить") } else { self.tr("Turn on", "Включить") };
        self.button(200, 560.0, 140.0, 160.0, 32.0, label);
        self.section(self.tr("Background", "Фон"), 26.0, 180.0);
        let wm = self.view.wall_mode;
        self.chip(210, 24.0, 200.0, 128.0, 32.0, self.tr("Music video", "Клип"), wm == 2);
        self.chip(211, 158.0, 200.0, 128.0, 32.0, self.tr("Cover", "Обложка"), wm != 2);
        self.section(self.tr("Edge light", "Подсветка краёв"), 316.0, 180.0);
        let em = self.view.edge_mode;
        let names = [self.tr("Music", "Музыка"), "RGB", self.tr("Color", "Цвет"), self.tr("Off", "Выкл")];
        for (i, n) in names.iter().enumerate() { let mode = [3, 1, 2, 0][i]; self.chip(220 + i as u32, 314.0 + i as f32 * 102.0, 200.0, 96.0, 32.0, n, em == mode); }
        // RGB studio: saturation/brightness square, hue strip, R/G/B, presets; every move lights the desktop live
        if self.hsv_of != self.view.edge_color { let oh = self.hsv.0; self.hsv = rgb_hsv(self.view.edge_color); if self.hsv.1 < 0.001 { self.hsv.0 = oh; } self.hsv_of = self.view.edge_color; }
        let (h, sat, v) = self.hsv;
        let col = self.view.edge_color;
        let (cr, cg, cb) = hex(col);
        self.rr(20.0, 246.0, 700.0, 218.0, 20.0, c(1.0, 1.0, 1.0, 0.04));
        self.section(self.tr("RGB studio", "RGB-студия"), 36.0, 256.0);
        let (sx, sy, ss) = (34.0, 280.0, 170.0);
        self.reg(610, sx, sy, ss, ss);
        let (pr, pg, pb) = hex(hsv_rgb(h, 1.0, 1.0));
        self.grad(sx, sy, ss, ss, 14.0, &[(0.0, c(1.0, 1.0, 1.0, 1.0)), (1.0, c(pr, pg, pb, 1.0))], false);
        self.grad(sx, sy, ss, ss, 14.0, &[(0.0, c(0.0, 0.0, 0.0, 0.0)), (1.0, c(0.0, 0.0, 0.0, 1.0))], true);
        let (kx, ky) = (sx + sat * ss, sy + (1.0 - v) * ss);
        self.ring(kx, ky, 9.0, c(1.0, 1.0, 1.0, 1.0), 2.5); self.circle(kx, ky, 6.5, c(cr, cg, cb, 1.0));
        // hue strip under the square's right: horizontal, full width of the sliders column
        let (hx, hy, hw) = (224.0, 284.0, 300.0);
        let t = self.reg(611, hx - 6.0, hy - 6.0, hw + 12.0, 26.0);
        let rainbow: Vec<(f32, D2D1_COLOR_F)> = (0..=6).map(|k| { let (r, g, b) = hex(hsv_rgb(k as f32 * 60.0, 1.0, 1.0)); (k as f32 / 6.0, c(r, g, b, 1.0)) }).collect();
        self.grad(hx, hy, hw, 14.0, 7.0, &rainbow, false);
        let px = hx + h / 360.0 * hw;
        self.circle(px, hy + 7.0, 9.0 + 1.5 * t, c(1.0, 1.0, 1.0, 1.0)); self.circle(px, hy + 7.0, 6.0 + 1.5 * t, c(pr, pg, pb, 1.0));
        for (k, (lb, sh)) in [("R", 16u32), ("G", 8), ("B", 0)].iter().enumerate() {
            let y = 322.0 + k as f32 * 34.0;
            let id = 612 + k as u32;
            let t = self.reg(id, hx - 6.0, y - 6.0, hw + 12.0, 22.0);
            self.text(lb, hx - 4.0, y - 6.0, 16.0, 22.0, 11.5, true, c(1.0, 1.0, 1.0, 0.55), 0);
            let (bx, bw) = (hx + 16.0, hw - 16.0);
            let (a0, a1) = (hex(col & !(0xFF << sh)), hex(col | (0xFF << sh)));
            self.grad(bx, y, bw, 10.0, 5.0, &[(0.0, c(a0.0, a0.1, a0.2, 1.0)), (1.0, c(a1.0, a1.1, a1.2, 1.0))], false);
            let val = (col >> sh) & 255;
            let kx = bx + val as f32 / 255.0 * bw;
            self.circle(kx, y + 5.0, 8.0 + 1.5 * t, c(1.0, 1.0, 1.0, 1.0)); self.circle(kx, y + 5.0, 5.0 + 1.5 * t, c(cr, cg, cb, 1.0));
            self.text(&val.to_string(), hx + hw + 8.0, y - 6.0, 36.0, 22.0, 11.5, true, c(1.0, 1.0, 1.0, 0.85), 2);
        }
        // current colour
        self.rr(584.0, 280.0, 120.0, 86.0, 16.0, c(cr, cg, cb, 1.0));
        self.stroke(584.5, 280.5, 119.0, 85.0, 16.0, c(1.0, 1.0, 1.0, 0.18), 1.0);
        self.text(&format!("#{:06X}", col), 584.0, 372.0, 120.0, 20.0, 12.5, true, c(1.0, 1.0, 1.0, 0.85), 1);
        for (i, pc) in PRESETS.iter().enumerate() {
            let (cx, cy) = (238.0 + i as f32 * 39.5, 432.0);
            let t = self.reg(230 + i as u32, cx - 17.0, cy - 17.0, 34.0, 34.0);
            if *pc == col && em == 2 { self.circle(cx, cy, 16.5, c(1.0, 1.0, 1.0, 1.0)); }
            let (r, g, b) = hex(*pc);
            self.circle(cx, cy, 13.0 + 2.0 * t, c(r, g, b, 1.0));
        }
    }

''' + s[i1:]
# ---- island mode: attached (0) is flush with the top edge, floating (1) has the gap ----
rep("            let (x, y) = ((PW - w) / 2.0, 8.0);", "            let flush = self.view.island_mode == 0;\n            let (x, y) = ((PW - w) / 2.0, if flush { 0.0 } else { 8.0 });\n            let lift = if flush { 34.0 } else { 0.0 }; // flush: the top corners sit above the screen edge")
rep("            for k in 1..=4 { let f = k as f32 * 3.0; self.rr(x - f, y - f + 6.0, w + 2.0 * f, h + 2.0 * f, 30.0 + f, c(0.0, 0.0, 0.0, 0.07 * o)); }\n            self.rr(x, y, w, h, 18.0 + 14.0 * o, c(0.055, 0.055, 0.07, 1.0));",
    "            for k in 1..=4 { let f = k as f32 * 3.0; self.rr(x - f, y - lift - f + 6.0, w + 2.0 * f, h + lift + 2.0 * f, 30.0 + f, c(0.0, 0.0, 0.0, 0.07 * o)); }\n            self.rr(x, y - lift, w, h + lift, 18.0 + 14.0 * o, c(0.055, 0.055, 0.07, 1.0));")
rep("let (x, y) = (wr.left + ((ox + 20.0) * s) as i32, wr.top + ((8.0 + AI_TOP) * s) as i32);",
    "let top = if self.view.island_mode == 0 { 0.0 } else { 8.0 };\n            let (x, y) = (wr.left + ((ox + 20.0) * s) as i32, wr.top + ((top + AI_TOP) * s) as i32);")
p.write_text(s, encoding='utf-8', newline='\n'); print('panel patched')

q = Path('src/island.rs'); u = q.read_text(encoding='utf-8')
def rep3(a, b):
    global u
    assert a in u, a[:100]; u = u.replace(a, b, 1)
rep3("    pub accent: (f32, f32, f32),", "    pub accent: (f32, f32, f32),\n    /// 0: attached to the top edge (flush, square top), 1: floating capsule with a gap.\n    pub mode: u32,")
rep3("accent: (0.91, 0.20, 0.31), last:", "accent: (0.91, 0.20, 0.31), mode: 0, last:")
rep3("            let y = 8.0;\n            let r = (h / 2.0).min(18.0 + 10.0 * o);",
     "            let y = if self.mode == 0 { 0.0 } else { 8.0 };\n            let r = (h / 2.0).min(18.0 + 10.0 * o);\n            let lift = if self.mode == 0 { r + 2.0 } else { 0.0 }; // attached: the top corners sit above the screen edge")
rep3("self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: x - f, top: y - f + 3.0, right: x + w + f, bottom: y + h + f + 3.0 }, radiusX: r + f, radiusY: r + f }, b);",
     "self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: x - f, top: y - lift - f + 3.0, right: x + w + f, bottom: y + h + f + 3.0 }, radiusX: r + f, radiusY: r + f }, b);")
rep3("self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h }, radiusX: r, radiusY: r }, b);",
     "self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: x, top: y - lift, right: x + w, bottom: y + h }, radiusX: r, radiusY: r }, b);")
q.write_text(u, encoding='utf-8', newline='\n'); print('island patched')

m = Path('src/main.rs'); t = m.read_text(encoding='utf-8')
def rep2(a, b):
    global t
    assert a in t, a[:110]; t = t.replace(a, b, 1)
rep2("        let panel = match panel::Panel::create(hwnd) { Ok(p) => Some(p), Err(e) => { eprintln!(\"panel: {e}\"); None } };",
     """        let mut island = island;
        if let Some(i) = island.as_mut() { i.mode = cfg.island_mode; }
        let mut panel = match panel::Panel::create(hwnd) { Ok(p) => Some(p), Err(e) => { eprintln!("panel: {e}"); None } };
        if let Some(p) = panel.as_mut() { // the saved settings, not the defaults
            p.view.lang = cfg.ui_language; p.view.island_mode = cfg.island_mode; p.view.wall_mode = cfg.wall_mode; p.view.edge_mode = cfg.edge_mode; p.view.edge_color = cfg.edge_color;
        }""")
rep2("            Island(m) => { self.cfg.island_mode = m; settings::set_dword(\"IslandMode\", m); }",
     "            Island(m) => { self.cfg.island_mode = m; settings::set_dword(\"IslandMode\", m); if let Some(i) = self.island.as_mut() { i.mode = m; i.animating = true; } }")
m.write_text(t, encoding='utf-8', newline='\n'); print('main patched')
