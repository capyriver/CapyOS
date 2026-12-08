from pathlib import Path
import sys
D = Path(sys.argv[1])
def patch(name, pairs):
    p = D / name; s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert s.count(a) == 1, (name, s.count(a), a[:70])
        s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8')

# clock painted last (just under the tooltip), so nothing in the scene ever covers it; its hit area wins too
patch('wall_e.rs', [
 ("    st_draw_clock(1.0);\n    st_draw_list(", "    st_draw_list("),
 ("    st_draw_tip();\n    GdipFlush(G, FlushIntentionSync);", "    st_draw_clock(1.0);\n    st_draw_tip();\n    GdipFlush(G, FlushIntentionSync);"),
])

# a light that runs around the screen edges
patch('wall_c.rs', [
 ("        for y in 0..H { add(gSt.bits.add(((y * W + x) * 4) as usize), ab, ag, ar); } } }\n}",
  "        for y in 0..H { add(gSt.bits.add(((y * W + x) * 4) as usize), ab, ag, ar); } } }\n"
  "    st_comet(cr, cg, cb, kpx, p);\n}\n"
  "/// bright streak with a fading tail travelling clockwise along the screen border (one lap in about 7 s)\n"
  "unsafe fn st_comet(cr: f32, cg: f32, cb: f32, kpx: f32, p: f32) {\n"
  "    let (W, H) = (gSt.W, gSt.H); if W < 8 || H < 8 { return; } let per = 2 * (W + H);\n"
  "    let head = ((now() as u64 % 7000) as f32 / 7000.0 * per as f32) as i32; let tail = (per as f32 * 0.16) as i32;\n"
  "    let th = ((5.0 + 6.0 * p) * kpx).max(3.0) as i32; let lift = 0.85 + 0.6 * p;\n"
  "    let (wr, wg, wb) = (cr + (255.0 - cr) * 0.55, cg + (255.0 - cg) * 0.55, cb + (255.0 - cb) * 0.55);\n"
  "    for u in 0..tail { let f = 1.0 - u as f32 / tail as f32; let a = f * f * lift; let hot = if u < (14.0 * kpx) as i32 { 1.0 - u as f32 / (14.0 * kpx) } else { 0.0 };\n"
  "        let s = ((head - u) % per + per) % per;\n"
  "        /* point on the border and the inward direction */\n"
  "        let (x, y, nx, ny) = if s < W { (s, 0, 0, 1) } else if s < W + H { (W - 1, s - W, -1, 0) } else if s < 2 * W + H { (W - 1 - (s - W - H), H - 1, 0, -1) } else { (0, H - 1 - (s - 2 * W - H), 1, 0) };\n"
  "        for d in 0..th { let k = (1.0 - d as f32 / th as f32).powi(2) * a; if k < 0.01 { break; }\n"
  "            let (r, g, b) = (cr + (wr - cr) * hot, cg + (wg - cg) * hot, cb + (wb - cb) * hot);\n"
  "            let (px, py) = (x + nx * d, y + ny * d); let q = gSt.bits.add(((py * W + px) * 4) as usize);\n"
  "            *q = (*q as f32 + b * k).min(255.0) as u8; *q.add(1) = (*q.add(1) as f32 + g * k).min(255.0) as u8; *q.add(2) = (*q.add(2) as f32 + r * k).min(255.0) as u8; } }\n"
  "}"),
])
print('ok')
