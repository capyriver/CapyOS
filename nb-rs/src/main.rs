//! NotchBar 4 (Rust) — stage 2: desktop scene on the desktop layer, fed by native media sessions.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod calc;
mod clip;
mod content;
mod editor;
mod i18n;
mod input;
mod island;
mod media;
mod net;
mod panel;
mod play;
mod settings;
mod spotify;
mod search;
mod sysctl;
mod stage;
mod winlist;

use std::cell::RefCell;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};
use windows::core::{w, Result};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW};
use windows::Win32::UI::WindowsAndMessaging::*;

const WM_TRAY: u32 = WM_APP + 1;
const ID_EXIT: usize = 1;
const TIMER_PUMP: usize = 1;

/// From the media thread to the window thread.
enum Update {
    Track(Option<media::Track>),
    Cover(Vec<u8>),
    Apps(Vec<media::App>),
    /// (generation, ready-to-post JSON for the scene)
    Page(u64, String),
}

struct App {
    hwnd: HWND,
    island: Option<island::Island>,
    panel: Option<panel::Panel>,
    ai: Option<ai::Ai>,
    stage: Option<stage::Stage>,
    page_rx: Receiver<stage::PageMsg>,
    upd_rx: Receiver<Update>,
    cmd_tx: Sender<media::Cmd>,
    track: Option<media::Track>,
    apps: Vec<media::App>,
    art: String,
    ready: bool,
    show_at: Option<Instant>,
    last_state: String,
    last_state_at: Instant,
    cfg: settings::Settings,
    tip: String,
    gen: u64,
    content_key: String,
    page_cache: Vec<String>,
    upd_tx: Sender<Update>,
    ptr: (i32, i32),
}

thread_local! { static APP: RefCell<Option<App>> = RefCell::new(None); }

/// --dev log in %TEMP%\nb_rs.log
pub fn log(s: &str) {
    if !std::env::args().any(|a| a == "--dev") { return; }
    let _ = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("nb_rs.log")).and_then(|mut f| { use std::io::Write; writeln!(f, "{s}") });
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--media") {
        media_probe(args.iter().position(|a| a == "--secs").and_then(|i| args.get(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(10));
        return;
    }
    if let Err(e) = run(&args) {
        eprintln!("NotchBar: {e}");
    }
}

fn media_probe(secs: u64) {
    unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); }
    let m = match media::Media::new() { Ok(m) => m, Err(e) => { println!("media: {e}"); return; } };
    for a in m.apps().unwrap_or_default() { println!("app: {} ({})", a.name, a.id); }
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(secs) {
        match m.track("") {
            Ok(Some(t)) => println!("{:>5}ms | {} — {} | {} | {}/{} ms", t0.elapsed().as_millis(), t.title, t.artist, if t.playing { "playing" } else { "paused" }, t.pos_ms, t.dur_ms),
            Ok(None) => println!("nothing playing"),
            Err(e) => println!("media error: {e}"),
        }
        std::thread::sleep(Duration::from_millis(1000));
    }
}

