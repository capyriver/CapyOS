import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
def ed(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:90]); s = s.replace(a, b)

# Gpu: a Windows Graphics Capture source (any GPU, cursor drawn by Windows) besides desktop duplication
ed("    alloc: mf::IMFVideoSampleAllocatorEx, oviews: Vec<(usize, u32, d3d::ID3D11VideoProcessorOutputView)>, have: bool, sw: i32, sh: i32 }",
   "    alloc: mf::IMFVideoSampleAllocatorEx, oviews: Vec<(usize, u32, d3d::ID3D11VideoProcessorOutputView)>, have: bool, sw: i32, sh: i32,\n    wgc: Option<(windows::Graphics::Capture::Direct3D11CaptureFramePool, windows::Graphics::Capture::GraphicsCaptureSession)> }")
ed("    Some((Gpu { dev, ctx, vctx, vdev, venum, vp, out: o1, dup: Some(dup), desk, comp, iview, cst, alloc, oviews: Vec::new(), have: false, sw, sh }, mgr))",
   "    Some((Gpu { dev, ctx, vctx, vdev, venum, vp, out: o1, dup, desk, comp, iview, cst, alloc, oviews: Vec::new(), have: false, sw, sh, wgc }, mgr))")
ed("    let Some(dup) = &g.dup else { return -1 };",
   "    if let Some((pool, _)) = &g.wgc { return wgc_grab(g, pool.clone(), timeout); }\n    let Some(dup) = &g.dup else { return -1 };")
ed("unsafe fn gpu_relost(g: &mut Gpu) {", "unsafe fn gpu_relost(g: &mut Gpu) { if g.wgc.is_some() { Sleep(5); return; }")
# WGC: the cursor comes with the frame; frames are used straight from `desk`
ed("    let q0 = qpc(); g.ctx.CopyResource(&g.comp, &g.desk);\n    if let Some((hc, x, y)) = cur { gpu_cursor_gdi(g, hc, x, y); }",
   "    let q0 = qpc(); if g.wgc.is_none() { g.ctx.CopyResource(&g.comp, &g.desk);\n    if let Some((hc, x, y)) = cur { gpu_cursor_gdi(g, hc, x, y); } }")
ed("        if optRecCursor != 0 { let mut ci: CURSORINFO = zeroed(); ci.cbSize = size_of::<CURSORINFO>() as u32;\n            if GetCursorInfo(&mut ci) != 0 && (ci.flags & CURSOR_SHOWING) != 0 && ci.hCursor != 0 { if ci.hCursor != cc.hc { cur_hot(&mut cc, ci.hCursor); }",
   "        if optRecCursor != 0 && g.wgc.is_none() { let mut ci: CURSORINFO = zeroed(); ci.cbSize = size_of::<CURSORINFO>() as u32;\n            if GetCursorInfo(&mut ci) != 0 && (ci.flags & CURSOR_SHOWING) != 0 && ci.hCursor != 0 { if ci.hCursor != cc.hc { cur_hot(&mut cc, ci.hCursor); }")
ed("unsafe fn gpu_loop(r: &Rec, mut g: Gpu) {", "unsafe fn gpu_loop(r: &Rec, mut g: Gpu) {\n    let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);")

