from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:110]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')

# island: a click on the capsule itself (not a button) opens the panel
edit('src/island.rs', [
 ("            WM_LBUTTONUP if self.open.x > 0.8 => self.btn.iter().position(|&(bx, by, r)| (x - bx).powi(2) + (y - by).powi(2) <= r * r),",
  "            WM_LBUTTONUP if self.open.x > 0.8 => self.btn.iter().position(|&(bx, by, r)| (x - bx).powi(2) + (y - by).powi(2) <= r * r).or(Some(99)),\n            WM_LBUTTONUP => Some(99),"),
])

# panel: off-screen in tests, and a PNG dump of its pixels
edit('src/panel.rs', [
 ("            SetWindowPos(hwnd, HWND_TOPMOST, (sw - pw) / 2, 0, pw, ph, SWP_NOACTIVATE)?;",
  "            let px = if std::env::args().any(|a| a == \"--offscreen\") { -pw - 6000 } else { (sw - pw) / 2 };\n            SetWindowPos(hwnd, HWND_TOPMOST, px, 0, pw, ph, SWP_NOACTIVATE)?;"),
 ("            let mut bits = std::ptr::null_mut();\n            let dib = CreateDIBSection(memdc, &bi, DIB_RGB_COLORS, &mut bits, None, 0)?;\n            SelectObject(memdc, dib);\n            Ok(Panel {",
  "            let mut bits = std::ptr::null_mut();\n            let dib = CreateDIBSection(memdc, &bi, DIB_RGB_COLORS, &mut bits, None, 0)?;\n            SelectObject(memdc, dib);\n            BITS.with(|b| b.set(bits as usize));\n            Ok(Panel {"),
 ("impl Drop for Panel {", r'''thread_local! { static BITS: std::cell::Cell<usize> = std::cell::Cell::new(0); }
impl Panel {
    pub fn set_tab(&mut self, t: usize) { self.tab = t.min(2); self.tabx.x = self.tab as f32; self.animating = true; }
    /// Test harness: the panel's pixels as a PNG.
    pub fn dump(&self, path: &str) {
        unsafe {
            let (pw, ph) = ((PW * self.scale) as u32, (PH * self.scale) as u32);
            let bits = BITS.with(|b| b.get()) as *const u8; if bits.is_null() { return; }
            let px = std::slice::from_raw_parts(bits, (pw * ph * 4) as usize);
            let Ok(bmp) = self.wic.CreateBitmapFromMemory(pw, ph, &GUID_WICPixelFormat32bppPBGRA, pw * 4, px) else { return };
            let Ok(st) = self.wic.CreateStream() else { return };
            if st.InitializeFromFilename(&HSTRING::from(path), 0x40000000).is_err() { return; }
            let Ok(enc) = self.wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()) else { return };
            let _ = enc.Initialize(&st, WICBitmapEncoderNoCache);
            let mut fr = None; let mut bag = None;
            if enc.CreateNewFrame(&mut fr, &mut bag).is_ok() { if let Some(f) = fr { let _ = f.Initialize(bag.as_ref()); let _ = f.WriteSource(&bmp, std::ptr::null()); let _ = f.Commit(); } }
            let _ = enc.Commit();
        }
    }
}

impl Drop for Panel {'''),
])

m = Path('src/main.rs'); s = m.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:110]; s = s.replace(a, b, 1)
rep("mod net;\n", "mod net;\nmod panel;\n")
rep("mod spotify;\n", "mod spotify;\nmod sysctl;\n")
rep("    island: Option<island::Island>,\n", "    island: Option<island::Island>,\n    panel: Option<panel::Panel>,\n")
rep("        let (page_tx, page_rx) = mpsc::channel();",
    "        let panel = match panel::Panel::create(hwnd) { Ok(p) => Some(p), Err(e) => { eprintln!(\"panel: {e}\"); None } };\n"
    "        let _ = windows::Win32::UI::Input::KeyboardAndMouse::RegisterHotKey(hwnd, 1, windows::Win32::UI::Input::KeyboardAndMouse::MOD_CONTROL | windows::Win32::UI::Input::KeyboardAndMouse::MOD_ALT, 'N' as u32);\n"
    "        let (page_tx, page_rx) = mpsc::channel();")
rep("            hwnd, island, stage, page_rx,", "            hwnd, island, panel, stage, page_rx,")
# panel data + cover
rep("                Update::Cover(c) => {\n                    if let Some(i) = self.island.as_mut() { i.set_cover(&c); }",
    "                Update::Cover(c) => {\n                    if let Some(i) = self.island.as_mut() { i.set_cover(&c); }\n                    if let Some(p) = self.panel.as_mut() { p.set_cover(&c); }")
