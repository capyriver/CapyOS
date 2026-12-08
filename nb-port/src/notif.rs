// ---- notif.rs: Windows notifications caught into the island (every edition) ----
// A reader thread watches the system notification store (%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db,
// opened read-only through Windows' own winsqlite3.dll). Every new toast is parsed (title, text, avatar, launch args,
// inline reply box) and handed to the UI thread, which shows it as a card that grows out of the island.
// Hiding the Windows banner: the toast is removed from the system right after CapyOS has it (UserNotificationListener).
// Reply: like the reply box of the Windows banner itself, the app's toast activator (COM, INotificationActivationCallback)
// gets the action arguments plus the typed text. Claude Desktop toasts have no reply box: the session is opened and the
// text is pasted into it. Tasks of the built-in Claude / ChatGPT panels reply through their own page (ai.rs).

pub const WM_NOTIF: u32 = WM_APP + 52; pub const WM_NFSENT: u32 = WM_APP + 53;
pub const ID_NF_CARD: i32 = 746; pub const ID_NF_REPLY: i32 = 747; pub const ID_NF_CLOSE: i32 = 748; pub const ID_NF_SEND: i32 = 749;
pub const ID_NF_IN: i32 = 770; pub const ID_AI_LIVE: i32 = 771; pub const ID_TOG_NF: i32 = 772; pub const ID_TOG_NFH: i32 = 773;
pub static mut optNf: i32 = 1; pub static mut optNfHide: i32 = 1;
pub static mut edNf: Ed = Ed { b: Vec::new(), all: 0, cur: 0, anc: 0, scroll: 0.0, multi: 0 };

pub struct NfItem {
    pub kind: i32,          // 0 Windows toast, 1 Claude panel task, 2 ChatGPT panel task
    pub nid: u32, pub aumid: String, pub app: WS, pub sub: WS, pub title: WS, pub body: WS,
    pub icon: *mut GpBitmap, pub avatar: *mut GpBitmap,
    pub launch: String, pub proto: bool, pub input: String, pub reply_args: String, pub mode: i32, pub task: i32, pub acc: u32,   // mode: 0 no reply, 1 app's own reply handler, 2 open app + paste + Enter, 3 open app + paste
}
unsafe impl Send for NfItem {}
impl Drop for NfItem { fn drop(&mut self) { unsafe { if !self.icon.is_null() { dispose_img(self.icon as *mut GpImage); } if !self.avatar.is_null() { dispose_img(self.avatar as *mut GpImage); } } } }
impl NfItem { pub fn can_reply(&self) -> bool { false } }

pub static mut gNfQ: Vec<Box<NfItem>> = Vec::new(); pub static mut gNfCur: Option<Box<NfItem>> = None;
pub static mut gNfState: i32 = 0; pub static mut gNfT0: u32 = 0; pub static mut gNfUntil: u32 = 0; pub static mut gNfReply: i32 = 0;
pub static mut gNfSending: i32 = 0; pub static mut gNfSentT: u32 = 0; pub static mut gNfFail: i32 = 0; pub static mut spNf: Spring = SP0; pub static mut gNfSeen: u32 = 0;
pub static mut gNfAccess: i32 = -1;

pub fn nf_log(s: &str) { unsafe { if gDev == 0 { return; } } use std::io::Write; let p = std::env::temp_dir().join("nb_notif.log"); if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) { let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0); let _ = writeln!(f, "{} {}", ms, s); } }

// ---------- system store reader ----------
type SqOpen = unsafe extern "system" fn(*const u8, *mut *mut c_void, i32, *const u8) -> i32;
type SqPrep = unsafe extern "system" fn(*mut c_void, *const u8, i32, *mut *mut c_void, *mut *const u8) -> i32;
type SqI = unsafe extern "system" fn(*mut c_void) -> i32;
type SqBind = unsafe extern "system" fn(*mut c_void, i32, i64) -> i32;
type SqColI = unsafe extern "system" fn(*mut c_void, i32) -> i64;
type SqColP = unsafe extern "system" fn(*mut c_void, i32) -> *const u8;
type SqColN = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type SqBusy = unsafe extern "system" fn(*mut c_void, i32) -> i32;
struct Sq { open: SqOpen, prep: SqPrep, step: SqI, reset: SqI, fin: SqI, close: SqI, bind: SqBind, coli: SqColI, colp: SqColP, coln: SqColN, busy: SqBusy }
unsafe fn sq_load() -> Option<Sq> {
    let n = zs("winsqlite3.dll"); let m = LoadLibraryExW(n.as_ptr(), 0, 0x800); if m == 0 { return None; }
    macro_rules! f { ($s:expr) => { match GetProcAddress(m, concat!($s, "\0").as_ptr()) { Some(p) => std::mem::transmute(p), None => return None } }; }
    Some(Sq { open: f!("sqlite3_open_v2"), prep: f!("sqlite3_prepare_v2"), step: f!("sqlite3_step"), reset: f!("sqlite3_reset"), fin: f!("sqlite3_finalize"), close: f!("sqlite3_close"),
        bind: f!("sqlite3_bind_int64"), coli: f!("sqlite3_column_int64"), colp: f!("sqlite3_column_blob"), coln: f!("sqlite3_column_bytes"), busy: f!("sqlite3_busy_timeout") })
}
unsafe fn sq_stmt(q: &Sq, db: *mut c_void, sql: &str) -> *mut c_void { let s = format!("{}\0", sql); let mut st = null_mut(); if (q.prep)(db, s.as_ptr(), -1, &mut st, null_mut()) != 0 { return null_mut(); } st }
unsafe fn sq_blob(q: &Sq, st: *mut c_void, i: i32) -> Vec<u8> { let p = (q.colp)(st, i); let n = (q.coln)(st, i); if p.is_null() || n <= 0 { Vec::new() } else { std::slice::from_raw_parts(p, n as usize).to_vec() } }

