// ---- q3.c: toast, windows list, Spotify + album art, settings, notes, clipboard history, translate/spell workers, system actions ----

/// A raw pointer handed to a worker thread (3.13 passes such pointers through CreateThread/PostMessage).
pub struct SendPtr<T>(pub *mut T);
unsafe impl<T> Send for SendPtr<T> {}
pub fn spawn<F: FnOnce() + Send + 'static>(f: F) { let _ = std::thread::Builder::new().stack_size(1 << 20).spawn(f); }

pub unsafe fn toast(s: &[u16], kind: i32) { gToastText = Some(s.to_vec()); gToastKind = kind; gToastOn = 1; gToastUntil = now().wrapping_add(2300); kick(); }
pub unsafe fn face_anim() { gFaceT0 = now(); toast(&w(UI(17)), 5); gToastUntil = now().wrapping_add(2700); }
pub unsafe fn detect_cam() -> i32 {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
    let g1 = GUID { data1: 0xca3e7ab9, data2: 0xb4c3, data3: 0x4ae6, data4: [0x82, 0x51, 0x57, 0x9e, 0xf9, 0x33, 0x89, 0x0f] };
    let g2 = GUID { data1: 0x6bdd1fc6, data2: 0x810f, data3: 0x11d0, data4: [0xbe, 0xc7, 0x08, 0x00, 0x2b, 0xe2, 0x09, 0x2f] };
    for g in [&g1, &g2] { let h = SetupDiGetClassDevsW(g, null(), 0, DIGCF_PRESENT); if h == INVALID_HANDLE_VALUE { continue; } let mut d: SP_DEVINFO_DATA = zeroed(); d.cbSize = size_of::<SP_DEVINFO_DATA>() as u32; let ok = SetupDiEnumDeviceInfo(h, 0, &mut d); SetupDiDestroyDeviceInfoList(h); if ok != 0 { return 1; } }
    0
}