fn run(args: &[String]) -> Result<()> {
    unsafe {
        let _m = CreateMutexW(None, true, if args.iter().any(|a| a == "--dev") { w!("NotchBarRsSingleInstanceDev") } else { w!("NotchBarRsSingleInstance") })?; // test runs never clash with the real one
        if GetLastError() == ERROR_ALREADY_EXISTS { return Ok(()); }
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let cfg = settings::Settings::load();
        let inst = GetModuleHandleW(None)?;
        let wc = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst.into(), lpszClassName: w!("NotchBarRs"), ..Default::default() };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), w!("NotchBarRs"), w!("NotchBar"), WS_OVERLAPPED, 0, 0, 0, 0, None, None, inst, None)?;

        let mut nid = tray_data(hwnd);
        nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY;
        nid.hIcon = LoadIconW(None, IDI_APPLICATION)?;
        set_tip(&mut nid, "NotchBar");
        if !args.iter().any(|a| a == "--offscreen") { let _ = Shell_NotifyIconW(NIM_ADD, &nid); }

        let island = if args.iter().any(|a| a == "--offscreen") { None } else { match island::Island::create(hwnd) { Ok(i) => Some(i), Err(e) => { eprintln!("island: {e}"); None } } };
        let mut island = island;
        if let Some(i) = island.as_mut() { i.mode = cfg.island_mode; }
        let mut panel = match panel::Panel::create(hwnd) { Ok(p) => Some(p), Err(e) => { eprintln!("panel: {e}"); None } };
        if let Some(p) = panel.as_mut() { // the saved settings, not the defaults
            p.view.lang = cfg.ui_language; p.view.island_mode = cfg.island_mode; p.view.wall_mode = cfg.wall_mode; p.view.edge_mode = cfg.edge_mode; p.view.edge_color = cfg.edge_color;
        }
        let _ = windows::Win32::UI::Input::KeyboardAndMouse::RegisterHotKey(hwnd, 1, windows::Win32::UI::Input::KeyboardAndMouse::MOD_CONTROL | windows::Win32::UI::Input::KeyboardAndMouse::MOD_ALT, 'N' as u32);
        let (page_tx, page_rx) = mpsc::channel();
        let preview = args.iter().position(|a| a == "--stage-window" || a == "--offscreen").map(|_| (1600, 900)); // tests never touch the real desktop
        let stage = match stage::Stage::create(preview, page_tx) {
            Ok(s) => Some(s),
            Err(e) => { eprintln!("desktop scene: {e}"); None }
        };

        let (upd_tx, upd_rx) = mpsc::channel();
        let upd_tx2 = upd_tx.clone();
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let pick = cfg.media_pick.clone();
        std::thread::spawn(move || media_loop(pick, upd_tx, cmd_rx));

        APP.with(|a| *a.borrow_mut() = Some(App {
            hwnd, island, panel, stage, page_rx, upd_rx, cmd_tx, track: None, apps: vec![], art: String::new(), ready: false, show_at: None,
            last_state: String::new(), last_state_at: Instant::now(), cfg, tip: String::new(),
            gen: 0, content_key: String::new(), page_cache: vec![], upd_tx: upd_tx2, ptr: (-99999, -99999), ai: None,
        }));
        APP.with(|a| if let Some(app) = a.borrow().as_ref() { if let Some(st) = &app.stage { input::start(hwnd, st.origin); } });
        SetTimer(hwnd, TIMER_PUMP, 16, None);
        let _ = windows::Win32::System::DataExchange::AddClipboardFormatListener(hwnd);
        if args.iter().any(|a| a == "--spa-test") { spotify::connect(); }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = Shell_NotifyIconW(NIM_DELETE, &tray_data(hwnd));
    }
    Ok(())
}

/// Follows the player; the cover is read on every track change and again for a few seconds,
/// because players update it after the title (and must never show the previous track's picture).
fn media_loop(pick: String, tx: Sender<Update>, rx: Receiver<media::Cmd>) {
    unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); }
    let Ok(m) = media::Media::new() else { return };
    let (mut key, mut cover, mut prev_cover) = (String::new(), Vec::<u8>::new(), Vec::<u8>::new());
    let mut cover_tries = 0;
    let mut same: Option<Vec<u8>> = None;
    let mut apps_sent: Vec<media::App> = vec![];
    let mut tick = 0u32;
    loop {
        let mut acted = false;
        while let Ok(c) = rx.try_recv() { let _ = m.send(&pick, c); acted = true; }
        let t = m.track(&pick).ok().flatten();
        let k = t.as_ref().map(|t| t.key()).unwrap_or_default();
        if k != key { key = k; cover_tries = 12; prev_cover = cover.clone(); same = None; }
        if cover_tries > 0 {
            cover_tries -= 1;
            if let Ok(Some(c)) = m.cover(&pick) {
                if c != cover && c != prev_cover { cover = c.clone(); cover_tries = 0; let _ = tx.send(Update::Cover(c)); same = None; }
                else { same = Some(c); }
            }
            if cover_tries == 0 { if let Some(c) = same.take() { cover = c.clone(); let _ = tx.send(Update::Cover(c)); } }
        }
        let _ = tx.send(Update::Track(t));
        if tick % 4 == 0 {
            let apps = m.apps().unwrap_or_default();
            if apps != apps_sent { apps_sent = apps.clone(); let _ = tx.send(Update::Apps(apps)); }
        }
        tick += 1;
        std::thread::sleep(Duration::from_millis(if acted || cover_tries > 0 { 250 } else { 500 }));
    }
}

