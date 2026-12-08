// ---- clip_web.inc: the track's music video behind the desktop scene (invisible WebView2 page) ----
use webview2_com::Microsoft::Web::WebView2::Win32 as cw2;
pub struct Mv { pub host: HWND, pub ctl: Option<cw2::ICoreWebView2Controller>, pub wv: Option<cw2::ICoreWebView2>, pub state: i32, pub pending: WS, pub vid: WS, pub vurl: WS, pub key: WS, pub gen: i32, pub accept: i32, pub lastSync: u32, pub firstFrame: u32,
    pub slot: std::sync::Mutex<Option<String>>, pub ev: HANDLE, pub th: Option<std::thread::JoinHandle<()>>, pub quit: AtomicI32 }
pub static mut gMv: Mv = Mv { host: 0, ctl: None, wv: None, state: 0, pending: Vec::new(), vid: Vec::new(), vurl: Vec::new(), key: Vec::new(), gen: 0, accept: 0, lastSync: 0, firstFrame: 0, slot: std::sync::Mutex::new(None), ev: 0, th: None, quit: AtomicI32::new(0) };
const CLIP_SCRIPT: &str = concat!(
"(function(){ if(window.__nb) return; window.__nb=1; if(!/(^|\\.)youtube\\.com$/.test(location.hostname)) return;",
" var cv=document.createElement('canvas'), cx=cv.getContext('2d'); window.__nbWant=1; window.__nbPlay=1; window.__nbT=-1;",
" window.__nbSync=function(t,pl,want){ window.__nbWant=want; window.__nbPlay=pl; var v=document.querySelector('video'); if(!v||!isFinite(v.duration)||v.duration<=0) { window.__nbT=t; return; }",
"   var tt=t%v.duration; if(Math.abs(v.currentTime-tt)>1.5) v.currentTime=tt; if(pl&&want){ if(v.paused) v.play().catch(function(){}); } else if(!v.paused) v.pause(); };",
" function tick(){ var v=document.querySelector('video'), p=document.querySelector('#movie_player'); var ad=!!(p&&p.classList.contains('ad-showing'));",
"  if(ad){ var s=document.querySelector('.ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern'); if(s) s.click(); if(v&&isFinite(v.duration)&&v.duration>0&&v.duration<120) v.currentTime=v.duration; }",
"  if(v){ v.muted=true; v.loop=true; if(window.__nbT>=0&&isFinite(v.duration)&&v.duration>0){ v.currentTime=window.__nbT%v.duration; window.__nbT=-1; }",
"   if(v.paused&&window.__nbWant&&window.__nbPlay&&!ad) v.play().catch(function(){}); }",
"  var delay=200;",
"  if(v&&!ad&&window.__nbWant&&v.readyState>=2&&v.videoWidth){ var tw=960, th=Math.round(960*v.videoHeight/v.videoWidth); if(th>960){ th=960; tw=Math.round(960*v.videoWidth/v.videoHeight); }",
"   if(cv.width!=tw||cv.height!=th){ cv.width=tw; cv.height=th; } cx.drawImage(v,0,0,tw,th); chrome.webview.postMessage('F'+cv.toDataURL('image/jpeg',0.8).substring(23)); delay=v.paused?400:38; }",
"  setTimeout(tick,delay); }",
" setTimeout(tick,300); })();");
fn b64dec_bytes(s: &str) -> Vec<u8> { let mut o = Vec::with_capacity(s.len() * 3 / 4); let mut acc = 0u32; let mut bits = 0; for ch in s.bytes() { let v = match ch { b'A'..=b'Z' => ch - b'A', b'a'..=b'z' => ch - b'a' + 26, b'0'..=b'9' => ch - b'0' + 52, b'+' => 62, b'/' => 63, _ => continue } as u32; acc = acc << 6 | v; bits += 6; if bits >= 8 { bits -= 8; o.push((acc >> bits) as u8); } } o }
/// frame worker: JPEG -> scaled background, off the UI thread
unsafe fn clip_worker() {
    let mut back: Vec<u8> = Vec::new();
    while gMv.quit.load(SeqCst) == 0 { WaitForSingleObject(gMv.ev, INFINITE); if gMv.quit.load(SeqCst) != 0 { break; }
        let b = gMv.slot.lock().unwrap().take(); let Some(b) = b else { continue };
        let jpg = b64dec_bytes(&b); if jpg.is_empty() { continue; }
        let bm = bitmap_from_bytes(&jpg);
        if !bm.is_null() && gWall.vig.is_some() && gWall.outW > 0 && gSt.covered == 0 { let (w, h) = img_size(bm); let r = grect(0, 0, w as i32, h as i32); let mut bd: BitmapData = zeroed(); let (W, H) = (gWall.outW, gWall.outH);
            if w != 0 && h != 0 && GdipBitmapLockBits(bm, &r, ImageLockModeRead as u32, PixelFormat32bppRGB, &mut bd) == 0 {
                if back.len() != (W * H * 4) as usize { back = vec![0u8; (W * H * 4) as usize]; }
                let src = std::slice::from_raw_parts(bd.Scan0 as *const u8, (bd.Stride as usize) * h as usize);
                wall_scale_cover(src, w as i32, h as i32, bd.Stride as usize, false, &mut back, W, H, gWall.vig.as_ref().unwrap(), 256);
                { let mut f = gWall.frame.lock().unwrap(); let old = f.take(); *f = Some(std::mem::replace(&mut back, old.unwrap_or_default())); }
                GdipBitmapUnlockBits(bm, &mut bd); } }
        if !bm.is_null() { dispose_img(bm as *mut GpImage); }
    }
}
pub static mut clip_cnt: i32 = 0; pub static mut clip_lt: u32 = 0;
unsafe fn clip_msg(m: String) {
    clip_cnt += 1; if now().wrapping_sub(clip_lt) > 3000 { clip_lt = now(); st_log(&format!("clip msgs={} accept={} first={} len={}", clip_cnt, gMv.accept, m.chars().next().unwrap_or(' '), m.len())); }
    if m.starts_with('F') && gMv.accept != 0 && gWall.enabled != 0 && gWall.mode == 2 {
        *gMv.slot.lock().unwrap() = Some(m[1..].to_string()); SetEvent(gMv.ev);
        if gMv.firstFrame == 0 { gMv.firstFrame = now(); gAutoState = 2; kick(); } }
}
pub unsafe fn clip_nav(url: &[u16]) { if gMv.state == 2 && gMv.wv.is_some() { let _ = gMv.wv.as_ref().unwrap().Navigate(&windows::core::HSTRING::from_wide(url).unwrap_or_default()); } else { gMv.pending = wcap(url, 320); } }
unsafe fn clip_ctl_done(ok: bool, c: Option<cw2::ICoreWebView2Controller>) {
    st_log(&format!("clip controller ok={}", ok));
    let c = match c { Some(c) if ok => c, _ => { gMv.state = -1; gAutoState = 4; kick(); return; } };
    let _ = c.SetBounds(windows::Win32::Foundation::RECT { left: 0, top: 0, right: 960, bottom: 540 }); let _ = c.SetIsVisible(true);
    gMv.wv = c.CoreWebView2().ok(); gMv.ctl = Some(c);
    if let Some(wv) = &gMv.wv { let mut tok = zeroed();
        let _ = wv.add_WebMessageReceived(&webview2_com::WebMessageReceivedEventHandler::create(Box::new(|_s, a| { if let Some(a) = a { let mut m = windows::core::PWSTR::null(); if a.TryGetWebMessageAsString(&mut m).is_ok() && !m.is_null() { clip_msg(webview2_com::take_pwstr(m)); } } Ok(()) })), &mut tok);
        let _ = wv.AddScriptToExecuteOnDocumentCreated(&windows::core::HSTRING::from(CLIP_SCRIPT), None); }
    gMv.state = 2; if !gMv.pending.is_empty() { let p = gMv.pending.clone(); gMv.pending.clear(); if let Some(wv) = &gMv.wv { let _ = wv.Navigate(&windows::core::HSTRING::from_wide(&p).unwrap_or_default()); } }
}
unsafe fn clip_env_done(ok: bool, e: Option<cw2::ICoreWebView2Environment>) {
    st_log(&format!("clip env ok={}", ok));
    let e = match e { Some(e) if ok && gMv.host != 0 => e, _ => { gMv.state = -1; gAutoState = 4; kick(); return; } };
    let h = webview2_com::CreateCoreWebView2ControllerCompletedHandler::create(Box::new(|r, c| { clip_ctl_done(r.is_ok(), c); Ok(()) }));
    if e.CreateCoreWebView2Controller(windows::Win32::Foundation::HWND(gMv.host as *mut c_void), &h).is_err() { gMv.state = -1; gAutoState = 4; kick(); }
}
pub unsafe fn webview2_loader_ok() -> bool { wv2_module() != 0 }
pub unsafe fn clip_create() {
    if gMv.state != 0 { return; } gMv.state = 1;
    if gMv.th.is_none() { gMv.ev = CreateEventW(null(), 0, 0, null()); gMv.quit.store(0, SeqCst); gMv.th = std::thread::Builder::new().spawn(|| unsafe { clip_worker() }).ok(); }
    if !webview2_loader_ok() { gMv.state = -1; gAutoState = 4; return; }
    let cls = zs("CapyOSClipHost"); let mut wc: WNDCLASSW = zeroed(); wc.lpfnWndProc = Some(DefWindowProcW); wc.hInstance = gInst; wc.lpszClassName = cls.as_ptr(); RegisterClassW(&wc);
    let t = zs(""); gMv.host = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT, cls.as_ptr(), t.as_ptr(), WS_POPUP, 0, 0, 960, 540, 0, 0, gInst, null());
    if gMv.host == 0 { gMv.state = -1; gAutoState = 4; return; }
    SetLayeredWindowAttributes(gMv.host, 0, 0, LWA_ALPHA); ShowWindow(gMv.host, SW_SHOWNOACTIVATE);
    std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--mute-audio --autoplay-policy=no-user-gesture-required --disable-features=CalculateNativeWinOcclusion,HardwareMediaKeyHandling,MediaSessionService --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-background-timer-throttling");
    let mut ud = env_var("LOCALAPPDATA"); ud.extend(w(if gDev != 0 { "\\CapyOSDev\\WebView2" } else { "\\CapyOS\\WebView2" }));
    let h = webview2_com::CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(|r, e| { clip_env_done(r.is_ok(), e); Ok(()) }));
    if !wv2_create_env(&ud, &h) { gMv.state = -1; gAutoState = 4; }
}
/// stop showing the clip (keeps the view for the next track)
pub unsafe fn clip_stop() {
    gMv.accept = 0; gMv.vid.clear(); gMv.vurl.clear(); gMv.firstFrame = 0; gMv.gen += 1; gMv.key.clear();
    if gMv.state == 2 { clip_nav(&w("about:blank")); } else { gMv.pending.clear(); }
    *gWall.frame.lock().unwrap() = None;
    if ws_is_on() { ws_video(); }
}
pub unsafe fn clip_destroy() {
    clip_stop();
    if let Some(c) = gMv.ctl.take() { let _ = c.Close(); } gMv.wv = None;
    if gMv.host != 0 { DestroyWindow(gMv.host); gMv.host = 0; }
    if let Some(t) = gMv.th.take() { gMv.quit.store(1, SeqCst); SetEvent(gMv.ev); let _ = t.join(); }
    if gMv.state != -1 { gMv.state = 0; }
}
/// The track's official music video from the YouTube Music catalogue (type OMV) or nothing.
unsafe fn ytm_omv(q: &[u16]) -> WS {
    let u = to_u8(q); let mut esc = Vec::new(); for &ch in &u { if ch == b'"' || ch == b'\\' { esc.push(b'\\'); } esc.push(if ch == b'\n' || ch == b'\r' || ch == b'\t' { b' ' } else { ch }); }
    let body = format!("{{\"context\":{{\"client\":{{\"clientName\":\"WEB_REMIX\",\"clientVersion\":\"1.20241106.01.00\",\"hl\":\"en\"}}}},\"query\":\"{}\"}}", String::from_utf8_lossy(&esc));
    let r = http("music.youtube.com", &w("/youtubei/v1/search?prettyPrint=false"), Some(body.as_bytes())); let mut vid = WS::new();
    if let Some(r) = r { if let Some(t) = bfind(&r, b"\"musicVideoType\":\"MUSIC_VIDEO_TYPE_OMV\"") { let mut best = None; let mut p = 0; while let Some(i) = bfind_from(&r, p, b"\"videoId\":\"") { if i >= t { break; } best = Some(i); p = i + 11; }
        if let Some(b) = best { let b = b + 11; let mut m = 0; while m < 11 && b + m < r.len() && r[b + m] != b'"' { let ch = r[b + m]; if !(ch.is_ascii_alphanumeric() || ch == b'-' || ch == b'_') { break; } vid.push(ch as u16); m += 1; } if m != 11 { vid.clear(); } } } }
    st_log(&format!("clip ytm omv {} -> {}", String::from_utf16_lossy(q), if vid.is_empty() { "none".to_string() } else { String::from_utf16_lossy(&vid) })); vid
}
unsafe fn clip_search_thread(gen: i32, q: WS) {
    let mut q2 = wcap(&q, 600); if let Some(i) = wfinds(&q2, " official video") { q2.truncate(i); }
    let vid = ytm_omv(&q2); let mut apple: Option<WS> = None;
    if vid.is_empty() { let e2 = String::from_utf8_lossy(&logic::url_encode(&to_u8(&q2))).to_string();
        if let Some(r2) = http("itunes.apple.com", &w(&format!("/search?term={}&entity=musicVideo&limit=1", e2)), None) { if let Some(k) = bfind(&r2, b"\"previewUrl\":\"") { let k = k + 14; if let Some(e) = bfind_from(&r2, k, b"\"") { if e - k < 690 { apple = Some(from_u8(&r2[k..e])); } } } }
        st_log(&format!("clip apple music fallback: {}", apple.as_ref().map(|a| String::from_utf16_lossy(a)).unwrap_or("none".into()))); }
    let mut res = Box::new(StRes { gen, kind: 6, lyrics: Some(vid), idx: 0, n: 0, art: null_mut(), list: None, url: None });
    if let Some(a) = apple { res.url = Some(a); res.n = 1; } st_post(res);
}
pub unsafe fn wall_cancel_search() { clip_stop(); gAutoState = 0; gAutoWhy = 0; }
pub unsafe fn wall_search_tick() {
    return;   // the scene no longer plays music videos
    #[allow(unreachable_code)]
    if gWall.enabled == 0 || gWall.mode != 2 || gTrack.is_empty() { return; }
    let title = nb_lookup_title(&gTrack, &gArtist, 256); let mut key = gArtist.clone(); key.push(0x1F); key.extend_from_slice(if !title.is_empty() { &title } else { &gTrack }); let key = wcap(&key, 520);
    if key == gMv.key { return; }
    clip_stop(); gMv.key = key;
    if !ws_is_on() { clip_create(); if gMv.host != 0 { ShowWindow(gMv.host, SW_SHOWNOACTIVATE); } if gMv.state == -1 { gAutoState = 4; return; } }
    let mut ca = WS::new(); { let a = &gArtist; let mut k = 0; while k < a.len() && ca.len() < 255 { if a[k] == ',' as u16 || (a[k] == 32 && a.get(k + 1) == Some(&('&' as u16))) { break; } ca.push(a[k]); k += 1; } while ca.last() == Some(&32) { ca.pop(); } }
    let q = wcap(&cf!("%ls %ls official video", &ca, if !title.is_empty() { &title } else { &gTrack }), 600);
    gAutoState = 1; let gen = gMv.gen; spawn(move || unsafe { clip_search_thread(gen, q) });
}
pub unsafe fn clip_found_url(gen: i32, url: &[u16]) { if gen != gMv.gen || gWall.enabled == 0 || gWall.mode != 2 || !ws_is_on() { return; } gMv.vid.clear(); gMv.vurl = wcap(url, 700); gAutoState = 2; ws_video(); }
pub unsafe fn clip_found(gen: i32, vid: Option<&[u16]>) {
    st_log(&format!("clip found '{}' gen={}/{} state={} mode={}", vid.map(|v| String::from_utf16_lossy(v)).unwrap_or_default(), gen, gMv.gen, gMv.state, gWall.mode));
    if gen != gMv.gen || gWall.enabled == 0 || gWall.mode != 2 { return; }
    let vid = match vid { Some(v) if v.len() == 11 => v.to_vec(), _ => { gAutoState = 3; gAutoWhy = 3; gMv.vid.clear(); gMv.vurl.clear(); if ws_is_on() { ws_video(); } kick(); return; } };
    if ws_is_on() { gMv.vid = vid; gAutoState = 1; ws_video(); return; }
    gMv.vid = vid.clone(); let t = st_ms() / 1000; let url = wcap(&cf!("https://www.youtube.com/watch?v=%ls&t=%ds", &vid, if t > 0 { t } else { 0 }), 160);
    gMv.accept = 1; gMv.firstFrame = 0; gAutoState = 1; clip_nav(&url); gMv.lastSync = 0;
}
/// keep the clip in step with the track; pause it while the desktop is hidden
pub unsafe fn clip_sync() {
    if gMv.state != 2 || gMv.wv.is_none() || gMv.vid.is_empty() { return; } let t = now(); if t.wrapping_sub(gMv.lastSync) < 900 { return; } gMv.lastSync = t;
    let js = format!("window.__nbSync&&window.__nbSync({:.2},{},{})", st_ms() as f64 / 1000.0, if gPlaying != 0 { 1 } else { 0 }, if gSt.covered == 0 && gWall.enabled != 0 { 1 } else { 0 });
    let _ = gMv.wv.as_ref().unwrap().ExecuteScript(&windows::core::HSTRING::from(js), None);
}