pub unsafe fn icon_bmp(hi: HICON, keep: &mut Vec<u8>) -> *mut GpBitmap {
    let mut ii: ICONINFO = zeroed(); keep.clear(); if hi == 0 || GetIconInfo(hi, &mut ii) == 0 { return null_mut(); }
    let mut res: *mut GpBitmap = null_mut();
    if ii.hbmColor != 0 {
        let mut bm: BITMAP = zeroed(); GetObjectW(ii.hbmColor, size_of::<BITMAP>() as i32, &mut bm as *mut _ as *mut c_void); let (w, h) = (bm.bmWidth, bm.bmHeight);
        if w > 0 && h > 0 && w <= 256 && h <= 256 {
            let mut bi: BITMAPINFO = zeroed(); bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32; bi.bmiHeader.biWidth = w; bi.bmiHeader.biHeight = -h; bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32; bi.bmiHeader.biCompression = BI_RGB as u32;
            let n = (w * h) as usize; let mut px = vec![0u8; n * 4]; let dc = GetDC(0);
            GetDIBits(dc, ii.hbmColor, 0, h as u32, px.as_mut_ptr() as *mut c_void, &mut bi, DIB_RGB_COLORS);
            let has_a = (0..n).any(|i| px[i * 4 + 3] != 0);
            if !has_a && ii.hbmMask != 0 { let mut m = vec![0u8; n * 4]; GetDIBits(dc, ii.hbmMask, 0, h as u32, m.as_mut_ptr() as *mut c_void, &mut bi, DIB_RGB_COLORS); for i in 0..n { px[i * 4 + 3] = if m[i * 4] != 0 { 0 } else { 255 }; } }
            for i in 0..n { let a = px[i * 4 + 3] as u32; px[i * 4] = (px[i * 4] as u32 * a / 255) as u8; px[i * 4 + 1] = (px[i * 4 + 1] as u32 * a / 255) as u8; px[i * 4 + 2] = (px[i * 4 + 2] as u32 * a / 255) as u8; }
            ReleaseDC(0, dc);
            if GdipCreateBitmapFromScan0(w, h, w * 4, PixelFormat32bppPARGB as i32, px.as_mut_ptr(), &mut res) == 0 { *keep = px; } else { res = null_mut(); }
        }
    }
    if ii.hbmColor != 0 { DeleteObject(ii.hbmColor); } if ii.hbmMask != 0 { DeleteObject(ii.hbmMask); }
    res
}
pub unsafe fn free_wins() { for it in gWins.iter() { if !it.icon.is_null() { dispose_img(it.icon as *mut GpImage); } } gWins.clear(); gNWin = 0; }
unsafe extern "system" fn win_enum(h: HWND, _l: LPARAM) -> BOOL {
    if gNWin >= 64 { return 0; }
    if h == gW || IsWindowVisible(h) == 0 || GetWindow(h, GW_OWNER) != 0 { return 1; }
    if (GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW) != 0 { return 1; }
    let mut cl: i32 = 0; DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, &mut cl as *mut i32 as *mut c_void, 4); if cl != 0 { return 1; }
    let mut t = [0u16; 160]; if GetWindowTextW(h, t.as_mut_ptr(), 160) <= 0 { return 1; }
    let mut c = [0u16; 64]; GetClassNameW(h, c.as_mut_ptr(), 64); let cn = cut0(&c); if cn == w("Progman").as_slice() || cn == w("WorkerW").as_slice() || cn == w("Shell_TrayWnd").as_slice() { return 1; }
    let mut it = WinItem { h, title: cut0(&t).to_vec(), icon: null_mut(), bits: Vec::new() };
    let mut r: usize = 0; let mut hi: HICON = 0; let mut own = false;
    if SendMessageTimeoutW(h, WM_GETICON, ICON_BIG as usize, 0, SMTO_ABORTIFHUNG, 30, &mut r) != 0 && r != 0 { hi = r as HICON; }
    if hi == 0 { hi = GetClassLongPtrW(h, GCLP_HICON) as HICON; }
    if hi == 0 && SendMessageTimeoutW(h, WM_GETICON, ICON_SMALL2 as usize, 0, SMTO_ABORTIFHUNG, 30, &mut r) != 0 && r != 0 { hi = r as HICON; }
    if hi == 0 { let mut pid = 0u32; GetWindowThreadProcessId(h, &mut pid); let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p != 0 { let mut path = [0u16; 260]; let mut n = 260u32; if QueryFullProcessImageNameW(p, 0, path.as_mut_ptr(), &mut n) != 0 { let mut big: HICON = 0; if ExtractIconExW(path.as_ptr(), 0, &mut big, null_mut(), 1) > 0 && big != 0 { hi = big; own = true; } } CloseHandle(p); } }
    if hi != 0 { it.icon = icon_bmp(hi, &mut it.bits); if own { DestroyIcon(hi); } }
    gWins.push(it); gNWin += 1; 1
}
#[cfg(feature = "pro")] pub unsafe fn refresh_wins() { free_wins(); EnumWindows(Some(win_enum), 0); if gScrollWin > (gNWin + 3) / 4 - 4 { gScrollWin = 0; } }