pub unsafe fn nf_start() {
    NF_MUTE = cmd_has("--offscreen") && !cmd_has("--nf-sound");
    if gDev != 0 { if let Some(d) = cmd_after("--nf-wavs ") { let d = String::from_utf16_lossy(&d); for i in 1..13 { let _ = std::fs::write(format!("{}/s{:02}.wav", d, i), nf_wav(i, 1.0)); } } }
    if gDev != 0 { if let Some(a) = cmd_after("--nf-probe ") { let a = String::from_utf16_lossy(&a); spawn(move || unsafe { use windows::Win32::System::Com::*; let _ = CoInitializeEx(None, COINIT_MULTITHREADED); for x in a.split(',') { let t0 = qpc(); let (n, px) = app_info(x); let ms = (qpc() - t0) as f64 * 1000.0 / gQpf as f64; nf_log(&format!("probe {} -> name {} icon {} {:.0} ms", x, String::from_utf16_lossy(&n), px.is_some(), ms)); } }); } }
    if cmd_has("--offscreen") && !cmd_has("--nf-live") { return; }
    spawn(|| unsafe { nf_thread() });
}
unsafe fn nf_thread() {
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    let q = match sq_load() { Some(q) => q, None => { nf_log("winsqlite3 missing"); return; } };
    let mut path = env_var("LOCALAPPDATA"); path.extend(w("\\Microsoft\\Windows\\Notifications\\wpndatabase.db"));
    let p8 = format!("{}\0", String::from_utf16_lossy(&path));
    let mut cache: std::collections::HashMap<String, (WS, Option<(i32, i32, Vec<u8>)>)> = std::collections::HashMap::new();
    let mut last: i64 = -1;
    // wake-up: the listener's NotificationChanged event when Windows allows it, otherwise a light poll
    let ev = CreateEventW(null(), 0, 0, null()) as isize;
    let evented = { use windows::UI::Notifications::Management::*; use windows::Foundation::TypedEventHandler;
        match UserNotificationListener::Current() { Ok(l) => { let e2 = ev; l.NotificationChanged(&TypedEventHandler::<UserNotificationListener, windows::UI::Notifications::UserNotificationChangedEventArgs>::new(move |_, _| { SetEvent(e2 as HANDLE); Ok(()) })).is_ok() } Err(_) => false } };
    // Windows stamps LastNotificationAddedTime under ...\Notifications\Settings\<app> for each new toast of most apps:
    // a registry change notification wakes the reader at once; a light 250 ms check covers the other apps
    let rk = { let mut k: HKEY = 0; let p = zs("Software\\Microsoft\\Windows\\CurrentVersion\\Notifications\\Settings"); if RegOpenKeyExW(HKEY_CURRENT_USER, p.as_ptr(), 0, KEY_NOTIFY, &mut k) == 0 { k } else { 0 } };
    let rev = CreateEventW(null(), 0, 0, null());
    let arm = || -> bool { rk != 0 && RegNotifyChangeKeyValue(rk, 1, REG_NOTIFY_CHANGE_LAST_SET | REG_NOTIFY_CHANGE_NAME, rev, 1) == 0 };
    let mut armed = arm(); let mut burst = 0u32;
    // SQLite's WAL index (<db>-shm) is a shared memory file: its header changes on every write. Mapped read-only,
    // comparing 48 bytes every 15 ms costs nothing and wakes the reader within a frame of a new toast.
    let shm: *const u8 = { use windows_sys::Win32::Storage::FileSystem::*; let mut sp = path.clone(); sp.extend(w("-shm")); let sz = z(&sp);
        let fh = CreateFileW(sz.as_ptr(), 0x80000000 /* GENERIC_READ */, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, null(), OPEN_EXISTING, 0, 0);
        if fh == INVALID_HANDLE_VALUE { null() } else { let mp = CreateFileMappingW(fh, null(), PAGE_READONLY, 0, 0, null()); if mp == 0 { null() } else { MapViewOfFile(mp, FILE_MAP_READ, 0, 0, 4096).Value as *const u8 } } };
    let mut shm_last = [0u8; 48]; let mut lastq = 0u32;
    nf_log(&format!("shm watch {}", !shm.is_null()));
    nf_log(&format!("change event {} registry watch {}", evented, armed));
    loop {
        let mut db = null_mut();
        if (q.open)(p8.as_ptr(), &mut db, 1 /* READONLY */, null()) != 0 || db.is_null() { if !db.is_null() { (q.close)(db); } Sleep(5000); continue; }
        (q.busy)(db, 250);
        let smax = sq_stmt(&q, db, "SELECT MAX(Id) FROM Notification");
        let snew = sq_stmt(&q, db, "SELECT n.[Order], n.Id, h.PrimaryId, n.Payload FROM Notification n JOIN NotificationHandler h ON n.HandlerId = h.RecordId WHERE n.Id > ?1 AND n.Type = 'toast' ORDER BY n.Id LIMIT 12");
        if smax.is_null() || snew.is_null() { nf_log("prepare failed"); if !smax.is_null() { (q.fin)(smax); } if !snew.is_null() { (q.fin)(snew); } (q.close)(db); Sleep(5000); continue; }
        let mut fails = 0;
        loop {
            if optNf == 0 { Sleep(600); continue; }
            let mut m: i64 = -1; let rc = (q.step)(smax); if rc == 100 { m = (q.coli)(smax, 0); } (q.reset)(smax);
            if rc != 100 { fails += 1; if fails > 20 { break; } Sleep(300); continue; } fails = 0;
            if last < 0 { last = m; nf_log(&format!("store open, last id {}", m)); }
            if m > last {
                (q.bind)(snew, 1, last);
                while (q.step)(snew) == 100 {
                    let ord = (q.coli)(snew, 1); let nid = ord as u32; let aumid = String::from_utf8_lossy(&sq_blob(&q, snew, 2)).to_string(); let pay = String::from_utf8_lossy(&sq_blob(&q, snew, 3)).to_string();
                    if ord > last { last = ord; }
                    if optNf == 0 || aumid.is_empty() || aumid.to_ascii_lowercase().contains("capyos") { continue; }
                    if gDev != 0 { let only = String::from_utf16_lossy(&env_var("CAPYOS_NF_ONLY")); if !only.is_empty() && !aumid.to_ascii_lowercase().contains(&only.to_ascii_lowercase()) { continue; } }
                    // the Windows banner must go before anything else (the icon lookup can take a moment the first time)
                    if optNfHide != 0 && gHidden == 0 { nf_hide_system(nid); }
                    if let Some(it) = nf_build(nid, &aumid, &pay, &mut cache) { PostMessageW(gW, WM_NOTIF, 0, Box::into_raw(Box::new(it)) as isize); }
                }
                (q.reset)(snew); if m > last { last = m; }
            }
            if !shm.is_null() { loop { Sleep(20); if optNf == 0 { break; } let mut cur = [0u8; 48]; std::ptr::copy_nonoverlapping(shm, cur.as_mut_ptr(), 48); if cur != shm_last || now().wrapping_sub(lastq) > 2000 { shm_last = cur; break; } } lastq = now(); }
            else { let wait = if burst > 0 { burst -= 1; 40 } else if evented { 2500 } else { 250 };
                let hs = [ev as HANDLE, rev]; let r = WaitForMultipleObjects(if armed { 2 } else { 1 }, hs.as_ptr(), 0, wait);
                if r == WAIT_OBJECT_0 + 1 { armed = arm(); burst = 8; } else if r == WAIT_OBJECT_0 { burst = 8; } }
        }
        (q.fin)(smax); (q.fin)(snew); (q.close)(db); Sleep(1000);
    }
}

// ---------- toast XML ----------
fn xml_unesc(s: &str) -> String {
    if !s.contains('&') { return s.to_string(); } let mut o = String::with_capacity(s.len()); let b = s.as_bytes();
    let mut i = 0; while i < s.len() { if b[i] == b'&' { if let Some(e) = s[i..].find(';') { let ent = &s[i + 1..i + e]; let r = match ent { "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''),
        _ if ent.starts_with("#x") || ent.starts_with("#X") => u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32), _ if ent.starts_with('#') => ent[1..].parse::<u32>().ok().and_then(char::from_u32), _ => None };
        if let Some(c) = r { o.push(c); i += e + 1; continue; } } } let c = s[i..].chars().next().unwrap(); o.push(c); i += c.len_utf8(); }
    o
}
fn xml_attr(tag: &str, name: &str) -> Option<String> {
    let mut k = 0; while let Some(p) = tag[k..].find(name) { let i = k + p; let before = if i == 0 { b' ' } else { tag.as_bytes()[i - 1] }; let rest = &tag[i + name.len()..];
        if (before == b' ' || before == b'\t' || before == b'\n') && rest.trim_start().starts_with('=') { let r = rest.trim_start()[1..].trim_start(); let qc = r.chars().next()?; if qc == '"' || qc == '\'' { let e = r[1..].find(qc)?; return Some(xml_unesc(&r[1..1 + e])); } }
        k = i + name.len(); }
    None
}
#[derive(Default)] pub struct Toast { pub texts: Vec<String>, pub logo: String, pub launch: String, pub proto: bool, pub header_title: String, pub header_args: String, pub input: String, pub reply_args: String, pub first_args: String }
pub fn toast_parse(x: &str) -> Toast {
    let mut t = Toast::default(); let mut i = 0; let mut in_text = false; let mut text_buf = String::new(); let mut in_binding = false; let mut inputs: Vec<String> = Vec::new(); let mut acts: Vec<(String, String, String)> = Vec::new();
    while let Some(p) = x[i..].find('<') { let s = i + p; if in_text { text_buf.push_str(&x[i..s]); } let e = match x[s..].find('>') { Some(e) => s + e, None => break }; let tag = &x[s + 1..e]; i = e + 1;
        let close = tag.starts_with('/'); let name: String = tag.trim_start_matches('/').chars().take_while(|c| c.is_alphanumeric() || *c == '-' || *c == ':').collect();
        match (name.as_str(), close) {
            ("toast", false) => { t.launch = xml_attr(tag, "launch").unwrap_or_default(); t.proto = xml_attr(tag, "activationType").map(|v| v == "protocol").unwrap_or(false); }
            ("header", false) => { t.header_title = xml_attr(tag, "title").unwrap_or_default(); t.header_args = xml_attr(tag, "arguments").unwrap_or_default(); }
            ("binding", false) => in_binding = true, ("binding", true) => in_binding = false,
            ("text", false) => { if tag.ends_with('/') { continue; } in_text = in_binding; text_buf.clear(); }
            ("text", true) => { if in_text { let v = xml_unesc(text_buf.trim()); if !v.is_empty() && t.texts.len() < 4 { t.texts.push(v); } } in_text = false; }
            ("image", false) => { let pl = xml_attr(tag, "placement").unwrap_or_default(); if (pl == "appLogoOverride" || (pl.is_empty() && t.logo.is_empty() && false)) && in_binding { t.logo = xml_attr(tag, "src").unwrap_or_default(); } }
            ("input", false) => { if xml_attr(tag, "type").map(|v| v == "text").unwrap_or(false) { inputs.push(xml_attr(tag, "id").unwrap_or_default()); } }
            ("action", false) => { let at = xml_attr(tag, "activationType").unwrap_or_default(); if at == "system" || at == "protocol" { continue; } acts.push((xml_attr(tag, "arguments").unwrap_or_default(), xml_attr(tag, "hint-inputId").unwrap_or_default(), at)); }
            _ => {}
        }
    }
    if let Some(inp) = inputs.first() { let a = acts.iter().find(|a| a.1 == *inp).or_else(|| acts.first()); if let Some(a) = a { t.input = inp.clone(); t.reply_args = a.0.clone(); } }
    if let Some(a) = acts.first() { t.first_args = a.0.clone(); }
    t
}