rep("        if let Some(i) = self.island.as_mut() { if i.animating { i.render(); } }",
    """        if let Some(i) = self.island.as_mut() { if i.animating { i.render(); } }
        let accent = self.island.as_ref().map(|i| i.accent).unwrap_or((0.91, 0.2, 0.31));
        if let Some(p) = self.panel.as_mut() {
            let t = self.track.clone().unwrap_or_default();
            p.view.title = t.title; p.view.artist = t.artist; p.view.playing = t.playing; p.view.pos_ms = t.pos_ms; p.view.dur_ms = t.dur_ms; p.view.accent = accent;
            if p.animating || p.shown { p.render(); }
        }
        // test harness: --panel-dump SECONDS TAB FILE
        let args: Vec<String> = std::env::args().collect();
        if let (Some(i), Some(p)) = (args.iter().position(|x| x == "--panel-dump"), self.panel.as_mut()) {
            thread_local! { static PT: std::cell::Cell<Option<Instant>> = std::cell::Cell::new(None); static PD: std::cell::Cell<u8> = std::cell::Cell::new(0); }
            let t0 = PT.with(|c| { if c.get().is_none() { c.set(Some(Instant::now())); } c.get().unwrap() });
            let secs: u64 = args.get(i + 1).and_then(|x| x.parse().ok()).unwrap_or(8);
            let stage_n = PD.with(|d| d.get());
            if stage_n == 0 { p.set_tab(args.get(i + 2).and_then(|x| x.parse().ok()).unwrap_or(0)); p.show(); PD.with(|d| d.set(1)); }
            else if stage_n == 1 && t0.elapsed() >= Duration::from_secs(secs) { if let Some(f) = args.get(i + 3) { p.dump(f); } PD.with(|d| d.set(2)); }
        }""")
# state: accent and wallpaper mode follow the settings
rep("\\\"accent\\\":\\\"#{:06x}\\\",\\\"mode\\\":2,", "\\\"accent\\\":\\\"#{:06x}\\\",\\\"mode\\\":{},")
rep("t.shuffle.map(|b| b as i32).unwrap_or(-1), t.repeat, self.cfg.edge_color,",
    "t.shuffle.map(|b| b as i32).unwrap_or(-1), t.repeat, self.accent_hex(), self.cfg.wall_mode,")
rep("    fn send_state(&mut self, with_art: bool) {", """    fn accent_hex(&self) -> u32 {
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
            Island(m) => { self.cfg.island_mode = m; settings::set_dword("IslandMode", m); }
            WallOn(on) => { if let Some(st) = &self.stage { st.show(on); } }
            WallMode(m) => { self.cfg.wall_mode = m; settings::set_dword("WallMode", m); }
            EdgeMode(m) => { self.cfg.edge_mode = m; settings::set_dword("EdgeMode", m); }
            EdgeColor(c) => { self.cfg.edge_color = c; self.cfg.edge_mode = 2; settings::set_dword("EdgeColor", c); settings::set_dword("EdgeMode", 2); }
            Sys(i) => { if let Some(p) = self.panel.as_mut() { p.close(); } sysctl::action(i); }
            Volume(v) => sysctl::set_volume(v),
            Mute => sysctl::toggle_mute(),
        }
        self.last_state.clear();
    }

    fn send_state(&mut self, with_art: bool) {""")
rep("                if let Some(b) = hit { let _ = app.cmd_tx.send(match b { 0 => media::Cmd::Prev, 1 => media::Cmd::PlayPause, _ => media::Cmd::Next }); }",
    "                match hit { Some(99) => { if let Some(p) = app.panel.as_mut() { p.toggle(); } } Some(b) => { let _ = app.cmd_tx.send(match b { 0 => media::Cmd::Prev, 1 => media::Cmd::PlayPause, _ => media::Cmd::Next }); } None => {} }")
rep("        WM_TRAY => {", """        panel::WM_PANEL => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() {
                let m = (wp.0 & 0xFFFF) as u32;
                if m == WM_ACTIVATE { if (wp.0 >> 16) & 0xFFFF == 0 { if let Some(p) = app.panel.as_mut() { if !std::env::args().any(|x| x == "--panel-dump") { p.close(); } } } }
                else if let Some(act) = app.panel.as_mut().and_then(|p| p.mouse(m, lp)) { app.panel_act(act); }
            } });
            LRESULT(0)
        }
        WM_HOTKEY => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() { if let Some(p) = app.panel.as_mut() { p.toggle(); } } });
            LRESULT(0)
        }
        WM_TRAY => {""")
m.write_text(s, encoding='utf-8', newline='\n')
print('panel wired')
