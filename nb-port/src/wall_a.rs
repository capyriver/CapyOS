// ---- wall.inc (1): desktop scene state, settings, audio peak, island streaks, video decoder, history ----
pub const WM_WALLERROR: u32 = WM_APP + 45; pub const WM_WALLFOUND: u32 = WM_APP + 46; pub const WM_WALLDATA: u32 = WM_APP + 47; pub const WM_WALLCLICK: u32 = WM_APP + 48; pub const WM_WSFAIL: u32 = WM_APP + 49; pub const WM_WSIN: u32 = WM_APP + 50;

pub struct Wall { pub window: HWND, pub thread: Option<std::thread::JoinHandle<()>>, pub stop: AtomicI32, pub enabled: i32, pub mode: i32, pub restore: i32, pub outW: i32, pub outH: i32, pub frame: std::sync::Mutex<Option<Vec<u8>>>, pub vig: Option<Vec<u8>>, pub path: WS }
pub static mut gWall: Wall = Wall { window: 0, thread: None, stop: AtomicI32::new(0), enabled: 0, mode: 0, restore: 0, outW: 0, outH: 0, frame: std::sync::Mutex::new(None), vig: None, path: Vec::new() };
pub static mut gEdgeMode: i32 = 3; pub static mut gEdgeWidth: i32 = 1; pub static mut gEdgePower: i32 = 1; pub static mut gEdgeColor: u32 = 0xE8324F;
pub static mut gWallPeak: f32 = 0.0;
pub static mut gAutoPath: WS = Vec::new(); pub static mut gAutoKey: WS = Vec::new(); pub static gAutoGeneration: AtomicI32 = AtomicI32::new(0); pub static mut gAutoState: i32 = 0; pub static mut gAutoWhy: i32 = 0;