// ---------- app name, icon, activator ----------
unsafe fn hbmp_pixels(hb: HBITMAP) -> Option<(i32, i32, Vec<u8>)> {
    let mut bm: BITMAP = zeroed(); if GetObjectW(hb, size_of::<BITMAP>() as i32, &mut bm as *mut _ as *mut c_void) == 0 { return None; } let (w, h) = (bm.bmWidth, bm.bmHeight.abs()); if w <= 0 || h <= 0 || w > 512 || h > 512 { return None; }
    let mut bi: BITMAPINFO = zeroed(); bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32; bi.bmiHeader.biWidth = w; bi.bmiHeader.biHeight = -h; bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32; bi.bmiHeader.biCompression = BI_RGB as u32;
    let mut px = vec![0u8; (w * h * 4) as usize]; let dc = GetDC(0); let r = GetDIBits(dc, hb, 0, h as u32, px.as_mut_ptr() as *mut c_void, &mut bi, DIB_RGB_COLORS); ReleaseDC(0, dc); if r == 0 { return None; }
    if !(0..(w * h) as usize).any(|i| px[i * 4 + 3] != 0) { for i in 0..(w * h) as usize { px[i * 4 + 3] = 255; } }
    Some((w, h, px))
}
pub unsafe fn bmp_from_px(p: &(i32, i32, Vec<u8>)) -> *mut GpBitmap {
    let (w, h, px) = p; let mut b = null_mut(); if GdipCreateBitmapFromScan0(*w, *h, 0, PixelFormat32bppPARGB, null_mut(), &mut b) != 0 || b.is_null() { return null_mut(); }
    let rc = Rect { X: 0, Y: 0, Width: *w, Height: *h }; let mut bd: BitmapData = zeroed();
    if GdipBitmapLockBits(b, &rc, ImageLockModeWrite as u32, PixelFormat32bppPARGB, &mut bd) == 0 { for y in 0..*h { std::ptr::copy_nonoverlapping(px.as_ptr().add((y * w * 4) as usize), (bd.Scan0 as *mut u8).offset((y * bd.Stride) as isize), (w * 4) as usize); } GdipBitmapUnlockBits(b, &mut bd); }
    b
}
unsafe fn shell_item_info(path: &str) -> Option<(WS, Option<(i32, i32, Vec<u8>)>)> {
    use windows::Win32::UI::Shell::*; use windows::core::HSTRING;
    let it = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(path), None).ok()?; let mut name = WS::new(); let mut px = None;
    if let Ok(p) = it.GetDisplayName(SIGDN_NORMALDISPLAY) { name = from_pw(p.0); windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const c_void)); }
    if let Ok(f) = windows::core::Interface::cast::<IShellItemImageFactory>(&it) { if let Ok(hb) = f.GetImage(windows::Win32::Foundation::SIZE { cx: 96, cy: 96 }, SIIGBF_BIGGERSIZEOK | SIIGBF_ICONONLY) { px = hbmp_pixels(hb.0 as HBITMAP); DeleteObject(hb.0 as HBITMAP); } }
    Some((name, px))
}
/// an AUMID that is a path ("{known folder GUID}\dirpp.exe" or "C:\...pp.exe")
unsafe fn aumid_path(a: &str) -> Option<String> {
    if a.starts_with('{') { let e = a.find('}')?; let g = guid_parse(&a[..=e])?; let p = windows::Win32::UI::Shell::SHGetKnownFolderPath(&g, windows::Win32::UI::Shell::KNOWN_FOLDER_FLAG(0), None).ok()?;
        let base = String::from_utf16_lossy(&from_pw(p.0)); windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const c_void)); return Some(format!("{}{}", base, &a[e + 1..])); }
    if a.len() > 3 && a.as_bytes()[1] == b':' { return Some(a.to_string()); } None
}
type Px = (i32, i32, Vec<u8>);
/// pixels of a GDI+ bitmap scaled into a 96 px square (premultiplied BGRA)
unsafe fn gp_px(b: *mut GpBitmap) -> Option<Px> {
    if b.is_null() { return None; } let n = 96; let mut d = null_mut(); if GdipCreateBitmapFromScan0(n, n, 0, PixelFormat32bppPARGB, null_mut(), &mut d) != 0 || d.is_null() { return None; }
    let mut g = null_mut(); GdipGetImageGraphicsContext(d as *mut GpImage, &mut g); let (mut iw, mut ih) = (0u32, 0u32); GdipGetImageWidth(b as *mut GpImage, &mut iw); GdipGetImageHeight(b as *mut GpImage, &mut ih);
    GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); GdipGraphicsClear(g, 0);
    GdipDrawImageRectRectI(g, b as *mut GpImage, 0, 0, n, n, 0, 0, iw as i32, ih as i32, UnitPixel, null_mut(), 0, null_mut()); GdipDeleteGraphics(g);
    let rc = Rect { X: 0, Y: 0, Width: n, Height: n }; let mut bd: BitmapData = zeroed(); let mut px = vec![0u8; (n * n * 4) as usize];
    if GdipBitmapLockBits(d, &rc, ImageLockModeRead as u32, PixelFormat32bppPARGB, &mut bd) == 0 { for y in 0..n { std::ptr::copy_nonoverlapping((bd.Scan0 as *const u8).offset((y * bd.Stride) as isize), px.as_mut_ptr().add((y * n * 4) as usize), (n * 4) as usize); } GdipBitmapUnlockBits(d, &mut bd); }
    GdipDisposeImage(d as *mut GpImage); Some((n, n, px))
}
unsafe fn file_px(path: &str) -> Option<Px> {
    let low = path.to_ascii_lowercase();
    if low.ends_with(".exe") || low.ends_with(".dll") || low.ends_with(".lnk") { return shell_item_info(path).and_then(|(_, p)| p); }
    let b = std::fs::read(path).ok()?; if b.len() > 4 << 20 { return None; } let bm = bitmap_from_bytes(&b); let r = gp_px(bm); if !bm.is_null() { GdipDisposeImage(bm as *mut GpImage); } r
}
fn expand_env(s: &str) -> String { let z = zs(s); let mut b = vec![0u16; 1024]; let n = unsafe { ExpandEnvironmentStringsW(z.as_ptr(), b.as_mut_ptr(), 1024) }; if n == 0 || n > 1024 { s.to_string() } else { String::from_utf16_lossy(cut0(&b)) } }
unsafe fn reg_str(root: HKEY, key: &str, val: &str) -> Option<String> {
    let k = zs(key); let v = zs(val); let mut b = vec![0u16; 1024]; let mut n = (b.len() * 2) as u32;
    if RegGetValueW(root, k.as_ptr(), v.as_ptr(), RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | 0x10000000 /* NOEXPAND */, null_mut(), b.as_mut_ptr() as *mut c_void, &mut n) != 0 { return None; }
    let s = String::from_utf16_lossy(cut0(&b)); if s.is_empty() { None } else { Some(s) }
}
/// "@file,-id" resource strings (DisplayName of system handlers)
unsafe fn indirect(s: &str) -> String {
    if !s.starts_with('@') { return expand_env(s); } let z = zs(s); let mut b = vec![0u16; 512];
    if windows::Win32::UI::Shell::SHLoadIndirectString(windows::core::PCWSTR(z.as_ptr()), &mut b, None).is_ok() { String::from_utf16_lossy(cut0(&b)) } else { String::new() }
}
/// icon of a running window that carries this AUMID (or whose exe name is part of it)
unsafe fn window_px(aumid: &str) -> Option<Px> {
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    let key: String = aumid.to_ascii_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0); if snap == INVALID_HANDLE_VALUE { return None; }
    let mut pe: PROCESSENTRY32W = zeroed(); pe.dwSize = size_of::<PROCESSENTRY32W>() as u32; let mut found = None;
    if Process32FirstW(snap, &mut pe) != 0 { loop {
        let exe = String::from_utf16_lossy(cut0(&pe.szExeFile)).to_ascii_lowercase(); let stem: String = exe.trim_end_matches(".exe").chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        if stem.len() >= 4 && key.contains(&stem) && !["svchost", "runtimebroker", "explorer", "conhost", "capyos"].contains(&stem.as_str()) {
            let hp = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pe.th32ProcessID); if hp != 0 { let mut b = [0u16; 600]; let mut n = 600u32; if QueryFullProcessImageNameW(hp, 0, b.as_mut_ptr(), &mut n) != 0 { found = Some(String::from_utf16_lossy(&b[..n as usize])); } CloseHandle(hp); }
            if found.is_some() { break; } }
        if Process32NextW(snap, &mut pe) == 0 { break; } } }
    CloseHandle(snap);
    found.and_then(|p| shell_item_info(&p)).and_then(|(_, px)| px)
}
/// Start menu apps whose name is part of the AUMID ("FirefoxToast-..." -> Firefox); the list is read once, only when needed
pub static mut gAppsList: Option<Vec<(String, String)>> = None;
unsafe fn apps_match_px(aumid: &str) -> Option<(WS, Px)> {
    use windows::Win32::UI::Shell::*; use windows::core::HSTRING;
    let take = |p: windows::core::PWSTR| -> String { let s = String::from_utf16_lossy(&from_pw(p.0)); windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const c_void)); s };
    if gAppsList.is_none() { let mut v = Vec::new();
        if let Ok(root) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from("shell:AppsFolder"), None) {
            if let Ok(en) = root.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) { loop { let mut it = [None]; let mut got = 0u32; if en.Next(&mut it, Some(&mut got)).is_err() || got == 0 { break; }
                if let Some(i) = it[0].take() { let nm = i.GetDisplayName(SIGDN_NORMALDISPLAY).map(take).unwrap_or_default(); let pn = i.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING).map(take).unwrap_or_default();
                    if !nm.is_empty() && !pn.is_empty() { v.push((nm, pn)); } } } } }
        nf_log(&format!("apps list {}", v.len())); gAppsList = Some(v); }
    let k2 = |s: &str| -> String { s.to_ascii_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect() };
    let key = k2(aumid); let list = gAppsList.as_ref()?;
    let best = list.iter().filter(|(n, _)| { let nk = k2(n); nk.len() >= 4 && key.contains(&nk) }).max_by_key(|(n, _)| k2(n).len())
        .or_else(|| list.iter().find(|(n, _)| { let fw = k2(n.split(' ').next().unwrap_or("")); fw.len() >= 4 && key.starts_with(&fw) }))?;
    let (_, px) = shell_item_info(&best.1)?; Some((w(&best.0), px?))
}
fn nf_is_system(a: &str) -> bool { let l = a.to_ascii_lowercase(); l.starts_with("microsoft.windows") || l.starts_with("windows.") || l.starts_with("microsoftwindows.") || l.contains("_cw5n1h2txyewy") || l == "consentcoordinator" || l.starts_with("microsoft.connecteddeviceplatform") }
unsafe fn icon_cache_file(aumid: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325; for b in aumid.bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
    let la = String::from_utf16_lossy(&env_var("LOCALAPPDATA")); let dir = format!("{}\\{}\\Icons", la, if gDev != 0 { "CapyOSDev" } else { "CapyOS" }); let _ = std::fs::create_dir_all(&dir);
    format!("{}\\{:016x}.bin", dir, h)
}
fn cache_load(f: &str) -> Option<(WS, Option<Px>)> {
    let b = std::fs::read(f).ok()?; if b.len() < 12 { return None; } let rd = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
    let (w, h, nl) = (rd(0), rd(4), rd(8)); let ne = 12 + nl * 2; if b.len() < ne || w > 512 || h > 512 { return None; }
    let name: WS = (0..nl).map(|i| u16::from_le_bytes([b[12 + i * 2], b[13 + i * 2]])).collect();
    let px = if w > 0 && b.len() == ne + w * h * 4 { Some((w as i32, h as i32, b[ne..].to_vec())) } else { None };
    Some((name, px))
}
fn cache_save(f: &str, name: &[u16], px: &Option<Px>) {
    let mut b = Vec::new(); let (w, h) = px.as_ref().map(|p| (p.0 as u32, p.1 as u32)).unwrap_or((0, 0));
    b.extend(w.to_le_bytes()); b.extend(h.to_le_bytes()); b.extend((name.len() as u32).to_le_bytes()); for c in name { b.extend(c.to_le_bytes()); } if let Some(p) = px { b.extend(&p.2); }
    let _ = std::fs::write(f, b);
}
/// name + real icon of the app behind an AUMID: disk cache -> Start menu entry -> registered toast app (DisplayName/IconUri)
/// -> exe path -> running process -> Windows itself for system handlers. Looked up once per app, ~40 KB on disk.
unsafe fn app_info(aumid: &str) -> (WS, Option<Px>) {
    let cf = icon_cache_file(aumid); if let Some(c) = cache_load(&cf) { if c.1.is_some() { return c; } }
    let (mut name, mut px) = shell_item_info(&format!("shell:AppsFolder\\{}", aumid)).unwrap_or_default();
    let bad = |n: &WS| n.is_empty() || n.iter().any(|&c| c == '!' as u16 || c == '\\' as u16) || String::from_utf16_lossy(n) == aumid;
    for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] { let k = format!("Software\\Classes\\AppUserModelId\\{}", aumid);
        if bad(&name) { if let Some(d) = reg_str(root, &k, "DisplayName") { let d = indirect(&d); if !d.is_empty() { name = w(&d); } } }
        if px.is_none() { if let Some(i) = reg_str(root, &k, "IconUri") { px = file_px(&expand_env(&i)); } } }
    if px.is_none() || bad(&name) { if let Some(p) = aumid_path(aumid) { if let Some((n2, p2)) = shell_item_info(&p) { if bad(&name) { name = n2; } if px.is_none() { px = p2; } } } }
    if px.is_none() { px = window_px(aumid); }
    if px.is_none() { if let Some((n2, p2)) = apps_match_px(aumid) { if bad(&name) || name.iter().any(|&c| c == '-' as u16 || c == '_' as u16) { name = n2; } px = Some(p2); } }
    if px.is_none() && nf_is_system(aumid) { if let Some((_, p2)) = shell_item_info("shell:AppsFolder\\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel") { px = p2; } if bad(&name) { name = w("Windows"); } }
    if bad(&name) { let tail = aumid.rsplit(['!', '\\']).next().unwrap_or(aumid); name = w(tail); }
    let s = String::from_utf16_lossy(&name); if s.to_ascii_lowercase().ends_with(".exe") { name = w(&s[..s.len() - 4]); }
    if let Some(c) = name.first_mut() { if (b'a' as u16..=b'z' as u16).contains(c) { *c -= 32; } }
    if px.is_some() { cache_save(&cf, &name, &px); }
    (name, px)
}
unsafe fn pkg_dir(family: &str) -> Option<String> {
    use windows::Win32::Storage::Packaging::Appx::*; use windows::core::{HSTRING, PWSTR};
    let f = HSTRING::from(family); let (mut cnt, mut blen) = (0u32, 0u32);
    let _ = GetPackagesByPackageFamily(&f, &mut cnt, None, &mut blen, PWSTR::null()); if cnt == 0 || blen == 0 { return None; }
    let mut names = vec![PWSTR::null(); cnt as usize]; let mut buf = vec![0u16; blen as usize];
    if GetPackagesByPackageFamily(&f, &mut cnt, Some(names.as_mut_ptr()), &mut blen, PWSTR(buf.as_mut_ptr())).0 != 0 { return None; }
    let full = from_pw(names[0].0); let fz = z(&full); let mut plen = 0u32; let _ = GetPackagePathByFullName(windows::core::PCWSTR(fz.as_ptr()), &mut plen, PWSTR::null());
    let mut pb = vec![0u16; plen as usize + 1]; if GetPackagePathByFullName(windows::core::PCWSTR(fz.as_ptr()), &mut plen, PWSTR(pb.as_mut_ptr())).0 != 0 { return None; }
    Some(String::from_utf16_lossy(cut0(&pb)))
}
unsafe fn guid_parse(s: &str) -> Option<windows::core::GUID> { let t = s.trim().trim_matches(|c| c == '{' || c == '}'); if t.len() != 36 { return None; } let h: String = t.chars().filter(|c| *c != '-').collect(); u128::from_str_radix(&h, 16).ok().map(windows::core::GUID::from_u128) }
unsafe fn activator_clsid(aumid: &str) -> Option<windows::core::GUID> {
    // 1. registered through the Windows App SDK / registry way
    { let k = zs(&format!("Software\\Classes\\AppUserModelId\\{}", aumid)); let v = zs("CustomActivator"); let mut b = [0u16; 64]; let mut n = (b.len() * 2) as u32;
      if RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), v.as_ptr(), RRF_RT_REG_SZ, null_mut(), b.as_mut_ptr() as *mut c_void, &mut n) == 0 || { n = (b.len() * 2) as u32; RegGetValueW(HKEY_LOCAL_MACHINE, k.as_ptr(), v.as_ptr(), RRF_RT_REG_SZ, null_mut(), b.as_mut_ptr() as *mut c_void, &mut n) == 0 } { if let Some(g) = guid_parse(&String::from_utf16_lossy(cut0(&b))) { return Some(g); } } }
    // 2. packaged app: the manifest names the activator
    if let Some(bang) = aumid.find('!') { let (fam, app) = (&aumid[..bang], &aumid[bang + 1..]);
        if let Some(dir) = pkg_dir(fam) { if let Ok(m) = std::fs::read_to_string(format!("{}\\AppxManifest.xml", dir)) {
            let from = m.find(&format!("Id=\"{}\"", app)).unwrap_or(0); let key = "ToastActivatorCLSID=\"";
            let pos = m[from..].find(key).map(|p| from + p).or_else(|| m.find(key));
            if let Some(p) = pos { let s = &m[p + key.len()..]; if let Some(e) = s.find('"') { if let Some(g) = guid_parse(&s[..e]) { return Some(g); } } } } } }
    // 3. classic app: Start menu shortcut property System.AppUserModel.ToastActivatorCLSID
    { use windows::Win32::UI::Shell::*; let path = windows::core::HSTRING::from(format!("shell:AppsFolder\\{}", aumid));
      if let Ok(it) = SHCreateItemFromParsingName::<_, _, IShellItem2>(&path, None) { let k = windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY { fmtid: windows::core::GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3), pid: 26 }; if let Ok(g) = it.GetCLSID(&k) { if g != windows::core::GUID::zeroed() { return Some(g); } } } }
    None
}
/// what the Windows banner does on a click / on Send: hand the arguments (and typed text) to the app's activator
pub unsafe fn toast_activate(aumid: &str, args: &str, input: Option<(&str, &str)>) -> bool {
    use windows::Win32::System::Com::*; use windows::Win32::UI::Notifications::*; use windows::core::{HSTRING, PCWSTR};
    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    let Some(clsid) = activator_clsid(aumid) else { nf_log("no activator"); return false; };
    AllowSetForegroundWindow(ASFW_ANY);
    let cb: INotificationActivationCallback = match CoCreateInstance(&clsid, None, CLSCTX_LOCAL_SERVER) { Ok(c) => c, Err(e) => { nf_log(&format!("activator create {:?}", e)); return false; } };
    let (k, v) = input.map(|(k, v)| (zs(k), zs(v))).unwrap_or_default();
    let data = [NOTIFICATION_USER_INPUT_DATA { Key: PCWSTR(k.as_ptr()), Value: PCWSTR(v.as_ptr()) }];
    let r = cb.Activate(&HSTRING::from(aumid), &HSTRING::from(args), if input.is_some() { &data[..] } else { &[] });
    nf_log(&format!("activate ok={}", r.is_ok())); r.is_ok()
}
unsafe fn logo_path(aumid: &str, src: &str) -> Option<String> {
    let s = src.trim(); let low = s.to_ascii_lowercase();
    let p = if low.starts_with("file:///") { s[8..].replace('/', "\\") } else if low.starts_with("ms-appdata:///local/") || low.starts_with("ms-appdata:///temp/") || low.starts_with("ms-appdata:///roaming/") {
        let fam = aumid.split('!').next()?; let (sub, rest) = if low.starts_with("ms-appdata:///local/") { ("LocalState", &s[20..]) } else if low.starts_with("ms-appdata:///temp/") { ("TempState", &s[19..]) } else { ("RoamingState", &s[22..]) };
        let la = String::from_utf16_lossy(&env_var("LOCALAPPDATA")); format!("{}\\Packages\\{}\\{}\\{}", la, fam, sub, rest.replace('/', "\\"))
    } else if low.starts_with("ms-appx:///") { let fam = aumid.split('!').next()?; format!("{}\\{}", pkg_dir(fam)?, s[11..].replace('/', "\\")) }
    else if s.len() > 2 && s.as_bytes()[1] == b':' { s.to_string() } else { return None; };
    Some(p.replace("%20", " "))
}
unsafe fn nf_build(nid: u32, aumid: &str, pay: &str, cache: &mut std::collections::HashMap<String, (WS, Option<(i32, i32, Vec<u8>)>)>) -> Option<NfItem> {
    let t = toast_parse(pay); if t.texts.is_empty() && t.header_title.is_empty() { return None; }
    if !cache.contains_key(aumid) { let i = app_info(aumid); cache.insert(aumid.to_string(), i); }
    let (name, px) = cache.get(aumid).unwrap();
    let icon = px.as_ref().map(|p| bmp_from_px(p)).unwrap_or(null_mut());
    if px.is_none() { nf_log("no app icon"); }
    let mut avatar = null_mut(); if !t.logo.is_empty() { if let Some(p) = logo_path(aumid, &t.logo) { if let Ok(b) = std::fs::read(&p) { if b.len() < 8 << 20 { avatar = bitmap_from_bytes(&b); } } } }
    let ai_app = (aumid.starts_with("Claude_") && aumid.ends_with("!Claude")) || aumid.starts_with("OpenAI.Codex_") || aumid.starts_with("OpenAI.ChatGPT");
    let mode = 0; let _ = ai_app; let acc = px.as_ref().map(px_accent).unwrap_or(0xFF9A9AA8);
    let title = t.texts.first().cloned().unwrap_or_else(|| t.header_title.clone()); let body = t.texts.iter().skip(1).cloned().collect::<Vec<_>>().join("\n");
    let launch = if !t.launch.is_empty() { t.launch.clone() } else if !t.header_args.is_empty() { t.header_args.clone() } else { String::new() };
    Some(NfItem { kind: 0, nid, aumid: aumid.to_string(), app: name.clone(), sub: w(&t.header_title), title: w(&title), body: w(&body), icon, avatar, launch, proto: t.proto, input: t.input, reply_args: t.reply_args, mode, task: 0, acc })
}

