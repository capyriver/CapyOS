// ---- platform_player.inc + platform_logic.h: which media session to control, which service opens clicked tracks ----
pub const PLATFORM_SPOTIFY: i32 = 0; pub const PLATFORM_YTMUSIC: i32 = 1; pub const PLATFORM_SOUNDCLOUD: i32 = 2; pub const PLATFORM_COUNT: i32 = 3;
pub fn platform_clamp(p: i32) -> i32 { if (0..PLATFORM_COUNT).contains(&p) { p } else { PLATFORM_SPOTIFY } }
pub fn platform_home(p: i32) -> &'static str { ["https://open.spotify.com/", "https://music.youtube.com/", "https://soundcloud.com/"][platform_clamp(p) as usize] }
pub fn platform_library(p: i32) -> &'static str { ["https://open.spotify.com/collection/tracks", "https://music.youtube.com/playlist?list=LM", "https://soundcloud.com/you/likes"][platform_clamp(p) as usize] }
pub fn platform_install_help(p: i32) -> &'static str { ["https://www.spotify.com/download/windows/", "https://support.google.com/youtubemusic/answer/9231765", "https://help.soundcloud.com/hc/en-us/articles/1260803560930-Desktop-Player"][platform_clamp(p) as usize] }
pub fn platform_hit(x: f32, y: f32, w: f32, volume: bool) -> i32 { if y < 4.0 || y >= 60.0 { return 0; } if x >= 8.0 && x < 52.0 { return 1; } if x >= 55.0 && x < 97.0 { return 2; } if x >= 97.0 && x < 139.0 { return 3; } if x >= 139.0 && x < 181.0 { return 4; } if volume && x >= w - 136.0 && x <= w - 12.0 { return 5; } 0 }
pub static mut gPlatform: i32 = PLATFORM_SPOTIFY; pub static mut gPlatformMenu: i32 = 0;
pub unsafe fn wall_player_dpi(h: HWND) -> u32 { let d = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(h); if d != 0 { d } else { 96 } }
pub fn platform_name(p: i32) -> &'static str { ["Spotify", "YouTube Music", "SoundCloud"][platform_clamp(p) as usize] }
pub static RES_ICONS: [&[u8]; 3] = [include_bytes!("../../nb/src/icons/spotify.png"), include_bytes!("../../nb/src/icons/youtubemusic.png"), include_bytes!("../../nb/src/icons/soundcloud.png")];
pub static mut gPlatformIcons: [*mut GpBitmap; 3] = [null_mut(); 3]; pub static mut gPlatformIconsLoaded: bool = false;
pub unsafe fn platform_load_icons() {
    if gPlatformIconsLoaded { return; } gPlatformIconsLoaded = true;
    for i in 0..3 { let src = bitmap_from_bytes(RES_ICONS[i]); if src.is_null() { continue; } let mut dst: *mut GpBitmap = null_mut();
        if GdipCreateBitmapFromScan0(192, 192, 0, PixelFormat32bppPARGB, null_mut(), &mut dst) == 0 { let mut g = null_mut(); if GdipGetImageGraphicsContext(dst as *mut GpImage, &mut g) == 0 { GdipDrawImageRectI(g, src as *mut GpImage, 0, 0, 192, 192); GdipDeleteGraphics(g); gPlatformIcons[i] = dst; } else { dispose_img(dst as *mut GpImage); } }
        dispose_img(src as *mut GpImage); }
}
pub unsafe fn platform_icon(g: *mut GpGraphics, p: i32, x: f32, y: f32, size: f32) {
    platform_load_icons(); let bg: ARGB = if p == PLATFORM_SPOTIFY { 0xFF102D1A } else if p == PLATFORM_YTMUSIC { 0xFFFF0033 } else { 0xFFFF5500 };
    if p == PLATFORM_SOUNDCLOUD { wall_round(g, x, y, size, size, size * 0.22, bg, 0); } else { let mut b = null_mut(); if GdipCreateSolidFill(bg, &mut b) == 0 { GdipFillEllipse(g, b as *mut GpBrush, x, y, size, size); GdipDeleteBrush(b as *mut GpBrush); } }
    let ic = gPlatformIcons[p as usize]; if !ic.is_null() { let pad = if p == PLATFORM_SOUNDCLOUD { size * 0.12 } else { 0.0 }; GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipDrawImageRect(g, ic as *mut GpImage, x + pad, y + pad, size - 2.0 * pad, size - 2.0 * pad); }
}
pub unsafe fn platform_open(url: &[u16]) { let o = zs("open"); let u = z(url); if ShellExecuteW(0, o.as_ptr(), u.as_ptr(), null(), null(), SW_SHOWNORMAL as i32) as isize <= 32 { toast(&w(WL("Could not open the link", "Не удалось открыть ссылку", "无法打开链接")), 3); } }
pub unsafe fn platform_media(c: i32) { music_cmd(c); }
pub unsafe fn platform_save() { let k = open_key(); if k != 0 { wr_dw(k, "DesktopPlatform", gPlatform as u32); RegCloseKey(k); } }
pub unsafe fn platform_auto(source: &[u16], name: &[u16]) {
    let mut p = -1;
    if nb_contains_ci(source, "spotify") || nb_contains_ci(name, "spotify") { p = PLATFORM_SPOTIFY; }
    else if nb_contains_ci(source, "cinhimbnkk") || nb_contains_ci(name, "youtube music") || nb_contains_ci(name, "youtube") { p = PLATFORM_YTMUSIC; }
    else if nb_contains_ci(source, "soundcloud") || nb_contains_ci(name, "soundcloud") { p = PLATFORM_SOUNDCLOUD; }
    if p >= 0 && p != gPlatform { gPlatform = p; platform_save(); }
}
pub unsafe fn media_pick_send(id: Option<&[u16]>) { match id { Some(i) if !i.is_empty() => media_send(&format!("PICK {}", media_b64_encode(&to_u8(i)))), _ => media_send("AUTO") } }
pub const PM_HDR1: i32 = 3090; pub const PM_AUTO: i32 = 3100; pub const PM_SESS0: i32 = 3101; pub const PM_HDR2: i32 = 3119; pub const PM_BASE: i32 = 3120;
unsafe fn platform_menu_label(id: i32) -> WS {
    if id == PM_HDR1 { return w(WL("CONTROL PLAYER", "УПРАВЛЯТЬ ПЛЕЕРОМ", "控制播放器")); }
    if id == PM_HDR2 { return w(WL("OPEN CLICKED TRACKS IN", "ОТКРЫВАТЬ ТРЕКИ В", "点击曲目时打开")); }
    if id == PM_AUTO { return w(WL("Automatic — what is playing now", "Автоматически — что играет сейчас", "自动 — 当前正在播放的")); }
    if id >= PM_SESS0 && id < PM_SESS0 + 8 { return gSessName.get((id - PM_SESS0) as usize).cloned().unwrap_or_default(); }
    if id >= PM_BASE && id < PM_BASE + PLATFORM_COUNT { return w(platform_name(id - PM_BASE)); }
    WS::new()
}
unsafe fn platform_menu_checked(id: i32) -> bool {
    if id == PM_AUTO { return gMediaPick.is_empty(); }
    if id >= PM_SESS0 && id < PM_SESS0 + 8 { return !gMediaPick.is_empty() && gSessId.get((id - PM_SESS0) as usize) == Some(&gMediaPick); }
    if id >= PM_BASE && id < PM_BASE + PLATFORM_COUNT { return gPlatform == id - PM_BASE; }
    false
}
pub unsafe fn platform_menu_measure(m: *mut MEASUREITEMSTRUCT, h: HWND) { let m = &mut *m; if m.CtlType != ODT_MENU { return; } let dpi = wall_player_dpi(h) as i32; let id = m.itemID as i32;
    m.itemWidth = windows_sys::Win32::System::WindowsProgramming::MulDiv(330, dpi, 96) as u32; m.itemHeight = windows_sys::Win32::System::WindowsProgramming::MulDiv(if id == PM_HDR1 || id == PM_HDR2 { 30 } else if id >= PM_BASE { 46 } else { 40 }, dpi, 96) as u32; }
