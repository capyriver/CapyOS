import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
def ed(a, b, n=1):
    global s
    assert s.count(a) == n, (s.count(a), a[:90]); s = s.replace(a, b)

# ---- Rec: GPU path fields ----
ed("pub ach: i32, pub afloat: bool, pub abits: i32, pub sr: u32, pub vframes: AtomicI32, pub dda: bool, pub done: AtomicI32 }",
   "pub ach: i32, pub afloat: bool, pub abits: i32, pub sr: u32, pub vframes: AtomicI32, pub dda: bool, pub done: AtomicI32,\n    pub cw: i32, pub ch: i32, pub hevc: bool, pub mgr: Option<mf::IMFDXGIDeviceManager>, pub dropped: AtomicI32 }")

# ---- writer: optional D3D manager (GPU frames straight into the hardware encoder) and HEVC ----
ed("        at.SetUINT32(&mf::MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, (lvl < 3) as u32)?;",
   "        at.SetUINT32(&mf::MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, (lvl < 3) as u32)?;\n        if let Some(m) = &r.mgr { at.SetUnknown(&mf::MF_SINK_WRITER_D3D_MANAGER, m)?; }")
ed("        let o = mk_type(&mf::MFMediaType_Video, &mf::MFVideoFormat_H264);",
   "        let o = mk_type(&mf::MFMediaType_Video, if r.hevc { &mf::MFVideoFormat_HEVC } else { &mf::MFVideoFormat_H264 });")
ed("        if lvl < 2 { o.SetUINT32(&g(0xad76a80b_2d5c_4e0b_b375_64e520137036), 100)?; set_709(&o); }",
   "        if lvl < 2 { o.SetUINT32(&g(0xad76a80b_2d5c_4e0b_b375_64e520137036), if r.hevc { 1 } else { 100 })?; set_709(&o); }")

# ---- video thread: the GPU path first ----
ed("unsafe fn video_thread(r: &Rec) {\n    windows_sys::Win32::System::Threading::SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);",
   "unsafe fn video_thread(r: &Rec) {\n    windows_sys::Win32::System::Threading::SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);\n    if let Some(g) = REC_GPU.take() { gpu_loop(r, g); return; }")

# ---- rec_thread: try the GPU pipeline, else the CPU one at screen size ----
ed("""    let br = RQ[gRecQ as usize].br; let mut ok = false;
    for lvl in 0..4 { if ok { break; } ok = writer_init(r, br, lvl); if !ok { r.w = None; del(&r.path); r.hasAudio = false; } }""",
   """    let br = RQ[gRecQ as usize].br; let mut ok = false;
    /* GPU: desktop -> colour convert + scale on the video card -> hardware encoder, no CPU copies.
       H.264 tops out at 4K60 (level 5.2), so faster/larger modes use HEVC first */
    if let Some((gp, mgr)) = gpu_init(r.src, r.ow, r.oh, r.fps) {
        r.mgr = Some(mgr); let mbs = ((r.ow + 15) / 16) as i64 * ((r.oh + 15) / 16) as i64 * r.fps as i64; let first_hevc = mbs > 2_073_600;
        'enc: for hv in [first_hevc, !first_hevc] { r.hevc = hv; for lvl in 0..3 { ok = writer_init(r, br, lvl); if ok { break 'enc; } r.w = None; del(&r.path); r.hasAudio = false; } }
        if ok { REC_GPU = Some(gp); rec_log(&format!("gpu {}x{}@{} {}", r.ow, r.oh, r.fps, if r.hevc { "hevc" } else { "h264" })); }
        else { r.mgr = None; r.hevc = false; drop(gp); rec_log("gpu writer failed, cpu path"); }
    } else { rec_log("gpu init failed, cpu path"); }
    if !ok { r.ow = r.cw; r.oh = r.ch; }
    for lvl in 0..4 { if ok { break; } ok = writer_init(r, br, lvl); if !ok { r.w = None; del(&r.path); r.hasAudio = false; } }""")
