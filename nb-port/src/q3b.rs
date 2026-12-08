// ---- q3b.c: system volume, image clipboard history, OLE drag source, search backend ----

// ---- system volume (IAudioEndpointVolume) ----
pub static mut gEpv: Option<windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume> = None;
pub unsafe fn vol_open() -> bool {
    use windows::Win32::Media::Audio::*; use windows::Win32::System::Com::*;
    if gEpv.is_some() { return true; }
    if let Ok(en) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) {
        if let Ok(dev) = en.GetDefaultAudioEndpoint(eRender, eConsole) { if let Ok(v) = dev.Activate::<Endpoints::IAudioEndpointVolume>(CLSCTX_ALL, None) { gEpv = Some(v); return true; } }
    }
    false
}
pub unsafe fn vol_sync() { if !vol_open() { return; } let e = gEpv.as_ref().unwrap(); if let Ok(v) = e.GetMasterVolumeLevelScalar() { gVol = v; } if let Ok(m) = e.GetMute() { gMute = m.as_bool() as i32; } }
pub unsafe fn vol_set(v: f32) { if !vol_open() { return; } let v = c01(v); let e = gEpv.as_ref().unwrap(); let _ = e.SetMasterVolumeLevelScalar(v, null()); gVol = v; if gMute != 0 && v > 0.0 { let _ = e.SetMute(false, null()); gMute = 0; } gVolShowUntil = now().wrapping_add(1500); }
pub unsafe fn vol_mute_toggle() { if !vol_open() { return; } let _ = gEpv.as_ref().unwrap().SetMute(gMute == 0, null()); gMute = (gMute == 0) as i32; gVolShowUntil = now().wrapping_add(1500); }
pub unsafe fn vol_nudge(d: f32) { if gVol < 0.0 { vol_sync(); } vol_set((if gVol < 0.0 { 0.5 } else { gVol }) + d); }

