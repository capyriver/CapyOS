// ---- media_bridge.inc + media-session.ps1, done natively ----
// 3.13 runs media-session.ps1 in a hidden PowerShell and talks to it through pipes. Here the same loop runs on a
// thread with WinRT directly: same session choice, same polling (1 s, 400 ms while the cover is pending, 250 ms
// after a command), same cover retries, same messages (DATA / NONE / SESS) and the same commands
// (PLAY PAUSE NEXT PREV SHUF REP SEEK <ms> PICK <base64> AUTO).

pub const WM_MEDIASESSION: u32 = WM_APP + 13;
#[derive(Default)]
pub struct MediaMsg { pub title: WS, pub artist: WS, pub source: WS, pub album: WS, pub valid: i32, pub playing: i32, pub pos: i32, pub dur: i32, pub shuffle: i32, pub repeat: i32, pub art: Option<Vec<u8>>, pub nsess: i32, pub sessId: Vec<WS>, pub sessName: Vec<WS>, pub cur: WS, pub pick: WS }
pub static mut gMediaTx: Option<std::sync::mpsc::Sender<String>> = None;
pub unsafe fn media_bridge_on() -> bool { gMediaTx.is_some() }
pub unsafe fn media_send(l: &str) { if let Some(tx) = &gMediaTx { let _ = tx.send(l.to_string()); } }
fn wcap16(s: &str, cap: usize) -> WS { wcap(&w(s), cap) }
fn b64enc(b: &[u8]) -> String { const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"; let mut o = String::new(); for c in b.chunks(3) { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; o.push(T[(n >> 18) as usize & 63] as char); o.push(T[(n >> 12) as usize & 63] as char); o.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' }); o.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' }); } o }
fn b64dec(s: &str) -> Vec<u8> { let mut o = Vec::new(); let mut acc = 0u32; let mut bits = 0; for ch in s.bytes() { let v = match ch { b'A'..=b'Z' => ch - b'A', b'a'..=b'z' => ch - b'a' + 26, b'0'..=b'9' => ch - b'0' + 52, b'+' => 62, b'/' => 63, _ => continue } as u32; acc = acc << 6 | v; bits += 6; if bits >= 8 { bits -= 8; o.push((acc >> bits) as u8); } } o }

fn media_app_name(names: &mut std::collections::HashMap<String, String>, id: &str) -> String {
    if let Some(n) = names.get(id) { return n.clone(); }
    if id.to_lowercase().contains("cinhimbnkk") { names.insert(id.into(), "YouTube Music".into()); return "YouTube Music".into(); }
    let mut n = String::new();
    if let Ok(ai) = windows::ApplicationModel::AppInfo::GetFromAppUserModelId(&windows::core::HSTRING::from(id)) { if let Ok(di) = ai.DisplayInfo() { if let Ok(dn) = di.DisplayName() { n = dn.to_string(); } } }
    if n.is_empty() {
        let l = id.to_lowercase();
        n = if l.contains("spotify") { "Spotify".into() } else if l.contains("cinhimbnkk") { "YouTube Music".into() } else if l.contains("msedge") { "Microsoft Edge".into() } else if l.contains("chrome") { "Google Chrome".into() } else if l.contains("firefox") { "Firefox".into() } else if l.contains("opera") { "Opera".into() } else if l.contains("yandex") { "Yandex".into() }
            else { let last = id.rsplit(|c| c == '\\' || c == '!').next().unwrap_or(id); let lc = last.to_lowercase(); if lc.ends_with(".exe") { last[..last.len() - 4].to_string() } else { last.to_string() } };
    }
    names.insert(id.into(), n.clone()); n
}
fn media_thread(rx: std::sync::mpsc::Receiver<String>) {
    use windows::Media::Control::{GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as St};
    use std::time::{Duration, Instant};
    unsafe { let _ = windows::Win32::System::WinRT::RoInitialize(windows::Win32::System::WinRT::RO_INIT_MULTITHREADED); }
    let manager = match Manager::RequestAsync().and_then(|op| op.get()) { Ok(m) => m, Err(_) => { unsafe { gMediaTx = None; } return; } };
    let own = |id: &str| id.to_lowercase().contains("msedgewebview2");
    let mut names = std::collections::HashMap::new();
    let (mut old, mut pick, mut last_sess) = (String::new(), String::new(), String::new());
    let mut next = Instant::now(); let mut art_tries = 0; let (mut last_art, mut prev_art, mut same_art) = (Vec::<u8>::new(), Vec::<u8>::new(), Vec::<u8>::new());
    let status_s = |s: St| -> &'static str { match s { St::Playing => "Playing", St::Paused => "Paused", St::Stopped => "Stopped", St::Changing => "Changing", St::Opened => "Opened", _ => "Closed" } };
    loop {
        // commands from CapyOS
        let mut acted = false;
        loop {
            let line = match rx.try_recv() { Ok(l) => l, Err(std::sync::mpsc::TryRecvError::Empty) => break, Err(_) => return };
            let (cmd, arg) = match line.split_once(' ') { Some((a, b)) => (a.to_string(), Some(b.to_string())), None => (line.clone(), None) };
            if cmd == "PICK" && arg.is_some() { pick = String::from_utf8_lossy(&b64dec(arg.as_ref().unwrap())).to_string(); old.clear(); acted = true; continue; }
            if cmd == "AUTO" { pick.clear(); old.clear(); acted = true; continue; }
            let _ = (|| -> windows::core::Result<()> {
                let all = manager.GetSessions()?; let mut s = None;
                if !pick.is_empty() { for x in &all { if x.SourceAppUserModelId()?.to_string() == pick { s = Some(x); } } }
                if s.is_none() { s = manager.GetCurrentSession().ok(); if let Some(c) = &s { if own(&c.SourceAppUserModelId()?.to_string()) { s = None; for x in &all { if !own(&x.SourceAppUserModelId()?.to_string()) && (s.is_none() || x.GetPlaybackInfo()?.PlaybackStatus()? == St::Playing) { s = Some(x); } } } } }
                if let Some(s) = s {
                    match cmd.as_str() {
                        "PLAY" => { s.TryTogglePlayPauseAsync()?.get()?; }
                        "PAUSE" => { s.TryPauseAsync()?.get()?; }
                        "NEXT" => { s.TrySkipNextAsync()?.get()?; }
                        "PREV" => { s.TrySkipPreviousAsync()?.get()?; }
                        "SHUF" => { let pi = s.GetPlaybackInfo()?; let cur = pi.IsShuffleActive().ok().and_then(|v| v.Value().ok()).unwrap_or(false); s.TryChangeShuffleActiveAsync(!cur)?.get()?; }
                        "REP" => { let pi = s.GetPlaybackInfo()?; let r = pi.AutoRepeatMode().ok().and_then(|v| v.Value().ok()).map(|m| m.0).unwrap_or(0); let nr = [2, 0, 1][(r.clamp(0, 2)) as usize]; s.TryChangeAutoRepeatModeAsync(windows::Media::MediaPlaybackAutoRepeatMode(nr))?.get()?; }
                        "SEEK" => { if let Some(a) = &arg { let ms: i64 = a.trim().parse().unwrap_or(0); s.TryChangePlaybackPositionAsync(ms * 10000)?.get()?; } }
                        _ => {}
                    }
                }
                Ok(())
            })();
            acted = true;
        }
        if acted { next = Instant::now() + Duration::from_millis(250); }
        if Instant::now() < next { std::thread::sleep(Duration::from_millis(60)); continue; }
        next = Instant::now() + Duration::from_millis(if art_tries > 0 { 400 } else { 1000 });
        let r = (|| -> windows::core::Result<()> {
            let all: Vec<_> = manager.GetSessions()?.into_iter().filter(|x| x.SourceAppUserModelId().map(|i| !own(&i.to_string())).unwrap_or(false)).collect();
            let mut sl: Vec<(String, String)> = Vec::new();
            for x in &all { let id = x.SourceAppUserModelId()?.to_string(); let nm = media_app_name(&mut names, &id); sl.push((id, nm)); }
            let mut s = None;
            if !pick.is_empty() { for x in &all { if x.SourceAppUserModelId()?.to_string() == pick { s = Some(x.clone()); } } }
            if s.is_none() { s = manager.GetCurrentSession().ok(); if let Some(c) = &s { if own(&c.SourceAppUserModelId()?.to_string()) { s = None; for x in &all { if s.is_none() || x.GetPlaybackInfo()?.PlaybackStatus()? == St::Playing { s = Some(x.clone()); } } } } }
            let cur_id = match &s { Some(x) => x.SourceAppUserModelId()?.to_string(), None => String::new() };
            let sess_key = format!("{}\t{}\t{:?}", cur_id, pick, sl);
            if sess_key != last_sess { last_sess = sess_key;
                let mut m = MediaMsg { valid: 3, cur: wcap16(&cur_id, 200), pick: wcap16(&pick, 200), ..Default::default() };
                for (id, nm) in sl.iter().take(8) { m.sessId.push(wcap16(id, 200)); m.sessName.push(wcap16(nm, 64)); m.nsess += 1; }
                unsafe { let p = Box::into_raw(Box::new(m)); if PostMessageW(gW, WM_MEDIASESSION, 0, p as isize) == 0 { drop(Box::from_raw(p)); } } }
            match s {
                None => { old.clear(); unsafe { let p = Box::into_raw(Box::new(MediaMsg { valid: 2, ..Default::default() })); if PostMessageW(gW, WM_MEDIASESSION, 0, p as isize) == 0 { drop(Box::from_raw(p)); } } }
                Some(s) => {
                    let p = s.TryGetMediaPropertiesAsync()?.get()?;
                    let pi = s.GetPlaybackInfo()?; let status = pi.PlaybackStatus()?;
                    let shuf = pi.IsShuffleActive().ok().and_then(|v| v.Value().ok()).map(|b| b as i32).unwrap_or(-1);
                    let rep = pi.AutoRepeatMode().ok().and_then(|v| v.Value().ok()).map(|m| m.0).unwrap_or(-1);
                    let (title, artist, album) = (p.Title()?.to_string(), p.Artist()?.to_string(), p.AlbumTitle()?.to_string());
                    let key = format!("{}\n{}\n{}\n{}", cur_id, title, artist, album);
                    let mut art: Vec<u8> = Vec::new();
                    if key != old { art_tries = 12; prev_art = last_art.clone(); same_art.clear(); }
                    if art_tries > 0 { if let Ok(th) = p.Thumbnail() { art_tries -= 1;
                        let _ = (|| -> windows::core::Result<()> { let st = th.OpenReadAsync()?.get()?; let size = st.Size()?;
                            if size > 0 && size <= 524288 { let rd = windows::Storage::Streams::DataReader::CreateDataReader(&st.GetInputStreamAt(0)?)?; let n = rd.LoadAsync(size as u32)?.get()?; let mut bytes = vec![0u8; n as usize]; rd.ReadBytes(&mut bytes)?; let _ = rd.Close();
                                if bytes != last_art && bytes != prev_art { art = bytes.clone(); last_art = bytes; art_tries = 0; same_art.clear(); } else { same_art = bytes; } }
                            Ok(()) })(); } }
                    if art_tries == 0 && art.is_empty() && !same_art.is_empty() { art = same_art.clone(); last_art = same_art.clone(); same_art.clear(); }
                    old = key;
                    let (mut pos, mut dur) = (-1i64, 0i64);
                    if let Ok(tl) = s.GetTimelineProperties() { let ms = |t: windows::Foundation::TimeSpan| t.Duration as f64 / 10000.0;
                        let d = (ms(tl.EndTime()?) - ms(tl.StartTime()?)) as i64; dur = d;
                        if d > 0 { let mut ps = ms(tl.Position()?); if status == St::Playing { let upd = tl.LastUpdatedTime()?.UniversalTime as f64 / 10000.0; let ft = unsafe { let mut f = zeroed(); windows_sys::Win32::System::SystemInformation::GetSystemTimePreciseAsFileTime(&mut f); f }; let nowms = (((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64) as f64 / 10000.0; ps += nowms - upd; } if ps < 0.0 { ps = 0.0; } if ps > d as f64 { ps = d as f64; } pos = ps as i64; } else { dur = 0; } }
                    let art_ok = !art.is_empty() && art.len() <= 524288;
                    let m = MediaMsg { valid: 1, title: wcap16(&title, 256), artist: wcap16(&artist, 256), playing: (status_s(status) == "Playing") as i32, art: if art_ok { Some(art) } else { None }, source: wcap16(&cur_id, 256), pos: pos as i32, dur: dur as i32, album: wcap16(&album, 256), shuffle: shuf, repeat: rep, ..Default::default() };
                    unsafe { let pp = Box::into_raw(Box::new(m)); if PostMessageW(gW, WM_MEDIASESSION, 0, pp as isize) == 0 { drop(Box::from_raw(pp)); } }
                }
            }
            Ok(())
        })();
        let _ = r;
    }
}
pub unsafe fn media_start() {
    let (tx, rx) = std::sync::mpsc::channel::<String>(); gMediaTx = Some(tx);
    if !gMediaPick.is_empty() { let u = to_u8(&gMediaPick); media_send(&format!("PICK {}", b64enc(&u))); }
    let _ = std::thread::Builder::new().stack_size(1 << 20).spawn(move || media_thread(rx));
}
pub fn media_b64_encode(b: &[u8]) -> String { b64enc(b) }
/// a browser or app icon handed over instead of a cover: tiny, or transparent around a round/rounded shape
unsafe fn art_is_icon(b: *mut GpBitmap) -> bool {
    let (mut w, mut h) = (0u32, 0u32); GdipGetImageWidth(b as *mut GpImage, &mut w); GdipGetImageHeight(b as *mut GpImage, &mut h); if w <= 96 || h <= 96 { return true; }
    let mut clear = 0; for (x, y) in [(1, 1), (w - 2, 1), (1, h - 2), (w - 2, h - 2), (w / 2, 1), (1, h / 2)] { let mut c: u32 = 0; if GdipBitmapGetPixel(b, x as i32, y as i32, &mut c) == 0 && (c >> 24) < 40 { clear += 1; } }
    clear >= 3
}
pub unsafe fn media_art(data: &[u8]) -> *mut GpBitmap {
    let st = SHCreateMemStream(data.as_ptr(), data.len() as u32); let mut src: *mut GpBitmap = null_mut(); let mut dst: *mut GpBitmap = null_mut();
    if !st.is_null() && GdipCreateBitmapFromStream(st as _, &mut src) == 0 { if art_is_icon(src) { st_log("cover is an app icon, ignored"); } else if GdipCreateBitmapFromScan0(300, 300, 0, PixelFormat32bppPARGB, null_mut(), &mut dst) == 0 { let mut g = null_mut(); if GdipGetImageGraphicsContext(dst as *mut GpImage, &mut g) == 0 { GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipDrawImageRectI(g, src as *mut GpImage, 0, 0, 300, 300); GdipDeleteGraphics(g); } } dispose_img(src as *mut GpImage); }
    if !st.is_null() { com_release(st as *mut c_void); } dst
}