ed("    { let _l = r.cs.lock().unwrap(); r.ok = r.vframes.load(SeqCst) > 0 && r.w.as_ref().map(|w| w.Finalize().is_ok()).unwrap_or(false); }",
   "    { let _l = r.cs.lock().unwrap(); r.ok = r.vframes.load(SeqCst) > 0 && r.w.as_ref().map(|w| w.Finalize().is_ok()).unwrap_or(false); }\n    rec_log(&format!(\"done ok={} frames={} dropped={} secs={:.2}\", r.ok, r.vframes.load(SeqCst), r.dropped.load(SeqCst), rec_time() as f64 / 1e7));\n    r.mgr = None;")

# ---- rec_start: the chosen size for real (the GPU scales), screen size kept for the CPU fallback ----
ed("""    let mut th = RQ[gRecQ as usize].h; if th == 0 || th > sh { th = sh; }
    let oh = th & !1; let mut ow = ((sw as f64 * th as f64 / sh as f64 + 0.5) as i32) & !3; if ow > sw { ow = sw & !3; }""",
   """    let rh = RQ[gRecQ as usize].h; let mut th = rh; if th == 0 || th > sh { th = sh; }
    let ch = th & !1; let mut cw = ((sw as f64 * th as f64 / sh as f64 + 0.5) as i32) & !3; if cw > sw { cw = sw & !3; }
    let oh = (if rh > 0 { rh } else { sh }) & !1; let ow = ((sw as f64 * oh as f64 / sh as f64 + 0.5) as i32) & !3;""")
ed("vframes: AtomicI32::new(0), dda: false, done: AtomicI32::new(0) });",
   "vframes: AtomicI32::new(0), dda: false, done: AtomicI32::new(0), cw, ch, hevc: false, mgr: None, dropped: AtomicI32::new(0) });")