// ---- PNG encoder + image clipboard history (disk-backed) ----
pub unsafe fn png_clsid() -> Option<GUID> {
    let (mut num, mut sz) = (0u32, 0u32); GdipGetImageEncodersSize(&mut num, &mut sz); if sz == 0 { return None; }
    let mut buf = vec![0u8; sz as usize]; let ci = buf.as_mut_ptr() as *mut ImageCodecInfo; GdipGetImageEncoders(num, sz, ci);
    for i in 0..num as usize { let c = &*ci.add(i); if from_pw(c.MimeType) == w("image/png") { return Some(c.Clsid); } }
    None
}
pub unsafe fn clip_dir() -> WS { let mut p = env_var("APPDATA"); p.extend(w("\\CapyOS")); create_dir(&p); p.extend(w("\\clip")); create_dir(&p); p }
pub fn grect(x: i32, y: i32, w: i32, h: i32) -> Rect { Rect { X: x, Y: y, Width: w, Height: h } }
pub unsafe fn dib_to_bitmap(h: HANDLE) -> *mut GpBitmap {
    if h == 0 { return null_mut(); } let bi = GlobalLock(h as _) as *const BITMAPINFO; if bi.is_null() { return null_mut(); }
    let mut out: *mut GpBitmap = null_mut(); let bh = &(*bi).bmiHeader;
    let w = bh.biWidth; let hh = bh.biHeight.abs(); let topdown = bh.biHeight < 0;
    if w > 0 && hh > 0 && w <= 8000 && hh <= 8000 && (bh.biBitCount == 32 || bh.biBitCount == 24) {
        let mut clr = bh.biClrUsed as i32; if bh.biBitCount <= 8 && clr == 0 { clr = 1 << bh.biBitCount; }
        let bits = (bi as *const u8).add(bh.biSize as usize + clr as usize * 4);
        let srcstride = ((w * bh.biBitCount as i32 + 31) / 32) * 4;
        GdipCreateBitmapFromScan0(w, hh, 0, PixelFormat32bppARGB as i32, null_mut(), &mut out);
        if !out.is_null() { let rc = grect(0, 0, w, hh); let mut bd: BitmapData = zeroed();
            if GdipBitmapLockBits(out, &rc, ImageLockModeWrite as u32, PixelFormat32bppARGB as i32, &mut bd) == 0 {
                let bpp = (bh.biBitCount / 8) as i32;
                for y in 0..hh { let d = (bd.Scan0 as *mut u8).offset((y * bd.Stride) as isize); let s = bits.offset(((if topdown { y } else { hh - 1 - y }) * srcstride) as isize);
                    for x in 0..w { *d.offset((x * 4) as isize) = *s.offset((x * bpp) as isize); *d.offset((x * 4 + 1) as isize) = *s.offset((x * bpp + 1) as isize); *d.offset((x * 4 + 2) as isize) = *s.offset((x * bpp + 2) as isize); *d.offset((x * 4 + 3) as isize) = if bpp == 4 { *s.offset((x * bpp + 3) as isize) } else { 255 }; }
                    if bh.biBitCount == 32 { let has_a = (0..w).any(|x| *d.offset((x * 4 + 3) as isize) != 0); if !has_a { for x in 0..w { *d.offset((x * 4 + 3) as isize) = 255; } } } }
                GdipBitmapUnlockBits(out, &mut bd);
            } else { dispose_img(out as *mut GpImage); out = null_mut(); }
        }
    }
    GlobalUnlock(h as _); out
}
pub unsafe fn img_size(b: *mut GpBitmap) -> (u32, u32) { let (mut iw, mut ih) = (0u32, 0u32); GdipGetImageWidth(b as *mut GpImage, &mut iw); GdipGetImageHeight(b as *mut GpImage, &mut ih); (iw, ih) }
pub unsafe fn make_thumb(src: *mut GpBitmap, maxw: i32, maxh: i32, ow: Option<&mut i32>, oh: Option<&mut i32>) -> *mut GpBitmap {
    let (iw, ih) = img_size(src);
    if let Some(o) = ow { *o = iw as i32; } if let Some(o) = oh { *o = ih as i32; } if iw == 0 || ih == 0 { return null_mut(); }
    let mut k = 1.0f32; if iw as i32 > maxw { k = maxw as f32 / iw as f32; } if ih as f32 * k > maxh as f32 { k = maxh as f32 / ih as f32; }
    let mut tw = (iw as f32 * k + 0.5) as i32; let mut th = (ih as f32 * k + 0.5) as i32; if tw < 1 { tw = 1; } if th < 1 { th = 1; }
    let mut d: *mut GpBitmap = null_mut(); GdipCreateBitmapFromScan0(tw, th, 0, PixelFormat32bppPARGB as i32, null_mut(), &mut d); if d.is_null() { return null_mut(); }
    let mut g = null_mut(); GdipGetImageGraphicsContext(d as *mut GpImage, &mut g); GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
    GdipDrawImageRectI(g, src as *mut GpImage, 0, 0, tw, th); GdipDeleteGraphics(g); d
}
pub unsafe fn clip_free_item(it: &mut ClipItem) {
    it.t = None; if !it.thumb.is_null() { dispose_img(it.thumb as *mut GpImage); } if !it.big.is_null() { dispose_img(it.big as *mut GpImage); }
    if let Some(f) = it.file.take() { let zf = z(&f); windows_sys::Win32::Storage::FileSystem::DeleteFileW(zf.as_ptr()); }
    it.thumb = null_mut(); it.big = null_mut(); it.sel = 0;
}
#[cfg(feature = "pro")] pub unsafe fn clip_hist_add_img(full: *mut GpBitmap) {
    if full.is_null() { return; } let (mut iw, mut ih) = (0, 0); let th = make_thumb(full, 120, 90, Some(&mut iw), Some(&mut ih)); if iw == 0 || ih == 0 { return; } let big = make_thumb(full, 196, 124, None, None);
    let dir = clip_dir(); let path = wcap(&cf!("%ls\\clip_%08X_%u.png", &dir, now(), GetTickCount() & 0xFFFF), 300);
    if let Some(pc) = png_clsid() { let zp = z(&path); GdipSaveImageToFile(full as *mut GpImage, zp.as_ptr(), &pc, null()); }
    if gNClip == 30 { let mut it = gClip.pop().unwrap(); clip_free_item(&mut it); gNClip -= 1; clip_sel_fix(); }
    let mut it = ClipItem::default(); it.img = 1; it.iw = iw; it.ih = ih; it.thumb = th; it.big = big; it.file = Some(path); it.tick = now();
    it.t = Some(wcap(&cf!(UI(22), iw, ih), 48)); gClip.insert(0, it); gNClip += 1;
}
pub unsafe fn clipboard_has_image() -> bool { IsClipboardFormatAvailable(CF_DIB as u32) != 0 || IsClipboardFormatAvailable(CF_BITMAP as u32) != 0 }
pub static mut gLastImgHash: u32 = 0; pub static mut gLastImgTick: u32 = 0;
#[cfg(feature = "pro")] pub unsafe fn capture_clip_image() {
    for _ in 0..10 { if OpenClipboard(gW) != 0 { let h = GetClipboardData(CF_DIB as u32); let mut hs: u32 = 0;
            if h != 0 { let n = GlobalSize(h as _); let p = GlobalLock(h as _) as *const u8; if !p.is_null() { hs = n as u32; let mut k = 0; while k < n { hs = hs.wrapping_mul(31).wrapping_add(*p.add(k) as u32); k += 61; } GlobalUnlock(h as _); } }
            if h != 0 && hs == gLastImgHash && now().wrapping_sub(gLastImgTick) < 4000 { CloseClipboard(); return; }
            let b = if h != 0 { dib_to_bitmap(h) } else { null_mut() }; CloseClipboard(); if !b.is_null() { gLastImgHash = hs; gLastImgTick = now(); clip_hist_add_img(b); dispose_img(b as *mut GpImage); } return; } Sleep(15); }
}
#[cfg(feature = "pro")] pub unsafe fn set_clip_image(it: &ClipItem) {
    let f = match &it.file { Some(f) => f, None => return }; let mut b: *mut GpBitmap = null_mut(); let zf = z(f); if GdipCreateBitmapFromFile(zf.as_ptr(), &mut b) != 0 || b.is_null() { return; }
    let mut hb: HBITMAP = 0; GdipCreateHBITMAPFromBitmap(b, &mut hb, 0);
    let (iw, ih) = img_size(b);
    let stride = iw * 4; let sz = size_of::<BITMAPINFOHEADER>() + (stride * ih) as usize; let g = GlobalAlloc(GMEM_MOVEABLE, sz);
    if !g.is_null() { let p = GlobalLock(g) as *mut u8; let bh = p as *mut BITMAPINFOHEADER; std::ptr::write_bytes(bh, 0, 1);
        (*bh).biSize = size_of::<BITMAPINFOHEADER>() as u32; (*bh).biWidth = iw as i32; (*bh).biHeight = ih as i32; (*bh).biPlanes = 1; (*bh).biBitCount = 32; (*bh).biCompression = BI_RGB as u32; (*bh).biSizeImage = stride * ih;
        let rc = grect(0, 0, iw as i32, ih as i32); let mut bd: BitmapData = zeroed();
        if GdipBitmapLockBits(b, &rc, ImageLockModeRead as u32, PixelFormat32bppARGB as i32, &mut bd) == 0 { for y in 0..ih { std::ptr::copy_nonoverlapping((bd.Scan0 as *const u8).offset(((ih - 1 - y) as i32 * bd.Stride) as isize), p.add(size_of::<BITMAPINFOHEADER>() + (y * stride) as usize), stride as usize); } GdipBitmapUnlockBits(b, &mut bd); }
        GlobalUnlock(g);
        for _ in 0..10 { if OpenClipboard(gW) != 0 { EmptyClipboard(); SetClipboardData(CF_DIB as u32, g as _); if hb != 0 { SetClipboardData(CF_BITMAP as u32, hb as _); } CloseClipboard(); break; } Sleep(15); }
    }
    dispose_img(b as *mut GpImage);
}