pub static mut wcc_old: *mut GpBitmap = null_mut(); pub static mut wcc_id: i32 = -1; pub static mut wcc_color: u32 = 0xE8324F;
pub unsafe fn wall_cover_color() -> u32 {
    if gArt.is_null() { wcc_old = null_mut(); wcc_id = -1; wcc_color = 0xE8324F; return wcc_color; }
    if wcc_old != gArt || wcc_id != gArtId { let (w, h) = img_size(gArt); let (mut rr, mut gg, mut bb, mut weight) = (0f64, 0f64, 0f64, 0f64);
        if w != 0 && h != 0 { for yy in 1..15u64 { for xx in 1..15u64 { let mut c: u32 = 0; if GdipBitmapGetPixel(gArt, (xx * (w as u64 - 1) / 15) as i32, (yy * (h as u64 - 1) / 15) as i32, &mut c) != 0 { continue; } let (r, g, b) = (((c >> 16) & 255) as i32, ((c >> 8) & 255) as i32, (c & 255) as i32); let hi = r.max(g.max(b)); let lo = r.min(g.min(b)); if hi < 60 || lo > 215 { continue; } let mut t = (hi - lo) as f64; t = t * t + 4.0; rr += r as f64 * t; gg += g as f64 * t; bb += b as f64 * t; weight += t; } } }
        if weight > 0.0 { let (mut r, mut g, mut b) = ((rr / weight) as f32, (gg / weight) as f32, (bb / weight) as f32); let mut hi = r.max(g.max(b)); let lo = r.min(g.min(b));
            if hi - lo < 24.0 { wcc_color = 0xE8324F; } else { let m = (r + g + b) / 3.0; r = m + (r - m) * 1.5; g = m + (g - m) * 1.5; b = m + (b - m) * 1.5; r = clampf(r, 0.0, 255.0); g = clampf(g, 0.0, 255.0); b = clampf(b, 0.0, 255.0); hi = r.max(g.max(b)); if hi > 0.0 { let k = 236.0 / hi; r *= k; g *= k; b *= k; }
                wcc_color = ((r as i32 as u32) << 16) | ((g as i32 as u32) << 8) | (b as i32 as u32); } }
        else { wcc_color = 0xE8324F; }
        wcc_old = gArt; wcc_id = gArtId; }
    wcc_color
}
pub fn tick64() -> u64 { unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() } }
pub unsafe fn wall_rgb() -> u32 {
    if gEdgeMode == 2 { return gEdgeColor & 0xffffff; }
    if gEdgeMode != 1 { return wall_cover_color(); }
    let h = (tick64() % 14000) as f32 / 14000.0 * 6.0; let i = h as i32; let f = h - i as f32; let q = 1.0 - f; let (mut r, mut g, mut b) = (0, 0, 0);
    match i % 6 { 0 => { r = 255; g = (f * 255.0) as i32; } 1 => { r = (q * 255.0) as i32; g = 255; } 2 => { g = 255; b = (f * 255.0) as i32; } 3 => { g = (q * 255.0) as i32; b = 255; } 4 => { r = (f * 255.0) as i32; b = 255; } _ => { r = 255; b = (q * 255.0) as i32; } }
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}
pub static mut gWallShell: HWND = 0; pub static mut gWallWorker: HWND = 0; pub static mut gWallRaised: i32 = 0; pub static mut gWallError: u32 = 0; pub static mut gWallStage: &str = "unknown";
unsafe extern "system" fn wall_find_worker(top: HWND, lp: LPARAM) -> BOOL {
    let sd = zs("SHELLDLL_DefView"); let ww = zs("WorkerW");
    let v = FindWindowExW(top, 0, sd.as_ptr(), null());
    if v != 0 { let behind = FindWindowExW(0, top, ww.as_ptr(), null()); if behind != 0 { *(lp as *mut HWND) = behind; gWallShell = v; return 0; } } 1
}
pub unsafe fn wall_host() -> HWND {
    let pm = zs("Progman"); let sd = zs("SHELLDLL_DefView"); let ww = zs("WorkerW");
    let prog = FindWindowW(pm.as_ptr(), null()); let mut host: HWND = 0; let mut result: usize = 0;
    gWallShell = 0; gWallWorker = 0; gWallRaised = 0;
    if prog == 0 { gWallStage = "FindWindow Progman"; gWallError = GetLastError(); return 0; }
    gWallRaised = ((GetWindowLongPtrW(prog, GWL_EXSTYLE) & 0x00200000) != 0) as i32;
    SendMessageTimeoutW(prog, 0x052C, 0xD, 1, SMTO_ABORTIFHUNG, 1000, &mut result);
    for i in 0..8 {
        if gWallRaised != 0 { gWallShell = FindWindowExW(prog, 0, sd.as_ptr(), null()); gWallWorker = FindWindowExW(prog, 0, ww.as_ptr(), null()); if gWallShell != 0 && gWallWorker != 0 { return prog; } }
        else { host = 0; EnumWindows(Some(wall_find_worker), &mut host as *mut HWND as isize); if host != 0 { return host; } }
        if i == 1 { SendMessageTimeoutW(prog, 0x052C, 0, 0, SMTO_ABORTIFHUNG, 1000, &mut result); }
        Sleep(120);
    }
    gWallStage = if gWallRaised != 0 { "Find raised ShellView/WorkerW" } else { "Find classic WorkerW" }; gWallError = GetLastError(); 0
}
pub unsafe fn wall_report_error() {
    let msg = wcap(&cf!(WL("Could not attach the desktop layer.\nStage: %ls\nWindows error: %lu\nDesktop type: %ls", "Не удалось подключить слой рабочего стола.\nЭтап: %ls\nОшибка Windows: %lu\nТип рабочего стола: %ls", "无法连接桌面图层。\n阶段: %ls\nWindows 错误: %lu\n桌面类型: %ls"), gWallStage, gWallError, if gWallRaised != 0 { "raised" } else { "classic" }), 512);
    let m = z(&msg); let t = zs("CapyOS — Wallpaper"); MessageBoxW(gW, m.as_ptr(), t.as_ptr(), MB_OK | MB_ICONERROR);
}
/// --dev only: timings and data-flow notes in %TEMP%\nb_stage.log
pub static ST_LOG: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);
pub fn st_log(s: &str) { unsafe { if gDev == 0 { return; } } use std::io::Write; let mut g = ST_LOG.lock().unwrap(); if g.is_none() { let p = std::env::temp_dir().join("nb_stage.log"); *g = std::fs::File::create(p).ok(); } if let Some(f) = g.as_mut() { let _ = writeln!(f, "{} {}", now(), s); } }
pub unsafe fn st_qms(a: i64, b: i64) -> f64 { (b - a) as f64 * 1000.0 / gQpf as f64 }
pub static gStDecUs: AtomicI32 = AtomicI32::new(0); pub static gStDecN: AtomicI32 = AtomicI32::new(0);