# gpu_init: pick the source first. WGC on the strongest GPU (on hybrid laptops the screen belongs to the weak one),
# else desktop duplication on the GPU that owns the screen.
a = s.index("unsafe fn gpu_init(mon: RECT, ow: i32, oh: i32, fps: i32) -> Option<(Gpu, mf::IMFDXGIDeviceManager)> {")
b = s.index("    let rt = (d3d::D3D11_BIND_RENDER_TARGET.0 | d3d::D3D11_BIND_SHADER_RESOURCE.0) as u32;", a)
s = s[:a] + r'''unsafe fn mk_dev(ad: &dxgi::IDXGIAdapter1) -> Option<(d3d::ID3D11Device, d3d::ID3D11DeviceContext)> {
    use windows::core::Interface;
    let fl = [windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_1, windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0, windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_10_1];
    let mut dev: Option<d3d::ID3D11Device> = None; let mut ctx: Option<d3d::ID3D11DeviceContext> = None;
    d3d::D3D11CreateDevice(ad, windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN, None, d3d::D3D11_CREATE_DEVICE_BGRA_SUPPORT | d3d::D3D11_CREATE_DEVICE_VIDEO_SUPPORT, Some(&fl), d3d::D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).ok()?;
    let (dev, ctx) = (dev?, ctx?); if let Ok(mt) = ctx.cast::<d3d::ID3D11Multithread>() { let _ = mt.SetMultithreadProtected(true); } Some((dev, ctx))
}
/// Windows Graphics Capture of the monitor on the given device (Windows composes the cursor in)
unsafe fn wgc_start(dev: &d3d::ID3D11Device, mon: RECT) -> Option<(windows::Graphics::Capture::Direct3D11CaptureFramePool, windows::Graphics::Capture::GraphicsCaptureSession, i32, i32)> {
    use windows::core::Interface; use windows::Graphics::Capture::*;
    let c = POINT { x: (mon.left + mon.right) / 2, y: (mon.top + mon.bottom) / 2 }; let hm = MonitorFromPoint(c, MONITOR_DEFAULTTOPRIMARY);
    let interop = windows::core::factory::<GraphicsCaptureItem, windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop>().ok()?;
    let item: GraphicsCaptureItem = interop.CreateForMonitor(windows::Win32::Graphics::Gdi::HMONITOR(hm as _)).ok()?;
    let dd: dxgi::IDXGIDevice = dev.cast().ok()?; let insp = windows::Win32::System::WinRT::Direct3D11::CreateDirect3D11DeviceFromDXGIDevice(&dd).ok()?;
    let wdev: windows::Graphics::DirectX::Direct3D11::IDirect3DDevice = insp.cast().ok()?;
    let sz = item.Size().ok()?;
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&wdev, windows::Graphics::DirectX::DirectXPixelFormat::B8G8R8A8UIntNormalized, 3, sz).ok()?;
    let ses = pool.CreateCaptureSession(&item).ok()?;
    let _ = ses.SetIsCursorCaptureEnabled(optRecCursor != 0); let _ = ses.SetIsBorderRequired(false);
    let _ = ses.SetMinUpdateInterval(windows::Foundation::TimeSpan { Duration: 10000 });   // as fast as the screen refreshes
    ses.StartCapture().ok()?;
    Some((pool, ses, sz.Width, sz.Height))
}
/// newest WGC frame into `desk` (polls up to `timeout` ms)
unsafe fn wgc_grab(g: &mut Gpu, pool: windows::Graphics::Capture::Direct3D11CaptureFramePool, timeout: u32) -> i32 {
    use windows::core::Interface;
    let t0 = GetTickCount();
    loop {
        let mut last = None; while let Ok(f) = pool.TryGetNextFrame() { last = Some(f); }
        if let Some(f) = last { if let Ok(sf) = f.Surface() { if let Ok(acc) = sf.cast::<windows::Win32::System::WinRT::Direct3D11::IDirect3DDxgiInterfaceAccess>() {
            if let Ok(tex) = acc.GetInterface::<d3d::ID3D11Texture2D>() { let mut td: d3d::D3D11_TEXTURE2D_DESC = zeroed(); tex.GetDesc(&mut td);
                if td.Width as i32 == g.sw && td.Height as i32 == g.sh { g.ctx.CopyResource(&g.desk, &tex); g.have = true; } } } } let _ = f.Close(); return 1; }
        if GetTickCount().wrapping_sub(t0) >= timeout { return 0; } Sleep(1);
    }
}
unsafe fn gpu_init(mon: RECT, ow: i32, oh: i32, fps: i32) -> Option<(Gpu, mf::IMFDXGIDeviceManager)> {
    use windows::core::Interface;
    let f: dxgi::IDXGIFactory1 = dxgi::CreateDXGIFactory1().ok()?;
    /* 1. the strongest GPU (high-performance preference) with Windows Graphics Capture */
    let mut pick: Option<(d3d::ID3D11Device, d3d::ID3D11DeviceContext, Option<dxgi::IDXGIOutput1>, Option<dxgi::IDXGIOutputDuplication>, Option<(windows::Graphics::Capture::Direct3D11CaptureFramePool, windows::Graphics::Capture::GraphicsCaptureSession)>, i32, i32)> = None;
    if std::env::var("CAPYOS_REC_NOWGC").is_err() { if let Ok(f6) = f.cast::<dxgi::IDXGIFactory6>() { if let Ok(ad) = f6.EnumAdapterByGpuPreference::<dxgi::IDXGIAdapter1>(0, dxgi::DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE) {
        if let Ok(dsc) = ad.GetDesc1() { rec_log(&format!("wgc adapter {}", String::from_utf16_lossy(cut0(&dsc.Description)))); }
        if let Some((dev, ctx)) = mk_dev(&ad) { if let Some((pool, ses, w2, h2)) = wgc_start(&dev, mon) { pick = Some((dev, ctx, None, None, Some((pool, ses)), w2, h2)); } else { rec_log("wgc start failed"); } } } } }
    /* 2. desktop duplication on the GPU that drives this screen */
    if pick.is_none() {
        let mut found: Option<(dxgi::IDXGIAdapter1, dxgi::IDXGIOutput)> = None; let mut i = 0;
        while found.is_none() { let Ok(ad) = f.EnumAdapters1(i) else { break }; i += 1; let mut k = 0;
            while let Ok(out) = ad.EnumOutputs(k) { k += 1; if let Ok(od) = out.GetDesc() { let dc = od.DesktopCoordinates;
                if od.AttachedToDesktop.as_bool() && dc.left == mon.left && dc.top == mon.top && dc.right == mon.right && dc.bottom == mon.bottom && (od.Rotation == dxgi::Common::DXGI_MODE_ROTATION_IDENTITY || od.Rotation == dxgi::Common::DXGI_MODE_ROTATION_UNSPECIFIED) { found = Some((ad.clone(), out)); break; } } } }
        let (ad, out) = found?; if let Ok(dsc) = ad.GetDesc1() { rec_log(&format!("dda adapter {}", String::from_utf16_lossy(cut0(&dsc.Description)))); }
        let (dev, ctx) = mk_dev(&ad)?;
        let o1: dxgi::IDXGIOutput1 = out.cast().ok()?; let dup = match o1.DuplicateOutput(&dev) { Ok(d) => d, Err(e) => { rec_log(&format!("gpu: duplicate {:?}", e)); return None; } };
        let dd = dup.GetDesc(); let (w2, h2) = (dd.ModeDesc.Width as i32, dd.ModeDesc.Height as i32);
        if w2 != mon.right - mon.left || h2 != mon.bottom - mon.top { rec_log("gpu: size mismatch"); return None; }
        pick = Some((dev, ctx, Some(o1), Some(dup), None, w2, h2));
    }
    let (dev, ctx, o1, dup, wgc, sw, sh) = pick?;
''' + s[b:]
# the rest of gpu_init: `out` is optional now; input view on desk for WGC
ed("    let mut iview = None; if vdev.CreateVideoProcessorInputView(&comp, &venum, &ivd, Some(&mut iview)).is_err()",
   "    let mut iview = None; if vdev.CreateVideoProcessorInputView(if wgc.is_some() { &desk } else { &comp }, &venum, &ivd, Some(&mut iview)).is_err()")
ed("struct Gpu { dev: d3d::ID3D11Device, ctx: d3d::ID3D11DeviceContext, vctx: d3d::ID3D11VideoContext, vdev: d3d::ID3D11VideoDevice, venum: d3d::ID3D11VideoProcessorEnumerator, vp: d3d::ID3D11VideoProcessor,\n    out: dxgi::IDXGIOutput1,",
   "struct Gpu { dev: d3d::ID3D11Device, ctx: d3d::ID3D11DeviceContext, vctx: d3d::ID3D11VideoContext, vdev: d3d::ID3D11VideoDevice, venum: d3d::ID3D11VideoProcessorEnumerator, vp: d3d::ID3D11VideoProcessor,\n    out: Option<dxgi::IDXGIOutput1>,")
ed("unsafe fn gpu_relost(g: &mut Gpu) { if g.wgc.is_some() { Sleep(5); return; } g.dup = g.out.DuplicateOutput(&g.dev).ok();",
   "unsafe fn gpu_relost(g: &mut Gpu) { if g.wgc.is_some() { Sleep(5); return; } g.dup = g.out.as_ref().and_then(|o| o.DuplicateOutput(&g.dev).ok());")
open(p, 'w', encoding='utf-8').write(s); print('ok')