// ---------- Spotify + album art ----------
pub unsafe fn proc_exe_name(h: HWND) -> Option<WS> {
    let mut pid = 0u32; GetWindowThreadProcessId(h, &mut pid); let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid); if p == 0 { return None; }
    let mut path = [0u16; 260]; let mut n = 260u32; let mut r = None;
    if QueryFullProcessImageNameW(p, 0, path.as_mut_ptr(), &mut n) != 0 { let s = cut0(&path); let b = s.iter().rposition(|&c| c == '\\' as u16).map(|i| i + 1).unwrap_or(0); r = Some(s[b..].to_vec()); }
    CloseHandle(p); r
}
pub unsafe fn is_spotify(h: HWND) -> bool { proc_exe_name(h).map(|b| wieq(&b, &w("Spotify.exe"))).unwrap_or(false) }
unsafe extern "system" fn spot_enum(h: HWND, _l: LPARAM) -> BOOL { let mut c = [0u16; 64]; GetClassNameW(h, c.as_mut_ptr(), 64); if !cut0(&c).starts_with(&w("Chrome_WidgetWin")) { return 1; } if GetWindowTextLengthW(h) <= 0 { return 1; } if is_spotify(h) { gSpot = h; return 0; } 1 }
pub struct ArtJob { pub id: i32, pub q: WS, pub bmp: *mut GpBitmap }
pub unsafe fn bitmap_from_bytes(img: &[u8]) -> *mut GpBitmap {
    let st = SHCreateMemStream(img.as_ptr(), img.len() as u32); let mut src: *mut GpBitmap = null_mut();
    if !st.is_null() { if GdipCreateBitmapFromStream(st as _, &mut src) != 0 { src = null_mut(); } com_release(st as *mut c_void); }
    src
}
pub unsafe fn com_release(p: *mut c_void) { if !p.is_null() { let vt = *(p as *mut *mut usize); let rel: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vt.add(2)); rel(p); } }
pub unsafe fn art_from_url(url: &[u8]) -> *mut GpBitmap {
    if !url.starts_with(b"https://") { return null_mut(); } let u2 = &url[8..url.len().min(8 + 1023)];
    let sl = match u2.iter().position(|&c| c == b'/') { Some(i) => i, None => return null_mut() };
    let host = String::from_utf8_lossy(&u2[..sl]).to_string(); let wp = from_u8(&u2[sl..]);
    let img = http(&host, &wp, None); let mut out: *mut GpBitmap = null_mut();
    if let Some(img) = img { if !img.is_empty() { let st = SHCreateMemStream(img.as_ptr(), img.len() as u32); let mut src: *mut GpBitmap = null_mut();
        if !st.is_null() && GdipCreateBitmapFromStream(st as _, &mut src) == 0 { let mut dst: *mut GpBitmap = null_mut(); GdipCreateBitmapFromScan0(300, 300, 0, PixelFormat32bppPARGB as i32, null_mut(), &mut dst);
            if !dst.is_null() { let mut g = null_mut(); GdipGetImageGraphicsContext(dst as *mut GpImage, &mut g); GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); GdipDrawImageRectI(g, src as *mut GpImage, 0, 0, 300, 300); GdipDeleteGraphics(g); out = dst; }
            dispose_img(src as *mut GpImage); }
        if !st.is_null() { com_release(st as *mut c_void); } } }
    out
}
/// json_get_url: the string value after `key` (which includes the opening quote), with \/ unescaped; at most n-1 bytes.
pub fn json_get_url(r: &[u8], key: &str, n: usize) -> Vec<u8> { let mut out = Vec::new(); let a = match bfind(r, key.as_bytes()) { Some(i) => i + key.len(), None => return out }; let mut i = a; while i < r.len() && r[i] != 0 && r[i] != b'"' && out.len() < n - 1 { if r[i] == b'\\' && i + 1 < r.len() && r[i + 1] == b'/' { out.push(b'/'); i += 2; } else { out.push(r[i]); i += 1; } } out }
pub unsafe fn art_itunes(q: &[u16]) -> *mut GpBitmap {
    let e = logic::url_encode(&to_u8(q)); let path = w(&format!("/search?term={}&entity=song&limit=3", String::from_utf8_lossy(&e)));
    let r = match http("itunes.apple.com", &path, None) { Some(r) => r, None => return null_mut() };
    let mut url = json_get_url(&r, "\"artworkUrl100\":\"", 1024); if url.is_empty() { return null_mut(); }
    if let Some(s) = bfind(&url, b"100x100bb") { url[s..s + 9].copy_from_slice(b"300x300bb"); }
    art_from_url(&url)
}
pub unsafe fn art_deezer(q: &[u16]) -> *mut GpBitmap {
    let e = logic::url_encode(&to_u8(q)); let path = w(&format!("/search?q={}&limit=3", String::from_utf8_lossy(&e)));
    let r = match http("api.deezer.com", &path, None) { Some(r) => r, None => return null_mut() };
    let url = json_get_url(&r, "\"cover_medium\":\"", 1024); if url.is_empty() { return null_mut(); }
    art_from_url(&url)
}
pub fn clean_title(inp: &[u16], n: usize) -> WS { let mut out = WS::new(); let mut depth = 0; let s = cut0(inp); let mut i = 0; while i < s.len() && out.len() < n - 1 { let p = s[i]; if p == '(' as u16 || p == '[' as u16 { depth += 1; i += 1; continue; } if p == ')' as u16 || p == ']' as u16 { if depth > 0 { depth -= 1; } i += 1; continue; } if depth > 0 { i += 1; continue; } if p == 32 && s.get(i + 1) == Some(&('-' as u16)) && s.get(i + 2) == Some(&32) { break; } out.push(p); i += 1; } while out.last() == Some(&32) { out.pop(); } out }
/// nb_lookup_title (media_identity.h): strip an artist prefix that matches the artist field and parenthesized qualifiers.
pub fn nb_lookup_title(track: &[u16], artist: &[u16], cap: usize) -> WS {
    let mut out = WS::new(); if cap == 0 { return out; } let track = cut0(track); let artist = cut0(artist);
    let mut start = 0; while start < track.len() && track[start] == 32 { start += 1; }
    if let Some(d) = wfinds(&track[start..], " - ") { if !artist.is_empty() { let n = d; if n > 0 && n <= artist.len() { let mut i = 0; while i < n && wtolower(track[start + i]) == wtolower(artist[i]) { i += 1; } let an = artist.get(n).copied().unwrap_or(0); if i == n && (an == 0 || an == 32 || an == ',' as u16 || an == '&' as u16) { start = start + d + 3; } } } }
    let mut depth = 0;
    for &p in &track[start..] { if out.len() + 1 >= cap { break; } if p == '(' as u16 || p == '[' as u16 { depth += 1; continue; } if p == ')' as u16 || p == ']' as u16 { if depth > 0 { depth -= 1; } continue; } if depth > 0 { continue; } if p == 32 && (out.is_empty() || *out.last().unwrap() == 32) { continue; } out.push(p); }
    while out.last() == Some(&32) { out.pop(); } out
}
pub fn nb_contains_ci(s: &[u16], needle: &str) -> bool { let nd = w(needle); !nd.is_empty() && wfind_ci(cut0(s), &nd).is_some() }
pub fn nb_media_is_browser(s: &[u16]) -> bool { ["chrome", "msedge", "firefox", "brave", "opera"].iter().any(|b| nb_contains_ci(s, b)) }
unsafe fn art_thread(mut j: Box<ArtJob>) {
    let (mut art, mut trk) = (WS::new(), WS::new());
    if let Some(sep) = j.q.iter().position(|&c| c == 0x1F) { art = j.q[..sep.min(255)].to_vec(); trk = wcap(&j.q[sep + 1..], 256); } else { trk = wcap(&j.q, 256); }
    let ct = nb_lookup_title(&trk, &art, 256);
    let mut ca = WS::new(); { let mut k = 0; while k < art.len() && ca.len() < 255 { if art[k] == ',' as u16 || (art[k] == 32 && art.get(k + 1) == Some(&('&' as u16))) { break; } ca.push(art[k]); k += 1; } }
    let q1 = wcap(&cf!("%ls %ls", &art, &trk), 600); let q2 = wcap(&cf!("%ls %ls", &ca, &ct), 600);
    let mut b = art_itunes(&q1);
    if b.is_null() && q1 != q2 { b = art_itunes(&q2); }
    if b.is_null() { b = art_deezer(&q2); }
    if b.is_null() && !ct.is_empty() { b = art_itunes(&ct); }
    j.bmp = b; PostMessageW(gW, WM_ARTDONE, 0, Box::into_raw(j) as isize);
}
pub unsafe fn request_art_now() { gArtId += 1; let mut q = gArtist.clone(); q.push(0x1F); q.extend_from_slice(&gTrack); let j = Box::new(ArtJob { id: gArtId, q: wcap(&q, 600), bmp: null_mut() }); let p = SendPtr(Box::into_raw(j)); spawn(move || { let p = p; art_thread(Box::from_raw(p.0)) }); }
pub unsafe fn request_art() {
    let mut k = gArtist.clone(); k.push(0x1F); k.extend_from_slice(&gTrack); let k = wcap(&k, 512);
    if k == gArtKey { return; } gArtKey = k;
    gArtTries = 0; gArtRetryAt = 0; request_art_now();
}
pub static mut upd_spotify_last: u32 = 0;
pub unsafe fn upd_spotify() -> i32 {
    if gSpot != 0 && IsWindow(gSpot) == 0 { gSpot = 0; }
    if gSpot != 0 && GetWindowTextLengthW(gSpot) <= 0 { gSpot = 0; }
    if gSpot == 0 && (upd_spotify_last == 0 || now().wrapping_sub(upd_spotify_last) > 4000) { upd_spotify_last = now(); EnumWindows(Some(spot_enum), 0); }
    let mut tb = [0u16; 256]; if gSpot != 0 { GetWindowTextW(gSpot, tb.as_mut_ptr(), 256); } let t = cut0(&tb).to_vec();
    if t == gSpotTitle { return 0; }
    gSpotTitle = t.clone();
    let d = wfinds(&t, " - ");
    if gSpot != 0 && d.is_some() { let d = d.unwrap(); let a = &t[..d]; let tr = &t[d + 3..]; let nw = gTrack.as_slice() != tr || gArtist.as_slice() != a; gArtist = wcap(a, 256); gTrack = wcap(tr, 256); gPlaying = 1;
        if nw { request_art(); if gOpen == 0 { let m = wcap(&cf!("%ls — %ls", &gTrack, &gArtist), 300); toast(&m, 1); } } }
    else { gPlaying = 0; if gSpot == 0 { gTrack.clear(); gArtist.clear(); gArtKey.clear(); gArtId += 1; gArtRetryAt = 0; KillTimer(gW, 13); if !gArt.is_null() { dispose_img(gArt as *mut GpImage); gArt = null_mut(); } } }
    1
}
pub unsafe fn music_cmd(c: i32) {
    if media_bridge_on() { media_send(["PREV", "PLAY", "NEXT"][c as usize]); if c == 1 { gPlaying = (gPlaying == 0) as i32; } return; }
    let ac = [APPCOMMAND_MEDIA_PREVIOUSTRACK, APPCOMMAND_MEDIA_PLAY_PAUSE, APPCOMMAND_MEDIA_NEXTTRACK];
    let vk = [VK_MEDIA_PREV_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_NEXT_TRACK];
    if gSpot != 0 && IsWindow(gSpot) != 0 { PostMessageW(gSpot, WM_APPCOMMAND, 0, ((ac[c as usize] as u32) << 16) as isize); } else { tap(vk[c as usize]); }
    SetTimer(gW, 6, 350, None); SetTimer(gW, 7, 1200, None);
}