pub static mut gClk: [i32; 4] = [0; 4];
pub static mut gStBlur: i32 = 1;
/// scene layout chosen by dragging (0,0 = default place) and the lyrics style
pub static mut gMp: [i32; 2] = [0; 2]; pub static mut gLyPos: [i32; 2] = [0; 2]; pub static mut gLyrStyle: i32 = 0; pub const LYR_STYLES: i32 = 7;
const CLKN: [&str; 4] = ["StageClockX", "StageClockY", "StageClockW", "StageClockH"];
pub unsafe fn wall_save() {
    let k = open_key(); if k == 0 { return; }
    for i in 0..4 { wr_dw(k, CLKN[i], gClk[i] as u32); }
    wr_dw(k, "WallRestore", gWall.restore as u32); wr_dw(k, "WallMode", gWall.mode as u32); wr_dw(k, "EdgeMode", gEdgeMode as u32); wr_dw(k, "EdgeWidth", gEdgeWidth as u32); wr_dw(k, "EdgePower", gEdgePower as u32); wr_dw(k, "EdgeColor", gEdgeColor); wr_dw(k, "StageVer", 2); wr_dw(k, "StageCarousel", gSt.carousel as u32); wr_dw(k, "StageBlur", gStBlur as u32); wr_dw(k, "StageMpX", gMp[0] as u32); wr_dw(k, "StageMpY", gMp[1] as u32); wr_dw(k, "StageLyX", gLyPos[0] as u32); wr_dw(k, "StageLyY", gLyPos[1] as u32); wr_dw(k, "StageLyrStyle", gLyrStyle as u32); wr_dw(k, "StageHideList", gSt.hideList as u32);
    let n = zs("WallVideo"); let v = z(&gWall.path); RegSetValueExW(k, n.as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, (v.len() * 2) as u32); RegCloseKey(k);
}
pub unsafe fn wall_load() {
    let k = open_key(); if k == 0 { return; } gWall.restore = (rd_dw(k, "WallRestore", 0) != 0) as i32; gWall.mode = (rd_dw(k, "WallMode", 0) % 3) as i32; // mode 2 = album cover (it used to be the music video)
    if rd_dw(k, "StageVer", 0) >= 2 { gEdgeMode = (rd_dw(k, "EdgeMode", 3) % 4) as i32; gEdgeWidth = (rd_dw(k, "EdgeWidth", 1) % 3) as i32; gEdgePower = (rd_dw(k, "EdgePower", 1) % 3) as i32; gEdgeColor = rd_dw(k, "EdgeColor", 0xE8324F) & 0xFFFFFF; }
    for i in 0..4 { gClk[i] = rd_dw(k, CLKN[i], 0) as i32; } if gClk[2] < 80 || gClk[3] < 60 { gClk[2] = 0; gClk[3] = 0; }
    gSt.carousel = (rd_dw(k, "StageCarousel", 0) != 0) as i32; gStBlur = (rd_dw(k, "StageBlur", 0) != 0) as i32; gMp = [rd_dw(k, "StageMpX", 0) as i32, rd_dw(k, "StageMpY", 0) as i32]; gLyPos = [rd_dw(k, "StageLyX", 0) as i32, rd_dw(k, "StageLyY", 0) as i32]; gLyrStyle = (rd_dw(k, "StageLyrStyle", 0) as i32).rem_euclid(LYR_STYLES); gSt.hideList = (rd_dw(k, "StageHideList", 0) != 0) as i32;
    let mut buf = [0u16; 260]; let mut n: u32 = 520; let mut ty: u32 = 0; let vn = zs("WallVideo");
    if RegQueryValueExW(k, vn.as_ptr(), null(), &mut ty, buf.as_mut_ptr() as *mut u8, &mut n) != ERROR_SUCCESS || ty != REG_SZ { gWall.path.clear(); } else { gWall.path = cut0(&buf[..259]).to_vec(); }
    RegCloseKey(k);
    if gWall.path.is_empty() && gWall.mode == 1 { gWall.mode = 0; }
}

