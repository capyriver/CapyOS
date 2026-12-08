//! The island: a topmost per-pixel-alpha window at the top of the screen, drawn with Direct2D.
//! Collapsed: black capsule with the cover and a live equalizer. Hover: it grows and shows the track and controls.
//! It only redraws while something moves; idle it costs nothing.

use std::time::Instant;
use windows::core::{w, Result};
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::*;

pub const WM_ISLAND_CLICK: u32 = WM_APP + 20;
const WM_MOUSELEAVE: u32 = 0x02A3;
/// Canvas in logical pixels; the capsule is drawn inside it.
const CW: f32 = 560.0;
const CH: f32 = 150.0;

#[derive(Clone, Copy)]
struct Spring { x: f32, v: f32 }
impl Spring {
    fn step(&mut self, target: f32, dt: f32, k: f32, d: f32) -> bool {
        let a = (target - self.x) * k - self.v * d;
        self.v += a * dt;
        self.x += self.v * dt;
        if (target - self.x).abs() < 0.002 && self.v.abs() < 0.01 { self.x = target; self.v = 0.0; false } else { true }
    }
}

pub struct Island {
    pub hwnd: HWND,
    d2d: ID2D1Factory,
    rt: ID2D1DCRenderTarget,
    dw: IDWriteFactory,
    tf_title: IDWriteTextFormat,
    tf_sub: IDWriteTextFormat,
    wic: IWICImagingFactory,
    cover_wic: Option<IWICBitmap>,
    cover_bmp: Option<ID2D1Bitmap>,
    memdc: HDC,
    dib: HBITMAP,
    bits: *mut u8,
    scale: f32,
    open: Spring,
    hover: bool,
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub accent: (f32, f32, f32),
    /// 0: attached to the top edge (flush, square top), 1: floating capsule with a gap.
    pub mode: u32,
    last: Instant,
    eq_phase: f32,
    pub animating: bool,
    btn: [(f32, f32, f32); 3],
}

fn color(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F { D2D1_COLOR_F { r, g, b, a } }

unsafe extern "system" fn island_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONUP => {
            if m == WM_MOUSEMOVE {
                let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
            }
            // the owner (main window) runs the island; forward the event
            if let Ok(owner) = GetWindow(h, GW_OWNER) { let _ = PostMessageW(owner, WM_ISLAND_CLICK, WPARAM(m as usize), lp); }
            LRESULT(0)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => DefWindowProcW(h, m, wp, lp),
    }
}

impl Island {
    pub fn create(owner: HWND) -> Result<Island> {
        unsafe {
            let inst = GetModuleHandleW(None)?;
            let wc = WNDCLASSW { lpfnWndProc: Some(island_proc), hInstance: inst.into(), lpszClassName: w!("NotchBarRsIsland"), hCursor: LoadCursorW(None, IDC_HAND)?, ..Default::default() };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("NotchBarRsIsland"), w!("NotchBar Island"), WS_POPUP, 0, 0, 10, 10, owner, None, inst, None)?;
            let scale = GetDpiForWindow(hwnd).max(96) as f32 / 96.0;
            let (pw, ph) = ((CW * scale) as i32, (CH * scale) as i32);
            let sw = GetSystemMetrics(SM_CXSCREEN);
            SetWindowPos(hwnd, HWND_TOPMOST, (sw - pw) / 2, 0, pw, ph, SWP_NOACTIVATE | SWP_SHOWWINDOW)?;

            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0, dpiY: 96.0, usage: D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE, minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let rt = d2d.CreateDCRenderTarget(&props)?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let tf_title = dw.CreateTextFormat(w!("Segoe UI Variable Display"), None, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, 15.0 * scale, w!(""))?;
            let tf_sub = dw.CreateTextFormat(w!("Segoe UI Variable Text"), None, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, 12.5 * scale, w!(""))?;
            for tf in [&tf_title, &tf_sub] {
                tf.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                let trim = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 };
                tf.SetTrimming(&trim, None)?;
            }
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;