// ---------- settings ----------
pub unsafe fn open_key() -> HKEY { let mut k: HKEY = 0; let p = zs(if gDev != 0 { "Software\\CapyOSDev" } else { "Software\\CapyOS" }); RegCreateKeyExW(HKEY_CURRENT_USER, p.as_ptr(), 0, null(), 0, KEY_ALL_ACCESS, null(), &mut k, null_mut()); k }
pub unsafe fn rd_dw(k: HKEY, n: &str, def: u32) -> u32 { let mut v: u32 = 0; let mut sz: u32 = 4; let mut t: u32 = 0; let nz = zs(n); if k != 0 && RegQueryValueExW(k, nz.as_ptr(), null(), &mut t, &mut v as *mut u32 as *mut u8, &mut sz) == ERROR_SUCCESS && t == REG_DWORD { return v; } def }
pub unsafe fn wr_dw(k: HKEY, n: &str, v: u32) { if k != 0 { let nz = zs(n); RegSetValueExW(k, nz.as_ptr(), 0, REG_DWORD, &v as *const u32 as *const u8, 4); } }
pub unsafe fn save_settings() { let k = open_key(); wr_dw(k, "Dock", gDock as u32); wr_dw(k, "Along", gAlong as i32 as u32); wr_dw(k, "Lang", gLang as u32); wr_dw(k, "UILanguage", gUiLang as u32); wr_dw(k, "HideFS", optHideFS as u32); wr_dw(k, "ClipToast", optClipToast as u32); wr_dw(k, "NotifIsland", optNf as u32); wr_dw(k, "NotifHideWin", optNfHide as u32); wr_dw(k, "NotifSound", gNfSound as u32); wr_dw(k, "NotifVol", (gNfVol * 100.0 + 0.5) as u32); wr_dw(k, "RecQ", gRecQ as u32); wr_dw(k, "RecAudio", optRecAudio as u32); wr_dw(k, "RecCursor", optRecCursor as u32); wr_dw(k, "HideCap", optHideCap as u32); wr_dw(k, "Glass", gGlass as u32); wr_dw(k, "GlassTint", gGlassTint as u32); wr_dw(k, "FaceId", optFaceId as u32); wr_dw(k, "IslandMode", gIslandMode as u32); wr_dw(k, "AIService", gAiWhich as u32); if k != 0 { RegCloseKey(k); } }
pub unsafe fn load_settings() { let k = open_key(); gDock = (rd_dw(k, "Dock", 0) % 3) as i32; gAlong = rd_dw(k, "Along", (-99999i32) as u32) as i32 as f32; gLang = (rd_dw(k, "Lang", 0) % NLANG as u32) as i32; gUiLang = (rd_dw(k, "UILanguage", 0) % NUI as u32) as i32; optHideFS = rd_dw(k, "HideFS", 0) as i32; optClipToast = rd_dw(k, "ClipToast", 1) as i32; optNf = rd_dw(k, "NotifIsland", 1) as i32; optNfHide = rd_dw(k, "NotifHideWin", 1) as i32; gNfSound = (rd_dw(k, "NotifSound", 1) % 13) as i32; gNfVol = (rd_dw(k, "NotifVol", 55).min(100)) as f32 / 100.0; gRecQ = (rd_dw(k, "RecQ", 1) % RQ.len() as u32) as i32; optRecAudio = rd_dw(k, "RecAudio", 1) as i32; optRecCursor = rd_dw(k, "RecCursor", 1) as i32; optHideCap = rd_dw(k, "HideCap", 0) as i32; gGlass = (rd_dw(k, "Glass", 2) & 3) as i32; gGlassTint = (rd_dw(k, "GlassTint", 0) % 4) as i32; optFaceId = (rd_dw(k, "FaceId", 0) & 1) as i32; gIslandMode = (rd_dw(k, "IslandMode", 0) & 1) as i32; gAiWhich = (rd_dw(k, "AIService", 0) & 1) as i32; if k != 0 { RegCloseKey(k); } }
const RUNK: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
pub const WM_UPDATE: u32 = WM_APP + 51;