// ---------- UI thread ----------
pub unsafe fn nf_push(it: Box<NfItem>) {
    if optNf == 0 { return; }
    if gHidden != 0 { return; }   // a fullscreen app hid the island: leave the Windows banner alone
    if it.kind == 0 && it.nid != 0 && agent_dup(&it.aumid) { return; }
    nf_log(&format!("push kind={} mode={}", it.kind, it.mode));
    let mut it = it; it.title = nf_clean(&it.title); it.body = nf_clean(&it.body); it.sub = nf_clean(&it.sub); it.app = nf_clean(&it.app);
    if gNfQ.len() >= 20 { gNfQ.remove(0); }
    gNfQ.push(it); gNfSeen += 1;
    if gNfCur.is_some() && gNfState == 1 && gNfReply == 0 && gNfT0 != 0 { let lim = now().wrapping_add(1800); if (gNfUntil.wrapping_sub(lim) as i32) > 0 { gNfUntil = lim; } }
    kick();
}
pub static mut NF_DEV_REPLY: i32 = 0;
/// GDI+ text has no colour emoji (they come out as boxes): drop pictographs, joiners and variation selectors
pub fn nf_clean(s: &[u16]) -> WS {
    let t: String = char::decode_utf16(s.iter().copied()).map(|r| r.unwrap_or('\u{FFFD}')).filter(|&c| { let u = c as u32; !(u >= 0x1F000 || (0x2600..=0x27BF).contains(&u) || (0xFE00..=0xFE0F).contains(&u) || u == 0x200D || u == 0x20E3 || (0x2B00..=0x2BFF).contains(&u) || c == '\u{FFFD}') }).collect();
    let t = t.split(' ').filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" "); w(t.trim())
}
pub unsafe fn nf_hide_system(nid: u32) {
    use windows::UI::Notifications::Management::*;
    let Ok(l) = UserNotificationListener::Current() else { gNfAccess = 0; return; };
    if gNfAccess < 0 { gNfAccess = match l.GetAccessStatus() { Ok(s) if s == UserNotificationListenerAccessStatus::Allowed => 1, Ok(s) if s == UserNotificationListenerAccessStatus::Unspecified => { let _ = l.RequestAccessAsync(); 1 } _ => 0 }; nf_log(&format!("listener access {}", gNfAccess)); }
    let r = l.RemoveNotification(nid); nf_log(&format!("remove {} ok={}", nid, r.is_ok()));
}
pub unsafe fn nf_showing() -> bool { gNfCur.is_some() && gNfState == 1 && gOpen == 0 && gDragging == 0 && gHidden == 0 }
pub unsafe fn nf_close() { if gNfState == 1 { gNfState = 2; } if gFocus == addr_of_mut!(edNf) { gFocus = null_mut(); } kick(); }
pub static mut CLICK_TEST: u32 = 0; pub static mut AI_TAB_DEV: i32 = 0;
pub unsafe fn nf_tick() -> bool {
    let n = now();
    if gDev != 0 && CLICK_TEST == 0 && cmd_has("--click-test") { CLICK_TEST = n; }
    if AI_TAB_DEV >= 10 { if gOpen == 0 { set_open(1); } gAiWhich = AI_TAB_DEV - 10; gAiOpen = 1; }
    if CLICK_TEST > 1 && n.wrapping_sub(CLICK_TEST) > 2600 { CLICK_TEST = 1; let id = hit_at(WW as f32 / 2.0 + 60.0, 28.0); nf_log(&format!("click-test id {} (pill {}, ai {})", id, ID_PILL, ID_AI_LIVE)); on_click(id); }
    if gNfCur.is_none() && !gNfQ.is_empty() && spNf.x < 0.05 { gNfCur = Some(gNfQ.remove(0)); gNfState = 1; gNfT0 = 0; gNfReply = 0; gNfSending = 0; gNfSentT = 0; gNfFail = 0; ed_set(&mut edNf, Some(&[])); }
    if gNfCur.is_some() && gNfState == 1 {
        if gNfT0 == 0 && gOpen == 0 && gDragging == 0 && gHidden == 0 { gNfT0 = n; gNfUntil = n.wrapping_add(if gNfQ.is_empty() { 7000 } else { 4200 });
            nf_play(gNfSound, gNfVol);
            if NF_DEV_REPLY != 0 { NF_DEV_REPLY = 0; gNfReply = 1; gFocus = addr_of_mut!(edNf); ed_set(&mut edNf, Some(&w("Да, буду к семи!"))); } }
        if gNfT0 != 0 {
            let hold = (gInside != 0 && gOpen == 0) || gNfReply != 0 || gNfSending != 0;
            if hold { let lim = n.wrapping_add(2600); if (lim.wrapping_sub(gNfUntil) as i32) > 0 { gNfUntil = lim; } }
            if gNfSentT != 0 && n.wrapping_sub(gNfSentT) > 1250 { gNfState = 2; }
            else if !hold && (n.wrapping_sub(gNfUntil) as i32) > 0 { gNfState = 2; }
        }
    }
    if gNfState == 2 { if gFocus == addr_of_mut!(edNf) { gFocus = null_mut(); } if spNf.x < 0.03 { gNfCur = None; gNfState = 0; gNfReply = 0; } }
    spNf.t = if nf_showing() { 1.0 } else { 0.0 };
    gNfCur.is_some() || !gNfQ.is_empty()
}
pub unsafe fn nf_dims(d: i32, w: &mut f32, h: &mut f32) {
    if !nf_showing() { return; } if d == 0 { *w = 460.0; *h = 84.0; } else { *w = 364.0; *h = 88.0; }
}
pub unsafe fn nf_click(id: i32) -> bool {
    if !(id == ID_NF_CARD || id == ID_NF_CLOSE) { return false; }
    let Some(it) = gNfCur.as_ref() else { return true; };
    if id == ID_NF_CLOSE { nf_close(); return true; }
    // card body: open the source like a click on the Windows banner
    if it.kind != 0 { ai_open_task(it.kind - 1); nf_close(); return true; }
    let (a, l, p) = (it.aumid.clone(), it.launch.clone(), it.proto);
    if p && !l.is_empty() { shell_open(&l, None); }
    else { spawn(move || unsafe { if l.is_empty() || !toast_activate(&a, &l, None) { shell_open(&format!("shell:AppsFolder\\{}", a), None); } }); }
    nf_close(); true
}
pub unsafe fn nf_send() {
    if gNfSending != 0 || gNfSentT != 0 { return; } let Some(it) = gNfCur.as_ref() else { return; };
    let text: String = String::from_utf16_lossy(&edNf.b).trim().to_string(); if text.is_empty() { return; }
    gNfSending = 1; gNfFail = 0; kick();
    if it.kind != 0 { if !ai_reply(it.kind - 1, &text) { PostMessageW(gW, WM_NFSENT, 0, 0); } return; }
    let (a, args, inp, mode) = (it.aumid.clone(), it.reply_args.clone(), it.input.clone(), it.mode);
    spawn(move || unsafe {
        let ok = match mode { 1 => toast_activate(&a, &args, Some((&inp, &text))), 2 => app_reply(&a, &text, true), 3 => app_reply(&a, &text, false), _ => false };
        PostMessageW(gW, WM_NFSENT, ok as usize, 0);
    });
}
/// apps without a reply handler of their own (Claude, Codex, Store Telegram): bring the app forward, paste the text,
/// press Enter for the AI apps (their window opens on the chat that just finished); others get the text in their box only
unsafe fn app_reply(aumid: &str, text: &str, enter: bool) -> bool {
    let prev = GetForegroundWindow(); let fam = aumid.split('!').next().unwrap_or("").to_ascii_lowercase(); let famn = fam.split('_').next().unwrap_or("").to_string();
    let is_app = |h: HWND| -> bool { if h == 0 || h == gW { return false; } let p = proc_path_of(h).to_ascii_lowercase(); if p.is_empty() { return false; } if aumid.contains('!') { p.contains(&famn) } else { !p.ends_with("capyos.exe") } };
    AllowSetForegroundWindow(ASFW_ANY); shell_open(&format!("shell:AppsFolder\\{}", aumid), None);
    let mut ok = false; for _ in 0..70 { Sleep(70); if is_app(GetForegroundWindow()) { ok = true; break; } }
    if !ok { nf_log("app did not come forward"); return false; }
    Sleep(600); if !is_app(GetForegroundWindow()) { return false; }
    let old = clip_get(); gIgnoreUntil.store(now().wrapping_add(2500), SeqCst);
    clip_set(&w(text)); Sleep(40); wait_mods(); combo(VK_CONTROL, 0, 'V' as u16); Sleep(160);
    if enter { combo(0, 0, VK_RETURN); Sleep(250); }
    if let Some(o) = &old { gIgnoreUntil.store(now().wrapping_add(800), SeqCst); Sleep(60); clip_set(o); }
    if enter && prev != 0 && prev != gW && IsWindow(prev) != 0 { Sleep(120); SetForegroundWindow(prev); }
    true
}
pub unsafe fn proc_path_of(h: HWND) -> String {
    let mut pid = 0u32; GetWindowThreadProcessId(h, &mut pid); let hp = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid); if hp == 0 { return String::new(); }
    let mut b = [0u16; 600]; let mut n = 600u32; let ok = QueryFullProcessImageNameW(hp, 0, b.as_mut_ptr(), &mut n); CloseHandle(hp); if ok == 0 { return String::new(); }
    String::from_utf16_lossy(&b[..n as usize])
}
pub unsafe fn proc_name_of(h: HWND) -> String {
    let mut pid = 0u32; GetWindowThreadProcessId(h, &mut pid); let hp = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid); if hp == 0 { return String::new(); }
    let mut b = [0u16; 400]; let mut n = 400u32; let ok = QueryFullProcessImageNameW(hp, 0, b.as_mut_ptr(), &mut n); CloseHandle(hp); if ok == 0 { return String::new(); }
    let s = String::from_utf16_lossy(&b[..n as usize]); s.rsplit('\\').next().unwrap_or("").to_string()
}
pub unsafe fn nf_sent(ok: bool) {
    gNfSending = 0; if ok { gNfSentT = now(); gNfReply = 0; if gFocus == addr_of_mut!(edNf) { gFocus = null_mut(); } } else { gNfFail = 1; gNfSentT = 0; }
    kick();
}
pub unsafe fn nf_deactivated() { if gNfReply != 0 && edNf.n() == 0 && gNfSending == 0 { gNfReply = 0; if gFocus == addr_of_mut!(edNf) { gFocus = null_mut(); } kick(); } }
pub unsafe fn nf_escape() -> bool { if gFocus == addr_of_mut!(edNf) || gNfReply != 0 { gNfReply = 0; gFocus = null_mut(); kick(); return true; } false }