const LANG_CODES: [&str; 15] = ["en", "ru", "zh", "kk", "be", "uz", "de", "fr", "es", "it", "pt", "tr", "pl", "ja", "ko"];

fn svc_key(id: &str) -> &'static str {
    let l = id.to_ascii_lowercase();
    if l.contains("spotify") { "spotify" } else if l.contains("cinhimbnkk") { "ytm" } else if l.contains("applemusic") || l.contains("appleinc") { "apple" } else if l.contains("amazon") { "amazon" } else { "" }
}

impl App {
    fn state_json(&self) -> String {
        let t = self.track.clone().unwrap_or_default();
        let sessions: Vec<String> = self.apps.iter().map(|a| format!("[{},{},{}]", stage::js(&a.name), stage::js(svc_key(&a.id)), (a.id == t.app) as i32)).collect();
        let mut svcs: Vec<&str> = self.apps.iter().map(|a| svc_key(&a.id)).filter(|k| !k.is_empty()).collect();
        svcs.dedup();
        format!(
            "{{\"type\":\"state\",\"track\":{},\"artist\":{},\"album\":{},\"playing\":{},\"pos\":{},\"dur\":{},\"shuffle\":{},\"repeat\":{},\"mute\":0,\"accent\":\"#{:06x}\",\"mode\":{},\"file\":\"\",\"lang\":{},\"carousel\":0,\"hideList\":0,\"svc\":{},\"svcs\":{},\"sessions\":[{}],\"pick\":-1,\"spapi\":{}",
            stage::js(&t.title), stage::js(&t.artist), stage::js(&t.album), t.playing, t.pos_ms.max(0), t.dur_ms,
            t.shuffle.map(|b| b as i32).unwrap_or(-1), t.repeat, self.accent_hex(), self.cfg.wall_mode,
            stage::js(LANG_CODES.get(self.cfg.ui_language as usize).copied().unwrap_or("en")),
            stage::js(svc_key(&t.app)), stage::js(&svcs.join(",")), sessions.join(","), spotify::state()
        )
    }

    fn accent_hex(&self) -> u32 {
        if self.cfg.edge_mode == 2 { return self.cfg.edge_color; }
        let (r, g, b) = self.island.as_ref().map(|i| i.accent).unwrap_or((0.91, 0.2, 0.31));
        ((r * 255.0) as u32) << 16 | ((g * 255.0) as u32) << 8 | (b * 255.0) as u32
    }