s += r'''
// ---------- GPU recorder: duplication -> video processor (BGRA -> NV12 + scale) -> hardware encoder ----------
fn rec_log(m: &str) { unsafe { if gDev == 0 { return; } } use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("nb_rec.log")) { let _ = writeln!(f, "{}", m); } }
struct Gpu { dev: d3d::ID3D11Device, ctx: d3d::ID3D11DeviceContext, vctx: d3d::ID3D11VideoContext, vdev: d3d::ID3D11VideoDevice, venum: d3d::ID3D11VideoProcessorEnumerator, vp: d3d::ID3D11VideoProcessor,
    out: dxgi::IDXGIOutput1, dup: Option<dxgi::IDXGIOutputDuplication>, desk: d3d::ID3D11Texture2D, comp: d3d::ID3D11Texture2D, iview: d3d::ID3D11VideoProcessorInputView, cst: d3d::ID3D11Texture2D,
    alloc: mf::IMFVideoSampleAllocatorEx, oviews: Vec<(usize, u32, d3d::ID3D11VideoProcessorOutputView)>, have: bool, sw: i32, sh: i32 }
unsafe impl Send for Gpu {}
static mut REC_GPU: Option<Gpu> = None;
const CST: i32 = 256;
unsafe fn tex2d(dev: &d3d::ID3D11Device, w: i32, h: i32, usage: d3d::D3D11_USAGE, bind: u32, cpu: u32) -> Option<d3d::ID3D11Texture2D> {
    let td = d3d::D3D11_TEXTURE2D_DESC { Width: w as u32, Height: h as u32, MipLevels: 1, ArraySize: 1, Format: dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: usage, BindFlags: bind, CPUAccessFlags: cpu, MiscFlags: 0 };
    let mut t = None; dev.CreateTexture2D(&td, None, Some(&mut t)).ok()?; t }
unsafe fn gpu_init(mon: RECT, ow: i32, oh: i32, fps: i32) -> Option<(Gpu, mf::IMFDXGIDeviceManager)> {
    use windows::core::Interface;
    let f: dxgi::IDXGIFactory1 = dxgi::CreateDXGIFactory1().ok()?;
    let mut found: Option<(dxgi::IDXGIAdapter1, dxgi::IDXGIOutput)> = None; let mut i = 0;
    while found.is_none() { let Ok(ad) = f.EnumAdapters1(i) else { break }; i += 1; let mut k = 0;
        while let Ok(out) = ad.EnumOutputs(k) { k += 1; if let Ok(od) = out.GetDesc() { let dc = od.DesktopCoordinates;
            if od.AttachedToDesktop.as_bool() && dc.left == mon.left && dc.top == mon.top && dc.right == mon.right && dc.bottom == mon.bottom && (od.Rotation == dxgi::Common::DXGI_MODE_ROTATION_IDENTITY || od.Rotation == dxgi::Common::DXGI_MODE_ROTATION_UNSPECIFIED) { found = Some((ad.clone(), out)); break; } } } }
    let (ad, out) = found?;
    let fl = [windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_1, windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0, windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_10_1];
    let mut dev: Option<d3d::ID3D11Device> = None; let mut ctx: Option<d3d::ID3D11DeviceContext> = None;
    let fl_ok = d3d::D3D11CreateDevice(&ad, windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN, None, d3d::D3D11_CREATE_DEVICE_BGRA_SUPPORT | d3d::D3D11_CREATE_DEVICE_VIDEO_SUPPORT, Some(&fl), d3d::D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx));
    if fl_ok.is_err() { rec_log("gpu: device failed"); return None; }
    let (dev, ctx) = (dev?, ctx?);
    if let Ok(mt) = ctx.cast::<d3d::ID3D11Multithread>() { mt.SetMultithreadProtected(true); }
    let o1: dxgi::IDXGIOutput1 = out.cast().ok()?; let dup = match o1.DuplicateOutput(&dev) { Ok(d) => d, Err(e) => { rec_log(&format!("gpu: duplicate {:?}", e)); return None; } };
    let dd = dup.GetDesc(); let (sw, sh) = (dd.ModeDesc.Width as i32, dd.ModeDesc.Height as i32);
    if sw != mon.right - mon.left || sh != mon.bottom - mon.top { rec_log("gpu: size mismatch"); return None; }
    let rt = (d3d::D3D11_BIND_RENDER_TARGET.0 | d3d::D3D11_BIND_SHADER_RESOURCE.0) as u32;
    let desk = tex2d(&dev, sw, sh, d3d::D3D11_USAGE_DEFAULT, rt, 0)?; let comp = tex2d(&dev, sw, sh, d3d::D3D11_USAGE_DEFAULT, rt, 0)?;
    let cst = tex2d(&dev, CST, CST, d3d::D3D11_USAGE_STAGING, 0, (d3d::D3D11_CPU_ACCESS_READ.0 | d3d::D3D11_CPU_ACCESS_WRITE.0) as u32)?;
    let vdev: d3d::ID3D11VideoDevice = dev.cast().ok()?; let vctx: d3d::ID3D11VideoContext = ctx.cast().ok()?;
    let rate = dxgi::Common::DXGI_RATIONAL { Numerator: fps as u32, Denominator: 1 };
    let cd = d3d::D3D11_VIDEO_PROCESSOR_CONTENT_DESC { InputFrameFormat: d3d::D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE, InputFrameRate: rate, InputWidth: sw as u32, InputHeight: sh as u32, OutputFrameRate: rate, OutputWidth: ow as u32, OutputHeight: oh as u32, Usage: d3d::D3D11_VIDEO_USAGE_OPTIMAL_QUALITY };
    let venum = match vdev.CreateVideoProcessorEnumerator(&cd) { Ok(v) => v, Err(e) => { rec_log(&format!("gpu: vp enum {:?}", e)); return None; } };
    let vp = vdev.CreateVideoProcessor(&venum, 0).ok()?;
    let mut ivd: d3d::D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC = zeroed(); ivd.ViewDimension = d3d::D3D11_VPIV_DIMENSION_TEXTURE2D;
    let mut iview = None; if vdev.CreateVideoProcessorInputView(&comp, &venum, &ivd, Some(&mut iview)).is_err() { rec_log("gpu: input view"); return None; } let iview = iview?;
    vctx.VideoProcessorSetStreamFrameFormat(&vp, 0, d3d::D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE);
    vctx.VideoProcessorSetStreamAutoProcessingMode(&vp, 0, false);
    /* full-range RGB in, BT.709 limited-range YUV out (what players expect) */
    let cin = d3d::D3D11_VIDEO_PROCESSOR_COLOR_SPACE { _bitfield: 0 }; let cout = d3d::D3D11_VIDEO_PROCESSOR_COLOR_SPACE { _bitfield: (1 << 2) | (1 << 4) };
    vctx.VideoProcessorSetStreamColorSpace(&vp, 0, &cin); vctx.VideoProcessorSetOutputColorSpace(&vp, &cout);
    let mut tok = 0u32; let mut mgr: Option<mf::IMFDXGIDeviceManager> = None; mf::MFCreateDXGIDeviceManager(&mut tok, &mut mgr).ok()?; let mgr = mgr?; mgr.ResetDevice(&dev, tok).ok()?;
    let mut ap: *mut c_void = null_mut(); mf::MFCreateVideoSampleAllocatorEx(&mf::IMFVideoSampleAllocatorEx::IID, &mut ap).ok()?; let alloc = mf::IMFVideoSampleAllocatorEx::from_raw(ap);
    alloc.SetDirectXManager(&mgr).ok()?;
    let t = mk_type(&mf::MFMediaType_Video, &mf::MFVideoFormat_NV12); let _ = t.SetUINT64(&mf::MF_MT_FRAME_SIZE, ((ow as u64) << 32) | oh as u32 as u64); let _ = t.SetUINT64(&mf::MF_MT_FRAME_RATE, ((fps as u64) << 32) | 1);
    let _ = t.SetUINT32(&mf::MF_MT_INTERLACE_MODE, mf::MFVideoInterlace_Progressive.0 as u32); let _ = t.SetUINT64(&mf::MF_MT_PIXEL_ASPECT_RATIO, (1u64 << 32) | 1);
    let mut ok = false;
    for bind in [d3d::D3D11_BIND_RENDER_TARGET.0 as u32 | 0x400 /* VIDEO_ENCODER */, d3d::D3D11_BIND_RENDER_TARGET.0 as u32] {
        let mut at: Option<mf::IMFAttributes> = None; if mf::MFCreateAttributes(&mut at, 2).is_err() { continue; } let at = at.unwrap();
        let _ = at.SetUINT32(&mf::MF_SA_D3D11_BINDFLAGS, bind);
        if alloc.InitializeSampleAllocatorEx(6, 32, &at, &t).is_ok() { ok = true; break; } }
    if !ok { rec_log("gpu: sample allocator"); return None; }
    Some((Gpu { dev, ctx, vctx, vdev, venum, vp, out: o1, dup: Some(dup), desk, comp, iview, cst, alloc, oviews: Vec::new(), have: false, sw, sh }, mgr))
}
/// 1: a new desktop image, 0: nothing new, -1: duplication lost
unsafe fn gpu_grab(g: &mut Gpu, timeout: u32) -> i32 {
    use windows::core::Interface;
    let Some(dup) = &g.dup else { return -1 };
    let mut fi: dxgi::DXGI_OUTDUPL_FRAME_INFO = zeroed(); let mut res: Option<dxgi::IDXGIResource> = None;
    match dup.AcquireNextFrame(timeout, &mut fi, &mut res) { Ok(()) => {}, Err(e) if e.code() == dxgi::DXGI_ERROR_WAIT_TIMEOUT => return 0, Err(_) => { g.dup = None; return -1; } }
    let mut got = 0;
    if let Some(r) = &res { if fi.LastPresentTime != 0 || fi.AccumulatedFrames > 0 || !g.have { if let Ok(tex) = r.cast::<d3d::ID3D11Texture2D>() { g.ctx.CopyResource(&g.desk, &tex); g.have = true; got = 1; } } }
    drop(res); let _ = dup.ReleaseFrame(); got
}
unsafe fn gpu_relost(g: &mut Gpu) { g.dup = g.out.DuplicateOutput(&g.dev).ok(); if g.dup.is_none() { Sleep(30); } }
/// the cursor is drawn into the frame on the video card side: read back only the small square under it, blend, write back
unsafe fn gpu_cursor(g: &Gpu, ci: &CurImg, x0: i32, y0: i32) {
    let (x1, y1) = (x0.max(0), y0.max(0)); let (x2, y2) = ((x0 + ci.w).min(g.sw).min(x1 + CST), (y0 + ci.h).min(g.sh).min(y1 + CST)); if x2 <= x1 || y2 <= y1 { return; }
    let (w, h) = (x2 - x1, y2 - y1);
    let bx = d3d::D3D11_BOX { left: x1 as u32, top: y1 as u32, front: 0, right: x2 as u32, bottom: y2 as u32, back: 1 };
    g.ctx.CopySubresourceRegion(&g.cst, 0, 0, 0, 0, &g.comp, 0, Some(&bx));
    let mut mp: d3d::D3D11_MAPPED_SUBRESOURCE = zeroed();
    if g.ctx.Map(&g.cst, 0, d3d::D3D11_MAP_READ_WRITE, 0, Some(&mut mp)).is_err() || mp.pData.is_null() { return; }
    let base = mp.pData as *mut u8; let pitch = mp.RowPitch as usize;
    for j in 0..h { let cy = y1 + j - y0; for i in 0..w { let cx = x1 + i - x0; let k = (cy * ci.w + cx) as usize; let d = base.add(j as usize * pitch + i as usize * 4);
        if !ci.inv.is_empty() && ci.inv[k] != 0 { *d = 255 - *d; *d.add(1) = 255 - *d.add(1); *d.add(2) = 255 - *d.add(2); continue; }
        let a = ci.px[k * 4 + 3] as u32; if a == 0 { continue; } let ia = 255 - a;
        for c in 0..3 { *d.add(c) = (ci.px[k * 4 + c] as u32 + (*d.add(c) as u32 * ia + 127) / 255).min(255) as u8; } } }
    g.ctx.Unmap(&g.cst, 0);
    let sb = d3d::D3D11_BOX { left: 0, top: 0, front: 0, right: w as u32, bottom: h as u32, back: 1 };
    g.ctx.CopySubresourceRegion(&g.comp, 0, x1 as u32, y1 as u32, 0, &g.cst, 0, Some(&sb));
}
/// one video frame: compose, convert/scale on the GPU into an encoder surface, hand it to the writer
unsafe fn gpu_emit(g: &mut Gpu, r: &Rec, cur: Option<(&CurImg, i32, i32)>, t: i64, dur: i64) -> bool {
    use windows::core::Interface;
    if !g.have { return false; }
    g.ctx.CopyResource(&g.comp, &g.desk);
    if let Some((ci, x, y)) = cur { gpu_cursor(g, ci, x, y); }
    let Ok(sm) = g.alloc.AllocateSample() else { r.dropped.fetch_add(1, SeqCst); return false };   // the encoder is behind: skip this frame
    let Ok(buf) = sm.GetBufferByIndex(0) else { return false }; let Ok(dx) = buf.cast::<mf::IMFDXGIBuffer>() else { return false };
    let mut tp: *mut c_void = null_mut(); if dx.GetResource(&d3d::ID3D11Texture2D::IID, &mut tp).is_err() || tp.is_null() { return false; }
    let tex = d3d::ID3D11Texture2D::from_raw(tp); let sub = dx.GetSubresourceIndex().unwrap_or(0); let key = tex.as_raw() as usize;
    let ov = match g.oviews.iter().find(|(k, s2, _)| *k == key && *s2 == sub) { Some((_, _, v)) => v.clone(), None => {
        let mut od: d3d::D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC = zeroed();
        if sub == 0 { od.ViewDimension = d3d::D3D11_VPOV_DIMENSION_TEXTURE2D; } else { od.ViewDimension = d3d::D3D11_VPOV_DIMENSION_TEXTURE2DARRAY; od.Anonymous.Texture2DArray = d3d::D3D11_TEX2D_ARRAY_VPOV { MipSlice: 0, FirstArraySlice: sub, ArraySize: 1 }; }
        let mut v = None; if g.vdev.CreateVideoProcessorOutputView(&tex, &g.venum, &od, Some(&mut v)).is_err() { return false; } let v = v.unwrap();
        if g.oviews.len() > 64 { g.oviews.clear(); } g.oviews.push((key, sub, v.clone())); v } };
    let st = d3d::D3D11_VIDEO_PROCESSOR_STREAM { Enable: true.into(), OutputIndex: 0, InputFrameOrField: 0, PastFrames: 0, FutureFrames: 0, ppPastSurfaces: null_mut(), pInputSurface: std::mem::ManuallyDrop::new(Some(g.iview.clone())),
        ppFutureSurfaces: null_mut(), ppPastSurfacesRight: null_mut(), pInputSurfaceRight: std::mem::ManuallyDrop::new(None), ppFutureSurfacesRight: null_mut() };
    let mut sts = [st]; let ok = g.vctx.VideoProcessorBlt(&g.vp, &ov, 0, &sts).is_ok(); std::mem::ManuallyDrop::drop(&mut sts[0].pInputSurface);
    if !ok { return false; }
    if let Ok(ml) = buf.GetMaxLength() { let _ = buf.SetCurrentLength(ml); }
    let _ = sm.SetSampleTime(t); let _ = sm.SetSampleDuration(dur);
    let w = { let _l = r.cs.lock().unwrap(); r.w.as_ref().map(|w| w.WriteSample(r.vs, &sm).is_ok()).unwrap_or(false) };
    if w { r.vframes.fetch_add(1, SeqCst); } w
}
unsafe fn gpu_loop(r: &Rec, mut g: Gpu) {
    let fd = 10000000i64 / r.fps as i64; let mut frame: i64 = 0; let k = 1.0f32;
    let mut cc = CurCache { hc: 0, im: CurImg { w: 0, h: 0, hx: 0, hy: 0, px: Vec::new(), inv: Vec::new() } };
    windows_sys::Win32::Media::timeBeginPeriod(1);
    while gRecOn.load(SeqCst) != 0 {
        if gRecPaused.load(SeqCst) != 0 { if gpu_grab(&mut g, 10) < 0 { gpu_relost(&mut g); } continue; }
        let t = rec_time(); let mut want = frame * fd;
        if t < want { let ms = (want - t) / 10000;
            if ms >= 2 { if gpu_grab(&mut g, (ms - 1) as u32) < 0 { gpu_relost(&mut g); } } else { Sleep(0); }
            continue; }
        if t > want + fd * 4 { let nf = t / fd; r.dropped.fetch_add((nf - frame) as i32, SeqCst); frame = nf; want = frame * fd; }
        if gpu_grab(&mut g, 0) < 0 { gpu_relost(&mut g); }
        let mut cur: Option<(&CurImg, i32, i32)> = None;
        if optRecCursor != 0 { let mut ci: CURSORINFO = zeroed(); ci.cbSize = size_of::<CURSORINFO>() as u32;
            if GetCursorInfo(&mut ci) != 0 && (ci.flags & CURSOR_SHOWING) != 0 && ci.hCursor != 0 { if ci.hCursor != cc.hc { cur_make(&mut cc, ci.hCursor, k); }
                if !cc.im.px.is_empty() { cur = Some((&cc.im, ci.ptScreenPos.x - r.src.left - cc.im.hx, ci.ptScreenPos.y - r.src.top - cc.im.hy)); } } }
        gpu_emit(&mut g, r, cur, want, fd);
        frame += 1;
    }
    windows_sys::Win32::Media::timeEndPeriod(1);
}
'''
open(p, 'w', encoding='utf-8').write(s); print('ok')