// ---------- drawing ----------
pub fn ease_out(t: f32) -> f32 { let t = c01(t); 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t) }
pub fn back_out(t: f32) -> f32 { let t = c01(t); let c1 = 1.70158 * 1.15; let c3 = c1 + 1.0; 1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2) }
/// soft light band that runs across a shape (call inside a clip)
pub unsafe fn nf_shimmer(x: f32, y: f32, w: f32, h: f32, p: f32, a: u32) {
    if p <= 0.0 || p >= 1.0 { return; } let cx = x - 120.0 + (w + 240.0) * ease_out(p); let k = h * 0.55; let hw = 70.0f32;
    for half in 0..2 { let (x0, x1, c0, c1) = if half == 0 { (cx - hw, cx, 0u32, a << 24 | 0xFFFFFF) } else { (cx, cx + hw, a << 24 | 0xFFFFFF, 0u32) };
        let pts = [pf(x0 + k, y), pf(x1 + k, y), pf(x1 - k, y + h), pf(x0 - k, y + h)]; let mut path = null_mut(); GdipCreatePath(FillModeAlternate, &mut path); GdipAddPathPolygon(path, pts.as_ptr(), 4);
        let pa = PointF { X: x0, Y: y }; let pb = PointF { X: x1 + 0.01, Y: y }; let mut lg = null_mut();
        if GdipCreateLineBrush(&pa, &pb, AC(c0), AC(c1), WrapModeTileFlipXY, &mut lg) == 0 { GdipFillPath(G, lg as *mut GpBrush, path); GdipDeleteBrush(lg as *mut GpBrush); } GdipDeletePath(path); }
}
/// a light that runs around a rounded frame (dashed pen with a moving offset)
pub unsafe fn run_frame(x: f32, y: f32, w: f32, h: f32, r: f32, base: ARGB, hi: ARGB, pw: f32, phase: f32) {
    stroke_rr(x, y, w, h, r, base, pw);
    let p = rr_path(x, y, w, h, r); let per = 2.0 * (w + h) - (8.0 - 2.0 * std::f32::consts::PI) * r.min(w / 2.0).min(h / 2.0); let seg = per * 0.22 / pw;
    let mut pen = null_mut(); GdipCreatePen1(AC(hi), pw, UnitPixel, &mut pen); GdipSetPenStartCap(pen, LineCapRound); GdipSetPenEndCap(pen, LineCapRound);
    let dash = [seg, (per / pw) - seg]; GdipSetPenDashArray(pen, dash.as_ptr(), 2); GdipSetPenDashOffset(pen, -(phase.fract()) * per / pw);
    GdipDrawPath(G, pen, p); GdipDeletePen(pen); GdipDeletePath(p);
}
pub unsafe fn img_circle(b: *mut GpBitmap, cx: f32, cy: f32, r: f32) { let gs = save_g(); let mut p = null_mut(); GdipCreatePath(FillModeAlternate, &mut p); GdipAddPathEllipse(p, cx - r, cy - r, 2.0 * r, 2.0 * r); GdipSetClipPath(G, p, CombineModeIntersect); GdipDeletePath(p); image_rr(b, cx - r, cy - r, 2.0 * r, 2.0 * r, 0.0); rest_g(gs); }
unsafe fn nf_app_icon(it: &NfItem, x: f32, y: f32, s: f32, r: f32) {
    if it.kind != 0 { ai_tile_any(it.kind - 1, x, y, s, r); return; }
    if !it.icon.is_null() { image_rr(it.icon, x, y, s, s, r); return; }
    fill_grad_rr(x, y, s, s, r, 0xFF6A6A78, 0xFF26262E); let (cx, cy, k) = (x + s / 2.0, y + s / 2.0, s / 46.0);
    { let mut p = null_mut(); GdipCreatePath(FillModeAlternate, &mut p); GdipAddPathArc(p, cx - 10.0 * k, cy - 13.0 * k, 20.0 * k, 20.0 * k, 180.0, 180.0); GdipAddPathLine(p, cx + 10.0 * k, cy - 3.0 * k, cx + 13.0 * k, cy + 7.0 * k); GdipAddPathLine(p, cx - 13.0 * k, cy + 7.0 * k, cx - 10.0 * k, cy - 3.0 * k); GdipClosePathFigure(p); fill_path(p, 0xFFFFFFFF); GdipDeletePath(p); }
    circle(cx, cy + 10.5 * k, 3.2 * k, 0xFFFFFFFF);
}
/// accent colour of an app icon: average of its vivid pixels (used for the glow, tint, sparks and the time line)
pub fn px_accent(p: &(i32, i32, Vec<u8>)) -> u32 {
    let (mut r, mut g, mut b, mut wsum) = (0f32, 0f32, 0f32, 0f32);
    for c in p.2.chunks(4) { let a = c[3] as f32 / 255.0; if a < 0.5 { continue; } let (bb, gg, rr) = (c[0] as f32 / a, c[1] as f32 / a, c[2] as f32 / a);
        let mx = rr.max(gg).max(bb); let mn = rr.min(gg).min(bb); let sat = if mx > 0.0 { (mx - mn) / mx } else { 0.0 }; let wt = sat * sat * (mx / 255.0) + 0.002; r += rr * wt; g += gg * wt; b += bb * wt; wsum += wt; }
    if wsum <= 0.0 { return 0xFF9A9AA8; } let (mut r, mut g, mut b) = (r / wsum, g / wsum, b / wsum); let mx = r.max(g).max(b).max(1.0); if mx < 200.0 { let k = 200.0 / mx; r *= k; g *= k; b *= k; }
    0xFF000000 | ((r.min(255.0) as u32) << 16) | ((g.min(255.0) as u32) << 8) | (b.min(255.0) as u32)
}
pub unsafe fn nf_acc() -> u32 { gNfCur.as_ref().map(|i| i.acc).unwrap_or(0xFFFFFFFF) }
fn with_a(c: u32, a: f32) -> u32 { (c & 0xFFFFFF) | (((a.clamp(0.0, 1.0) * 255.0) as u32) << 24) }
/// soft coloured light around the island while a card shows (drawn under the island)
pub unsafe fn nf_glow(x: f32, y: f32, w: f32, h: f32, r: f32) {
    let k = c01(spNf.x); if k < 0.02 || gNfCur.is_none() || gOpen != 0 { return; }
    let t = if gNfT0 != 0 { now().wrapping_sub(gNfT0) as f32 } else { 0.0 }; let acc = nf_acc();
    let burst = (-t / 650.0).exp(); let breathe = 0.5 + 0.5 * (t / 900.0).sin();
    let it = k * (0.28 + 0.12 * breathe + 0.6 * burst);
    for i in 1..=6 { let f = i as f32; let a = it * 0.22 * (1.0 - f / 7.0); stroke_rr(x - f * 2.2, y - f * 2.2, w + f * 4.4, h + f * 4.4, r + f * 2.2, with_a(acc, a), 2.4); }
    gSysAnim = 1;
}
pub unsafe fn nf_draw(x: f32, y: f32, w: f32, h: f32) {
    let Some(it) = gNfCur.as_ref() else { return; }; if w < 250.0 { return; }
    let n = now(); let t = if gNfT0 != 0 { n.wrapping_sub(gNfT0) as f32 } else { 0.0 }; let a0 = gA; gSysAnim = 1; let acc = it.acc;
    // the app's colour washes in from the left, then settles
    { let p = ease_out(t / 700.0); let a = 0.10 + 0.22 * (-t / 900.0).exp(); fill_grad_rr(x - 40.0 + 40.0 * p, y, w * 0.75, h, 0.0, with_a(acc, a * p), 0x00000000); }
    nf_shimmer(x, y, w, h, t / 1100.0, 0x30);
    let s = 46.0f32; let (ix, iy) = (x + 18.0, y + (h - s) / 2.0); let (icx, icy) = (ix + s / 2.0, iy + s / 2.0);
    reg(ID_NF_CARD, ix - 6.0, iy - 6.0, s + 12.0, s + 12.0);   // the icon opens the app; the rest of the island opens the panel
    // halo behind the icon (breathes slowly)
    { let p = c01(t / 400.0); let br = 0.5 + 0.5 * (t / 700.0).sin(); for k in 0..3 { let kf = k as f32; gA = a0 * p * (0.16 - kf * 0.045) * (0.8 + 0.4 * br); circle(icx, icy, s / 2.0 + 5.0 + kf * 5.0, acc); } gA = a0; }
    // two ring waves + sparks flying out
    for (k, d0) in [(0, 0.0f32), (1, 180.0)] { let p = (t - d0) / 950.0; if p > 0.0 && p < 1.0 { gA = a0 * (1.0 - p) * if k == 0 { 0.8 } else { 0.5 }; ring(icx, icy, s / 2.0 + 3.0 + 30.0 * ease_out(p), lerpc(acc, 0xFFFFFFFF, 0.35), 2.2 * (1.0 - p) + 0.5); } }
    { let p = (t - 120.0) / 900.0; if p > 0.0 && p < 1.0 { let e = ease_out(p); for k in 0..12 { let ang = k as f32 * 0.5236 + 0.3 * ((k * 7) as f32).sin(); let dist = s / 2.0 + 4.0 + (26.0 + 10.0 * ((k * 3) as f32).cos().abs()) * e;
        gA = a0 * (1.0 - p) * 0.95; circle(icx + ang.cos() * dist, icy + ang.sin() * dist * 0.8, 2.2 * (1.0 - p) + 0.7, if k % 2 == 0 { 0xFFFFFFFF } else { lerpc(acc, 0xFFFFFFFF, 0.25) }); } } gA = a0; }
    // icon: drops in, overshoots, wobbles a little
    { let e = back_out(t / 520.0); let wob = 12.0 * (-t / 260.0).exp() * (t / 55.0).sin(); let gs = save_g();
      GdipTranslateWorldTransform(G, icx, icy, MatrixOrderPrepend); GdipRotateWorldTransform(G, wob, MatrixOrderPrepend); let sc = (0.35 + 0.65 * e).max(0.01); GdipScaleWorldTransform(G, sc, sc, MatrixOrderPrepend); GdipTranslateWorldTransform(G, -icx, -icy, MatrixOrderPrepend);
      gA = a0 * c01(t / 140.0);
      if !it.avatar.is_null() { img_circle(it.avatar, icx, icy, s / 2.0); let bs = 20.0; circle(ix + s - bs / 2.0 + 1.0, iy + s - bs / 2.0 + 1.0, bs / 2.0 + 2.0, 0xFF000000); nf_app_icon(it, ix + s - bs + 1.0, iy + s - bs + 1.0, bs, 6.0); }
      else { nf_app_icon(it, ix, iy, s, 13.0); }
      if it.kind != 0 { let p = c01((t - 260.0) / 520.0); if p > 0.0 { let (bx, by) = (ix + s - 6.0, iy + s - 6.0); circle(bx, by, 10.0, 0xFF000000); circle(bx, by, 8.5 * back_out(p), 0xFF30D158); let sa = gA; gA = sa * c01((t - 420.0) / 300.0); ic_check(bx, by, 9.0, 0xFFFFFFFF); gA = sa; } }
      rest_g(gs); gA = a0; }
    if !gNfQ.is_empty() { let lb = cf!("+%d", gNfQ.len() as i32); let bw = 14.0 + txt_w(&lb, 10.0, 1); let p = back_out((t - 300.0) / 400.0); gA = a0 * c01(p); fill_rr(ix - 6.0, iy - 6.0, bw * p.max(0.2), 18.0, 9.0, 0xFFFFFFFF); txt(&lb, ix - 6.0, iy - 6.0, bw, 18.0, 10.0, 1, 0xFF000000, 1, 1, 1); gA = a0; }
    // text glides in from the right, one line after another
    let tx = x + 78.0; let tw = w - 78.0 - 18.0; let hov = c01(spHover.x);
    let st = |d0: f32| -> (f32, f32) { let p = ease_out((t - d0) / 460.0); (p, (1.0 - p) * 18.0) };
    let (p1, o1) = st(90.0); let (p2, o2) = st(190.0); let (p3, _) = st(260.0);
    let meta: WS = { let mut m = it.app.clone(); if !it.sub.is_empty() && it.kind == 0 { m.extend(" \u{00B7} ".encode_utf16()); m.extend(it.sub.iter().copied().take(28)); } m };
    let mw = txt_w(&meta, 11.0, 0).min(tw * 0.45) + 4.0;
    gA = a0 * p1; txt(&it.title, tx + o1, y + 15.0, tw - mw - 8.0, 20.0, 13.5, 1, C_TXT, 0, 1, 1);
    gA = a0 * p3 * (1.0 - hov); txt(&meta, x + w - 18.0 - mw, y + 16.0, mw, 18.0, 11.0, 0, lerpc(C_TXT3, acc, 0.35), 2, 1, 1);
    gA = a0 * p2; txt(&it.body, tx + o2, y + 35.0, tw, 34.0, 12.5, 0, C_TXT2, 0, 0, 0);
    gA = a0;
    if hov > 0.02 { gA = a0 * hov; let cx = x + w - 30.0; let cy = y + 24.0; let hc = reg(ID_NF_CLOSE, cx - 13.0, cy - 13.0, 26.0, 26.0); circle(cx, cy, 12.0 * (0.7 + 0.3 * hov), if hc { C_CARD3 } else { C_CARD2 }); ic_x(cx, cy, 8.0, C_TXT); gA = a0; }
    // time left: a coloured line with a bright head
    if gNfT0 != 0 && gInside == 0 { let tot = if gNfQ.is_empty() { 7000.0 } else { 4200.0 }; let left = c01(gNfUntil.wrapping_sub(n) as i32 as f32 / tot); let lw = (w - 64.0) * left * ease_out(t / 500.0);
        gA = a0 * 0.85; fill_grad_rr(x + 32.0, y + h - 5.5, lw, 2.5, 1.25, with_a(acc, 0.25), with_a(lerpc(acc, 0xFFFFFFFF, 0.3), 0.9)); if lw > 4.0 { circle(x + 32.0 + lw, y + h - 4.25, 2.2, with_a(lerpc(acc, 0xFFFFFFFF, 0.5), 1.0)); } gA = a0; }
}