    fn panel_act(&mut self, a: panel::Act) {
        use panel::Act::*;
        match a {
            Prev => { let _ = self.cmd_tx.send(media::Cmd::Prev); }
            PlayPause => { let _ = self.cmd_tx.send(media::Cmd::PlayPause); }
            Next => { let _ = self.cmd_tx.send(media::Cmd::Next); }
            Seek(ms) => { let _ = self.cmd_tx.send(media::Cmd::Seek(ms)); }
            Lang(l) => { self.cfg.ui_language = l; settings::set_dword("UILanguage", l); }
            Island(m) => { self.cfg.island_mode = m; settings::set_dword("IslandMode", m); if let Some(i) = self.island.as_mut() { i.mode = m; i.animating = true; } }
            WallOn(on) => { if let Some(st) = &self.stage { st.show(on); } }
            WallMode(m) => { self.cfg.wall_mode = m; settings::set_dword("WallMode", m); }
            EdgeMode(m) => { self.cfg.edge_mode = m; settings::set_dword("EdgeMode", m); }
            EdgeColor(c) => { self.cfg.edge_color = c; self.cfg.edge_mode = 2; settings::set_dword("EdgeColor", c); settings::set_dword("EdgeMode", 2); }
            Sys(i) => { if let Some(p) = self.panel.as_mut() { p.close(); } sysctl::action(i); }
            Volume(v) => sysctl::set_volume(v),
            Mute => sysctl::toggle_mute(),
            Close => { if let Some(p) = self.panel.as_mut() { p.close(); } }
            Activate(h) => { if let Some(p) = self.panel.as_mut() { p.close(); } winlist::activate(h); }
            OpenUrl(u) => { if let Some(p) = self.panel.as_mut() { p.close(); } play::open(&u); }
            AiCmd(c) => { if let Some(a) = self.ai.as_mut() { a.cmd(c); if c == 2 { if let Some(p) = self.panel.as_mut() { p.close(); } } } }
            PlayTrack(title, artist) => { let svc = self.track.as_ref().map(|t| svc_key(&t.app)).unwrap_or(""); play::play(svc, &title, &artist, false); }
        }
        self.last_state.clear();
    }

    fn send_state(&mut self, with_art: bool) {
        if !self.ready { return; }
        let Some(st) = &self.stage else { return };
        let base = self.state_json();
        // positions move every tick: compare without them, but refresh at least once a second
        let sig = base.split("\"pos\"").next().unwrap_or("").to_string() + &base[base.find("\"dur\"").unwrap_or(0)..];
        if !with_art && sig == self.last_state && self.last_state_at.elapsed() < Duration::from_millis(1000) { return; }
        self.last_state = sig;
        self.last_state_at = Instant::now();
        let json = if with_art { format!("{base},\"art\":{}}}", stage::js(&self.art)) } else { base + "}" };
        st.post(&json);
    }