pub unsafe fn autostart_get() -> i32 { let mut k: HKEY = 0; let mut r = 0; let rk = zs(RUNK); if RegOpenKeyExW(HKEY_CURRENT_USER, rk.as_ptr(), 0, KEY_READ, &mut k) == ERROR_SUCCESS { let n = zs("CapyOS"); r = (RegQueryValueExW(k, n.as_ptr(), null(), null_mut(), null_mut(), null_mut()) == ERROR_SUCCESS) as i32; RegCloseKey(k); } r }
pub unsafe fn autostart_set(on: i32) {
    let mut k: HKEY = 0; let rk = zs(RUNK); if RegOpenKeyExW(HKEY_CURRENT_USER, rk.as_ptr(), 0, KEY_SET_VALUE, &mut k) != ERROR_SUCCESS { return; }
    let n = zs("CapyOS");
    if on != 0 { let mut p = [0u16; 260]; GetModuleFileNameW(0, p.as_mut_ptr(), 260); let mut v = w("\""); v.extend_from_slice(cut0(&p)); v.extend(w("\" --autostart")); v.push(0); RegSetValueExW(k, n.as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, (v.len() * 2) as u32); }
    else { RegDeleteValueW(k, n.as_ptr()); } RegCloseKey(k);
}
pub unsafe fn env_var(name: &str) -> WS { let mut b = [0u16; 260]; let n = zs(name); GetEnvironmentVariableW(n.as_ptr(), b.as_mut_ptr(), 260); cut0(&b).to_vec() }
pub unsafe fn create_dir(p: &[u16]) { let z0 = z(p); windows_sys::Win32::Storage::FileSystem::CreateDirectoryW(z0.as_ptr(), null()); }
pub unsafe fn notes_path() -> WS { let mut p = env_var("APPDATA"); p.extend(w("\\CapyOS")); create_dir(&p); p.extend(w("\\notes.txt")); p }
pub unsafe fn write_file(p: &[u16], data: &[u8]) -> bool { std::fs::write(String::from_utf16_lossy(p), data).is_ok() }
pub unsafe fn read_file(p: &[u16]) -> Option<Vec<u8>> { std::fs::read(String::from_utf16_lossy(p)).ok() }
pub unsafe fn notes_save() { if gNotesDirty == 0 { return; } gNotesDirty = 0; let p = notes_path(); write_file(&p, &to_u8(&edNote.b)); }
pub unsafe fn notes_load() { let p = notes_path(); match read_file(&p) { None => ed_set(&mut edNote, Some(&[])), Some(b) => { let wv = from_u8(&b); ed_set(&mut edNote, Some(&wv)); } } }
pub unsafe fn rec_dir() {
    let mut v = [0u16; 260]; let ok = SHGetFolderPathW(0, (CSIDL_MYVIDEO | CSIDL_FLAG_CREATE) as i32, 0, 0, v.as_mut_ptr()) == S_OK;
    let base = if ok { cut0(&v).to_vec() } else { let mut b = env_var("USERPROFILE"); b.extend(w("\\Videos")); create_dir(&b); b };
    gRecDir = wcap(&cf!("%ls\\CapyOS Videos", &base), 260); create_dir(&gRecDir);
}