// ---------- settings rows (Settings tab) ----------
pub const ID_NF_SPREV: i32 = 774; pub const ID_NF_SNEXT: i32 = 775; pub const ID_NF_SPLAY: i32 = 776; pub const ID_NF_VOL: i32 = 777;
pub unsafe fn nf_settings(y: f32) {
    txt(WL("NOTIFICATIONS", "УВЕДОМЛЕНИЯ", "通知"), 26.0, y, 400.0, 18.0, 10.5, 1, C_TXT3, 0, 1, 1);
    let ry = y + 19.0; let rh = 32.0f32;
    toggle(ID_TOG_NF, 24.0, ry, 196.0, rh, WL("In the island", "В островке", "在灵动岛中"), spTog[7].x);
    let a0 = gA; if optNf == 0 { gA = a0 * 0.45; }
    toggle(ID_TOG_NFH, 226.0, ry, 200.0, rh, WL("Hide banners", "Прятать баннеры", "隐藏横幅"), spTog[8].x);
    // sound: ‹ name ›  (a click on the name plays it)
    { let (sx, sw) = (432.0f32, 150.0f32); fill_rr(sx, ry, sw, rh, 12.0, C_CARD);
      for (id, bx, left) in [(ID_NF_SPREV, sx, true), (ID_NF_SNEXT, sx + sw - 28.0, false)] { reg(id, bx, ry, 28.0, rh); let t = hv(id); let c = lerpc(C_TXT2, C_TXT, t); let cx = bx + 14.0; let cy = ry + rh / 2.0; let d = if left { 1.0 } else { -1.0 };
          line(cx + 2.5 * d, cy - 5.0, cx - 2.5 * d, cy, c, 1.8); line(cx - 2.5 * d, cy, cx + 2.5 * d, cy + 5.0, c, 1.8); }
      reg(ID_NF_SPLAY, sx + 28.0, ry, sw - 56.0, rh); let t = hv(ID_NF_SPLAY); let pl = now().wrapping_sub(gNfSndT) < 600; if pl { gSysAnim = 1; }
      txt(nf_sound_name(gNfSound), sx + 28.0, ry, sw - 56.0, rh, 12.0, 1, lerpc(C_TXT, 0xFFFFFFFF, t), 1, 1, 1);
      if pl { let p = now().wrapping_sub(gNfSndT) as f32 / 600.0; let sa = gA; gA = sa * (1.0 - p); stroke_rr(sx + 0.5, ry + 0.5, sw - 1.0, rh - 1.0, 12.0, 0xC0FFFFFF, 1.4); gA = sa; } }
    // volume
    { let vx = 588.0f32; fill_rr(vx, ry, 108.0, rh, 12.0, C_CARD); let cy = ry + rh / 2.0; if gNfVol < 0.02 || gNfSound == 0 { ic_speaker_mute(vx + 15.0, cy, 11.0, C_TXT2); } else { ic_speaker(vx + 15.0, cy, 11.0, C_TXT2); }
      draw_slider(ID_NF_VOL, vx + 32.0, cy, 64.0, gNfVol, 0); }
    gA = a0;
}
pub static mut gNfSndT: u32 = 0;
pub unsafe fn nf_sound_click(id: i32) -> bool {
    if id == ID_NF_SPREV || id == ID_NF_SNEXT { gNfSound = (gNfSound + if id == ID_NF_SNEXT { 1 } else { 12 }) % 13; save_settings(); gNfSndT = now(); nf_play(gNfSound, gNfVol); kick(); return true; }
    if id == ID_NF_SPLAY { gNfSndT = now(); nf_play(gNfSound, gNfVol); kick(); return true; }
    false
}
pub unsafe fn nf_toggle(id: i32) -> bool {
    if id == ID_TOG_NF { optNf = (optNf == 0) as i32; if optNf == 0 { gNfQ.clear(); nf_close(); } save_settings(); nf_dnd_apply(); kick(); return true; }
    if id == ID_TOG_NFH { if optNf != 0 { optNfHide = (optNfHide == 0) as i32; save_settings(); nf_dnd_apply();
        // Windows lets only its own Settings switch an app's banner off ("Show notification banners"); the toast still
        // reaches the notification store, so CapyOS keeps showing it in the island. Open that page with a hint.
        if optNfHide != 0 { shell_open("ms-settings:notifications", None); set_open(0);
            toast(&w(WL("In Windows Settings turn off \"Show notification banners\" for ChatGPT, Claude, Telegram…", "В Параметрах выключи «Показывать баннеры» у ChatGPT, Claude, Telegram…", "在设置中关闭横幅")), 0); gToastUntil = now().wrapping_add(7000); }
        kick(); } return true; }
    false
}
/// dev: a fake notification (with a reply box) to check the card
pub unsafe fn nf_test(kind: i32) {
    let it = NfItem { kind, nid: 0, aumid: "CapyOS.Test".into(), app: w(if kind == 1 { "Claude" } else if kind == 2 { "ChatGPT" } else { "Telegram" }), sub: WS::new(),
        title: w(if kind == 1 { "Claude закончил: код готов" } else if kind == 2 { "ChatGPT: фото готово" } else { "Мама" }),
        body: w(if kind == 1 { "Напиши парсер логов на Rust с фильтром по дате" } else if kind == 2 { "Нарисуй капибару в стиле аниме на закате" } else { "Ты сегодня придёшь на ужин? Я приготовила твой любимый пирог 🙂" }),
        icon: null_mut(), avatar: null_mut(), launch: String::new(), proto: false, input: if kind == 0 { "fastReply".into() } else { String::new() }, reply_args: String::new(), mode: 0, task: 0, acc: if kind == 1 { 0xFFE8916F } else if kind == 2 { 0xFF3FD3A6 } else { 0xFF2AA3E0 } };
    let mut it = it; if kind == 0 { let (_, px) = app_info("TelegramMessengerLLP.TelegramDesktop_t4vj0pshhgkwm!Telegram.TelegramDesktop.Store"); if let Some(p) = px { it.icon = bmp_from_px(&p); it.acc = px_accent(&p); } }
    nf_push(Box::new(it));
}

