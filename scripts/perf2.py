from pathlib import Path
import sys
S = Path(sys.argv[1])
def ed(f, a, b):
    p = S / f; s = p.read_text(encoding='utf-8'); assert a in s, (f, a[:70]); p.write_text(s.replace(a, b, 1), encoding='utf-8')
# background blit: the area was just cleared, so copy without blending
ed('q7a.rs', '    GdipDrawImageRectI(G, BGC_BMP as *mut GpImage, bx, by, bw, bh); rest_g(st); true',
   '    GdipSetCompositingMode(G, CompositingModeSourceCopy); GdipDrawImageRectI(G, BGC_BMP as *mut GpImage, bx, by, bw, bh); rest_g(st); true')
# image_rr: keep pre-scaled copies of the last few images (covers, app icons) instead of bicubic scaling every frame
ed('q2.rs', '    GdipSetInterpolationMode(G, InterpolationModeHighQualityBicubic);\n    GdipDrawImageRectRect(G, b as *mut GpImage, x, y, w, h, 0.0, 0.0, iw as f32, ih as f32, UnitPixel, ia, 0, null_mut());',
   '    let scaled = if ia.is_null() { img_scaled(b, w, h) } else { null_mut() };\n'
   '    if !scaled.is_null() { GdipSetInterpolationMode(G, InterpolationModeNearestNeighbor); GdipDrawImageRect(G, scaled as *mut GpImage, x, y, w, h); }\n'
   '    else { GdipSetInterpolationMode(G, InterpolationModeHighQualityBicubic);\n'
   '    GdipDrawImageRectRect(G, b as *mut GpImage, x, y, w, h, 0.0, 0.0, iw as f32, ih as f32, UnitPixel, ia, 0, null_mut()); }')
ed('q2.rs', 'pub unsafe fn image_rr(', '''pub struct ImgC { pub src: *mut GpBitmap, pub w: i32, pub h: i32, pub bmp: *mut GpBitmap, pub used: u32 }
pub static mut gImgC: Vec<ImgC> = Vec::new();
/// pre-scaled copy of an image at its on-screen pixel size (12 most recent kept; dropped when the source image is replaced)
pub unsafe fn img_scaled(b: *mut GpBitmap, w: f32, h: f32) -> *mut GpBitmap {
    let (pw, ph) = ((w * S).round() as i32, (h * S).round() as i32); if pw <= 0 || ph <= 0 || pw > 1600 || ph > 1600 { return null_mut(); }
    let n = now();
    for c in gImgC.iter_mut() { if c.src == b && c.w == pw && c.h == ph { c.used = n; return c.bmp; } }
    let (mut iw, mut ih) = (0u32, 0u32); GdipGetImageWidth(b as *mut GpImage, &mut iw); GdipGetImageHeight(b as *mut GpImage, &mut ih); if iw == 0 || ih == 0 { return null_mut(); }
    let mut d = null_mut(); if GdipCreateBitmapFromScan0(pw, ph, 0, PixelFormat32bppPARGB, null_mut(), &mut d) != 0 || d.is_null() { return null_mut(); }
    let mut g = null_mut(); if GdipGetImageGraphicsContext(d as *mut GpImage, &mut g) != 0 { GdipDisposeImage(d as *mut GpImage); return null_mut(); }
    GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); GdipGraphicsClear(g, 0);
    GdipDrawImageRectRectI(g, b as *mut GpImage, 0, 0, pw, ph, 0, 0, iw as i32, ih as i32, UnitPixel, null_mut(), 0, null_mut()); GdipDeleteGraphics(g);
    if gImgC.len() >= 12 { let (mut oi, mut ou) = (0usize, u32::MAX); for (i, c) in gImgC.iter().enumerate() { if c.used < ou { ou = c.used; oi = i; } } let c = gImgC.remove(oi); GdipDisposeImage(c.bmp as *mut GpImage); }
    gImgC.push(ImgC { src: b, w: pw, h: ph, bmp: d, used: n }); d
}
/// call before an image passed to image_rr is disposed
pub unsafe fn img_forget(b: *mut GpBitmap) { gImgC.retain(|c| { if c.src == b { GdipDisposeImage(c.bmp as *mut GpImage); false } else { true } }); }
pub unsafe fn image_rr(''')
print('ok')
