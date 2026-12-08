// ---- webstage.inc: the desktop scene as an HTML page (stage.js) in WebView2; CapyOS supplies data and mouse ----
use webview2_com::Microsoft::Web::WebView2::Win32 as sw2;
pub struct Ws { pub on: i32, pub failed: i32, pub ready: i32, pub ctl: Option<sw2::ICoreWebView2Controller>, pub wv: Option<sw2::ICoreWebView2>, pub env: Option<sw2::ICoreWebView2Environment>, pub blocked: AtomicI32,
    pub rects: std::sync::Mutex<(Vec<RECT>, RECT)>, pub lastX: i32, pub lastY: i32, pub lastState: u32, pub lastPk: u32, pub coverChk: u32, pub dumpAt: u32, pub dumpN: i32,
    pub sig: WS, pub artSent: *mut GpBitmap, pub artIdSent: i32, pub pkSent: f32, pub visSent: i32, pub fileUrl: WS, pub showAt: u32 }
pub static mut gWs: Ws = Ws { on: 0, failed: 0, ready: 0, ctl: None, wv: None, env: None, blocked: AtomicI32::new(0), rects: std::sync::Mutex::new((Vec::new(), RECT { left: 0, top: 0, right: 0, bottom: 0 })), lastX: 0, lastY: 0, lastState: 0, lastPk: 0, coverChk: 0, dumpAt: 0, dumpN: 0,
    sig: Vec::new(), artSent: null_mut(), artIdSent: 0, pkSent: 0.0, visSent: 0, fileUrl: Vec::new(), showAt: 0 };
fn hsw(s: &[u16]) -> windows::core::HSTRING { windows::core::HSTRING::from_wide(s).unwrap_or_default() }
// ---------- small JSON builder ----------
struct JB { b: WS }
impl JB { fn s(&mut self, s: &str) { self.b.extend(s.encode_utf16()); } fn sw(&mut self, s: &[u16]) { self.b.extend_from_slice(s); }
    fn q(&mut self, s: &[u16]) { self.s("\""); for &c in cut0(s) { if c == '"' as u16 { self.s("\\\""); } else if c == '\\' as u16 { self.s("\\\\"); } else if c < 32 { self.s(&format!("\\u{:04x}", c)); } else { self.b.push(c); } } self.s("\""); }
    fn qs(&mut self, s: &str) { self.q(&w(s)); } fn i(&mut self, v: i64) { self.s(&v.to_string()); } }