    fn pump(&mut self) {
        while let Ok(m) = self.page_rx.try_recv() {
            match m {
                stage::PageMsg::Ready => {
                    self.ready = true; self.show_at = Some(Instant::now() + Duration::from_millis(300)); self.send_state(true);
                    input::ENABLED.store(true, std::sync::atomic::Ordering::Relaxed);
                    if let Some(st) = &self.stage { for j in &self.page_cache { st.post(j); } }
                }
                stage::PageMsg::Rects(r) => input::set_rects(&r),
                stage::PageMsg::Other(o) => { if std::env::args().any(|x| x == "--dev") { let _ = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("nb_rs.log")).and_then(|mut f| { use std::io::Write; writeln!(f, "page: {o}") }); } }
                stage::PageMsg::Action(a, arg) => self.action(&a, &arg),
                _ => {}
            }
        }
        let mut art_changed = false;
        while let Ok(u) = self.upd_rx.try_recv() {
            match u {
                Update::Track(t) => {
                    if let (Some(i), Some(tr)) = (self.island.as_mut(), t.as_ref()) {
                        if i.title != tr.title || i.artist != tr.artist || i.playing != tr.playing {
                            i.title = tr.title.clone(); i.artist = tr.artist.clone(); i.playing = tr.playing; i.animating = true;
                        }
                    }
                    self.track = t;
                }
                Update::Cover(c) => {
                    if let Some(i) = self.island.as_mut() { i.set_cover(&c); }
                    if let Some(p) = self.panel.as_mut() { p.set_cover(&c); }
                    let mime = if c.starts_with(&[0x89, b'P', b'N', b'G']) { "image/png" } else { "image/jpeg" };
                    self.art = format!("data:{mime};base64,{}", stage::b64(&c));
                    art_changed = true;
                }
                Update::Apps(a) => self.apps = a,
                Update::Page(g, json) => if g == self.gen { if self.ready { if let Some(st) = &self.stage { st.post(&json); } } self.page_cache.push(json); },
            }
        }
        self.content();
        self.pointer();
        if let Some(i) = self.island.as_mut() { if i.animating { i.render(); } }
        let accent = self.island.as_ref().map(|i| i.accent).unwrap_or((0.91, 0.2, 0.31));
        if let Some(p) = self.panel.as_mut() {
            let t = self.track.clone().unwrap_or_default();
            p.view.title = t.title; p.view.artist = t.artist; p.view.playing = t.playing; p.view.pos_ms = t.pos_ms; p.view.dur_ms = t.dur_ms; p.view.accent = accent;
            if p.animating || p.shown { p.render(); }
        }
        {
            let want = self.panel.as_ref().and_then(|p| p.ai_want());
            if want.is_some() && self.ai.is_none() { if let Some(p) = self.panel.as_ref() { self.ai = ai::Ai::new(p.hwnd); } }
            let acc = self.accent_hex();
            if let Some(a) = self.ai.as_mut() { a.sync(want, acc); let f = a.failed; if let Some(p) = self.panel.as_mut() { if p.ai_failed != f { p.ai_failed = f; p.animating = true; } } }
        }
        // test harness: --panel-dump SECONDS TAB FILE
        let args: Vec<String> = std::env::args().collect();
        if let (Some(i), Some(p)) = (args.iter().position(|x| x == "--panel-dump"), self.panel.as_mut()) {
            thread_local! { static PT: std::cell::Cell<Option<Instant>> = std::cell::Cell::new(None); static PD: std::cell::Cell<u8> = std::cell::Cell::new(0); }
            let t0 = PT.with(|c| { if c.get().is_none() { c.set(Some(Instant::now())); } c.get().unwrap() });
            let secs: u64 = args.get(i + 1).and_then(|x| x.parse().ok()).unwrap_or(8);
            let stage_n = PD.with(|d| d.get());
            if stage_n == 0 { p.set_tab(args.get(i + 2).and_then(|x| x.parse().ok()).unwrap_or(0)); if let Some(k) = args.iter().position(|x| x == "--lang") { p.view.lang = args.get(k + 1).and_then(|x| x.parse().ok()).unwrap_or(0); } p.test_fill(); if let Some(k) = args.iter().position(|x| x == "--ai") { p.ai = args.get(k + 1).and_then(|x| x.parse().ok()); } p.show(); PD.with(|d| d.set(1)); }
            else if stage_n == 1 && t0.elapsed() >= Duration::from_secs(secs) { if let Some(f) = args.get(i + 3) { p.dump(f); if let Some(a) = self.ai.as_ref() { a.dump(&format!("{f}.ai.png")); } } PD.with(|d| d.set(2)); }
        }
        // test harness: --dump SECONDS FILE
        if self.ready {
            let args: Vec<String> = std::env::args().collect();
            if let Some(i) = args.iter().position(|x| x == "--dump") {
                let secs: u64 = args.get(i + 1).and_then(|x| x.parse().ok()).unwrap_or(20);
                if let (Some(file), Some(st)) = (args.get(i + 2), &self.stage) {
                    thread_local! { static T0: std::cell::Cell<Option<Instant>> = std::cell::Cell::new(None); static DONE: std::cell::Cell<bool> = std::cell::Cell::new(false); }
                    let t0 = T0.with(|c| { if c.get().is_none() { c.set(Some(Instant::now())); } c.get().unwrap() });
                    if !DONE.with(|d| d.get()) && t0.elapsed() >= Duration::from_secs(secs) { DONE.with(|d| d.set(true)); st.dump(file); }
                }
            }
        }
        if let Some(at) = self.show_at { if Instant::now() >= at { self.show_at = None; if let Some(s) = &self.stage { s.show(true); } } }
        self.send_state(art_changed);
        let tip = self.track.as_ref().filter(|t| !t.title.is_empty()).map(|t| format!("{} — {}", t.title, t.artist)).unwrap_or_else(|| "NotchBar".into());
        if tip != self.tip {
            self.tip = tip.clone();
            unsafe { let mut nid = tray_data(self.hwnd); nid.uFlags = NIF_TIP; set_tip(&mut nid, &tip); let _ = Shell_NotifyIconW(NIM_MODIFY, &nid); }
        }
    }

    /// New song: lyrics, albums, top songs and the clip are fetched on a worker thread.
    fn content(&mut self) {
        let Some(t) = self.track.clone() else { return };
        if t.title.is_empty() { return; }
        let key = format!("{}\n{}", t.artist, t.title);
        if key == self.content_key { return; }
        self.content_key = key;
        self.gen += 1;
        self.page_cache.clear();
        let (g, tx) = (self.gen, self.upd_tx.clone());
        let video_off = format!("{{\"type\":\"video\",\"id\":null,\"url\":\"\",\"pos\":{}}}", t.pos_ms.max(0));
        let _ = tx.send(Update::Page(g, video_off));
        let _ = tx.send(Update::Page(g, content::lyrics_json(1, &[])));
        let t1 = t.clone(); let tx1 = tx.clone();
        std::thread::spawn(move || { let (st, l) = content::lyrics(&t1.artist, &t1.title, &t1.album, t1.dur_ms); let _ = tx1.send(Update::Page(g, content::lyrics_json(st, &l))); });
        let t2 = t.clone(); let tx2 = tx.clone();
        std::thread::spawn(move || {
            let a = content::albums(&t2.artist);
            let center = a.iter().position(|c| !t2.album.is_empty() && c.title.eq_ignore_ascii_case(&t2.album)).unwrap_or(a.len() / 2);
            let _ = tx2.send(Update::Page(g, content::cards_json("albums", &a, center)));
            let _ = tx2.send(Update::Page(g, content::cards_json("songs", &content::songs(&t2.artist), 0)));
        });
        let t3 = t; let tx3 = tx;
        std::thread::spawn(move || {
            if let Some(id) = content::clip(&t3.artist, &t3.title) {
                let _ = tx3.send(Update::Page(g, format!("{{\"type\":\"video\",\"id\":{},\"url\":\"\",\"pos\":{}}}", stage::js(&id), t3.pos_ms.max(0))));
            }
        });
    }

    /// The page needs the pointer to show hover states and tooltips.
    fn pointer(&mut self) {
        let (Some(st), true) = (&self.stage, self.ready) else { return };
        let mut pt = Default::default();
        unsafe { let _ = GetCursorPos(&mut pt); }
        let p = if input::on_desktop(pt) { (pt.x - st.origin.0, pt.y - st.origin.1) } else { (-1, -1) };
        if p != self.ptr {
            let k = if p.0 < 0 { "leave" } else { "move" };
            if !(k == "leave" && self.ptr.0 < 0) { st.post(&format!("{{\"type\":\"in\",\"k\":\"{k}\",\"x\":{},\"y\":{},\"d\":0}}", p.0, p.1)); }
            self.ptr = p;
        }
    }

    fn input(&mut self, k: usize, lp: LPARAM) {
        let Some(st) = &self.stage else { return };
        let (x, y) = ((lp.0 & 0xFFFF) as i16 as i32, ((lp.0 >> 16) & 0xFFFF) as i16 as i32);
        let (kind, d) = match k & 0xFF { 1 => ("down", 0), 2 => ("up", 0), _ => ("wheel", (k >> 8) as i16 as i32) };
        st.post(&format!("{{\"type\":\"in\",\"k\":\"{kind}\",\"x\":{x},\"y\":{y},\"d\":{d}}}"));
    }

    fn action(&mut self, a: &str, arg: &str) {
        if a == "spconnect" { if arg == "off" && spotify::connected() { spotify::disconnect(); } else { spotify::connect(); } self.last_state.clear(); return; }
        if a == "playtrack" || a == "playalbum" {
            let mut it = arg.splitn(2, '\t');
            let (title, artist) = (it.next().unwrap_or("").to_string(), it.next().unwrap_or("").to_string());
            let svc = self.track.as_ref().map(|t| svc_key(&t.app)).unwrap_or("");
            play::play(svc, &title, &artist, a == "playalbum");
            return;
        }
        use media::Cmd::*;
        let t = self.track.clone().unwrap_or_default();
        let cmd = match a {
            "play" => Some(PlayPause),
            "next" => Some(Next),
            "prev" => Some(Prev),
            "shuf" => Some(Shuffle(!t.shuffle.unwrap_or(false))),
            "rep" => Some(Repeat((t.repeat.max(0) + 1) % 3)),
            "seek" => arg.parse().ok().map(Seek),
            _ => None,
        };
        if let Some(c) = cmd { let _ = self.cmd_tx.send(c); }
    }
}