// ---------- clipboard history ----------
#[cfg(feature = "pro")] pub unsafe fn clip_hist_add(s: &[u16]) {
    let s = cut0(s); if s.is_empty() { return; }
    let n = s.len().min(20000); let s = &s[..n];
    for i in 0..gNClip as usize { if gClip[i].img == 0 && gClip[i].t.as_deref() == Some(s) { let it = gClip.remove(i); gClip.insert(0, it); gClip[0].tick = now(); return; } }
    if gNClip == 30 { let mut it = gClip.pop().unwrap(); clip_free_item(&mut it); gNClip -= 1; clip_sel_fix(); }
    let mut it = ClipItem::default(); it.t = Some(s.to_vec()); it.tick = now(); gClip.insert(0, it); gNClip += 1;
}
pub unsafe fn clip_hist_del(i: i32) { if i < 0 || i >= gNClip { return; } let s = gClip[i as usize].sel; let mut it = gClip.remove(i as usize); clip_free_item(&mut it); gNClip -= 1; if s != 0 { for k in 0..gNClip as usize { if gClip[k].sel > s { gClip[k].sel -= 1; } } } }
pub unsafe fn clip_nsel() -> i32 { gClip.iter().filter(|c| c.sel != 0).count() as i32 }
pub unsafe fn clip_sel_max() -> i32 { gClip.iter().map(|c| c.sel).max().unwrap_or(0).max(0) }
pub unsafe fn clip_sel_fix() { let mut k = 0; loop { let mut b: i32 = -1; for i in 0..gNClip as usize { if gClip[i].sel > k && (b < 0 || gClip[i].sel < gClip[b as usize].sel) { b = i as i32; } } if b < 0 { break; } k += 1; gClip[b as usize].sel = k; } }
pub unsafe fn clip_sel_toggle(i: i32) { if i < 0 || i >= gNClip { return; } let i = i as usize; if gClip[i].sel != 0 { let s = gClip[i].sel; gClip[i].sel = 0; for k in 0..gNClip as usize { if gClip[k].sel > s { gClip[k].sel -= 1; } } } else { gClip[i].sel = clip_sel_max() + 1; } }
pub unsafe fn clip_sel_none() { for c in gClip.iter_mut() { c.sel = 0; } }
pub unsafe fn clip_sel_all() { let mut m = clip_sel_max(); for c in gClip.iter_mut() { if c.sel == 0 { m += 1; c.sel = m; } } }
pub unsafe fn clip_sel_range(i: i32) {
    if i < 0 || i >= gNClip { return; } let (mut a, mut m) = (-1i32, 0); for k in 0..gNClip as usize { if gClip[k].sel > m { m = gClip[k].sel; a = k as i32; } }
    if a < 0 { clip_sel_toggle(i); return; } let d = if i > a { 1 } else { -1 }; let mut k = a; while k != i { k += d; if gClip[k as usize].sel == 0 { m += 1; gClip[k as usize].sel = m; } }
}
pub unsafe fn clip_sel_list() -> Vec<usize> { let mut idx: Vec<usize> = Vec::new(); for k in 0..gNClip as usize { if gClip[k].sel != 0 { let mut j = idx.len(); idx.push(0); while j > 0 && gClip[idx[j - 1]].sel > gClip[k].sel { idx[j] = idx[j - 1]; j -= 1; } idx[j] = k; } } idx }
pub unsafe fn clip_del_sel() { let mut k = gNClip - 1; while k >= 0 { if gClip[k as usize].sel != 0 { clip_hist_del(k); } k -= 1; } clip_sel_fix(); let mx = if gNClip > 6 { gNClip - 6 } else { 0 }; if gScrollClip > mx { gScrollClip = mx; } }

