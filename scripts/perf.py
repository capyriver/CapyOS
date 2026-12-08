"""Render caches: the panel background and the header's faded cover are drawn once into a ready bitmap and then copied."""
from pathlib import Path
import os, sys
S = Path(sys.argv[1]); T = Path(os.environ['TEMP'])
bg = (T / 'bgblock.txt').read_text(encoding='utf-8'); art = (T / 'artblock.txt').read_text(encoding='utf-8')

# ---- background ----
p = S / 'q7a.rs'; s = p.read_text(encoding='utf-8'); assert bg in s
head = '    if !gcached && (!glass_on || ga < 0.99) { '
assert bg.startswith(head)
body = bg[len(head):].rstrip()
assert body.endswith('}')
body = body[:-1]   # drop the closing brace of the outer if
new_block = head + 'if !(!glass_on && at_rest && panel_bg_cached(p, x, y, w, h, o)) { panel_bg(p, x, y, w, h, o, glass_on); } }\n'
s = s.replace(bg, new_block, 1)
fns = '''/// panel background: base fill, vertical gradient and the accent glow
pub unsafe fn panel_bg(p: *mut GpPath, x: f32, y: f32, w: f32, h: f32, o: f32, glass_on: bool) {
    ''' + body.strip() + '''
}
pub static mut BGC_BMP: *mut GpBitmap = null_mut(); pub static mut BGC_KEY: u64 = 0;
/// At rest the background never changes: draw it once into a bitmap, then copy it 1:1 (saves ~10 ms a frame).
pub unsafe fn panel_bg_cached(p: *mut GpPath, x: f32, y: f32, w: f32, h: f32, o: f32) -> bool {
    let bx = (x * S).floor() as i32 - 1; let by = (y * S).floor() as i32 - 1;
    let bw = ((x + w) * S).ceil() as i32 + 1 - bx; let bh = ((y + h) * S).ceil() as i32 + 1 - by;
    if bw <= 0 || bh <= 0 { return false; }
    let key = (bx as u64 & 0xFFFF) | ((by as u64 & 0xFFFF) << 16) | ((bw as u64 & 0xFFFF) << 32) | ((bh as u64 & 0xFFF) << 48) | ((gIslandMode as u64 & 1) << 60);
    let key = key ^ ((gAcc & 0xF8F8F8) as u64).wrapping_mul(0x9E3779B97F4A7C15);
    if BGC_BMP.is_null() || BGC_KEY != key {
        if !BGC_BMP.is_null() { GdipDisposeImage(BGC_BMP as *mut GpImage); BGC_BMP = null_mut(); }
        let mut b = null_mut(); if GdipCreateBitmapFromScan0(bw, bh, 0, PixelFormat32bppPARGB, null_mut(), &mut b) != 0 || b.is_null() { return false; }
        let mut g = null_mut(); if GdipGetImageGraphicsContext(b as *mut GpImage, &mut g) != 0 { GdipDisposeImage(b as *mut GpImage); return false; }
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); GdipSetCompositingQuality(g, CompositingQualityHighSpeed); GdipGraphicsClear(g, 0);
        GdipTranslateWorldTransform(g, -bx as f32, -by as f32, MatrixOrderPrepend); GdipScaleWorldTransform(g, S, S, MatrixOrderPrepend);
        let sv = G; G = g; let sa = gA; gA = 1.0; panel_bg(p, x, y, w, h, o, false); gA = sa; G = sv; GdipDeleteGraphics(g);
        BGC_BMP = b; BGC_KEY = key;
    }
    let st = save_g(); GdipResetWorldTransform(G); GdipSetInterpolationMode(G, InterpolationModeNearestNeighbor);
    GdipDrawImageRectI(G, BGC_BMP as *mut GpImage, bx, by, bw, bh); rest_g(st); true
}
'''
s = s.replace('pub unsafe fn render() {', fns + 'pub unsafe fn render() {', 1)
p.write_text(s, encoding='utf-8')

# ---- header cover ----
p = S / 'q6a.rs'; s = p.read_text(encoding='utf-8'); assert art in s
lines = art.split('\n')
first = lines[0]   # "if !gArt.is_null() { let gs = ...; clip ...;"
rest = '\n'.join(lines[1:])   # the slow draw block "{ let mut ia ... }"
new = first + '\n        if gA >= 0.999 && art_faded_draw(mx + mw * 0.35, my - mw * 0.3, mw * 0.65) {} else\n' + rest
s = s.replace(art, new, 1)
s += '''
pub static mut ARTC_BMP: *mut GpBitmap = null_mut(); pub static mut ARTC_KEY: u64 = 0;
/// the big faded cover behind the now-playing card, pre-scaled with its 30% opacity baked in
pub unsafe fn art_faded_draw(x: f32, y: f32, sz: f32) -> bool {
    if gArt.is_null() { return false; }
    let px = (sz * S).round() as i32; if px <= 0 { return false; }
    let key = (gArt as u64).wrapping_mul(31) ^ ((gArtId as u64) << 20) ^ px as u64;
    if ARTC_BMP.is_null() || ARTC_KEY != key {
        if !ARTC_BMP.is_null() { GdipDisposeImage(ARTC_BMP as *mut GpImage); ARTC_BMP = null_mut(); }
        let mut b = null_mut(); if GdipCreateBitmapFromScan0(px, px, 0, PixelFormat32bppPARGB, null_mut(), &mut b) != 0 || b.is_null() { return false; }
        let mut g = null_mut(); if GdipGetImageGraphicsContext(b as *mut GpImage, &mut g) != 0 { GdipDisposeImage(b as *mut GpImage); return false; }
        let mut ia = null_mut(); let mut cm = ColorMatrix { m: [0.0; 25] }; cm.m[0] = 1.0; cm.m[6] = 1.0; cm.m[12] = 1.0; cm.m[18] = 0.30; cm.m[24] = 1.0;
        GdipCreateImageAttributes(&mut ia); if !ia.is_null() { GdipSetImageAttributesColorMatrix(ia, ColorAdjustTypeDefault, 1, &cm, null(), ColorMatrixFlagsDefault); }
        GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipGraphicsClear(g, 0);
        GdipDrawImageRectRectI(g, gArt as *mut GpImage, 0, 0, px, px, 0, 0, 300, 300, UnitPixel, ia, 0, null_mut());
        if !ia.is_null() { GdipDisposeImageAttributes(ia); } GdipDeleteGraphics(g); ARTC_BMP = b; ARTC_KEY = key;
    }
    let st = save_g(); GdipSetInterpolationMode(G, InterpolationModeNearestNeighbor);
    GdipDrawImageRect(G, ARTC_BMP as *mut GpImage, x, y, sz, sz); rest_g(st); true
}
'''
p.write_text(s, encoding='utf-8'); print('ok')
