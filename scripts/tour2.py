from pathlib import Path
import sys
S = Path(sys.argv[1])
def ed(f, a, b):
    p = S / f; s = p.read_text(encoding='utf-8'); assert a in s, (f, a[:60]); p.write_text(s.replace(a, b, 1), encoding='utf-8')
# exactly one saved frame per video frame, numbered by frame (no duplicates, no reordering)
ed('q7a.rs', r'if !dump_dir.is_empty() && gTourT0 != 0 && dump_n < 6000 { let f = cf!("%ls\\t%07d.png", &dump_dir, now().wrapping_sub(gTourT0) as i32);',
   r'if !dump_dir.is_empty() && TOUR_DUMP { let f = cf!("%ls\\t%07d.png", &dump_dir, VFRAME as i32);')
ed('q7a.rs', 'else if !dump_dir.is_empty() && gTourT0 == 0 && now().wrapping_sub(dump_last) >= 400',
   'else if !dump_dir.is_empty() && VFPS == 0.0 && now().wrapping_sub(dump_last) >= 400')
t = (S / 'tour.rs').read_text(encoding='utf-8')
t = t.replace('pub static mut gTourT0: u32 = 0; static mut TOUR_I: usize = 0; static mut VFPS: f64 = 0.0; static mut VFRAME: u32 = 0;',
              'pub static mut gTourT0: u32 = 0; static mut TOUR_I: usize = 0; pub static mut VFPS: f64 = 0.0; pub static mut VFRAME: u32 = 0; pub static mut TOUR_DUMP: bool = false;')
t = t.replace('    stage_frame(); tick();\n}', '    stage_frame(); TOUR_DUMP = true; tick(); TOUR_DUMP = false;\n}')
# --still: our song and cover for single screenshots, no tour timer
t = t.replace('    if VFPS > 0.0 { VCLK_BASE = GetTickCount();', '    tour_history();\n    if cmd_has("--still") { kick(); return; }\n    if VFPS > 0.0 { VCLK_BASE = GetTickCount();')
t = t.replace('pub unsafe fn tour_start() {\n    if gDev == 0 || !cmd_has("--tour") { return; }', 'pub unsafe fn tour_start() {\n    if gDev == 0 || !(cmd_has("--tour") || cmd_has("--still")) { return; }')
# panel tour: notch first, then the floating island
t = t.replace('''        (25500, &|| { set_open(0); }),
        (27000, &|| { toast(&w("Copied · 3 images"), 0); }),
        (31000, &|| { DestroyWindow(gW); }),''', '''        (25500, &|| { set_open(0); }),
        (26600, &|| { toast(&w("Copied · 3 images"), 0); }),
        (29000, &|| { island_set(1); kick(); }),
        (30200, &|| { gInside = 1; kick(); }),
        (32400, &|| { gInside = 0; set_open(1); tab(T_CALC); }),
        (35000, &|| { set_open(0); }),
        (37500, &|| { DestroyWindow(gW); }),''')
t = t.replace('pub unsafe fn tour_start() {', '''/// recently played songs with their own covers (the wallpaper's song list)
#[cfg(feature = "ultra")]
unsafe fn tour_history() {
    let songs = [("Golden Hour", "Sunset Club", 0xFFFF9F0Au32, 0xFFE85D04u32), ("Blue Static", "Low Orbit", 0xFF0A84FF, 0xFF64D2FF), ("Paper Planes", "The Wires", 0xFF30D158, 0xFF0F8A5F), ("Velvet Room", "Mono Hearts", 0xFFBF5AF2, 0xFF6A2AD8)];
    gWallHistory.clear();
    gWallHistory.push(WallHistory { track: gTrack.clone(), artist: gArtist.clone(), art: null_mut() });
    for (t, a, c1, c2) in songs { let mut b = null_mut(); if GdipCreateBitmapFromScan0(300, 300, 0, PixelFormat32bppPARGB, null_mut(), &mut b) == 0 { let mut g = null_mut(); GdipGetImageGraphicsContext(b as *mut GpImage, &mut g);
        let (p0, p1) = (pf(0.0, 0.0), pf(300.0, 300.0)); let mut lg = null_mut(); if GdipCreateLineBrush(&p0, &p1, c1, c2, WrapModeTileFlipXY, &mut lg) == 0 { GdipFillRectangle(g, lg as *mut GpBrush, 0.0, 0.0, 300.0, 300.0); GdipDeleteBrush(lg as *mut GpBrush); }
        let mut pen = null_mut(); GdipCreatePen1(0x40FFFFFF, 6.0, UnitPixel, &mut pen); GdipDrawEllipse(g, pen, 70.0, 70.0, 160.0, 160.0); GdipDeletePen(pen); GdipDeleteGraphics(g); }
        gWallHistory.push(WallHistory { track: w(t), artist: w(a), art: b }); }
    gWallHistoryN = gWallHistory.len() as i32; gWallHistoryRev += 1;
}
#[cfg(not(feature = "ultra"))] unsafe fn tour_history() {}
pub unsafe fn tour_start() {''')
(S / 'tour.rs').write_text(t, encoding='utf-8')
print('ok', 'island_set(1)' in t, 'TOUR_DUMP = true' in t, 'tour_history();' in t)