// ---------- translate + spelling workers ----------
pub struct TrJob { pub id: i32, pub text: WS, pub tl: String, pub out: Option<WS>, pub lang: WS, pub nf: i32 }
#[cfg(feature = "pro")] pub unsafe fn start_spell() {
    gSpFix = None; gSpN = 0; gSpChecked = 0;
    if edTr.n() == 0 { gSpLoading = 0; return; }
    let id = gSpId.fetch_add(1, SeqCst) + 1; let mut j = Box::new(TrJob { id, text: edTr.b.clone(), tl: String::new(), out: None, lang: WS::new(), nf: 0 }); gSpLoading = 1;
    let p = SendPtr(Box::into_raw(j)); spawn(move || { let p = p; let mut j = Box::from_raw(p.0); let mut nf = 0; j.out = Some(full_fix(&j.text, &mut nf, Some(&gSpId), j.id)); j.nf = nf; PostMessageW(gW, WM_SPDONE, 0, Box::into_raw(j) as isize); });
}
#[cfg(feature = "pro")] pub unsafe fn start_translate() {
    if edTr.n() == 0 { gTrOut = None; gTrLoading = 0; gTrLang.clear(); gSpFix = None; gSpChecked = 0; redraw(); return; }
    gTrId += 1; let tl = if gLang == 0 { if logic::cyr_ratio_pct(&edTr.b) > 50 { "en" } else { "ru" } } else { LANGC[gLang as usize] };
    let j = Box::new(TrJob { id: gTrId, text: edTr.b.clone(), tl: tl.to_string(), out: None, lang: WS::new(), nf: 0 });
    gTrLoading = 1; let p = SendPtr(Box::into_raw(j));
    spawn(move || { let p = p; let mut j = Box::from_raw(p.0); gHttpLastCode.store(0, SeqCst); let mut lang = WS::new(); j.out = translate_sync(&j.text, &j.tl, &mut lang); j.lang = lang; if j.out.is_none() { j.nf = gHttpLastCode.load(SeqCst); } PostMessageW(gW, WM_TRDONE, 0, Box::into_raw(j) as isize); });
    start_spell(); kick();
}