/// Default output peak only: drives the glow locally; no audio is stored.
pub static mut gWallMeter: Option<windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation> = None; pub static mut gWallMeterAt: u32 = 0;
pub unsafe fn wall_peak() -> f32 {
    if gTourT0 != 0 { let ms = now().wrapping_sub(gTourT0) as f32; let ph = (ms % 500.0) / 500.0; gWallPeak = 0.22 + 0.5 * (-ph * 5.0).exp(); return gWallPeak; }
    use windows::Win32::Media::Audio::*; use windows::Win32::System::Com::*;
    let t = now();
    if (gWallMeter.is_none() && (gWallMeterAt == 0 || t.wrapping_sub(gWallMeterAt) > 5000)) || (gWallMeter.is_some() && t.wrapping_sub(gWallMeterAt) > 15000) {
        gWallMeter = None;
        if let Ok(en) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) { if let Ok(dev) = en.GetDefaultAudioEndpoint(eRender, eConsole) { gWallMeter = dev.Activate::<Endpoints::IAudioMeterInformation>(CLSCTX_ALL, None).ok(); } }
        gWallMeterAt = t;
    }
    let mut p = 0.0f32; if let Some(m) = &gWallMeter { match m.GetPeakValue() { Ok(v) => p = v, Err(_) => { gWallMeter = None; } } }
    p = clampf(p, 0.0, 1.0); gWallPeak += (p - gWallPeak) * if p > gWallPeak { 0.55 } else { 0.16 }; gWallPeak
}
/// running light along the island outline while music plays
pub unsafe fn wall_island_streaks(gg: *mut GpGraphics, path: *mut GpPath) {
    if gEdgeMode == 0 || gWallPeak < 0.008 { return; } let mut flat = null_mut(); if GdipClonePath(path, &mut flat) != 0 { return; }
    if GdipFlattenPath(flat, null_mut(), 0.8) != 0 { GdipDeletePath(flat); return; } let mut n = 0i32; GdipGetPointCount(flat, &mut n); if n < 2 || n > 4096 { GdipDeletePath(flat); return; }
    let mut pts = vec![pf(0.0, 0.0); n as usize]; let mut types = vec![0u8; n as usize];
    GdipGetPathPoints(flat, pts.as_mut_ptr(), n); GdipGetPathTypes(flat, types.as_mut_ptr(), n); GdipDeletePath(flat);
    let n = n as usize; let hyp = |a: PointF, b: PointF| (b.X - a.X).hypot(b.Y - a.Y);
    let mut total = 0.0f32; let mut start = 0; for i in 1..n { if (types[i] & 7) == 0 { start = i; continue; } total += hyp(pts[i - 1], pts[i]); if types[i] & 0x80 != 0 { total += hyp(pts[start], pts[i]); } }
    if total < 1.0 { return; } let phase = ((tick64() % 6000) as f32 / 6000.0 * total) % total; let mut offset = 0.0f32; let mut alpha = (90.0 + gWallPeak * 165.0) as i32; if alpha > 255 { alpha = 255; } let mut pen = null_mut();
    if GdipCreatePen1(((alpha as ARGB) << 24) | wall_rgb(), 1.5 + gWallPeak * 2.0, UnitPixel, &mut pen) == 0 { GdipSetPenStartCap(pen, LineCapRound); GdipSetPenEndCap(pen, LineCapRound); start = 0;
        for i in 1..n { if (types[i] & 7) == 0 { start = i; continue; } let count = if types[i] & 0x80 != 0 { 2 } else { 1 };
            for j in 0..count { let a = if j != 0 { pts[i] } else { pts[i - 1] }; let b = if j != 0 { pts[start] } else { pts[i] }; let len = hyp(a, b);
                if len > 0.001 { for k in 0..3 { let s = (phase + k as f32 * total / 3.0) % total; for wr in -1..=1 { let lo = offset.max(s + wr as f32 * total); let hi = (offset + len).min(s + wr as f32 * total + total * 0.055); if hi > lo { let x = (lo - offset) / len; let y = (hi - offset) / len; GdipDrawLine(gg, pen, a.X + (b.X - a.X) * x, a.Y + (b.Y - a.Y) * x, a.X + (b.X - a.X) * y, a.Y + (b.Y - a.Y) * y); } } } offset += len; } } }
        GdipDeletePen(pen); }
}