unsafe fn ws_post(j: JB) { if let Some(wv) = &gWs.wv { if gWs.ready != 0 { let _ = wv.PostWebMessageAsJson(&hsw(&j.b)); } } }
/// current cover as a data: URL (PNG)
unsafe fn ws_art_url() -> WS {
    if gArt.is_null() { return WS::new(); } let png = match png_clsid() { Some(p) => p, None => return WS::new() };
    let st = match windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal(windows::Win32::Foundation::HGLOBAL(null_mut()), true) { Ok(s) => s, Err(_) => return WS::new() };
    let raw = windows::core::Interface::as_raw(&st);
    if GdipSaveImageToStream(gArt as *mut GpImage, raw as _, &png, null()) == 0 {
        let mut stat: windows::Win32::System::Com::STATSTG = zeroed(); let _ = st.Stat(&mut stat, windows::Win32::System::Com::STATFLAG_NONAME); let sz = stat.cbSize as usize;
        let _ = st.Seek(0, windows::Win32::System::Com::STREAM_SEEK_SET, None); let mut data = vec![0u8; sz]; let mut rd = 0u32; let _ = st.Read(data.as_mut_ptr() as *mut c_void, sz as u32, Some(&mut rd)); data.truncate(rd as usize);
        let mut o = w("data:image/png;base64,"); o.extend(media_b64_encode(&data).encode_utf16()); return o; }
    WS::new()
}
pub unsafe fn svc_key(id: &[u16]) -> &'static str {
    if id.is_empty() { return ""; }
    if nb_contains_ci(id, "spotify") { return "spotify"; }
    if nb_contains_ci(id, "cinhimbnkk") || nb_contains_ci(id, "youtube music") { return "ytm"; }
    if nb_contains_ci(id, "AppleMusic") || nb_contains_ci(id, "AppleInc") { return "apple"; }
    if nb_contains_ci(id, "amazon") { return "amazon"; }
    if nb_contains_ci(id, "soundcloud") { return "soundcloud"; }
    ""
}
pub unsafe fn svc_now() -> &'static str { let k = svc_key(&gSessCur); if k.is_empty() { if gPlatform == PLATFORM_YTMUSIC { "ytm" } else if gPlatform == PLATFORM_SPOTIFY && !gSessCur.is_empty() { "spotify" } else { "" } } else { k } }
pub unsafe fn svc_running(n: usize) -> String { let mut out = String::new(); for i in 0..(gSessN as usize).min(8) { let k = svc_key(&gSessId[i]); if !k.is_empty() && !out.contains(k) && out.len() + k.len() + 2 < n { if !out.is_empty() { out.push(','); } out.push_str(k); } } out }
pub unsafe fn ws_state(force: bool) {
    use windows_sys::Win32::Globalization::*;
    if gWs.ready == 0 { return; }
    let mut acc = wall_cover_color(); if gEdgeMode == 2 { acc = gEdgeColor & 0xFFFFFF; } else if gEdgeMode == 1 { acc = wall_rgb(); }
    let mut date = [0u16; 64]; { let st = local_time(); let loc = zs(UI_LOCALE[(gUiLang % NUI) as usize]); let f = zs(if gUiLang == 2 { "M月d日 ddd" } else if gUiLang == 0 { "ddd, MMM d" } else { "ddd, d MMM" }); GetDateFormatEx(loc.as_ptr(), 0, &st, f.as_ptr(), date.as_mut_ptr(), 64, null()); }
    let date = cut0(&date).to_vec();
    let sig = wcap(&cf!("%ls|%ls|%ls|%d|%d|%d|%d|%d|%06lx|%d|%d|%d|%d|%ls|%ls|%ls|%d", &gTrack, &gArtist, &gAlbum, gPlaying, gMediaDurMs, gShuffle, gRepeat, gMute, acc, gWall.mode, gUiLang, gSt.carousel, gSt.hideList, &gWs.fileUrl, &date, &gSessCur, gSessN), 1400);
    let art_changed = gWs.artSent != gArt || gWs.artIdSent != gArtId;
    if !force && !art_changed && sig == gWs.sig && now().wrapping_sub(gWs.lastState) < 1000 { return; }
    gWs.sig = sig; gWs.lastState = now();
    let mut j = JB { b: WS::new() }; let acs = format!("#{:06x}", acc);
    j.s("{\"type\":\"state\",\"track\":"); j.q(&gTrack); j.s(",\"artist\":"); j.q(&gArtist); j.s(",\"album\":"); j.q(&gAlbum);
    j.s(",\"playing\":"); j.s(if gPlaying != 0 { "true" } else { "false" }); j.s(",\"pos\":"); j.i(st_ms() as i64); j.s(",\"dur\":"); j.i(gMediaDurMs as i64);
    j.s(",\"shuffle\":"); j.i(gShuffle as i64); j.s(",\"repeat\":"); j.i(gRepeat as i64); j.s(",\"mute\":"); j.i(gMute as i64);
    j.s(",\"accent\":"); j.qs(&acs); j.s(",\"mode\":"); j.i(gWall.mode as i64); j.s(",\"file\":"); j.q(&gWs.fileUrl.clone());
    j.s(",\"date\":"); j.q(&date);
    { let run = svc_running(64); j.s(",\"svc\":"); j.qs(svc_now()); j.s(",\"svcs\":"); j.qs(&run);
      let mut pk = -1i64; j.s(",\"sessions\":["); for i in 0..(gSessN as usize).min(8) { if i != 0 { j.s(","); } j.s("["); j.q(&gSessName[i].clone()); j.s(","); j.qs(svc_key(&gSessId[i])); j.s(","); j.i((gSessId[i] == gSessCur) as i64); j.s("]"); if !gMediaPick.is_empty() && gMediaPick == gSessId[i] { pk = i as i64; } }
      j.s("],\"pick\":"); j.i(pk); j.s(",\"spapi\":"); j.i(spa_state() as i64); }
    if gClk[2] > 0 { j.s(",\"clock\":["); for i in 0..4 { if i != 0 { j.s(","); } j.i(gClk[i] as i64); } j.s("]"); }
    j.s(",\"lang\":"); j.qs(UI_CODE[(gUiLang % NUI) as usize]); j.s(",\"carousel\":"); j.i(gSt.carousel as i64); j.s(",\"hideList\":"); j.i(gSt.hideList as i64); j.s(",\"blur\":"); j.i(gStBlur as i64); j.s(",\"bgk\":"); j.qs(WS_BGK); j.s(",\"glass\":"); j.i((gGlass != 0) as i64); j.s(",\"edge\":"); j.i(gEdgeMode as i64); j.s(",\"lst\":"); j.i(gLyrStyle as i64); j.s(",\"mp\":["); j.i(gMp[0] as i64); j.s(","); j.i(gMp[1] as i64); j.s("],\"ly\":["); j.i(gLyPos[0] as i64); j.s(","); j.i(gLyPos[1] as i64); j.s("]");
    if art_changed || force { let a = ws_art_url(); j.s(",\"art\":"); j.q(&a); gWs.artSent = gArt; gWs.artIdSent = gArtId; }
    j.s("}"); ws_post(j);
}
pub unsafe fn ws_video() {
    if gWs.ready == 0 { return; } let mut j = JB { b: WS::new() }; j.s("{\"type\":\"video\",\"id\":");
    if gWall.mode == 2 && !gMv.vid.is_empty() { j.q(&gMv.vid.clone()); } else { j.s("null"); }
    j.s(",\"url\":"); if gWall.mode == 2 && gMv.vid.is_empty() { j.q(&gMv.vurl.clone()); } else { j.qs(""); }
    j.s(",\"pos\":"); j.i(st_ms() as i64); j.s("}"); ws_post(j);
}
pub unsafe fn ws_lyrics() {
    if gWs.ready == 0 { return; } let mut j = JB { b: WS::new() }; j.s("{\"type\":\"lyrics\",\"state\":"); j.i(gSt.lyricState as i64); j.s(",\"lines\":[");
    for i in 0..gSt.lines.len() { let l = gSt.lines[i]; if i != 0 { j.s(","); } j.s("{\"t\":"); j.i(l.ms as i64); j.s(",\"w\":[");
        for k in 0..l.nw { if k != 0 { j.s(","); } let wd = gSt.words[(l.w0 + k) as usize].clone(); j.q(&wd); } j.s("]}"); }
    j.s("]}"); ws_post(j);
}
unsafe fn ws_cards(ty: &str, c: &[StCard], center: i32) {
    if gWs.ready == 0 { return; } let mut j = JB { b: WS::new() }; j.s("{\"type\":"); j.qs(ty); j.s(",\"center\":"); j.i(center as i64); j.s(",\"items\":[");
    for (i, x) in c.iter().enumerate() { if i != 0 { j.s(","); } j.s("{\"t\":"); j.q(&x.title); j.s(",\"s\":"); j.q(&x.sub); j.s(",\"img\":"); j.q(&x.url); j.s("}"); }
    j.s("]}"); ws_post(j);
}
pub unsafe fn ws_albums() { let mut c = gSt.nCards() / 2; if !gAlbum.is_empty() { for i in 0..gSt.cards.len() { if wieq(cut0(&gSt.cards[i].title), cut0(&gAlbum)) { c = i as i32; } } } let cards = gSt.cards.clone(); ws_cards("albums", &cards, c); }
pub unsafe fn ws_songs() { let s = gSt.songs.clone(); ws_cards("songs", &s, 0); }
pub unsafe fn ws_all() { ws_state(true); ws_video(); ws_lyrics(); ws_albums(); ws_songs(); }
pub unsafe fn ws_in(k: &str, x: i32, y: i32, d: i32) { if gWs.ready == 0 { return; } if let Some(wv) = &gWs.wv { let b = format!("{{\"type\":\"in\",\"k\":\"{}\",\"x\":{},\"y\":{},\"d\":{}}}", k, x, y, d); let _ = wv.PostWebMessageAsJson(&windows::core::HSTRING::from(b)); } }
/// local video file: served to the page from a virtual https host mapped to its folder
/// %LOCALAPPDATA%\\CapyOS\\Stage\\page: the scene page and its copy of the wallpaper
pub unsafe fn ws_page_dir() -> String { let mut d = env_var("LOCALAPPDATA"); d.extend(w(if gDev != 0 { "\\CapyOSDev\\Stage\\page" } else { "\\CapyOS\\Stage\\page" })); String::from_utf16_lossy(&d) }
pub static mut WS_BGK: &str = "img"; pub static mut WS_WALLSIG: u64 = 0;
/// the current Windows wallpaper file
pub unsafe fn wallpaper_path() -> WS { let mut p = [0u16; 520]; SystemParametersInfoW(SPI_GETDESKWALLPAPER, 520, p.as_mut_ptr() as *mut c_void, 0); cut0(&p).to_vec() }
fn file_mtime(p: &[u16]) -> u64 { std::fs::metadata(String::from_utf16_lossy(p)).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0) }
/// changes when the background file or its contents change (Windows keeps one file name for a new wallpaper)
pub unsafe fn ws_bg_sig() -> u64 { let p = if gWall.mode == 1 && !gWall.path.is_empty() { gWall.path.clone() } else { wallpaper_path() }; let mut h: u64 = file_mtime(&p) ^ (gWall.mode as u64) << 40; for &c in &p { h = h.wrapping_mul(31).wrapping_add(c as u64); } h }
unsafe fn ws_file() {
    use windows::core::Interface;
    gWs.fileUrl.clear(); WS_BGK = "img"; WS_WALLSIG = ws_bg_sig();
    let own = gWall.mode == 1 && !gWall.path.is_empty(); let mut path = if own { gWall.path.clone() } else { wallpaper_path() }; if path.is_empty() { return; } let Some(wv) = &gWs.wv else { return };
    /* Windows keeps the current wallpaper in a file with no extension (TranscodedWallpaper): a copy with a picture extension in our own folder */
    if !own { let src = String::from_utf16_lossy(cut0(&path)); let ext = std::path::Path::new(&src).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        { let _ = ext; let ds = format!("{}\\bg", ws_page_dir()); let _ = std::fs::create_dir_all(&ds); let dst = format!("{}\\wall.jpg", ds);
            if std::fs::copy(&src, &dst).is_ok() { gWs.fileUrl = wcap(&w(&format!("https://capyos.scene/bg/wall.jpg?v={}", file_mtime(&path))), 400); WS_BGK = "img"; } return; } }
    /* the user's own photo / video is served from the scene's own address (a second local address does not load):
       a hard link in the scene folder (instant, no extra space) or, on another drive, a copy */
    let _ = wv; let src = String::from_utf16_lossy(cut0(&path)); let ext = std::path::Path::new(&src).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    WS_BGK = if ["mp4", "m4v", "mov", "wmv", "webm", "mkv", "avi"].contains(&ext.as_str()) { "video" } else { "img" };
    let ds = format!("{}\\media", ws_page_dir()); let _ = std::fs::remove_dir_all(&ds); let _ = std::fs::create_dir_all(&ds);
    let name = format!("own.{}", if ext.is_empty() { "bin".to_string() } else { ext.clone() }); let dst = format!("{}\\{}", ds, name);
    let ok = std::fs::hard_link(&src, &dst).is_ok() || std::fs::copy(&src, &dst).is_ok();
    if ok { gWs.fileUrl = wcap(&w(&format!("https://capyos.scene/media/{}?v={}", name, file_mtime(&path))), 400); }
    st_log(&format!("bg own file '{}' -> {} ({})", src, if ok { "linked" } else { "FAILED" }, WS_BGK));
}
// ---------- page -> CapyOS ----------
const YTM_APP_ID: &str = "cinhimbnkkaeohfgghhklpknlkffjgod";
unsafe fn reg_sz(root: HKEY, path: &str) -> Option<WS> { let mut buf = [0u16; 260]; let mut n: u32 = 520; let p = zs(path); if RegGetValueW(root, p.as_ptr(), null(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr() as *mut c_void, &mut n) == ERROR_SUCCESS { Some(cut0(&buf).to_vec()) } else { None } }
fn file_exists(p: &[u16]) -> bool { std::path::Path::new(&String::from_utf16_lossy(cut0(p))).exists() }
/// YouTube Music installed as a Chrome app: chrome_proxy.exe and the profile that has it
unsafe fn ytm_app() -> Option<(WS, WS)> {
    let key = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\chrome.exe";
    let chrome = reg_sz(HKEY_LOCAL_MACHINE, key).or_else(|| reg_sz(HKEY_CURRENT_USER, key))?;
    let i = chrome.iter().rposition(|&c| c == '\\' as u16).unwrap_or(0); let mut proxy = chrome[..i].to_vec(); proxy.extend(w("\\chrome_proxy.exe")); if !file_exists(&proxy) { return None; }
    let base = env_var("LOCALAPPDATA"); if base.is_empty() { return None; }
    for k in -1..20 { let prof = if k < 0 { w("Default") } else { w(&format!("Profile {}", k)) };
        let d = cf!("%ls\\Google\\Chrome\\User Data\\%ls\\Web Applications\\Manifest Resources\\%ls", &base, &prof, YTM_APP_ID);
        if file_exists(&d) { return Some((proxy, prof)); } }
    None
}
unsafe extern "system" fn ytm_enum(h: HWND, lp: LPARAM) -> BOOL { let s = &mut *(lp as *mut Vec<HWND>); if IsWindowVisible(h) == 0 || s.len() >= 8 { return 1; }
    let mut c = [0u16; 64]; let mut tt = [0u16; 160]; GetClassNameW(h, c.as_mut_ptr(), 64); if cut0(&c) != w("Chrome_WidgetWin_1").as_slice() { return 1; } GetWindowTextW(h, tt.as_mut_ptr(), 160); if !cut0(&tt).starts_with(&w("YouTube Music")) { return 1; } s.push(h); 1 }
unsafe fn ytm_wins() -> Vec<HWND> { let mut v: Vec<HWND> = Vec::new(); EnumWindows(Some(ytm_enum), &mut v as *mut Vec<HWND> as isize); v }
pub static mut ytm_pushed: HWND = 0;
/// the app opens the track in a new window: keep that one, close the old ones, stay in the background if the old one was
unsafe fn ytm_handoff(old: &[HWND]) {
    if old.is_empty() { return; } let fg = GetForegroundWindow(); let was_fg = old.contains(&fg);
    for k in 0..80 { Sleep(250); let nowv = ytm_wins(); let mut nw: HWND = 0; for &x in &nowv { if !old.contains(&x) { nw = x; } }
        let mut tt = [0u16; 160]; if nw != 0 { GetWindowTextW(nw, tt.as_mut_ptr(), 160); }
        if nw != 0 && nw != ytm_pushed && !was_fg { ytm_pushed = nw; SetWindowPos(nw, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); if fg != 0 { SetForegroundWindow(fg); } }
        if gDev != 0 && k % 4 == 0 { st_log(&format!("ytm wait k={} new={} '{}'", k, nw, rs(&tt))); }
        if gDev != 0 && nw != 0 && cmd_has("--stage-noclose") { continue; }
        if nw != 0 && (cut0(&tt).starts_with(&w("YouTube Music - ")) || k == 79) { Sleep(10000); for &o in old { if IsWindow(o) != 0 { PostMessageW(o, WM_CLOSE, 0, 0); } } if !was_fg { ShowWindow(nw, SW_SHOWMINNOACTIVE); } st_log(&format!("ytm handoff: closed {} old window(s), new {}", old.len(), if was_fg { "shown" } else { "minimized" })); return; } }
}
fn pkg_installed(family: &str) -> bool { let mut d = unsafe { env_var("LOCALAPPDATA") }; if d.is_empty() { return false; } d.extend(w("\\Packages\\")); d.extend(w(family)); file_exists(&d) }
unsafe fn open_quiet(what: &[u16]) -> bool { let o = zs("open"); let z0 = z(what); ShellExecuteW(0, o.as_ptr(), z0.as_ptr(), null(), null(), SW_SHOWNORMAL as i32) as isize > 32 }
/// open without taking the screen: the window stays behind what the user is doing
unsafe fn open_bg(what: &[u16]) -> bool { let fg = GetForegroundWindow(); let o = zs("open"); let z0 = z(what); let ok = ShellExecuteW(0, o.as_ptr(), z0.as_ptr(), null(), null(), SW_SHOWMINNOACTIVE as i32) as isize > 32; if ok && fg != 0 { for _ in 0..12 { Sleep(250); if GetForegroundWindow() != fg { SetForegroundWindow(fg); } } } ok }
unsafe fn noexec() -> bool { gDev != 0 && cmd_has("--stage-noexec") }
unsafe fn run_proc(exe: &[u16], cmd: &[u16]) -> bool { let mut si: STARTUPINFOW = zeroed(); si.cb = size_of::<STARTUPINFOW>() as u32; let mut pi: PROCESS_INFORMATION = zeroed(); let e = z(exe); let mut c = z(cmd);
    if CreateProcessW(e.as_ptr(), c.as_mut_ptr(), null(), null(), 0, 0, null(), null(), &si, &mut pi) != 0 { CloseHandle(pi.hThread); CloseHandle(pi.hProcess); true } else { false } }
unsafe fn svc_start_thread(k: String) {
    if k == "spotify" { if !open_quiet(&w("spotify:")) { open_quiet(&w("https://open.spotify.com/")); } }
    else if k == "ytm" { if let Some((proxy, profile)) = ytm_app() { let c0 = wcap(&cf!("\"%ls\" --profile-directory=\"%ls\" --app-id=%ls", &proxy, &profile, YTM_APP_ID), 600); run_proc(&proxy, &c0); } else { open_quiet(&w("https://music.youtube.com/")); } }
    else if k == "apple" { if !(pkg_installed("AppleInc.AppleMusicWin_nzyj5cx40ttqa") && open_quiet(&w("shell:AppsFolder\\AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"))) { open_quiet(&w("https://music.apple.com/")); } }
    else if k == "soundcloud" { open_quiet(&w("https://soundcloud.com/discover")); }
    else if k == "amazon" { let mut exe = env_var("LOCALAPPDATA"); exe.extend(w("\\Amazon Music\\Amazon Music.exe"));
        if file_exists(&exe) { open_quiet(&exe); } else if !(pkg_installed("AmazonMobileLLC.AmazonMusic_kc6t79cpj4tp0") && open_quiet(&w("shell:AppsFolder\\AmazonMobileLLC.AmazonMusic_kc6t79cpj4tp0!AmazonMobileLLC.AmazonMusic"))) { open_quiet(&w("https://music.amazon.com/")); } }
}
unsafe fn ws_svc(k: &str) {
    let from = svc_now(); let (t, a) = (wcap(&gTrack, 300), wcap(&gArtist, 200));
    if !t.is_empty() && !from.is_empty() && from != k && ["spotify", "ytm", "soundcloud", "apple", "amazon"].contains(&k) {
        if gPlaying != 0 { media_send("PAUSE"); }
        if k == "spotify" { gPlatform = PLATFORM_SPOTIFY; } else if k == "ytm" { gPlatform = PLATFORM_YTMUSIC; } else if k == "soundcloud" { gPlatform = PLATFORM_SOUNDCLOUD; } platform_save();
        for i in 0..(gSessN as usize).min(8) { if svc_key(&gSessId[i]) == k { gMediaPick = wcap(&gSessId[i], 200); let pk = gMediaPick.clone(); media_pick_send(Some(&pk)); break; } }
        st_log(&format!("svc {} -> {}: continue '{}'", from, k, rs(&t)));
        let job = WsPlay { q: wcap(&cf!("%ls %ls", &a, &t), 600), artist: a, title: t, album: false, svc: k.to_string() }; spawn(move || unsafe { ws_playtrack_thread(job) }); return;
    }
    for i in 0..(gSessN as usize).min(8) { if svc_key(&gSessId[i]) == k { gMediaPick = wcap(&gSessId[i], 200); let pk = gMediaPick.clone(); media_pick_send(Some(&pk)); let (a, b) = (gSessId[i].clone(), gSessName[i].clone()); platform_auto(&a, &b); st_log(&format!("svc {} -> session {}", k, rs(&a))); return; } }
    if k == "spotify" { gPlatform = PLATFORM_SPOTIFY; } else if k == "ytm" { gPlatform = PLATFORM_YTMUSIC; } else if k == "soundcloud" { gPlatform = PLATFORM_SOUNDCLOUD; } platform_save();
    st_log(&format!("svc {} -> start app", k)); if noexec() { return; }
    let k = k.to_string(); spawn(move || unsafe { svc_start_thread(k) });
}
/// MusicBrainz allows about one request per second: on a refusal wait and ask again
unsafe fn mb_get(path: &[u16]) -> Option<Vec<u8>> { for t in 0..3 { if let Some(r) = http("musicbrainz.org", path, None) { return Some(r); } st_log(&format!("musicbrainz: http {}, retry", gHttpLastCode.load(SeqCst))); Sleep(1600 + t * 1200); } None }
unsafe fn spotify_title_ok(id: &str, want: &str) -> bool {
    let r = match http("open.spotify.com", &w(&format!("/oembed?url=https://open.spotify.com/track/{}", id)), None) { Some(r) => r, None => return false };
    let t = js_str(&r, "title", 300); let (a, b) = (norm_title(&t, 300), norm_title(want, 300)); let ok = !a.is_empty() && !b.is_empty() && (a.contains(&b) || b.contains(&a));
    st_log(&format!("spotify: {} is '{}' -> {}", id, t, if ok { "match" } else { "no" })); ok
}
fn spotify_cands(m: &[u8]) -> Vec<String> { let mut v = Vec::new(); let mut p = 0; while let Some(i) = bfind_from(m, p, b"open.spotify.com/track/") { let t = i + 23; let mut c = 0; while c < 22 && t + c < m.len() && m[t + c].is_ascii_alphanumeric() { c += 1; } if c == 22 { v.push(String::from_utf8_lossy(&m[t..t + 22]).to_string()); } p = t; } v }
/// Spotify: Deezer gives the recording's ISRC, MusicBrainz maps it to Spotify tracks; each candidate is checked by its title
unsafe fn spotify_track_id(q: &[u16], title: &[u16], artist_hint: &[u16]) -> Option<String> {
    let e = String::from_utf8_lossy(&logic::url_encode(&to_u8(q))).to_string();
    let want = rs(if !title.is_empty() { title } else { q }); let r = match http("api.deezer.com", &w(&format!("/search?q={}&limit=8", e)), None) { Some(r) => r, None => { st_log("spotify: deezer search failed"); return None; } };
    let mut tried: Vec<String> = Vec::new(); let mut at = 0usize; let wn = norm_title(&want, 300); let mut used = 0; let mut id: Option<String> = None;
    let mut n = 0; while n < 8 && used < 3 && id.is_none() { let k = match bfind_from(&r, at, b"\"isrc\":\"") { Some(k) => k, None => break }; let isrc = js_str(&r[k..], "isrc", 32); at = k + 8; n += 1; if isrc.is_empty() { continue; }
        { let mut tt = None; let mut q2 = 0; while let Some(j) = bfind_from(&r, q2, b"\"title\":\"") { if j >= k { break; } tt = Some(j); q2 = j + 9; } let it = tt.map(|j| js_str(&r[j..], "title", 300)).unwrap_or_default(); let itn = norm_title(&it, 300);
          if itn.is_empty() || wn.is_empty() || !(itn.contains(&wn) || wn.contains(&itn)) { st_log(&format!("spotify: skip deezer '{}'", it)); continue; } used += 1; }
        if n > 1 { Sleep(1100); }
        let m = match mb_get(&w(&format!("/ws/2/isrc/{}?inc=url-rels&fmt=json", isrc))) { Some(m) => m, None => continue };
        for cand in spotify_cands(&m) { if id.is_some() { break; } if tried.contains(&cand) || tried.len() >= 12 { continue; } tried.push(cand.clone()); if spotify_title_ok(&cand, &want) { id = Some(cand); } } }
    if id.is_none() && !title.is_empty() {
        let t8 = rs(title); let a8 = rs(artist_hint); let qs = if !a8.is_empty() { format!("recording:\"{}\" AND artist:\"{}\"", t8, a8) } else { format!("recording:\"{}\"", t8) };
        let qe = String::from_utf8_lossy(&logic::url_encode(qs.as_bytes())).to_string(); Sleep(1100);
        let mut rid: Vec<String> = Vec::new();
        if let Some(sr) = mb_get(&w(&format!("/ws/2/recording?query={}&fmt=json&limit=4", qe))) { let mut p2 = bfind(&sr, b"\"recordings\":["); while let Some(pp) = p2 { if rid.len() >= 3 { break; } let Some(i) = bfind_from(&sr, pp, b"{\"id\":\"") else { break }; let s = i + 7; let mut c = 0; while c < 36 && s + c < sr.len() && sr[s + c] != b'"' { c += 1; } if c == 36 { rid.push(String::from_utf8_lossy(&sr[s..s + 36]).to_string()); } p2 = bfind_from(&sr, s, b"\"releases\"").and_then(|x| bfind_from(&sr, x, b"]}")); } }
        for rd in rid { if id.is_some() { break; } Sleep(1100); let m = match mb_get(&w(&format!("/ws/2/recording/{}?inc=url-rels+isrcs&fmt=json", rd))) { Some(m) => m, None => continue };
            for cand in spotify_cands(&m) { if id.is_some() { break; } if tried.contains(&cand) || tried.len() >= 12 { continue; } tried.push(cand.clone()); if spotify_title_ok(&cand, &want) { id = Some(cand); } } } }
    st_log(&format!("spotify: -> {}", id.clone().unwrap_or("none (search)".into()))); id
}
fn json_esc_q(q: &[u16]) -> String { let u = to_u8(q); let mut esc = Vec::new(); for &ch in &u { if ch == b'"' || ch == b'\\' { esc.push(b'\\'); } esc.push(if ch == b'\n' || ch == b'\r' || ch == b'\t' { b' ' } else { ch }); } String::from_utf8_lossy(&esc).to_string() }
fn vid11(r: &[u8], p: usize) -> WS { let mut v = WS::new(); let mut m = 0; while m < 11 && p + m < r.len() && r[p + m] != b'"' { v.push(r[p + m] as u16); m += 1; } if m != 11 { v.clear(); } v }
/// YouTube Music: the top result of its own search (the song itself)
unsafe fn ytm_top(q: &[u16], title: &[u16], artist: &[u16]) -> WS {
    let body = format!("{{\"context\":{{\"client\":{{\"clientName\":\"WEB_REMIX\",\"clientVersion\":\"1.20241106.01.00\",\"hl\":\"en\"}}}},\"query\":\"{}\"}}", json_esc_q(q));
    let r = http("music.youtube.com", &w("/youtubei/v1/search?prettyPrint=false"), Some(body.as_bytes())); let mut vid = WS::new();
    if let Some(r) = &r { if !title.is_empty() {
        let t8 = rs(title); let mut a8 = rs(artist); if let Some(c) = a8.find(|c| c == ',' || c == '&' || c == '(') { a8.truncate(c); } let a8 = a8.trim_end().to_string(); let al = a8.len();
        let need_t = format!("\"text\":\"{}", t8); let rk = b"\"musicResponsiveListItemRenderer\""; let mut best = 0; let mut best_row: Option<usize> = None;
        let mut row = bfind(r, rk); while let Some(rw) = row { let nx = bfind_from(r, rw + 10, rk); let win = &r[rw..nx.unwrap_or(r.len())];
            let mut sc = 0; if bfind(win, need_t.as_bytes()).is_some() { sc = 2; if bfind(win, b"MUSIC_VIDEO_TYPE_ATV").is_some() { sc += 4; } else if bfind(win, b"MUSIC_VIDEO_TYPE_OMV").is_some() { sc += 3; } if al > 1 && bfind(win, a8.as_bytes()).is_some() { sc += 2; } }
            if sc > best && bfind(win, b"\"videoId\":\"").is_some() { best = sc; best_row = Some(rw); } row = nx; }
        if let Some(br) = best_row { if best >= 5 { let p = bfind_from(r, br, b"\"videoId\":\"").unwrap() + 11; vid = vid11(r, p); } } }
      let tys: [Option<&[u8]>; 3] = [Some(b"\"musicVideoType\":\"MUSIC_VIDEO_TYPE_ATV\""), Some(b"\"musicVideoType\":\"MUSIC_VIDEO_TYPE_OMV\""), None];
      for ty in tys.iter() { if !vid.is_empty() { break; } let lim = match ty { Some(t) => match bfind(r, t) { Some(l) => l, None => continue }, None => r.len() }; let mut best = None; let mut p = 0;
          while let Some(i) = bfind_from(r, p, b"\"videoId\":\"") { if i >= lim { break; } best = Some(i); if ty.is_none() { break; } p = i + 11; }
          if let Some(b) = best { vid = vid11(r, b + 11); } } }
    st_log(&format!("ytm song {} -> {}", rs(q), if vid.is_empty() { "none".into() } else { rs(&vid) })); vid
}
struct WinKeep { fg: HWND, app: HWND, iconic: bool }
unsafe extern "system" fn find_proc_win(h: HWND, lp: LPARAM) -> BOOL { let wk = &mut *(lp as *mut WinKeep); if IsWindowVisible(h) == 0 || GetWindow(h, GW_OWNER) != 0 { return 1; }
    if proc_exe_name(h).map(|n| nb_contains_ci(&n, "spotify.exe")).unwrap_or(false) { let mut t = [0u16; 8]; if GetWindowTextW(h, t.as_mut_ptr(), 8) > 0 { wk.app = h; return 0; } } 1 }
unsafe fn spotify_keep() -> WinKeep { let mut wk = WinKeep { fg: GetForegroundWindow(), app: 0, iconic: true }; EnumWindows(Some(find_proc_win), &mut wk as *mut WinKeep as isize); wk.iconic = if wk.app != 0 { IsIconic(wk.app) != 0 } else { true }; wk }
/// Spotify shows its window when it takes a link: park it invisible until the new track plays, then minimize it
unsafe fn spotify_restore(wk: &WinKeep, want: &[u16]) {
    let mut keep: WINDOWPLACEMENT = zeroed(); keep.length = size_of::<WINDOWPLACEMENT>() as u32; let mut parked: HWND = 0; let mut exs: isize = 0; let t0 = GetTickCount();
    loop { Sleep(25); let el = GetTickCount().wrapping_sub(t0); let nw = spotify_keep();
        let switched = !want.is_empty() && wfind_ci(&gTrack, cut0(want)).is_some();
        if nw.app != 0 && parked == 0 { let fg = GetForegroundWindow(); let jumped = if wk.iconic || wk.app == 0 { IsIconic(nw.app) == 0 } else { fg == nw.app && wk.fg != nw.app };
            if jumped { if wk.iconic || wk.app == 0 { GetWindowPlacement(nw.app, &mut keep); parked = nw.app; exs = GetWindowLongPtrW(nw.app, GWL_EXSTYLE); SetWindowLongPtrW(nw.app, GWL_EXSTYLE, exs | (WS_EX_LAYERED | WS_EX_TRANSPARENT) as isize); SetLayeredWindowAttributes(nw.app, 0, 0, LWA_ALPHA); }
                else { SetWindowPos(nw.app, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } } }
        if (switched && el > 600) || (parked != 0 && el > 3500) || el > 7000 { break; } }
    if parked != 0 && IsWindow(parked) != 0 { ShowWindow(parked, SW_SHOWMINNOACTIVE); SetWindowLongPtrW(parked, GWL_EXSTYLE, exs); SetWindowPos(parked, 0, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED); keep.showCmd = SW_SHOWMINIMIZED as u32; keep.flags = 0; SetWindowPlacement(parked, &keep); }
    st_log(&format!("spotify window {}, track {}", if parked != 0 { "invisible, then minimized" } else { "untouched" }, if !want.is_empty() && wfind_ci(&gTrack, cut0(want)).is_some() { "switched" } else { "not confirmed" }));
}
struct WsPlay { q: WS, artist: WS, title: WS, album: bool, svc: String }
unsafe fn ws_playtrack_thread(mut job: WsPlay) {
    let mut svk = if !job.svc.is_empty() { job.svc.clone() } else { svc_now().to_string() };
    if gDev != 0 && cmd_has("--stage-ytm") { svk = "ytm".into(); }
    if gDev != 0 { if let Some(f) = cmd_after("--stage-svc ") { svk = rs(&f).split_whitespace().next().unwrap_or("").chars().take(15).collect(); } }
    if svk.is_empty() { svk = if gPlatform == PLATFORM_YTMUSIC { "ytm".into() } else { "spotify".into() }; }
    if svk == "spotify" && !noexec() && spa_connected() { if spa_play(&job.title, &job.artist, job.album) { return; } st_log("spotify api: not played, using the app link"); }
    if job.album {
        let e0 = String::from_utf8_lossy(&logic::url_encode(&to_u8(&job.q))).to_string(); let mut aid: i64 = 0;
        if let Some(r0) = http("api.deezer.com", &w(&format!("/search/album?q={}&limit=1", e0)), None) { if let Some(k) = bfind(&r0, b"\"id\":") { aid = atoi(&r0[k + 5..]) as i64; let s = &r0[k + 5..]; let mut v: i64 = 0; let mut i = 0; while i < s.len() && s[i].is_ascii_digit() { v = v * 10 + (s[i] - b'0') as i64; i += 1; } aid = v; } }
        if aid != 0 { if let Some(r1) = http("api.deezer.com", &w(&format!("/album/{}/tracks?limit=1", aid)), None) { let t8 = js_str(&r1, "title", 300); if !t8.is_empty() { job.title = wcap(&from_u8(t8.as_bytes()), 300); job.q = wcap(&cf!("%ls %ls", &job.artist, &job.title), 600); } } }
        st_log(&format!("album -> first track '{}'", rs(&job.title))); }
    st_log(&format!("play '{}' in {}", rs(&job.q), svk));
    let e = String::from_utf8_lossy(&logic::url_encode(&to_u8(&job.q))).to_string();
    if svk == "spotify" {
        let url = match spotify_track_id(&job.q, &job.title, &job.artist) { Some(id) => format!("spotify:track:{}", id), None => format!("spotify:search:{}", e) };
        if noexec() { st_log(&format!("would open: {}", url)); }
        else { let wk = spotify_keep(); open_quiet(&w(&url)); spotify_restore(&wk, &job.title);
            let nw = spotify_keep(); let cur = GetForegroundWindow(); let spfg = proc_exe_name(cur).map(|n| nb_contains_ci(&n, "spotify.exe")).unwrap_or(false);
            if nw.app != 0 && spfg && wk.fg != 0 && IsWindow(wk.fg) != 0 { let ft = GetWindowThreadProcessId(cur, null_mut()); let me = GetCurrentThreadId(); AttachThreadInput(me, ft, 1); keybd_event(VK_MENU as u8, 0, 0, 0); keybd_event(VK_MENU as u8, 0, KEYEVENTF_KEYUP, 0); SetForegroundWindow(wk.fg); SetFocus(wk.fg); AttachThreadInput(me, ft, 0); st_log(&format!("focus back: {}", (GetForegroundWindow() == wk.fg) as i32)); }
            st_log("spotify fg lock 0"); }
    } else if svk == "apple" { let url = format!("https://music.apple.com/search?term={}", e); if noexec() { st_log(&format!("would open: {}", url)); } else { open_quiet(&w(&url)); } }
    else if svk == "soundcloud" { let url = format!("https://soundcloud.com/search/sounds?q={}", e); if noexec() { st_log(&format!("would open: {}", url)); } else { open_bg(&w(&url)); } }
    else if svk == "amazon" { let url = format!("https://music.amazon.com/search/{}", e); if noexec() { st_log(&format!("would open: {}", url)); } else { open_quiet(&w(&url)); } }
    else {
        let vid = ytm_top(&job.q, &job.title, &job.artist);
        let url = if !vid.is_empty() { format!("https://music.youtube.com/watch?v={}", rs(&vid)) } else { format!("https://music.youtube.com/search?q={}", e) };
        let mut launched = false;
        if let Some((proxy, profile)) = ytm_app() {
            let cmd = wcap(&cf!("\"%ls\" --profile-directory=\"%ls\" --app-id=%ls --app-launch-url-for-shortcuts-menu-item=\"%ls\"", &proxy, &profile, YTM_APP_ID, url.as_str()), 2400);
            if noexec() { st_log(&format!("would run: {}", rs(&cmd))); launched = true; }
            else { let mut old = ytm_wins();
                if old.is_empty() { let c0 = wcap(&cf!("\"%ls\" --profile-directory=\"%ls\" --app-id=%ls", &proxy, &profile, YTM_APP_ID), 600); run_proc(&proxy, &c0);
                    let mut k = 0; while k < 60 && old.is_empty() { Sleep(250); old = ytm_wins(); k += 1; } Sleep(2500); old = ytm_wins(); }
                if run_proc(&proxy, &cmd) { launched = true; ytm_handoff(&old); } } }
        if !launched { if noexec() { st_log(&format!("would open: {}", url)); } else { open_quiet(&w(&url)); } }
    }
}
/// double-click on a track: start it in the service that is playing
unsafe fn ws_play_track(title: &[u16], artist: &[u16], album: bool) {
    let job = WsPlay { q: wcap(&cf!("%ls %ls", artist, title), 600), artist: wcap(artist, 200), title: wcap(title, 300), album, svc: String::new() };
    spawn(move || unsafe { ws_playtrack_thread(job) });
}
unsafe fn ws_action(m: &[u16]) {
    let ms = String::from_utf16_lossy(m);
    if !ms.starts_with("R|") { st_log(&format!("page: {}", ms.chars().take(200).collect::<String>())); }
    if ms == "READY" { gWs.showAt = now().wrapping_add(300); gWs.ready = 1; gWs.visSent = -1; gWs.lastX = -9999; gWs.lastY = -9999; ws_file(); ws_all(); return; }
    if ms.starts_with("V|error") { st_log(&format!("clip cannot play ({}), showing the cover", ms)); gAutoState = 3; gAutoWhy = 3; gMv.vid.clear(); gMv.vurl.clear(); ws_video(); kick(); return; }
    if ms.starts_with("V|playing") { if gAutoState != 2 { gAutoState = 2; kick(); } return; }
    if let Some(rest) = ms.strip_prefix("R|") { let mut g = gWs.rects.lock().unwrap(); g.0.clear(); g.1 = zeroed();
        for part in rest.split(';') { if g.0.len() >= 96 { break; } let (is_w, p) = match part.strip_prefix('W') { Some(p) => (true, p), None => (false, part) }; let v: Vec<i32> = p.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            if v.len() >= 4 { let r = RECT { left: v[0], top: v[1], right: v[0] + v[2], bottom: v[1] + v[3] }; if is_w { g.1 = r; } else { g.0.push(r); } } }
        return; }
    let Some(rest) = ms.strip_prefix("A|") else { return };
    if gDev != 0 && cmd_has("--stage-noexec") && !rest.starts_with("playtrack") && !rest.starts_with("playalbum") { return; }
    let (a, arg) = match rest.split_once('|') { Some((a, b)) => (a, Some(b)), None => (rest, None) };
    let iarg = || arg.map(|x| wtoi(&w(x))).unwrap_or(0);
    match a {
        "play" => music_cmd(1), "next" => music_cmd(2), "prev" => music_cmd(0),
        "shuf" => { media_send("SHUF"); if gShuffle >= 0 { gShuffle = (gShuffle == 0) as i32; } }
        "rep" => { media_send("REP"); if gRepeat >= 0 { gRepeat = (gRepeat + 1) % 3; } }
        "seek" if arg.is_some() => { let ms = iarg(); media_send(&format!("SEEK {}", ms)); gMediaPosMs = ms as f64; gMediaPosTick = now(); gSt.fallbackMs = ms; }
        "more" => platform_show_menu(gW),
        "search" => { gSearchMusic = 1; set_tab(T_SRCH); set_open(1); force_fg(); }
        "settings" => { set_tab(T_WALL); set_open(1); force_fg(); }
        "mute" => vol_mute_toggle(),
        "vol" if arg.is_some() => vol_nudge(if iarg() > 0 { 0.04 } else { -0.04 }),
        "refresh" => st_track_changed(),
        "list" if arg.is_some() => { gSt.hideList = (iarg() != 0) as i32; wall_save(); }
        "svc" if arg.is_some() => { ws_svc(arg.unwrap()); ws_state(true); }
        "spconnect" => { if spa_connected() && arg == Some("off") { spa_disconnect(); } else { spa_connect(); } ws_state(true); }
        "pick" if arg.is_some() => { let i = iarg(); if i >= 0 && i < gSessN { gMediaPick = wcap(&gSessId[i as usize], 200); let pk = gMediaPick.clone(); media_pick_send(Some(&pk)); let (x, y) = (gSessId[i as usize].clone(), gSessName[i as usize].clone()); platform_auto(&x, &y); } else { gMediaPick.clear(); media_pick_send(Some(&[])); } ws_state(true); }
        "clock" if arg.is_some() => { let v: Vec<i32> = arg.unwrap().split(',').filter_map(|x| x.trim().parse().ok()).collect(); if v.len() >= 4 { for i in 0..4 { gClk[i] = v[i]; } wall_save(); } }
        "carousel" if arg.is_some() => { gSt.carousel = (iarg() != 0) as i32; wall_save(); }
        "mp" | "ly" if arg.is_some() => { let v: Vec<i32> = arg.unwrap().split(',').filter_map(|x| x.trim().parse().ok()).collect(); if v.len() >= 2 { if a == "mp" { gMp = [v[0], v[1]]; } else { gLyPos = [v[0], v[1]]; } wall_save(); } }
        "lyrstyle" if arg.is_some() => { gLyrStyle = iarg().rem_euclid(LYR_STYLES); wall_save(); }
        "playtrack" | "playalbum" if arg.is_some() => { let (t, ar) = match arg.unwrap().split_once('\t') { Some((t, ar)) => (t, ar), None => (arg.unwrap(), "") }; ws_play_track(&w(t), &w(ar), a == "playalbum"); }
        _ => {}
    }
    ws_state(true); kick();
}
// ---------- WebView2 plumbing ----------
const WS_ADBLOCK: [&str; 13] = ["*doubleclick.net*", "*googlesyndication.com*", "*googleadservices.com*", "*googletagservices.com*", "*imasdk.googleapis.com*",
    "*://*.youtube.com/pagead/*", "*://www.youtube.com/api/stats/ads*", "*://www.youtube.com/get_midroll_info*", "*://www.youtube.com/ptracking*", "*://www.youtube.com/pcs/activeview*",
    "*://*.youtube.com/youtubei/v1/log_event*", "*://www.youtube.com/generate_204*", "*google-analytics.com*"];
pub static STAGE_JS: &str = include_str!("../../nb/src/stage/stage.js");
unsafe fn ws_script() -> String {
    let font = media_b64_encode(RES_FONTS[1]); let six = media_b64_encode(RES_FONTS[0]); let mut js = STAGE_JS.to_string();
    if gDev != 0 { if let Some(o) = cmd_after("--stage-opts ") { let v: String = rs(&o).split_whitespace().next().unwrap_or("").chars().take(199).collect(); js = format!("window.__nbOpts='{}';{}", v, js); } }
    format!("window.__nbFontCap=\"data:font/ttf;base64,{}\";window.__nbFontSix=\"data:font/ttf;base64,{}\";\n{}", font, six, js)
}
unsafe fn ws_ctl_done(ok: bool, c: Option<sw2::ICoreWebView2Controller>) {
    use windows::core::Interface;
    st_log(&format!("stage controller ok={}", ok));
    let c = match c { Some(c) if ok && gWall.window != 0 => c, _ => { PostMessageW(gW, WM_WSFAIL, 0, 0); return; } };
    if let Ok(c2) = c.cast::<sw2::ICoreWebView2Controller2>() { let _ = c2.SetDefaultBackgroundColor(sw2::COREWEBVIEW2_COLOR { A: 255, R: 0, G: 0, B: 0 }); }
    let mut r: RECT = zeroed(); GetClientRect(gWall.window, &mut r); let _ = c.SetBounds(windows::Win32::Foundation::RECT { left: r.left, top: r.top, right: r.right, bottom: r.bottom }); let _ = c.SetIsVisible(true);
    let wv = match c.CoreWebView2() { Ok(w) => w, Err(_) => { gWs.ctl = Some(c); PostMessageW(gW, WM_WSFAIL, 0, 0); return; } };
    gWs.ctl = Some(c);
    if let Ok(st) = wv.Settings() { let _ = st.SetAreDefaultContextMenusEnabled(false); let _ = st.SetIsStatusBarEnabled(false); let _ = st.SetAreDevToolsEnabled(gDev != 0); let _ = st.SetIsZoomControlEnabled(false); }
    let mut tok = zeroed();
    let _ = wv.add_WebMessageReceived(&webview2_com::WebMessageReceivedEventHandler::create(Box::new(|_s, a| { if let Some(a) = a { let mut m = windows::core::PWSTR::null(); if a.TryGetWebMessageAsString(&mut m).is_ok() && !m.is_null() { let s = webview2_com::take_pwstr(m); ws_action(&w(&s)); } } Ok(()) })), &mut tok);
    let _ = wv.add_NavigationStarting(&webview2_com::NavigationStartingEventHandler::create(Box::new(|_s, a| { gWs.ready = 0; gWs.showAt = 0; if let Some(c) = &gWs.ctl { let _ = c.SetIsVisible(false); }
        if gDev != 0 { if let Some(a) = a { let mut u = windows::core::PWSTR::null(); if a.Uri(&mut u).is_ok() && !u.is_null() { st_log(&format!("stage nav {}", webview2_com::take_pwstr(u).chars().take(120).collect::<String>())); } } } Ok(()) })), &mut tok);
    let _ = wv.add_NavigationCompleted(&webview2_com::NavigationCompletedEventHandler::create(Box::new(|_s, a| { if let Some(a) = a { let mut ok = windows::Win32::Foundation::BOOL(0); let mut e = sw2::COREWEBVIEW2_WEB_ERROR_STATUS(0); let _ = a.IsSuccess(&mut ok); let _ = a.WebErrorStatus(&mut e); st_log(&format!("stage nav done ok={} err={}", ok.0, e.0)); } Ok(()) })), &mut tok);
    for f in WS_ADBLOCK.iter() { let _ = wv.AddWebResourceRequestedFilter(&windows::core::HSTRING::from(*f), sw2::COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL); }
    let _ = wv.add_WebResourceRequested(&webview2_com::WebResourceRequestedEventHandler::create(Box::new(|_s, a| { if let (Some(env), Some(a)) = (&gWs.env, a) { if let Ok(r) = env.CreateWebResourceResponse(None, 403, &windows::core::HSTRING::from("Blocked"), &windows::core::HSTRING::from("")) { let _ = a.SetResponse(&r); gWs.blocked.fetch_add(1, SeqCst); } } Ok(()) })), &mut tok);
    /* the page's browser process died (YouTube page crash, GPU reset, out of memory): bring the scene back instead of leaving the desktop empty */
    /* only a dead browser needs a new scene; a dead or hung page is reloaded; GPU / utility / ad-frame processes are
       restarted by the browser itself and must not touch the scene (restarting on those made the wallpaper drop out) */
    let _ = wv.add_ProcessFailed(&webview2_com::ProcessFailedEventHandler::create(Box::new(|_s, a| {
        let mut k = sw2::COREWEBVIEW2_PROCESS_FAILED_KIND(-1); if let Some(a) = a { let _ = a.ProcessFailedKind(&mut k); }
        st_log(&format!("stage process failed, kind {}", k.0));
        match k.0 { 0 => { PostMessageW(gW, WM_WSFAIL, 1, 0); } 1 | 2 => { if let Some(w) = &gWs.wv { let _ = w.Reload(); } } _ => {} }
        Ok(()) })), &mut 0i64 as *mut i64 as _);
    let sc = ws_script(); let _ = wv.AddScriptToExecuteOnDocumentCreated(&windows::core::HSTRING::from(sc), None);
    let pdir = ws_page_dir(); let _ = std::fs::create_dir_all(&pdir);
    let _ = std::fs::write(format!("{}\\index.html", pdir), "<!doctype html><html><head><meta charset='utf-8'><title>CapyOS</title></head><body style='margin:0;background:#000'></body></html>");
    let mapped = wv.cast::<sw2::ICoreWebView2_3>().ok().map(|w3| w3.SetVirtualHostNameToFolderMapping(&windows::core::HSTRING::from("capyos.scene"), &windows::core::HSTRING::from(pdir.as_str()), sw2::COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW).is_ok()).unwrap_or(false);
    if mapped { let _ = wv.Navigate(&windows::core::HSTRING::from("https://capyos.scene/index.html")); }
    else { let _ = wv.NavigateToString(&windows::core::HSTRING::from("<!doctype html><html><head><meta charset='utf-8'><title>CapyOS</title></head><body style='margin:0;background:#000'></body></html>")); }
    gWs.wv = Some(wv);
}
unsafe fn ws_env_done(ok: bool, e: Option<sw2::ICoreWebView2Environment>) {
    st_log(&format!("stage env ok={}", ok));
    if ok && e.is_some() && gWs.env.is_none() { gWs.env = e.clone(); }
    let fail = match &e { Some(env) if ok && gWall.window != 0 => { let h = webview2_com::CreateCoreWebView2ControllerCompletedHandler::create(Box::new(|r, c| { ws_ctl_done(r.is_ok(), c); Ok(()) })); env.CreateCoreWebView2Controller(windows::Win32::Foundation::HWND(gWall.window as *mut c_void), &h).is_err() } _ => true };
    if fail { PostMessageW(gW, WM_WSFAIL, 0, 0); }
}
pub unsafe fn ws_available() -> bool {
    if gWs.failed != 0 || (gDev != 0 && cmd_has("--stage-gdi")) { return false; }
    wv2_module() != 0
}
pub unsafe fn ws_start() -> bool {
    if !webview2_loader_ok() { return false; }
    let mut args = "--force_high_performance_gpu --mute-audio --autoplay-policy=no-user-gesture-required --disable-features=CalculateNativeWinOcclusion,HardwareMediaKeyHandling,MediaSessionService --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-background-timer-throttling --enable-gpu-rasterization --ignore-gpu-blocklist".to_string();
    if gDev != 0 && cmd_has("--stage-debug") { args.push_str(" --remote-debugging-port=9333"); }
    std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", args);
    let mut ud = env_var("LOCALAPPDATA"); ud.extend(w(if gDev != 0 { "\\CapyOSDev\\Stage" } else { "\\CapyOS\\Stage" }));
    gWs.on = 1; gWs.ready = 0; gWs.sig.clear(); gWs.artSent = null_mut(); gWs.artIdSent = -1; gWs.rects.lock().unwrap().0.clear(); gWs.visSent = -1; gWs.lastX = -9999; gWs.lastY = -9999;
    let h = webview2_com::CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(|r, e| { ws_env_done(r.is_ok(), e); Ok(()) }));
    if !wv2_create_env(&ud, &h) { gWs.on = 0; return false; }
    true
}
pub unsafe fn ws_stop() { if let Some(c) = gWs.ctl.take() { let _ = c.Close(); } gWs.wv = None; gWs.env = None; gWs.on = 0; gWs.ready = 0; gWs.rects.lock().unwrap().0.clear(); }
/// hook thread: does this desktop click belong to the scene?
pub unsafe fn ws_hit(pt: POINT, wheel: i32) -> bool {
    if gWs.on == 0 || gWs.ready == 0 || gSt.covered != 0 || !st_on_desktop(pt) { return false; } let c = POINT { x: pt.x - gSt.sx, y: pt.y - gSt.sy };
    let g = gWs.rects.lock().unwrap(); let mut hit = g.0.iter().any(|r| PtInRect(r, c) != 0); if !hit && wheel != 0 && PtInRect(&g.1, c) != 0 { hit = true; } hit
}
pub static mut wsd_dir: WS = Vec::new(); pub static mut wsd_init: bool = false; pub static mut wsd_ms: u32 = 1000;
unsafe fn ws_dump() {
    use windows::Win32::System::Com::*;
    if !wsd_init { wsd_init = true; if let Some(v) = cmd_after("--stage-dump \"") { if let Some(e) = v.iter().position(|&c| c == '"' as u16) { wsd_dir = v[..e].to_vec(); } } if let Some(m) = cmd_after("--stage-dump-ms ") { wsd_ms = wtoi(&m).max(100) as u32; } }
    if wsd_dir.is_empty() || gWs.wv.is_none() || now().wrapping_sub(gWs.dumpAt) < wsd_ms || gWs.dumpN >= 600 { return; } gWs.dumpAt = now();
    let f = cf!("%ls\\f%04d.png", &wsd_dir, gWs.dumpN); gWs.dumpN += 1;
    if let Ok(st) = windows::Win32::UI::Shell::SHCreateStreamOnFileEx(&hsw(&f), (STGM_CREATE | STGM_WRITE).0, 0x80, true, None) { let st2 = st.clone();
        let _ = gWs.wv.as_ref().unwrap().CapturePreview(sw2::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &st, &webview2_com::CapturePreviewCompletedHandler::create(Box::new(move |_| { let _ = &st2; Ok(()) }))); }
}
pub static mut WS_WALLT: u32 = 0; pub static mut wst_nocover: i32 = -1; pub static mut wst_ls: u32 = 0; pub static mut wst_lm: i32 = -1; pub static mut wst_lp: WS = Vec::new(); pub static mut wst_done: bool = false; pub static mut wst_t0: u32 = 0; pub static mut wst_lb: u32 = 0;
/// main-thread tick: track changes, covered state, pointer, audio level
pub unsafe fn ws_tick() {
    if gWs.showAt != 0 && now() >= gWs.showAt { if let Some(c) = &gWs.ctl { gWs.showAt = 0; let _ = c.SetIsVisible(true); } }
    let t = now();
    if t.wrapping_sub(gWs.coverChk) > 400 { gWs.coverChk = t; let mut cov = false; if wst_nocover < 0 { wst_nocover = (gDev != 0 && cmd_has("--stage-nocover")) as i32; }
        if gSt.preview == 0 && wst_nocover == 0 { let f = GetForegroundWindow(); if f != 0 && f != gW && IsWindowVisible(f) != 0 && IsIconic(f) == 0 { let mut c = [0u16; 64]; GetClassNameW(f, c.as_mut_ptr(), 64); let cn = cut0(&c);
            if cn != w("Progman").as_slice() && cn != w("WorkerW").as_slice() && cn != w("Shell_TrayWnd").as_slice() { let mut r: RECT = zeroed(); let mut mi: MONITORINFO = zeroed(); mi.cbSize = size_of::<MONITORINFO>() as u32; if GetWindowRect(f, &mut r) != 0 && GetMonitorInfoW(MonitorFromWindow(f, MONITOR_DEFAULTTONEAREST), &mut mi) != 0 { cov = IsZoomed(f) != 0 || (r.left <= mi.rcWork.left && r.top <= mi.rcWork.top && r.right >= mi.rcWork.right && r.bottom >= mi.rcWork.bottom); } if cov && (mi.rcMonitor.left != gSt.sx || mi.rcMonitor.top != gSt.sy) { cov = false; } } } }
        gSt.covered = cov as i32; if gWs.ready != 0 && gWs.visSent != (!cov) as i32 { gWs.visSent = (!cov) as i32; if let Some(wv) = &gWs.wv { let _ = wv.PostWebMessageAsJson(&windows::core::HSTRING::from(format!("{{\"type\":\"vis\",\"on\":{}}}", if cov { "false" } else { "true" }))); } } }
    if gPlaying != 0 { gSt.fallbackMs += 33; }
    { let mut key = gArtist.clone(); key.push(0x1F); key.extend_from_slice(&gTrack); let key = wcap(&key, 520); if key != gSt.key { gSt.key = key; st_track_changed(); ws_state(true); } }
    if gWs.ready == 0 { return; }
    if t.wrapping_sub(wst_ls) >= 250 { wst_ls = t;
        if gWs.artSent != gArt || gWs.artIdSent != gArtId { ws_state(false); }
        if now().wrapping_sub(WS_WALLT) > 4000 { WS_WALLT = now(); if ws_bg_sig() != WS_WALLSIG { ws_file(); ws_state(true); } }
        if wst_lm != gWall.mode || wst_lp != gWall.path { wst_lm = gWall.mode; wst_lp = gWall.path.clone(); ws_file(); ws_state(true); ws_video(); if gWall.mode == 2 { wall_search_tick(); } }
        ws_state(false); }
    if gSt.covered != 0 { return; }
    { let mut pt = POINT { x: 0, y: 0 }; GetCursorPos(&mut pt); let (mut x, mut y) = (-1, -1); if st_on_desktop(pt) { x = pt.x - gSt.sx; y = pt.y - gSt.sy; }
      if gDev != 0 { if let Some(v) = cmd_after("--stage-ptr ") { let s = rs(&v); let p: Vec<i32> = s.split(|c: char| c == ',' || c == ' ').filter_map(|x| x.parse().ok()).collect(); if p.len() >= 2 { x = p[0]; y = p[1]; } } }
      if gDev != 0 { if wst_t0 == 0 { wst_t0 = t; } if let Some(v) = cmd_after("--stage-dblclick ") { if !wst_done && t.wrapping_sub(wst_t0) > 14000 { let s = rs(&v); let p: Vec<i32> = s.split(|c: char| c == ',' || c == ' ').filter_map(|x| x.parse().ok()).collect(); if p.len() >= 2 { wst_done = true; let (cx, cy) = (p[0], p[1]); ws_in("move", cx, cy, 0); ws_in("down", cx, cy, 0); ws_in("up", cx, cy, 0); ws_in("down", cx, cy, 0); ws_in("up", cx, cy, 0); st_log(&format!("test dblclick at {},{}", cx, cy)); } } } }
      if x != gWs.lastX || y != gWs.lastY { gWs.lastX = x; gWs.lastY = y; ws_in(if x < 0 { "leave" } else { "move" }, x, y, 0); } }
    if t.wrapping_sub(gWs.lastPk) >= 50 { gWs.lastPk = t; let p = wall_peak(); if (p - gWs.pkSent).abs() > 0.008 { gWs.pkSent = p; if let Some(wv) = &gWs.wv { let _ = wv.PostWebMessageAsJson(&windows::core::HSTRING::from(format!("{{\"type\":\"pk\",\"v\":{:.3}}}", p))); } } }
    if gDev != 0 { ws_dump(); if t.wrapping_sub(wst_lb) > 5000 { wst_lb = t; st_log(&format!("adblock: {} requests blocked", gWs.blocked.load(SeqCst))); } }
}