// ---- OLE drag source (text or image/file) with preview ----
#[windows::core::implement(windows::Win32::System::Ole::IDropSource)]
struct DropSrc;
impl windows::Win32::System::Ole::IDropSource_Impl for DropSrc_Impl {
    fn QueryContinueDrag(&self, esc: windows::Win32::Foundation::BOOL, keys: windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS) -> windows::core::HRESULT {
        use windows::Win32::System::SystemServices::*;
        if esc.as_bool() { return DRAGDROP_S_CANCEL; } if (keys.0 & (MK_LBUTTON.0 | MK_RBUTTON.0)) == 0 { return DRAGDROP_S_DROP; } windows::core::HRESULT(0)
    }
    fn GiveFeedback(&self, _eff: windows::Win32::System::Ole::DROPEFFECT) -> windows::core::HRESULT { DRAGDROP_S_USEDEFAULTCURSORS }
}
unsafe fn with_g<F: FnOnce()>(g: *mut GpGraphics, f: F) { let sv = G; let sa = gA; let sg = gGlassActive; G = g; gA = 1.0; gGlassActive = 0; f(); G = sv; gA = sa; gGlassActive = sg; }
pub unsafe fn pargb_hbitmap(bm: *mut GpBitmap, w: i32, h: i32) -> HBITMAP {
    let mut bits: *mut c_void = null_mut(); let mut bi: BITMAPINFO = zeroed(); bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32; bi.bmiHeader.biWidth = w; bi.bmiHeader.biHeight = -h; bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32;
    let hb = CreateDIBSection(0, &bi, DIB_RGB_COLORS, &mut bits, 0, 0);
    if hb != 0 && !bits.is_null() { let rc = grect(0, 0, w, h); let mut bd: BitmapData = zeroed(); if GdipBitmapLockBits(bm, &rc, ImageLockModeRead as u32, PixelFormat32bppPARGB as i32, &mut bd) == 0 { for y in 0..h { std::ptr::copy_nonoverlapping((bd.Scan0 as *const u8).offset((y * bd.Stride) as isize), (bits as *mut u8).add((y * w * 4) as usize), (w * 4) as usize); } GdipBitmapUnlockBits(bm, &mut bd); } }
    hb
}
fn preview_line(s: &[u16]) -> WS { let mut pv = WS::new(); for &c in cut0(s) { if pv.len() >= 110 { break; } if c == 13 { continue; } pv.push(if c == 10 || c == 9 { 32 } else { c }); } pv }
pub unsafe fn drag_hbitmap_from_text(s: &[u16], ow: &mut i32, oh: &mut i32) -> HBITMAP {
    let (w, h) = (260, 58); let mut bm: *mut GpBitmap = null_mut(); if GdipCreateBitmapFromScan0(w, h, 0, PixelFormat32bppPARGB as i32, null_mut(), &mut bm) != 0 || bm.is_null() { return 0; }
    let mut g = null_mut(); GdipGetImageGraphicsContext(bm as *mut GpImage, &mut g); GdipSetSmoothingMode(g, SmoothingModeAntiAlias); GdipSetTextRenderingHint(g, TextRenderingHintAntiAliasGridFit); GdipGraphicsClear(g, 0);
    with_g(g, || {
        fill_rr(1.0, 1.0, (w - 2) as f32, (h - 2) as f32, 14.0, 0xF22C2C2E); stroke_rr(1.5, 1.5, (w - 3) as f32, (h - 3) as f32, 14.0, 0x40FFFFFF, 1.0);
        fill_rr(12.0, 14.0, 30.0, 30.0, 8.0, C_BLUE); txt("T", 12.0, 14.0, 30.0, 30.0, 15.0, 1, C_TXT, 1, 1, 1);
        txt(&preview_line(s), 52.0, 6.0, (w - 62) as f32, (h - 12) as f32, 12.5, 0, C_TXT, 0, 1, 0);
    });
    GdipDeleteGraphics(g);
    let hb = pargb_hbitmap(bm, w, h); dispose_img(bm as *mut GpImage); *ow = w; *oh = h; hb
}
pub unsafe fn drag_hbitmap_img(src: *mut GpBitmap, ow: &mut i32, oh: &mut i32) -> HBITMAP {
    let th = make_thumb(src, 200, 150, None, None); if th.is_null() { return 0; } let (tw, tht) = img_size(th);
    let (w, h) = (tw as i32 + 12, tht as i32 + 12); let mut bm: *mut GpBitmap = null_mut(); GdipCreateBitmapFromScan0(w, h, 0, PixelFormat32bppPARGB as i32, null_mut(), &mut bm); if bm.is_null() { dispose_img(th as *mut GpImage); return 0; }
    let mut g = null_mut(); GdipGetImageGraphicsContext(bm as *mut GpImage, &mut g); GdipSetSmoothingMode(g, SmoothingModeAntiAlias); GdipGraphicsClear(g, 0);
    with_g(g, || { fill_rr(0.0, 0.0, w as f32, h as f32, 12.0, 0xE62C2C2E); image_rr(th, 6.0, 6.0, tw as f32, tht as f32, 8.0); stroke_rr(0.5, 0.5, (w - 1) as f32, (h - 1) as f32, 12.0, 0x40FFFFFF, 1.0); });
    GdipDeleteGraphics(g); dispose_img(th as *mut GpImage);
    let hb = pargb_hbitmap(bm, w, h); dispose_img(bm as *mut GpImage); *ow = w; *oh = h; hb
}
pub static mut gDropPasteWnd: HWND = 0; pub static mut gDropPasteTry: i32 = 0;
pub unsafe fn drag_hbitmap_multi(idx: &[usize], ni: i32, nt: i32, ow: &mut i32, oh: &mut i32) -> HBITMAP {
    let n = idx.len(); let w = 240; let h = if ni != 0 { if nt != 0 { 204 } else { 172 } } else { 68 };
    let mut bm: *mut GpBitmap = null_mut(); if GdipCreateBitmapFromScan0(w, h, 0, PixelFormat32bppPARGB as i32, null_mut(), &mut bm) != 0 || bm.is_null() { return 0; }
    let mut g = null_mut(); GdipGetImageGraphicsContext(bm as *mut GpImage, &mut g); GdipSetSmoothingMode(g, SmoothingModeAntiAlias); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); GdipSetTextRenderingHint(g, TextRenderingHintAntiAliasGridFit); GdipGraphicsClear(g, 0);
    with_g(g, || {
        if ni != 0 {
            let mut sh: Vec<usize> = Vec::new(); for k in 0..n { if sh.len() >= 3 { break; } let it = &gClip[idx[k]]; if it.img != 0 && (!it.big.is_null() || !it.thumb.is_null()) { sh.push(idx[k]); } }
            for s in (0..sh.len()).rev() { let it = &gClip[sh[s]]; let th = if !it.big.is_null() { it.big } else { it.thumb }; let (tw, tht) = img_size(th); if tw == 0 || tht == 0 { continue; }
                let k = (196.0 / tw as f32).min(124.0 / tht as f32); let (iw, ih) = (tw as f32 * k, tht as f32 * k); let (fw, fh) = (iw + 8.0, ih + 8.0);
                let ang = if s == 0 { 0.0 } else if s == 1 { -7.0 } else { 7.0 }; let dx = if s == 0 { 0.0 } else if s == 1 { -12.0 } else { 12.0 }; let dy = if s == 0 { 0.0 } else { 4.0 };
                let mut st = 0u32; GdipSaveGraphics(g, &mut st); GdipTranslateWorldTransform(g, w as f32 / 2.0 + dx, 80.0 + dy, MatrixOrderPrepend); GdipRotateWorldTransform(g, ang, MatrixOrderPrepend);
                fill_rr(-fw / 2.0, -fh / 2.0 + 3.0, fw, fh, 12.0, 0x46000000); fill_rr(-fw / 2.0, -fh / 2.0, fw, fh, 12.0, 0xFA2C2C2E); image_rr(th, -iw / 2.0, -ih / 2.0, iw, ih, 8.0); stroke_rr(-fw / 2.0 + 0.5, -fh / 2.0 + 0.5, fw - 1.0, fh - 1.0, 12.0, 0x40FFFFFF, 1.0);
                GdipRestoreGraphics(g, st); }
        }
        if nt != 0 {
            let first = idx.iter().copied().find(|&k| gClip[k].img == 0 && gClip[k].t.is_some());
            let ty = if ni != 0 { h as f32 - 52.0 } else { 14.0 }; let tw2 = w as f32 - 24.0;
            fill_rr(12.0, ty + 2.0, tw2, 44.0, 13.0, 0x46000000); fill_rr(12.0, ty, tw2, 44.0, 13.0, 0xFA2C2C2E); stroke_rr(12.5, ty + 0.5, tw2 - 1.0, 43.0, 13.0, 0x40FFFFFF, 1.0);
            fill_rr(20.0, ty + 9.0, 26.0, 26.0, 8.0, C_BLUE); txt("T", 20.0, ty + 9.0, 26.0, 26.0, 13.0, 1, C_TXT, 1, 1, 1);
            let pv = first.map(|f| preview_line(gClip[f].t.as_ref().unwrap())).unwrap_or_default();
            txt(&pv, 54.0, ty, tw2 - 48.0 - if nt > 1 { 34.0 } else { 10.0 }, 44.0, 12.0, 0, C_TXT, 0, 1, 1);
            if nt > 1 { txt(&cf!("+%d", nt - 1), 12.0 + tw2 - 42.0, ty, 34.0, 44.0, 12.0, 1, C_TXT2, 2, 1, 1); }
        }
        { let c = cf!("%d", n as i32); let bx = w as f32 - 20.0; let by = if ni != 0 { 16.0 } else { 14.0 }; circle(bx, by, 12.0, C_BLUE); ring(bx, by, 12.0, 0xFFFFFFFF, 2.0); txt(&c, bx - 12.0, by - 12.0, 24.0, 24.0, 12.0, 1, C_TXT, 1, 1, 1); }
    });
    GdipDeleteGraphics(g);
    let hb = pargb_hbitmap(bm, w, h); dispose_img(bm as *mut GpImage); *ow = w; *oh = h; hb
}
unsafe fn hglobal_bytes(data: &[u8]) -> HGLOBAL { let g = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, data.len()); if !g.is_null() { std::ptr::copy_nonoverlapping(data.as_ptr(), GlobalLock(g) as *mut u8, data.len()); GlobalUnlock(g); } g }
unsafe fn hdrop_bytes(files: &[&WS]) -> Vec<u8> {
    // DROPFILES {pFiles, pt, fNC, fWide=1} followed by zero-separated wide names and a final zero
    let mut v = vec![0u8; 20]; v[0] = 20; v[16] = 1;
    for f in files { for &c in cut0(f) { v.extend_from_slice(&c.to_le_bytes()); } v.extend_from_slice(&[0, 0]); }
    v.extend_from_slice(&[0, 0]); v
}
unsafe fn dobj_set(dobj: &windows::Win32::System::Com::IDataObject, cf: u16, g: HGLOBAL) -> bool {
    use windows::Win32::System::Com::*;
    let fe = FORMATETC { cfFormat: cf, ptd: null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
    let mut sm: STGMEDIUM = zeroed(); sm.tymed = TYMED_HGLOBAL.0 as u32; sm.u.hGlobal = windows::Win32::Foundation::HGLOBAL(g as *mut c_void);
    dobj.SetData(&fe, &sm, true).is_ok()
}
unsafe fn do_drag(dobj: &windows::Win32::System::Com::IDataObject, hb: HBITMAP, bw: i32, bh: i32) -> (windows::core::HRESULT, u32) {
    use windows::Win32::System::Com::*; use windows::Win32::UI::Shell::*; use windows::Win32::System::Ole::*;
    let mut hlp: Option<IDragSourceHelper> = None;
    if hb != 0 { if let Ok(h) = CoCreateInstance::<_, IDragSourceHelper>(&CLSID_DragDropHelper, None, CLSCTX_INPROC_SERVER) {
            let di = SHDRAGIMAGE { sizeDragImage: windows::Win32::Foundation::SIZE { cx: bw, cy: bh }, ptOffset: windows::Win32::Foundation::POINT { x: bw / 2, y: bh - 8 }, hbmpDragImage: windows::Win32::Graphics::Gdi::HBITMAP(hb as *mut c_void), crColorKey: windows::Win32::Foundation::COLORREF(0xFFFFFFFF) };
            if h.InitializeFromBitmap(&di, dobj).is_err() { DeleteObject(hb); } hlp = Some(h);
        } else { DeleteObject(hb); } }
    let src: IDropSource = DropSrc.into(); let mut eff = DROPEFFECT(0);
    let hr = DoDragDrop(dobj, &src, DROPEFFECT_COPY | DROPEFFECT_LINK, &mut eff);
    drop(hlp); (hr, eff.0)
}
unsafe fn new_dobj() -> Option<windows::Win32::System::Com::IDataObject> { windows::Win32::UI::Shell::SHCreateDataObject(None, None, None::<&windows::Win32::System::Com::IDataObject>).ok() }
#[cfg(feature = "pro")] pub unsafe fn drag_clip_multi(idx: &[usize]) {
    let (mut ni, mut nt) = (0, 0);
    for &k in idx { let it = &gClip[k]; if it.img != 0 { if it.file.is_some() { ni += 1; } } else if it.t.is_some() { nt += 1; } }
    if ni == 0 && nt == 0 { return; }
    let dobj = match new_dobj() { Some(d) => d, None => return };
    let mut text: Option<WS> = None;
    if nt != 0 { let mut t = WS::new(); let mut first = true; for &k in idx { let it = &gClip[k]; if it.img != 0 || it.t.is_none() { continue; } if !first { t.push(13); t.push(10); } first = false; t.extend_from_slice(it.t.as_ref().unwrap()); } text = Some(t); }
    if ni != 0 { let files: Vec<&WS> = idx.iter().filter_map(|&k| { let it = &gClip[k]; if it.img != 0 { it.file.as_ref() } else { None } }).collect(); let g = hglobal_bytes(&hdrop_bytes(&files)); if !g.is_null() && !dobj_set(&dobj, CF_HDROP as u16, g) { GlobalFree(g); } }
    else if let Some(t) = &text { let zt = z(t); let bytes: Vec<u8> = zt.iter().flat_map(|c| c.to_le_bytes()).collect(); let g = hglobal_bytes(&bytes); if !g.is_null() && !dobj_set(&dobj, CF_UNICODETEXT as u16, g) { GlobalFree(g); } }
    let (mut bw, mut bh) = (0, 0); let hb = drag_hbitmap_multi(idx, ni, nt, &mut bw, &mut bh);
    let (hr, eff) = do_drag(&dobj, hb, bw, bh);
    drop(dobj);
    if hr == DRAGDROP_S_DROP && eff != 0 {
        if ni != 0 { if let Some(t) = text.as_ref().filter(|t| !t.is_empty()) { let mut p = POINT { x: 0, y: 0 }; GetCursorPos(&mut p); let mut t0 = WindowFromPoint(p); t0 = if t0 != 0 { GetAncestor(t0, GA_ROOT) } else { 0 }; let mut cn = [0u16; 64]; if t0 != 0 { GetClassNameW(t0, cn.as_mut_ptr(), 64); }
            let c = cut0(&cn); let shell = ["CabinetWClass", "ExploreWClass", "Progman", "WorkerW", "Shell_TrayWnd"].iter().any(|s| c == w(s).as_slice());
            if t0 != 0 && t0 != gW && !shell { gIgnoreUntil.store(now().wrapping_add(1500), SeqCst); clip_set(t); gDropPasteWnd = t0; gDropPasteTry = 0; SetForegroundWindow(t0); SetTimer(gW, 21, 450, None); } } }
        clip_sel_none();
    }
}
/// timer 21: the chat has taken the photos and opened its caption / message box -> paste the text there
pub unsafe fn drop_paste_tick() {
    let fg = GetForegroundWindow(); let r = if fg != 0 { GetAncestor(fg, GA_ROOT) } else { 0 }; let (mut p1, mut p2) = (0u32, 0u32);
    if r != 0 { GetWindowThreadProcessId(r, &mut p1); } if gDropPasteWnd != 0 { GetWindowThreadProcessId(gDropPasteWnd, &mut p2); }
    let busy = ((GetAsyncKeyState(VK_CONTROL as i32) | GetAsyncKeyState(VK_SHIFT as i32) | GetAsyncKeyState(VK_MENU as i32) | GetAsyncKeyState(VK_LWIN as i32) | GetAsyncKeyState(VK_LBUTTON as i32)) as u16 & 0x8000) != 0;
    if gDropPasteWnd == 0 { return; }
    if r != 0 && r != gW && (r == gDropPasteWnd || (p1 != 0 && p1 == p2)) && !busy { gDropPasteWnd = 0; combo(VK_CONTROL, 0, 'V' as u16); return; }
    gDropPasteTry += 1; if gDropPasteTry < 8 { SetTimer(gW, 21, 200, None); return; }
    gDropPasteWnd = 0; toast(&w(UI(23)), 0);
}
#[cfg(feature = "pro")] pub unsafe fn drag_clip_item(i: i32, _mx: i32, _my: i32) {
    if i < 0 || i >= gNClip { return; }
    if gClip[i as usize].sel != 0 && clip_nsel() > 1 { let idx = clip_sel_list(); drag_clip_multi(&idx); return; }
    let dobj = match new_dobj() { Some(d) => d, None => return };
    let it = &gClip[i as usize]; let mut hb: HBITMAP = 0; let (mut bw, mut bh) = (0, 0);
    if it.img != 0 && it.file.is_some() {
        let f = it.file.as_ref().unwrap(); let g = hglobal_bytes(&hdrop_bytes(&[f])); dobj_set(&dobj, CF_HDROP as u16, g);
        let mut b: *mut GpBitmap = null_mut(); let zf = z(f); if GdipCreateBitmapFromFile(zf.as_ptr(), &mut b) == 0 && !b.is_null() { hb = drag_hbitmap_img(b, &mut bw, &mut bh); dispose_img(b as *mut GpImage); }
    } else if let Some(t) = &it.t {
        let zt = z(t); let bytes: Vec<u8> = zt.iter().flat_map(|c| c.to_le_bytes()).collect(); let g = hglobal_bytes(&bytes); dobj_set(&dobj, CF_UNICODETEXT as u16, g);
        hb = drag_hbitmap_from_text(t, &mut bw, &mut bh);
    }
    let _ = do_drag(&dobj, hb, bw, bh);
}