// ---------- pixels: cover-fit bilinear scale with the dim + vignette multiplier baked in ----------
pub unsafe fn wall_build_vig(W: i32, H: i32) {
    let (wu, hu) = (W as usize, H as usize); let mut v = vec![0u8; wu * hu];
    for y in 0..hu { let ny = ((y as f32 + 0.5) / H as f32) * 2.0 - 1.0;
        for x in 0..wu { let nx = ((x as f32 + 0.5) / W as f32) * 2.0 - 1.0; let r = (nx * nx * 0.72 + ny * ny * 0.92).sqrt(); let mut t = c01((r - 0.30) / 0.86); t = t * t * (3.0 - 2.0 * t);
            let bottom = c01((ny - 0.35) / 0.65); let m = 0.60 * (1.0 - 0.80 * t) * (1.0 - 0.30 * bottom * bottom); v[y * wu + x] = (m * 255.0 + 0.5) as u8; } }
    gWall.vig = Some(v);
}
fn wall_hrow(r: &[u8], xi: &[i32], W: usize, o: &mut [u16]) {
    for x in 0..W { let wx = xi[2 * x + 1] as u32; let iwx = 256 - wx; let a = xi[2 * x] as usize * 4; let c = xi[2 * W + x] as usize * 4;
        o[3 * x] = (r[a] as u32 * iwx + r[c] as u32 * wx) as u16; o[3 * x + 1] = (r[a + 1] as u32 * iwx + r[c + 1] as u32 * wx) as u16; o[3 * x + 2] = (r[a + 2] as u32 * iwx + r[c + 2] as u32 * wx) as u16; }
}
pub fn wall_scale_cover(src: &[u8], sw: i32, sh: i32, pitch: usize, flip: bool, dst: &mut [u8], W: i32, H: i32, vig: &[u8], gain: u32) {
    let sc = (W as f32 / sw as f32).max(H as f32 / sh as f32); let inv = 1.0 / sc; let ox = (sw as f32 - W as f32 * inv) * 0.5; let oy = (sh as f32 - H as f32 * inv) * 0.5;
    let wu = W as usize; let mut xi = vec![0i32; 3 * wu]; let mut rb = vec![0u16; 6 * wu];
    for x in 0..wu { let mut fx = (x as f32 + 0.5) * inv + ox - 0.5; if fx < 0.0 { fx = 0.0; } if fx > (sw - 1) as f32 { fx = (sw - 1) as f32; } let i = fx as i32; xi[2 * x] = i; xi[2 * x + 1] = ((fx - i as f32) * 256.0) as i32; xi[2 * wu + x] = if i + 1 < sw { i + 1 } else { i }; }
    let mut have = [-1i32; 2];
    let row = |y: i32| -> &[u8] { let yy = if flip { sh - 1 - y } else { y } as usize; &src[yy * pitch..] };
    for y in 0..H {
        let mut fy = (y as f32 + 0.5) * inv + oy - 0.5; if fy < 0.0 { fy = 0.0; } if fy > (sh - 1) as f32 { fy = (sh - 1) as f32; } let y0 = fy as i32; let wy = ((fy - y0 as f32) * 256.0) as u32; let y1 = if y0 + 1 < sh { y0 + 1 } else { y0 };
        let mut ka: Option<usize> = None; let mut kb: Option<usize> = None;
        for k in 0..2 { if have[k] == y0 { ka = Some(k); } if have[k] == y1 { kb = Some(k); } }
        if ka.is_none() { let k = if kb == Some(0) { 1 } else { 0 }; let (b0, b1) = rb.split_at_mut(3 * wu); wall_hrow(row(y0), &xi, wu, if k == 0 { b0 } else { b1 }); have[k] = y0; ka = Some(k); if y1 == y0 { kb = ka; } }
        if kb.is_none() { let k = if ka == Some(0) { 1 } else { 0 }; let (b0, b1) = rb.split_at_mut(3 * wu); wall_hrow(row(y1), &xi, wu, if k == 0 { b0 } else { b1 }); have[k] = y1; kb = Some(k); }
        let (ka, kb) = (ka.unwrap() * 3 * wu, kb.unwrap() * 3 * wu); let iwy = 256 - wy; let vo = y as usize * wu; let o = y as usize * wu * 4;
        for x in 0..wu { let m = (vig[vo + x] as u32 * gain) >> 8; let a = &rb[ka + 3 * x..ka + 3 * x + 3]; let b = &rb[kb + 3 * x..kb + 3 * x + 3];
            let bc = (a[0] as u32 * iwy + b[0] as u32 * wy) >> 16; let gc = (a[1] as u32 * iwy + b[1] as u32 * wy) >> 16; let r = (a[2] as u32 * iwy + b[2] as u32 * wy) >> 16;
            let v = 0xFF000000u32 | (((r * m) >> 8) << 16) | (((gc * m) >> 8) << 8) | ((bc * m) >> 8); dst[o + 4 * x..o + 4 * x + 4].copy_from_slice(&v.to_le_bytes()); } }
}
// ---------- silent video decoder (Media Foundation), scaled straight to the scene size ----------
pub unsafe fn wall_stop_decoder() {
    gWall.stop.store(1, SeqCst);
    if let Some(t) = gWall.thread.take() { let _ = t.join(); }
    *gWall.frame.lock().unwrap() = None;
}
unsafe fn wall_decode() {
    use windows::Win32::Media::MediaFoundation::*; use windows::Win32::System::Com::*;
    let (W, H) = (gWall.outW, gWall.outH); let mut started = false;
    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    let res = (|| -> windows::core::Result<()> {
        MFStartup(MF_VERSION, MFSTARTUP_FULL)?; started = true;
        let mut at: Option<IMFAttributes> = None; if MFCreateAttributes(&mut at, 2).is_ok() { if let Some(a) = &at { let _ = a.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1); let _ = a.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1); } }
        let reader = MFCreateSourceReaderFromURL(&windows::core::HSTRING::from_wide(&gWall.path)?, at.as_ref())?;
        let _ = reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false);
        let _ = reader.SetStreamSelection(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, true);
        let want = MFCreateMediaType()?; want.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?; want.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
        reader.SetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, None, &want)?;
        let actual = reader.GetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32)?;
        let wh = actual.GetUINT64(&MF_MT_FRAME_SIZE)?; let w = (wh >> 32) as i32; let h = (wh & 0xffffffff) as i32; if w <= 0 || h <= 0 || w > 4096 || h > 2304 { return Err(windows::core::Error::from(windows::Win32::Foundation::E_FAIL)); }
        let mut stride = w * 4; if let Ok(rs) = actual.GetUINT32(&MF_MT_DEFAULT_STRIDE) { stride = rs as i32; }
        if stride == 0 || stride.abs() < w * 4 || stride.abs() > w * 4 + 65536 { return Err(windows::Win32::Foundation::E_FAIL.into()); }
        let pitch = stride.unsigned_abs() as usize; let mut bad = 0; let mut first: i64 = -1; let mut origin = 0u64;
        let mut back = vec![0u8; (W * H * 4) as usize];
        while gWall.stop.load(SeqCst) == 0 {
            if gSt.covered != 0 { Sleep(120); first = -1; continue; }
            let mut flags = 0u32; let mut ts = 0i64; let mut sample: Option<IMFSample> = None;
            reader.ReadSample(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut sample))?;
            if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 { return Err(windows::Win32::Foundation::E_FAIL.into()); }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 { let pos = windows::core::PROPVARIANT::from(0i64); reader.SetCurrentPosition(&windows::core::GUID::zeroed(), &pos)?; first = -1; continue; }
            let sample = match sample { Some(s) => s, None => { Sleep(5); continue; } };
            if first < 0 { first = ts; origin = tick64(); }
            let target = (ts - first) / 10000; let late = (tick64() - origin) as i64 - target;
            if late > 120 { if late > 1500 { first = -1; } continue; }
            while gWall.stop.load(SeqCst) == 0 { let wait = target - (tick64() - origin) as i64; if wait <= 0 { break; } Sleep(wait.min(20) as u32); }
            if let Ok(buf) = sample.ConvertToContiguousBuffer() { let mut src: *mut u8 = null_mut(); let mut len = 0u32;
                if buf.Lock(&mut src, None, Some(&mut len)).is_ok() {
                    let need = pitch * (h as usize - 1) + w as usize * 4;
                    if len as usize >= need && gWall.vig.is_some() && gSt.covered == 0 { let q0 = qpc(); wall_scale_cover(std::slice::from_raw_parts(src, len as usize), w, h, pitch, stride < 0, &mut back, W, H, gWall.vig.as_ref().unwrap(), 256); let q1 = qpc(); gStDecUs.fetch_add((st_qms(q0, q1) * 1000.0) as i32, SeqCst); gStDecN.fetch_add(1, SeqCst);
                        { let mut f = gWall.frame.lock().unwrap(); let old = f.take(); *f = Some(std::mem::replace(&mut back, old.unwrap_or_else(|| vec![0u8; (W * H * 4) as usize]))); } bad = 0; }
                    else if (len as usize) < need { bad += 1; }
                    let _ = buf.Unlock(); } }
            if bad >= 5 { return Err(windows::Win32::Foundation::E_FAIL.into()); }
        }
        Ok(())
    })();
    if res.is_err() && gWall.stop.load(SeqCst) == 0 && gW != 0 { PostMessageW(gW, WM_WALLERROR, 0, 0); }
    if started { let _ = MFShutdown(); } CoUninitialize();
}
pub unsafe fn wall_start_decoder() {
    if ws_is_on() { return; }   // the browser scene plays photos and videos itself
    wall_stop_decoder();
    if gWall.enabled != 0 && gWall.mode == 1 && !gWall.path.is_empty() { gWall.stop.store(0, SeqCst); gWall.thread = std::thread::Builder::new().spawn(|| unsafe { wall_decode() }).ok(); if gWall.thread.is_none() { PostMessageW(gW, WM_WALLERROR, 0, 0); } }
}