            let memdc = CreateCompatibleDC(None);
            let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: pw, biHeight: -ph, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let dib = CreateDIBSection(memdc, &bi, DIB_RGB_COLORS, &mut bits, None, 0)?;
            SelectObject(memdc, dib);
            let mut isl = Island {
                hwnd, d2d, rt, dw, tf_title, tf_sub, wic, cover_wic: None, cover_bmp: None, memdc, dib, bits: bits as *mut u8, scale,
                open: Spring { x: 0.0, v: 0.0 }, hover: false, title: String::new(), artist: String::new(), playing: false,
                accent: (0.91, 0.20, 0.31), mode: 0, last: Instant::now(), eq_phase: 0.0, animating: true, btn: [(0.0, 0.0, 0.0); 3],
            };
            isl.render();
            Ok(isl)
        }
    }

    /// New cover bytes (JPEG/PNG straight from the player).
    pub fn set_cover(&mut self, bytes: &[u8]) {
        unsafe {
            self.cover_bmp = None;
            self.cover_wic = None;
            let Ok(stream) = self.wic.CreateStream() else { return };
            if stream.InitializeFromMemory(bytes).is_err() { return; }
            let Ok(dec) = self.wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnLoad) else { return };
            let Ok(frame) = dec.GetFrame(0) else { return };
            let Ok(conv) = self.wic.CreateFormatConverter() else { return };
            if conv.Initialize(&frame, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeMedianCut).is_ok() {
                // accent: average colour of a coarse sample of the cover
                let (mut w, mut h) = (0u32, 0u32);
                let _ = conv.GetSize(&mut w, &mut h);
                if w > 0 && h > 0 {
                    let mut px = vec![0u8; (w * h * 4) as usize];
                    if conv.CopyPixels(std::ptr::null(), w * 4, &mut px).is_ok() {
                        let (mut r, mut g, mut b, mut n) = (0f32, 0f32, 0f32, 0f32);
                        for c in px.chunks(4).step_by(37) { let s = (c[0] as f32 + c[1] as f32 + c[2] as f32) / 3.0; if s > 30.0 && s < 235.0 { b += c[0] as f32; g += c[1] as f32; r += c[2] as f32; n += 1.0; } }
                        if n > 0.0 { self.accent = (r / n / 255.0, g / n / 255.0, b / n / 255.0); }
                    }
                }
                self.cover_wic = self.wic.CreateBitmapFromSource(&conv, WICBitmapCacheOnLoad).ok(); // own copy: the source bytes go away
            }
        }
        self.animating = true;
    }

    pub fn mouse(&mut self, msg: u32, lp: LPARAM) -> Option<usize> {
        let (x, y) = ((lp.0 & 0xFFFF) as i16 as f32 / self.scale, ((lp.0 >> 16) & 0xFFFF) as i16 as f32 / self.scale);
        match msg {
            WM_MOUSEMOVE => { if !self.hover { self.hover = true; self.animating = true; } None }
            WM_MOUSELEAVE => { self.hover = false; self.animating = true; None }
            WM_LBUTTONUP if self.open.x > 0.8 => self.btn.iter().position(|&(bx, by, r)| (x - bx).powi(2) + (y - by).powi(2) <= r * r).or(Some(99)),
            WM_LBUTTONUP => Some(99),
            _ => None,
        }
    }

    /// One frame; returns true while it still needs frames.
    pub fn render(&mut self) -> bool {
        let dt = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();
        let target = if self.hover { 1.0 } else { 0.0 };
        let mut moving = self.open.step(target, dt, 170.0, 19.0);
        if self.playing { self.eq_phase += dt; moving = true; }
        unsafe {
            let s = self.scale;
            let (pw, ph) = ((CW * s) as i32, (CH * s) as i32);
            let rc = RECT { left: 0, top: 0, right: pw, bottom: ph };
            if self.rt.BindDC(self.memdc, &rc).is_err() { return false; }
            self.rt.BeginDraw();
            self.rt.Clear(Some(&color(0.0, 0.0, 0.0, 0.0)));
            self.rt.SetTransform(&Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: 0.0, M32: 0.0 });
            if self.cover_bmp.is_none() {
                if let Some(c) = &self.cover_wic { self.cover_bmp = self.rt.CreateBitmapFromWicBitmap(c, None).ok(); }
            }
            let o = self.open.x.clamp(0.0, 1.2);
            let w = 180.0 + (460.0 - 180.0) * o;
            let h = 36.0 + (96.0 - 36.0) * o;
            let x = (CW - w) / 2.0;
            let y = if self.mode == 0 { 0.0 } else { 8.0 };
            let r = (h / 2.0).min(18.0 + 10.0 * o);
            let lift = if self.mode == 0 { r + 2.0 } else { 0.0 }; // attached: the top corners sit above the screen edge
            let black = self.rt.CreateSolidColorBrush(&color(0.0, 0.0, 0.0, 1.0), None).ok();
            let (ar, ag, ab) = self.accent;
            let acc = self.rt.CreateSolidColorBrush(&color(ar, ag, ab, 1.0), None).ok();
            let white = self.rt.CreateSolidColorBrush(&color(1.0, 1.0, 1.0, 1.0), None).ok();
            let dim = self.rt.CreateSolidColorBrush(&color(1.0, 1.0, 1.0, 0.62), None).ok();
            // soft shadow, then the capsule
            if let Some(b) = &black {
                for k in 1..=4 {
                    b.SetOpacity(0.06);
                    let f = k as f32 * 2.0;
                    self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: x - f, top: y - lift - f + 3.0, right: x + w + f, bottom: y + h + f + 3.0 }, radiusX: r + f, radiusY: r + f }, b);
                }
                b.SetOpacity(1.0);
                self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: x, top: y - lift, right: x + w, bottom: y + h }, radiusX: r, radiusY: r }, b);
            }
            // cover
            let cs = 24.0 + 40.0 * o;
            let cx = x + 6.0 + 10.0 * o;
            let cy = y + (h - cs) / 2.0;
            if let Some(bmp) = &self.cover_bmp {
                let rr = 6.0 + 6.0 * o;
                let geo = self.d2d.CreateRoundedRectangleGeometry(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: cx, top: cy, right: cx + cs, bottom: cy + cs }, radiusX: rr, radiusY: rr }).ok();
                if let Some(g) = geo {
                    let layer = self.rt.CreateLayer(None).ok();
                    if let Some(l) = &layer {
                        let p = D2D1_LAYER_PARAMETERS { contentBounds: D2D_RECT_F { left: -1e6, top: -1e6, right: 1e6, bottom: 1e6 }, geometricMask: std::mem::ManuallyDrop::new(Some(g.into())), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: Matrix3x2 { M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: 0.0, M32: 0.0 }, opacity: 1.0, opacityBrush: std::mem::ManuallyDrop::new(None), layerOptions: D2D1_LAYER_OPTIONS_NONE };
                        self.rt.PushLayer(&p, l);
                        self.rt.DrawBitmap(bmp, Some(&D2D_RECT_F { left: cx, top: cy, right: cx + cs, bottom: cy + cs }), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                        self.rt.PopLayer();
                    }
                }
            } else if let Some(a) = &acc {
                self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: cx, top: cy, right: cx + cs, bottom: cy + cs }, radiusX: 6.0, radiusY: 6.0 }, a);
            }
            // equalizer on the right
            if let Some(a) = &acc {
                let ex = x + w - 18.0 - 14.0 * o;
                let ey = y + (if o > 0.5 { 22.0 } else { h / 2.0 });
                for i in 0..4 {
                    let ph = self.eq_phase * (5.0 + i as f32 * 1.7) + i as f32;
                    let bh = if self.playing { 4.0 + 10.0 * (0.5 + 0.5 * ph.sin()) } else { 4.0 };
                    let bx = ex - 14.0 + i as f32 * 4.5;
                    self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: bx, top: ey - bh / 2.0, right: bx + 2.8, bottom: ey + bh / 2.0 }, radiusX: 1.4, radiusY: 1.4 }, a);
                }
            }
            // track text + controls when open
            if o > 0.35 {
                let al = ((o - 0.35) / 0.5).clamp(0.0, 1.0);
                let tx = cx + cs + 14.0;
                let tw = (x + w - 150.0) - tx;
                if let (Some(wb), Some(db)) = (&white, &dim) {
                    wb.SetOpacity(al);
                    db.SetOpacity(0.62 * al);
                    let t: Vec<u16> = self.title.encode_utf16().collect();
                    let a: Vec<u16> = self.artist.encode_utf16().collect();
                    self.rt.DrawText(&t, &self.tf_title, &D2D_RECT_F { left: tx, top: cy + 6.0, right: tx + tw, bottom: cy + 28.0 }, wb, D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL);
                    self.rt.DrawText(&a, &self.tf_sub, &D2D_RECT_F { left: tx, top: cy + 28.0, right: tx + tw, bottom: cy + 48.0 }, db, D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL);
                    // prev / play / next
                    let by = cy + cs / 2.0 + 4.0;
                    let bx = x + w - 112.0;
                    self.btn = [(bx, by, 14.0), (bx + 38.0, by, 17.0), (bx + 76.0, by, 14.0)];
                    let tri = |cxp: f32, cyp: f32, sz: f32, dir: f32| -> Option<ID2D1PathGeometry> {
                        let g = self.d2d.CreatePathGeometry().ok()?;
                        let sk = g.Open().ok()?;
                        sk.BeginFigure(D2D_POINT_2F { x: cxp - sz * 0.5 * dir, y: cyp - sz * 0.55 }, D2D1_FIGURE_BEGIN_FILLED);
                        sk.AddLine(D2D_POINT_2F { x: cxp + sz * 0.5 * dir, y: cyp });
                        sk.AddLine(D2D_POINT_2F { x: cxp - sz * 0.5 * dir, y: cyp + sz * 0.55 });
                        sk.EndFigure(D2D1_FIGURE_END_CLOSED);
                        sk.Close().ok()?;
                        Some(g)
                    };
                    for (dirx, off) in [(-1.0f32, 0.0f32), (1.0, 76.0)] {
                        for k in [-4.0f32, 4.0] { if let Some(g) = tri(bx + off + k, by, 10.0, dirx) { self.rt.FillGeometry(&g, wb, None); } }
                    }
                    let pc = self.rt.CreateSolidColorBrush(&color(1.0, 1.0, 1.0, al), None).ok();
                    if let Some(p) = &pc { self.rt.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: bx + 38.0, y: by }, radiusX: 17.0, radiusY: 17.0 }, p); }
                    let ink = self.rt.CreateSolidColorBrush(&color(0.0, 0.0, 0.0, al), None).ok();
                    if let Some(k) = &ink {
                        if self.playing {
                            for dx in [-4.5f32, 1.5] { self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: bx + 38.0 + dx, top: by - 6.5, right: bx + 38.0 + dx + 3.5, bottom: by + 6.5 }, radiusX: 1.0, radiusY: 1.0 }, k); }
                        } else if let Some(g) = tri(bx + 39.5, by, 12.0, 1.0) { self.rt.FillGeometry(&g, k, None); }
                    }
                }
            }
            let _ = self.rt.EndDraw(None, None);
            // hand the premultiplied pixels to the layered window
            let screen = GetDC(None);
            let mut src = POINT::default();
            let size = SIZE { cx: pw, cy: ph };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(self.hwnd, screen, None, Some(&size), self.memdc, Some(&mut src), COLORREF(0), Some(&blend), ULW_ALPHA);
            ReleaseDC(None, screen);
            let _ = self.bits;
        }
        self.animating = moving;
        moving
    }
}

impl Drop for Island {
    fn drop(&mut self) {
        unsafe { let _ = DeleteObject(self.dib); let _ = DeleteDC(self.memdc); let _ = DestroyWindow(self.hwnd); }
        let _ = &self.dw;
    }
}