// ---- search backend (Google suggest + DuckDuckGo lite results) ----
#[derive(Default, Clone)] pub struct SRes { pub title: WS, pub url: WS, pub snip: WS }
pub static mut gSearchMusic: i32 = 0; pub static mut gMusicState: i32 = 0;
pub static mut gSug: Vec<WS> = Vec::new(); pub static mut gNSug: i32 = 0; pub static mut gRes: Vec<SRes> = Vec::new(); pub static mut gNRes: i32 = 0;
pub static mut gSrchLoading: i32 = 0; pub static mut gSugId: i32 = 0; pub static mut gResId: i32 = 0; pub static mut gResQuery: WS = Vec::new();
#[derive(Default)] pub struct SrchJob { pub id: i32, pub q: WS, pub sug: Vec<WS>, pub res: Vec<SRes>, pub kind: i32, pub error: i32 }
pub fn json_unescape(s: &[u16]) -> WS {
    let mut d = WS::new(); let mut i = 0;
    while i < s.len() && s[i] != 0 {
        if s[i] == '\\' as u16 && i + 1 < s.len() && s[i + 1] != 0 { i += 1; let c = s[i];
            if c == 'n' as u16 { d.push(10); } else if c == 't' as u16 { d.push(32); }
            else if c == 'u' as u16 { let mut v: u32 = 0; let mut k = 0; while k < 4 && i + 1 < s.len() && s[i + 1] != 0 { i += 1; let ch = s[i]; v = v.wrapping_mul(16).wrapping_add(if (48..=57).contains(&ch) { (ch - 48) as u32 } else { ((ch | 32) as u32).wrapping_sub('a' as u32).wrapping_add(10) }); k += 1; } d.push(v as u16); }
            else { d.push(c); } i += 1; }
        else { d.push(s[i]); i += 1; }
    }
    d
}
pub fn html_unescape(s: &[u16]) -> WS {
    let t: [(&str, u16); 7] = [("&amp;", '&' as u16), ("&lt;", '<' as u16), ("&gt;", '>' as u16), ("&quot;", '"' as u16), ("&#39;", '\'' as u16), ("&#x27;", '\'' as u16), ("&nbsp;", 32)];
    let tw: Vec<(WS, u16)> = t.iter().map(|(e, c)| (w(e), *c)).collect(); let s = cut0(s);
    let mut d = WS::new(); let mut i = 0;
    while i < s.len() { let mut m = false; for (e, c) in &tw { if s[i..].starts_with(e) { d.push(*c); i += e.len(); m = true; break; } } if !m { d.push(s[i]); i += 1; } }
    d
}
pub fn strip_tags(a: &[u8]) -> WS { let wv = from_u8(a); let mut d = WS::new(); let mut depth = 0; for &c in &wv { if c == '<' as u16 { depth += 1; } else if c == '>' as u16 { if depth > 0 { depth -= 1; } } else if depth == 0 { d.push(c); } } html_unescape(&d) }
unsafe fn suggest_thread(mut j: Box<SrchJob>) {
    let e = logic::url_encode(&to_u8(&j.q)); let path = w(&format!("/complete/search?client=firefox&hl=ru&q={}", String::from_utf8_lossy(&e)));
    if let Some(r) = http("suggestqueries.google.com", &path, None) { let wv = from_u8(&r);
        let mut br = wv.iter().position(|&c| c == '[' as u16); if let Some(b) = br { br = wv[b + 1..].iter().position(|&c| c == '[' as u16).map(|i| i + b + 1); }
        if let Some(b) = br { let mut q = b + 1; while q < wv.len() && j.sug.len() < 8 { if wv[q] == '"' as u16 { let s = q + 1; let mut end = s; while end < wv.len() { if wv[end] == '\\' as u16 && end + 1 < wv.len() { end += 2; } else if wv[end] == '"' as u16 { break; } else { end += 1; } } let end = end.min(wv.len()); j.sug.push(json_unescape(&wv[s..end])); q = end + 1; } else if wv[q] == ']' as u16 { break; } else { q += 1; } } } }
    PostMessageW(gW, WM_SUGDONE, 0, Box::into_raw(j) as isize);
}
fn hexd(c: u8) -> i32 { if c.is_ascii_digit() { (c - b'0') as i32 } else { ((c | 32) as i32) - ('a' as i32) + 10 } }
pub fn ddg_url(href: &[u8]) -> WS {
    let wv = html_unescape(&from_u8(href));
    if let Some(uq) = wfinds(&wv, "uddg=") { let mut v = &wv[uq + 5..]; if let Some(a) = v.iter().position(|&c| c == '&' as u16) { v = &v[..a]; } let du = to_u8(v); let mut dec = Vec::new(); let mut i = 0;
        while i < du.len() { if du[i] == b'%' && i + 2 < du.len() + 0 && i + 2 <= du.len() - 1 { let hv = hexd(du[i + 1]) * 16 + hexd(du[i + 2]); dec.push(hv as u8); i += 3; } else if du[i] == b'+' { dec.push(b' '); i += 1; } else { dec.push(du[i]); i += 1; } }
        return from_u8(&dec); }
    wv
}
fn parse_ddg(j: &mut SrchJob, r: &[u8], linkcls: &str, snipcls: &str, snipend: &str) {
    let mut p2 = 0usize; let (lc, sc, se_) = (linkcls.as_bytes(), snipcls.as_bytes(), snipend.as_bytes());
    while j.res.len() < 8 {
        let a = match bfind_from(r, p2, lc) { Some(a) => a, None => break }; let href = match bfind_from(r, a, b"href=\"") { Some(h) => h + 6, None => break }; let he = match bfind_from(r, href, b"\"") { Some(h) => h, None => break };
        let gt = match bfind_from(r, he, b">") { Some(g) => g, None => break }; let close = match bfind_from(r, gt, b"</a>") { Some(c) => c, None => break };
        // C checks strstr(href,...) on the rest of the document from href
        if bfind_from(r, href, b"y.js?").is_some() || bfind_from(r, href, b"ad_domain").is_some() { p2 = close + 4; continue; }
        let url = ddg_url(&r[href..he]); let title = strip_tags(&r[gt + 1..close]);
        let mut snw: Option<WS> = None; let nx = bfind_from(r, close, lc); let sn = bfind_from(r, close, sc);
        if let Some(sn) = sn { if nx.map(|n| sn < n).unwrap_or(true) { if let Some(s2) = bfind_from(r, sn, b">") { if let Some(se) = bfind_from(r, s2, se_) { snw = Some(strip_tags(&r[s2 + 1..se])); } } } }
        j.res.push(SRes { title, url, snip: snw.unwrap_or_default() }); p2 = close + 4;
    }
}
fn music_span(s: &[u8]) -> Option<WS> { if s.len() > 8192 { return None; } Some(json_unescape(&from_u8(s))) }
fn music_safe_url(u: &[u16]) -> bool { u.starts_with(&w("https://music.apple.com/")) || u.starts_with(&w("https://itunes.apple.com/")) }
/// value of "key":"..." inside r[a..end] with JSON escapes decoded
fn dz_str(r: &[u8], a: usize, end: usize, key: &str) -> Option<WS> {
    let k = key.as_bytes(); let kl = k.len(); let mut p = a;
    while p + kl + 3 < end {
        if r[p] != b'"' || &r[p + 1..p + 1 + kl] != k || r[p + kl + 1] != b'"' { p += 1; continue; }
        let mut q = p + kl + 2; while q < end && (r[q] == b' ' || r[q] == b':') { q += 1; } if q >= end || r[q] != b'"' { p += 1; continue; } q += 1;
        let mut wv = WS::new();
        while q < end && r[q] != b'"' {
            if r[q] == b'\\' && q + 1 < end { let e = r[q + 1]; q += 2; if e == b'u' && q + 4 <= end { let v = u16::from_str_radix(std::str::from_utf8(&r[q..q + 4]).unwrap_or("0"), 16).unwrap_or(0); wv.push(v); q += 4; } else if e == b'n' { wv.push(32); } else { wv.push(e as u16); } }
            else { let c = r[q]; let len = if c < 0x80 { 1 } else if c < 0xE0 { 2 } else if c < 0xF0 { 3 } else { 4 }; if q + len > end { break; } wv.extend(from_u8(&r[q..q + len])); q += len; }
        }
        return Some(wv);
    }
    None
}
unsafe fn music_deezer(j: &mut SrchJob, e: &[u8]) -> bool {
    let path = w(&format!("/search?q={}&limit=8", String::from_utf8_lossy(e)));
    let r = match http("api.deezer.com", &path, None) { Some(r) => r, None => return false };
    let end = r.len(); let mut p = bfind(&r, b"\"readable\"");
    while let Some(pp) = p { if j.res.len() >= 8 { break; }
        let nx = bfind_from(&r, pp + 10, b"\"readable\""); let oe = nx.unwrap_or(end);
        let title = dz_str(&r, pp, oe, "title"); let ar = bfind_from(&r, pp, b"\"artist\""); let artist = match ar { Some(a) if a < oe => dz_str(&r, a, oe, "name"), _ => None }; let url = dz_str(&r, pp, oe, "link");
        if let (Some(t), Some(a)) = (&title, &artist) { if !t.is_empty() && !a.is_empty() { j.res.push(SRes { title: t.clone(), snip: a.clone(), url: url.unwrap_or_default() }); } }
        p = nx; }
    true
}
unsafe fn music_thread(mut j: Box<SrchJob>) {
    let e = logic::url_encode(&to_u8(&j.q));
    let path = w(&format!("/search?term={}&media=music&entity=song&limit=8", String::from_utf8_lossy(&e)));
    match http("itunes.apple.com", &path, None) {
        Some(r) => match music_json_parse(&r, 8) {
            None => j.error = 1,
            Some(tracks) => for t in tracks { let (ti, ar, ur) = (music_span(t.0), music_span(t.1), music_span(t.2));
                if let (Some(ti), Some(ar), Some(ur)) = (ti, ar, ur) { if !ti.is_empty() && !ar.is_empty() && music_safe_url(&ur) { j.res.push(SRes { title: ti, snip: ar, url: ur }); } } },
        },
        None => j.error = 1,
    }
    if j.res.is_empty() { j.error = if music_deezer(&mut j, &e) { 0 } else { 1 }; }
    PostMessageW(gW, WM_SRCHDONE, 0, Box::into_raw(j) as isize);
}
/// music_json.h: bounded reader for the iTunes Search response; None on invalid/missing results; (title, artist, url) raw spans.
pub fn music_json_parse(buf: &[u8], cap: usize) -> Option<Vec<(&[u8], &[u8], &[u8])>> {
    struct P<'a> { b: &'a [u8], p: usize, depth: i32 }
    impl<'a> P<'a> {
        fn ws(&mut self) { while self.p < self.b.len() && matches!(self.b[self.p], b' ' | b'\t' | b'\n' | b'\r') { self.p += 1; } }
        fn eof(&self) -> bool { self.p >= self.b.len() }
        fn next(&mut self) -> u8 { let c = self.b[self.p]; self.p += 1; c }
        fn string(&mut self) -> Option<&'a [u8]> { self.ws(); if self.eof() || self.next() != b'"' { return None; } let a = self.p;
            while !self.eof() { let c = self.next(); if c == b'"' { return Some(&self.b[a..self.p - 1]); } if c < 32 { return None; }
                if c == b'\\' { if self.eof() { return None; } let e = self.next(); if e == b'u' { for _ in 0..4 { if self.eof() || !self.b[self.p].is_ascii_hexdigit() { return None; } self.p += 1; } } else if !b"\"\\/bfnrt".contains(&e) { return None; } } }
            None }
        fn value(&mut self) -> bool { self.ws(); if self.eof() || self.depth >= 32 { return false; }
            let c = self.b[self.p]; if c == b'"' { return self.string().is_some(); }
            if c == b'{' || c == b'[' { self.p += 1; let end = if c == b'{' { b'}' } else { b']' }; let obj = end == b'}'; self.depth += 1; self.ws(); if !self.eof() && self.b[self.p] == end { self.p += 1; self.depth -= 1; return true; }
                loop { if obj { if self.string().is_none() { return false; } self.ws(); if self.eof() || self.next() != b':' { return false; } } if !self.value() { return false; } self.ws(); if self.eof() { return false; } let c = self.next(); if c == end { self.depth -= 1; return true; } if c != b',' { return false; } } }
            let a = self.p; while !self.eof() && !b",]} \t\r\n".contains(&self.b[self.p]) { self.p += 1; } self.p > a }
        fn object(&mut self) -> Option<(Option<&'a [u8]>, Option<&'a [u8]>, Option<&'a [u8]>)> { self.ws(); if self.eof() || self.next() != b'{' { return None; } let mut t = (None, None, None); self.ws(); if !self.eof() && self.b[self.p] == b'}' { self.p += 1; return Some(t); }
            loop { let k = self.string()?; self.ws(); if self.eof() || self.next() != b':' { return None; } self.ws(); let mut v: Option<&'a [u8]> = Some(&[]);
                if !self.eof() && self.b[self.p] == b'"' { v = Some(self.string()?); } else if !self.value() { return None; } else { v = None; }
                if k == b"trackName" { t.0 = v.or(Some(&[][..])).filter(|_| true); if v.is_none() { t.0 = None; } } else if k == b"artistName" { t.1 = v; } else if k == b"trackViewUrl" { t.2 = v; }
                self.ws(); if self.eof() { return None; } let c = self.next(); if c == b'}' { return Some(t); } if c != b',' { return None; } } }
    }
    let mut j = P { b: buf, p: 0, depth: 0 }; let mut out = Vec::new(); let mut found = 0;
    j.ws(); if j.eof() || j.next() != b'{' { return None; } j.ws(); if !j.eof() && j.b[j.p] == b'}' { return None; }
    loop { let k = j.string()?; j.ws(); if j.eof() || j.next() != b':' { return None; } j.ws();
        if k == b"results" { found += 1; if found > 1 || j.eof() || j.next() != b'[' { return None; } j.ws(); if !j.eof() && j.b[j.p] == b']' { j.p += 1; } else { loop { let t = j.object()?; if let (Some(a), Some(b), Some(c)) = t { if out.len() < cap { out.push((a, b, c)); } } j.ws(); if j.eof() { return None; } let c = j.next(); if c == b']' { break; } if c != b',' { return None; } } } }
        else if !j.value() { return None; }
        j.ws(); if j.eof() { return None; } let c = j.next(); if c == b'}' { break; } if c != b',' { return None; } }
    j.ws(); if found > 0 && j.eof() { Some(out) } else { None }
}
/// Bing results page (used when DuckDuckGo answers with its anti-bot page)
pub unsafe fn bing_url(href: &[u8]) -> WS {
    use windows_sys::Win32::Security::Cryptography::*;
    let wv = html_unescape(&from_u8(href));
    let u = wfinds(&wv, "&u=a1").or_else(|| wfinds(&wv, "?u=a1"));
    if let Some(u) = u { let mut v = &wv[u + 5..]; if let Some(a) = v.iter().position(|&c| c == '&' as u16) { v = &v[..a]; }
        let mut b = to_u8(v); for c in b.iter_mut() { if *c == b'-' { *c = b'+'; } else if *c == b'_' { *c = b'/'; } }
        while b.len() % 4 != 0 { b.push(b'='); } b.push(0); let mut dl: u32 = 0;
        if CryptStringToBinaryA(b.as_ptr(), 0, CRYPT_STRING_BASE64, null_mut(), &mut dl, null_mut(), null_mut()) != 0 && dl != 0 { let mut d = vec![0u8; dl as usize]; if CryptStringToBinaryA(b.as_ptr(), 0, CRYPT_STRING_BASE64, d.as_mut_ptr(), &mut dl, null_mut(), null_mut()) != 0 { d.truncate(dl as usize); if d.starts_with(b"http") { return from_u8(&d); } } } }
    wv
}
unsafe fn parse_bing(j: &mut SrchJob, r: &[u8]) {
    let mut p2 = 0usize;
    while j.res.len() < 8 {
        let li = match bfind_from(r, p2, b"class=\"b_algo\"") { Some(l) => l, None => break }; let nx = bfind_from(r, li + 14, b"class=\"b_algo\"");
        let h2 = bfind_from(r, li, b"<h2"); if h2.is_none() || nx.map(|n| h2.unwrap() > n).unwrap_or(false) { p2 = li + 14; continue; }
        let href = bfind_from(r, h2.unwrap(), b"href=\""); if href.is_none() || nx.map(|n| href.unwrap() > n).unwrap_or(false) { p2 = li + 14; continue; }
        let href = href.unwrap() + 6; let he = match bfind_from(r, href, b"\"") { Some(h) => h, None => break };
        let gt = bfind_from(r, he, b">"); let close = gt.and_then(|g| bfind_from(r, g, b"</a>")); let close = match close { Some(c) => c, None => break }; let gt = gt.unwrap();
        let url = bing_url(&r[href..he]); let title = strip_tags(&r[gt + 1..close]);
        let mut snw = None; if let Some(pp) = bfind_from(r, close, b"<p") { if nx.map(|n| pp < n).unwrap_or(true) { if let Some(s2) = bfind_from(r, pp, b">") { if let Some(se) = bfind_from(r, s2, b"</p>") { snw = Some(strip_tags(&r[s2 + 1..se])); } } } }
        j.res.push(SRes { url, title, snip: snw.unwrap_or_default() }); p2 = close + 4;
    }
}
unsafe fn results_thread(mut j: Box<SrchJob>) {
    let e = String::from_utf8_lossy(&logic::url_encode(&to_u8(&j.q))).to_string();
    { let path = wcap(&w(&format!("/html/?q={}&kl={}", e, if gUiLang == 1 { "ru-ru" } else if gUiLang == 2 { "cn-zh" } else { "us-en" })), 1200);
      if let Some(r) = http("html.duckduckgo.com", &path, None) { parse_ddg(&mut j, &r, "class=\"result__a\"", "class=\"result__snippet\"", "</a>"); } }
    if j.res.is_empty() { let body = format!("q={}", e); if let Some(r) = http("lite.duckduckgo.com", &w("/lite/"), Some(body.as_bytes())) { parse_ddg(&mut j, &r, "class=\"result-link\"", "result-snippet", "</td>"); } }
    if j.res.is_empty() { let path = wcap(&w(&format!("/search?q={}&setlang={}", e, if gUiLang == 1 { "ru" } else if gUiLang == 2 { "zh-hans" } else { "en" })), 1200);
        if let Some(r) = http("www.bing.com", &path, None) { parse_bing(&mut j, &r); } }
    PostMessageW(gW, WM_SRCHDONE, 0, Box::into_raw(j) as isize);
}
pub unsafe fn srch_clear_sug() { gSug.clear(); gNSug = 0; }
pub unsafe fn srch_clear_res() { gRes.clear(); gNRes = 0; }
#[cfg(feature = "pro")] pub unsafe fn start_suggest() { if gSearchMusic != 0 { return; } srch_clear_sug(); if edSrch.n() == 0 { redraw(); return; } gSugId += 1; let j = Box::new(SrchJob { id: gSugId, q: edSrch.b[..edSrch.b.len().min(255)].to_vec(), ..Default::default() }); let p = SendPtr(Box::into_raw(j)); spawn(move || { let p = p; suggest_thread(Box::from_raw(p.0)) }); }
pub unsafe fn start_results(q: &[u16]) {
    srch_clear_res(); gSrchLoading = 1; gMusicState = 0; gResQuery = wcap(q, 256);
    gResId += 1; let j = Box::new(SrchJob { id: gResId, kind: gSearchMusic, q: wcap(q, 256), ..Default::default() });
    let music = gSearchMusic != 0; let p = SendPtr(Box::into_raw(j));
    spawn(move || { let p = p; if music { music_thread(Box::from_raw(p.0)) } else { results_thread(Box::from_raw(p.0)) } }); kick();
}
pub unsafe fn music_open_youtube(title: &[u16], artist: &[u16]) {
    let q = cf!("%ls %ls", artist, title); let e = logic::url_encode(&to_u8(&q));
    let url = format!("https://music.youtube.com/search?q={}", String::from_utf8_lossy(&e));
    let o = zs("open"); let u = zs(&url);
    if ShellExecuteW(0, o.as_ptr(), u.as_ptr(), null(), null(), SW_SHOW as i32) as isize <= 32 { toast(&w(if gUiLang == 1 { "Не удалось открыть браузер" } else if gUiLang == 2 { "无法打开浏览器" } else { "Could not open browser" }), 3); }
}
#[cfg(feature = "pro")] pub unsafe fn srch_open_browser(q: &[u16]) { let e = logic::url_encode(&to_u8(q)); let url = wcap(&w(&format!("https://www.google.com/search?q={}", String::from_utf8_lossy(&e))), 600); let o = zs("open"); let u = z(&url); ShellExecuteW(0, o.as_ptr(), u.as_ptr(), null(), null(), SW_SHOW as i32); }