// ---------- tracks observed this run (shown first in the list) ----------
#[derive(Clone)] pub struct WallHistory { pub track: WS, pub artist: WS, pub art: *mut GpBitmap }
pub static mut gWallHistory: Vec<WallHistory> = Vec::new(); pub static mut gWallHistoryN: i32 = 0; pub static mut gWallHistoryRev: i32 = 0; pub static mut gWallResolvedArtId: i32 = -1; pub static mut gWallHistoryKey: WS = Vec::new();
pub unsafe fn wall_history_tick() {
    if gTrack.is_empty() { return; } let mut key = gArtist.clone(); key.push(0x1F); key.extend_from_slice(&gTrack); let key = wcap(&key, 520); if key == gWallHistoryKey { return; }
    gWallHistoryKey = key; if gWallHistoryN == 6 { if let Some(l) = gWallHistory.pop() { if !l.art.is_null() { dispose_img(l.art as *mut GpImage); } } gWallHistoryN = 5; }
    gWallHistory.insert(0, WallHistory { track: wcap(&gTrack, 256), artist: wcap(&gArtist, 256), art: null_mut() }); gWallHistoryN += 1; gWallHistoryRev += 1;
    if !gArt.is_null() && gWallResolvedArtId == gArtId { wall_history_cover(); }
}
pub unsafe fn wall_history_cover() {
    gWallResolvedArtId = gArtId; if gWallHistoryN == 0 || gArt.is_null() || gWallHistory[0].track != gTrack || gWallHistory[0].artist != gArtist { return; }
    let mut copy: *mut GpImage = null_mut(); if GdipCloneImage(gArt as *mut GpImage, &mut copy) == 0 && !copy.is_null() { if !gWallHistory[0].art.is_null() { dispose_img(gWallHistory[0].art as *mut GpImage); } gWallHistory[0].art = copy as *mut GpBitmap; gWallHistoryRev += 1; }
}
pub unsafe fn wall_history_free() { for h in gWallHistory.iter() { if !h.art.is_null() { dispose_img(h.art as *mut GpImage); } } gWallHistory.clear(); gWallHistoryN = 0; }
pub unsafe fn wall_current_history() -> bool { gWallHistoryN != 0 && !gTrack.is_empty() && gWallHistory[0].track == gTrack && gWallHistory[0].artist == gArtist }
pub unsafe fn wall_round(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, r: f32, color: ARGB, edge: ARGB) {
    let p = rr_path(x, y, w, h, r); let mut b = null_mut(); let mut pen = null_mut();
    if GdipCreateSolidFill(color, &mut b) == 0 { GdipFillPath(g, b as *mut GpBrush, p); GdipDeleteBrush(b as *mut GpBrush); }
    if edge != 0 && GdipCreatePen1(edge, 1.0, UnitPixel, &mut pen) == 0 { GdipDrawPath(g, pen, p); GdipDeletePen(pen); } GdipDeletePath(p);
}