fn rgbc(r: u32, g: u32, b: u32) -> u32 { r | (g << 8) | (b << 16) }
pub unsafe fn platform_menu_draw(d: *mut DRAWITEMSTRUCT, h: HWND) {
    let d = &*d; if d.CtlType != ODT_MENU { return; } let s = wall_player_dpi(h) as f32 / 96.0; let r = d.rcItem; let id = d.itemID as i32; let hdr = id == PM_HDR1 || id == PM_HDR2;
    let bg = CreateSolidBrush(if !hdr && (d.itemState & ODS_SELECTED) != 0 { rgbc(58, 56, 66) } else { rgbc(24, 24, 30) }); FillRect(d.hDC, &r, bg); DeleteObject(bg);
    let live = id >= PM_SESS0 && id < PM_SESS0 + 8 && gSessId.get((id - PM_SESS0) as usize) == Some(&gSessCur);
    let mut g = null_mut(); if GdipCreateFromHDC(d.hDC, &mut g) == 0 { GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        if id >= PM_BASE { platform_icon(g, id - PM_BASE, r.left as f32 + 14.0 * s, r.top as f32 + 9.0 * s, 28.0 * s); }
        let my = r.top as f32 + (r.bottom - r.top) as f32 / 2.0;
        if platform_menu_checked(id) { let mut b = null_mut(); if GdipCreateSolidFill(0xFF000000 | wall_cover_color(), &mut b) == 0 { GdipFillEllipse(g, b as *mut GpBrush, r.right as f32 - 34.0 * s, my - 9.0 * s, 18.0 * s, 18.0 * s); GdipDeleteBrush(b as *mut GpBrush); }
            let mut p = null_mut(); if GdipCreatePen1(0xFFFFFFFF, 2.0 * s, UnitPixel, &mut p) == 0 { let cx = r.right as f32 - 25.0 * s; let cy = my; GdipSetPenStartCap(p, LineCapRound); GdipSetPenEndCap(p, LineCapRound); GdipDrawLine(g, p, cx - 4.0 * s, cy, cx - 1.0 * s, cy + 3.0 * s); GdipDrawLine(g, p, cx - 1.0 * s, cy + 3.0 * s, cx + 4.0 * s, cy - 3.0 * s); GdipDeletePen(p); } }
        if live { let mut b = null_mut(); if GdipCreateSolidFill(0xFF30D158, &mut b) == 0 { GdipFillEllipse(g, b as *mut GpBrush, r.left as f32 + 16.0 * s, my - 4.0 * s, 8.0 * s, 8.0 * s); GdipDeleteBrush(b as *mut GpBrush); } }
        GdipDeleteGraphics(g); }
    SetBkMode(d.hDC, TRANSPARENT as i32); SetTextColor(d.hDC, if hdr { rgbc(142, 142, 154) } else { rgbc(245, 242, 244) });
    let face = zs("Segoe UI"); let f = CreateFontW(-((if hdr { 11.5 } else { 14.0 }) * s) as i32, 0, 0, 0, if hdr { FW_BOLD as i32 } else { FW_SEMIBOLD as i32 }, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, face.as_ptr()); let old = SelectObject(d.hDC, f);
    let mut t = r; t.left += ((if id >= PM_BASE { 54.0 } else if id >= PM_SESS0 && id < PM_SESS0 + 8 { 32.0 } else { 16.0 }) * s) as i32; t.right -= (42.0 * s) as i32;
    let lb = z(&platform_menu_label(id)); DrawTextW(d.hDC, lb.as_ptr(), -1, &mut t, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX);
    SelectObject(d.hDC, old); DeleteObject(f);
}
pub unsafe fn platform_show_menu(h: HWND) {
    let menu = CreatePopupMenu(); if menu == 0 { return; }
    AppendMenuW(menu, MF_OWNERDRAW | MF_DISABLED, PM_HDR1 as usize, PM_HDR1 as usize as *const u16);
    AppendMenuW(menu, MF_OWNERDRAW, PM_AUTO as usize, PM_AUTO as usize as *const u16);
    for i in 0..gSessN { AppendMenuW(menu, MF_OWNERDRAW, (PM_SESS0 + i) as usize, (PM_SESS0 + i) as usize as *const u16); }
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    AppendMenuW(menu, MF_OWNERDRAW | MF_DISABLED, PM_HDR2 as usize, PM_HDR2 as usize as *const u16);
    for i in 0..PLATFORM_COUNT { AppendMenuW(menu, MF_OWNERDRAW, (PM_BASE + i) as usize, (PM_BASE + i) as usize as *const u16); }
    let mut cp = POINT { x: 0, y: 0 }; GetCursorPos(&mut cp); let prev = GetForegroundWindow(); gPlatformMenu = 1; SetForegroundWindow(h);
    let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON, cp.x, cp.y - 8, 0, h, null());
    DestroyMenu(menu); gPlatformMenu = 0; if GetForegroundWindow() == h && prev != 0 && IsWindow(prev) != 0 { SetForegroundWindow(prev); } PostMessageW(h, WM_NULL, 0, 0);
    if cmd == PM_AUTO { gMediaPick.clear(); media_pick_send(None); toast(&w(WL("Following whatever is playing", "Слежу за тем, что играет", "跟随当前播放")), 0); }
    else if cmd >= PM_SESS0 && cmd < PM_SESS0 + gSessN { let i = (cmd - PM_SESS0) as usize; gMediaPick = wcap(&gSessId[i], 200); let pk = gMediaPick.clone(); media_pick_send(Some(&pk)); let nm = gSessName[i].clone(); platform_auto(&pk, &nm); toast(&wcap(&cf!("%ls: %ls", WL("Controlling", "Управляю", "正在控制"), &nm), 120), 0); }
    else if cmd >= PM_BASE && cmd < PM_BASE + PLATFORM_COUNT { gPlatform = cmd - PM_BASE; platform_save(); }
}
