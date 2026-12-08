// ---- dev only: scripted tours for the website videos ----
// Panel:  --dev --demo --tour --offscreen [--scale 3] [--render-fps 120] --panel-dump "dir"
// Stage:  --dev --demo --tour --offscreen --stage-window --stage-gdi --stage-size 3840x2160 --render-fps 120 --stage-dump "dir"
// With --render-fps the app runs on a virtual clock: every frame is rendered at an exact 1/fps step, so the video is
// smooth at any frame rate and resolution no matter how long one frame takes to draw and save.
pub static mut gTourT0: u32 = 0; static mut TOUR_I: usize = 0; pub static mut VFPS: f64 = 0.0; pub static mut VFRAME: u32 = 0; pub static mut TOUR_DUMP: bool = false; static mut STAGE_DIR: WS = Vec::new();
const TOUR_LRC: &str = "[00:00.40]Pack the sun in your pocket\n[00:02.80]Leave the grey city behind\n[00:05.20]Every song is a postcard\n[00:07.60]Every road is a sign\n[00:10.00]It's a holiday, holiday\n[00:12.40]Turn the music up high\n[00:14.80]It's a holiday, holiday\n[00:17.20]Under one endless sky";

/// our own album art (no real record cover in the video)
unsafe fn tour_cover() -> *mut GpBitmap {
    let mut b = null_mut(); if GdipCreateBitmapFromScan0(300, 300, 0, PixelFormat32bppPARGB, null_mut(), &mut b) != 0 { return null_mut(); }
    let mut g = null_mut(); GdipGetImageGraphicsContext(b as *mut GpImage, &mut g); GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    let (a, c) = (pf(0.0, 0.0), pf(300.0, 300.0)); let mut lg = null_mut();
    if GdipCreateLineBrush(&a, &c, 0xFFFFB13B, 0xFFE8324F, WrapModeTileFlipXY, &mut lg) == 0 { GdipFillRectangle(g, lg as *mut GpBrush, 0.0, 0.0, 300.0, 300.0); GdipDeleteBrush(lg as *mut GpBrush); }
    let mut el = null_mut(); GdipCreatePath(FillModeAlternate, &mut el); GdipAddPathEllipse(el, 40.0, 150.0, 260.0, 260.0); let mut pg = null_mut();
    if GdipCreatePathGradientFromPath(el, &mut pg) == 0 { let zc: ARGB = 0x00FF9F0A; let mut one = 1i32; GdipSetPathGradientCenterColor(pg, 0xE0FFB36B); GdipSetPathGradientSurroundColorsWithCount(pg, &zc, &mut one); GdipFillPath(g, pg as *mut GpBrush, el); GdipDeleteBrush(pg as *mut GpBrush); }
    GdipDeletePath(el);
    for k in 0..5 { let mut pen = null_mut(); GdipCreatePen1(0x38FFFFFF, 2.0, UnitPixel, &mut pen); let r = 30.0 + k as f32 * 26.0; GdipDrawEllipse(g, pen, 150.0 - r, 120.0 - r, r * 2.0, r * 2.0); GdipDeletePen(pen); }
    let mut br = null_mut(); GdipCreateSolidFill(0xF0FFFFFF, &mut br); GdipFillEllipse(g, br as *mut GpBrush, 138.0, 108.0, 24.0, 24.0); GdipDeleteBrush(br as *mut GpBrush);
    GdipDeleteGraphics(g); b
}
/// recently played songs with their own covers (the wallpaper's song list)
#[cfg(feature = "ultra")]
unsafe fn tour_history() {
    let songs = [("Golden Hour", "Sunset Club", 0xFFFF9F0Au32, 0xFFE85D04u32), ("Blue Static", "Low Orbit", 0xFF0A84FF, 0xFF64D2FF), ("Paper Planes", "The Wires", 0xFF30D158, 0xFF0F8A5F), ("Velvet Room", "Mono Hearts", 0xFFBF5AF2, 0xFF6A2AD8)];
    gWallHistory.clear();
    for (t, a, c1, c2) in songs { let mut b = null_mut(); if GdipCreateBitmapFromScan0(300, 300, 0, PixelFormat32bppPARGB, null_mut(), &mut b) == 0 { let mut g = null_mut(); GdipGetImageGraphicsContext(b as *mut GpImage, &mut g);
        let (p0, p1) = (pf(0.0, 0.0), pf(300.0, 300.0)); let mut lg = null_mut(); if GdipCreateLineBrush(&p0, &p1, c1, c2, WrapModeTileFlipXY, &mut lg) == 0 { GdipFillRectangle(g, lg as *mut GpBrush, 0.0, 0.0, 300.0, 300.0); GdipDeleteBrush(lg as *mut GpBrush); }
        let mut pen = null_mut(); GdipCreatePen1(0x40FFFFFF, 6.0, UnitPixel, &mut pen); GdipDrawEllipse(g, pen, 70.0, 70.0, 160.0, 160.0); GdipDeletePen(pen); GdipDeleteGraphics(g); }
        gWallHistory.push(WallHistory { track: w(t), artist: w(a), art: b }); }
    gWallHistoryN = gWallHistory.len() as i32; gWallHistoryRev += 1;
}
#[cfg(not(feature = "ultra"))] unsafe fn tour_history() {}
pub unsafe fn tour_start() {
    if gDev == 0 || !(cmd_has("--tour") || cmd_has("--still")) { return; }
    gTrack = w("Holiday"); gArtist = w("CapyOS"); gPlaying = 1; gSpot = 0;
    if let Ok(t) = std::env::var("CAPYOS_TOUR_TRACK") { let mut it = t.splitn(2, '|'); gTrack = w(it.next().unwrap_or("")); gArtist = w(it.next().unwrap_or("")); }
    let stage = cmd_has("--stage-window");
    if !stage { gMediaDurMs = 214000; gMediaPosMs = 51000.0; gMediaPosTick = now(); }
    let mut c = tour_cover(); if let Ok(f) = std::env::var("CAPYOS_TOUR_ART") { let fz = z(&w(&f)); let mut b = null_mut(); if GdipCreateBitmapFromFile(fz.as_ptr(), &mut b) == 0 && !b.is_null() { if !c.is_null() { dispose_img(c as *mut GpImage); } c = b; } }
    if !c.is_null() { if !gArt.is_null() { dispose_img(gArt as *mut GpImage); } gArt = c; gArtId += 1; }
    if let Some(v) = cmd_after("--render-fps ") { VFPS = wtoi(&v).clamp(0, 240) as f64; }
    if let Some(v) = cmd_after("--stage-dump \"") { if let Some(e) = v.iter().position(|&c| c == '"' as u16) { STAGE_DIR = v[..e].to_vec(); } }
    tour_history();
    if cmd_has("--still") { kick(); return; }
    if VFPS > 0.0 { VCLK_BASE = GetTickCount(); let mut q = 0i64; windows_sys::Win32::System::Performance::QueryPerformanceCounter(&mut q); VCLK_Q = q; VCLK_MS = 0.0; VCLK_ON = true; }
    gTourT0 = now().max(1); TOUR_I = 0; VFRAME = 0;
    if VFPS > 0.0 { SetTimer(gW, 78, 1, None); } else { SetTimer(gW, 77, 40, None); }
    kick();
}
/// one virtual frame (timer 78)
pub unsafe fn tour_vframe() {
    VCLK_MS += 1000.0 / VFPS; VFRAME += 1;
    tour_step(); if gW == 0 || IsWindow(gW) == 0 { return; }
    stage_frame(); TOUR_DUMP = true; tick(); TOUR_DUMP = false;
}
#[cfg(feature = "ultra")]
unsafe fn stage_frame() {
    if gWall.window == 0 { return; }
    if VFRAME == 3 { st_lyrics_parse(Some(&w(TOUR_LRC))); gSt.lyricState = if gSt.nLines() != 0 { 2 } else { 3 }; gSt.gen.fetch_add(1, SeqCst); gSt.fallbackMs = 0; }
    gSt.lastFrame = 0; st_frame();
    if !STAGE_DIR.is_empty() && !gSt.bmp.is_null() { if let Some(png) = png_clsid() { let f = z(&cf!("%ls\\s%06d.png", &STAGE_DIR, VFRAME as i32)); GdipSaveImageToFile(gSt.bmp as *mut GpImage, f.as_ptr(), &png, null()); } }
}
#[cfg(not(feature = "ultra"))] unsafe fn stage_frame() {}
pub unsafe fn tour_step() {
    let t = now().wrapping_sub(gTourT0);
    let tab = |x: i32| { if tab_on(x) { set_tab(x); } };
    let stage = gWall.window != 0;
    let panel: &[(u32, &dyn Fn())] = &[
        (2600, &|| { gInside = 1; kick(); }),
        (4800, &|| { gInside = 0; set_open(1); tab(T_CALC); }),
        (5600, &|| { calc_press('C' as u16); calc_press('1' as u16); }),
        (5900, &|| calc_press('2' as u16)), (6200, &|| calc_press('8' as u16)), (6500, &|| calc_press(0xD7)),
        (6800, &|| calc_press('1' as u16)), (7100, &|| calc_press('2' as u16)), (7700, &|| calc_press('=' as u16)),
        (9200, &|| { tab(T_NOTE); ed_set(&mut edNote, Some(&w("Ideas for the weekend:\n- finish the island video\n- new wallpaper\n- call Alex"))); gFocus = null_mut(); }),
        (12000, &|| { if tab_on(T_TR) { tab(T_TR); ed_set(&mut edTr, Some(&w("Where is the nearest train station?"))); start_translate(); gFocus = null_mut(); } }),
        (15500, &|| { if tab_on(T_CLIP) { clip_hist_add(&w("Meeting moved to 3 pm")); clip_hist_add(&w("https://capyos.pages.dev")); clip_hist_add(&w("Holiday - CapyOS")); tab(T_CLIP); } }),
        (18000, &|| tab(T_SYS)),
        (20500, &|| tab(T_REC)),
        (23000, &|| tab(T_SET)),
        (25500, &|| { set_open(0); }),
        (26600, &|| { toast(&w("Copied · 3 images"), 0); }),
        (29000, &|| { island_set(1); kick(); }),
        (30200, &|| { gInside = 1; kick(); }),
        (32400, &|| { gInside = 0; set_open(1); tab(T_CALC); }),
        (35000, &|| { set_open(0); }),
        (37500, &|| { DestroyWindow(gW); }),
    ];
    let stage_steps: &[(u32, &dyn Fn())] = &[
        (20500, &|| { DestroyWindow(gW); }),
    ];
    let steps = if stage { stage_steps } else { panel };
    while TOUR_I < steps.len() && t >= steps[TOUR_I].0 { (steps[TOUR_I].1)(); TOUR_I += 1; if gW != 0 && IsWindow(gW) != 0 { redraw(); kick(); } }
}
#[cfg(feature = "ultra")] unsafe fn stage_carousel(on: i32) { gSt.carousel = on; }
#[cfg(not(feature = "ultra"))] unsafe fn stage_carousel(on: i32) {}