unsafe fn tray_data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: 1, ..Default::default() }
}

fn set_tip(nid: &mut NOTIFYICONDATAW, s: &str) {
    let w: Vec<u16> = s.encode_utf16().take(nid.szTip.len() - 1).collect();
    nid.szTip = [0; 128];
    nid.szTip[..w.len()].copy_from_slice(&w);
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if wp.0 == TIMER_PUMP => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() { app.pump(); } });
            LRESULT(0)
        }
        island::WM_ISLAND_CLICK => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() {
                let hit = app.island.as_mut().and_then(|i| i.mouse(wp.0 as u32, lp));
                match hit { Some(99) => { if let Some(p) = app.panel.as_mut() { p.toggle(); } } Some(b) => { let _ = app.cmd_tx.send(match b { 0 => media::Cmd::Prev, 1 => media::Cmd::PlayPause, _ => media::Cmd::Next }); } None => {} }
            } });
            LRESULT(0)
        }
        input::WM_STAGE_IN => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() { app.input(wp.0, lp); } });
            LRESULT(0)
        }
        panel::WM_PANEL => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() {
                let m = (wp.0 & 0xFFFF) as u32;
                if m == WM_ACTIVATE { if (wp.0 >> 16) & 0xFFFF == 0 && !ai::is(HWND(lp.0 as _)) { if let Some(p) = app.panel.as_mut() { if !std::env::args().any(|x| x == "--panel-dump") { p.close(); } } } }
                else if m == WM_CHAR || m == WM_KEYDOWN { if let Some(act) = app.panel.as_mut().and_then(|p| p.key(m, ((wp.0 >> 16) & 0xFFFF) as u16)) { app.panel_act(act); } }
                else if m == WM_MOUSEWHEEL { }
                else if let Some(act) = app.panel.as_mut().and_then(|p| p.mouse(m, lp)) { app.panel_act(act); }
            } });
            LRESULT(0)
        }
        ai::WM_AI_DEACT => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() {
                let other = HWND(lp.0 as _);
                if let Some(p) = app.panel.as_mut() { if other != p.hwnd && !ai::is(other) && !std::env::args().any(|x| x == "--panel-dump") { p.close(); } }
            } });
            LRESULT(0)
        }
        WM_CLIPBOARDUPDATE => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() { if let Some(p) = app.panel.as_mut() { if p.clip.changed() { p.animating = true; } } } });
            LRESULT(0)
        }
        WM_HOTKEY => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() { if let Some(p) = app.panel.as_mut() { p.toggle(); } } });
            LRESULT(0)
        }
        WM_TRAY => {
            let ev = (lp.0 & 0xFFFF) as u32;
            if ev == WM_RBUTTONUP || ev == WM_CONTEXTMENU {
                let menu = CreatePopupMenu().unwrap_or_default();
                let _ = AppendMenuW(menu, MF_STRING, ID_EXIT, w!("Exit NotchBar"));
                let mut pt = Default::default();
                let _ = GetCursorPos(&mut pt);
                let _ = SetForegroundWindow(hwnd);
                let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, None);
                let _ = DestroyMenu(menu);
                if cmd.0 as usize == ID_EXIT { let _ = DestroyWindow(hwnd); }
            }
            LRESULT(0)
        }
        WM_DESTROY => { PostQuitMessage(0); LRESULT(0) }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