// ---------- Windows "Do not disturb" while banners are hidden ----------
// Removing a toast after it arrived is too late for the banner, so CapyOS switches Windows to "Do not disturb (alarms only)":
// toasts then go silently to the notification store, CapyOS still reads them there. The user's previous mode is restored.
unsafe fn qh_obj() -> *mut c_void {
    use windows_sys::Win32::System::Com::*; let clsid = GUID { data1: 0xf53321fa, data2: 0x34f8, data3: 0x4b7f, data4: [0xb9, 0xa3, 0x36, 0x18, 0x77, 0xcb, 0x94, 0xcf] };
    let iid = GUID { data1: 0x6bff4732, data2: 0x81ec, data3: 0x4ffb, data4: [0xae, 0x67, 0xb6, 0xc1, 0xbc, 0x29, 0x63, 0x1f] };
    let mut p: *mut c_void = null_mut(); if CoCreateInstance(&clsid, null_mut(), CLSCTX_INPROC_SERVER | CLSCTX_LOCAL_SERVER, &iid, &mut p) != 0 { return null_mut(); } p
}
pub unsafe fn qh_get() -> Option<String> {
    let p = qh_obj(); if p.is_null() { return None; } let vt = *(p as *mut *mut usize);
    let get: unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> i32 = std::mem::transmute(*vt.add(3)); let mut s: *mut u16 = null_mut(); let hr = get(p, &mut s);
    let r = if hr == 0 && !s.is_null() { let v = String::from_utf16_lossy(&from_pw(s)); windows_sys::Win32::System::Com::CoTaskMemFree(s as *const c_void); Some(v) } else { None };
    com_release(p); r
}
pub unsafe fn qh_set(id: &str) -> bool {
    let p = qh_obj(); if p.is_null() { return false; } let vt = *(p as *mut *mut usize);
    let put: unsafe extern "system" fn(*mut c_void, *const u16) -> i32 = std::mem::transmute(*vt.add(4)); let z = zs(id); let hr = put(p, z.as_ptr()); com_release(p); hr == 0
}
pub const QH_ALARMS: &str = "Microsoft.QuietHoursProfile.AlarmsOnly";
pub static mut gDndOn: bool = false;
/// keep Windows' quiet mode in step with the setting (call on start, on toggle, on exit with leaving = true)
pub unsafe fn nf_dnd_apply() { nf_dnd_sync(false); }
pub unsafe fn nf_dnd_sync(leaving: bool) {
    if cmd_has("--offscreen") { return; }
    let k = open_key(); let want = false && !leaving && optNf != 0 && optNfHide != 0;
    let mut prev = vec![0u16; 128]; let mut n = 256u32; let pn = zs("NotifPrevQuiet");
    let has_prev = RegQueryValueExW(k, pn.as_ptr(), null_mut(), null_mut(), prev.as_mut_ptr() as *mut u8, &mut n) == 0;
    let prev_s = if has_prev { String::from_utf16_lossy(cut0(&prev)) } else { String::new() };
    if want {
        let cur = qh_get().unwrap_or_default();
        if !has_prev && cur != QH_ALARMS { let v = zs(if cur.is_empty() { "Microsoft.QuietHoursProfile.Unrestricted" } else { &cur }); RegSetValueExW(k, pn.as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, (v.len() * 2) as u32); }
        if cur != QH_ALARMS { gDndOn = qh_set(QH_ALARMS); nf_log(&format!("dnd on {}", gDndOn)); } else { gDndOn = true; }
    } else if has_prev {
        // put back what the user had (also after a crash: the saved mode is restored on the next start)
        if qh_get().as_deref() == Some(QH_ALARMS) { qh_set(&prev_s); } RegDeleteValueW(k, pn.as_ptr()); gDndOn = false; nf_log("dnd restored");
    }
    RegCloseKey(k);
}