unsafe fn inplace_thread(op: i32) {
    wait_mods();
    gIgnoreUntil.store(now().wrapping_add(3000), SeqCst);
    let old = clip_get();
    let sel = copy_wait();
    if sel.as_ref().map(|s| s.is_empty()).unwrap_or(true) { post_toast(&w(UI(18)), 3); if let Some(o) = &old { clip_set(o); } gIgnoreUntil.store(now().wrapping_add(500), SeqCst); return; }
    let sel = sel.unwrap();
    if op == OP_TR { if let Some(o) = &old { clip_set(o); } gIgnoreUntil.store(now().wrapping_add(500), SeqCst); PostMessageW(gW, WM_SHOWTR, 0, Box::into_raw(Box::new(sel)) as isize); return; }
    let mut nf = 0; let res = full_fix(&sel, &mut nf, None, 0);
    { let m = if nf != 0 { cf!(UI(20), nf) } else { w(UI(21)) }; post_toast(&m, 0);
      if nf != 0 { clip_set(&res); Sleep(30); combo(VK_CONTROL, 0, 'V' as u16); Sleep(250); } }
    if let Some(o) = &old { clip_set(o); }
    gIgnoreUntil.store(now().wrapping_add(600), SeqCst);
}
pub unsafe fn run_inplace(op: i32) { spawn(move || unsafe { inplace_thread(op) }); }
pub unsafe fn force_fg() {
    let fg = GetForegroundWindow(); let a = GetWindowThreadProcessId(fg, null_mut()); let b = GetCurrentThreadId();
    if fg != gW && a != b { AttachThreadInput(a, b, 1); SetForegroundWindow(gW); SetFocus(gW); AttachThreadInput(a, b, 0); } else { SetForegroundWindow(gW); }
}
pub unsafe fn shell_open(file: &str, params: Option<&str>) { let f = zs(file); let o = zs("open"); let p = params.map(zs); ShellExecuteW(0, o.as_ptr(), f.as_ptr(), p.as_ref().map(|v| v.as_ptr()).unwrap_or(null()), null(), SW_SHOW as i32); }
pub unsafe fn sys_action(i: i32) {
    match i {
        0 => combo(VK_LWIN, VK_SHIFT, 'S' as u16),
        1 => { windows_sys::Win32::System::Shutdown::LockWorkStation(); }
        2 => { PostMessageW(HWND_BROADCAST, WM_SYSCOMMAND, SC_MONITORPOWER as usize, 2); }
        3 => combo(VK_LWIN, 0, 'D' as u16),
        4 => shell_open("taskmgr.exe", None),
        5 => shell_open("explorer.exe", None),
        6 => shell_open("ms-settings:", None),
        7 => shell_open("ms-settings:nightlight", None),
        8 => { SHEmptyRecycleBinW(gW, null(), 0); }
        _ => {}
    }
}
