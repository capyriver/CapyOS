from pathlib import Path
p = Path('src/panel.rs'); s = p.read_text(encoding='utf-8')
def rep(a, b, cnt=1):
    global s
    assert a in s, a[:120]; s = s.replace(a, b, cnt)

rep("PlayTrack(String, String), OpenUrl(String) }", "PlayTrack(String, String), OpenUrl(String), AiCmd(u8) }")
rep("    wins: Vec<crate::winlist::Win>,", "    pub ai: Option<usize>, pub ai_failed: bool, ai_wic: [Option<IWICBitmap>; 2], ai_bmp: [Option<ID2D1Bitmap>; 2],\n    wins: Vec<crate::winlist::Win>,")
rep("                wins: vec![], wins_at: None,", "                ai: None, ai_failed: false, ai_wic: [decode(&wic, AI_ICONS[0]), decode(&wic, AI_ICONS[1])], ai_bmp: [None, None],\n                wins: vec![], wins_at: None,")
# shared decoder
rep("    pub fn set_cover(&mut self, bytes: &[u8]) {\n        unsafe {\n            self.cover_bmp = None; self.cover_wic = None;\n            let Ok(st) = self.wic.CreateStream() else { return };\n            if st.InitializeFromMemory(bytes).is_err() { return; }\n            let Ok(dec) = self.wic.CreateDecoderFromStream(&st, std::ptr::null(), WICDecodeMetadataCacheOnLoad) else { return };\n            let Ok(fr) = dec.GetFrame(0) else { return };\n            let Ok(cv) = self.wic.CreateFormatConverter() else { return };\n            if cv.Initialize(&fr, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeMedianCut).is_ok() { self.cover_wic = self.wic.CreateBitmapFromSource(&cv, WICBitmapCacheOnLoad).ok(); } // own copy: the source bytes go away\n",
    "    pub fn set_cover(&mut self, bytes: &[u8]) {\n        unsafe {\n            self.cover_bmp = None;\n            self.cover_wic = decode(&self.wic, bytes);\n")
rep("const PRESETS: [u32; 12]", r'''const AI_ICONS: [&[u8]; 2] = [include_bytes!("../../nb/src/icons/ai_claude.png"), include_bytes!("../../nb/src/icons/ai_chatgpt.png")];
const AI_TOP: f32 = 184.0;

/// PNG/JPEG bytes → a WIC bitmap with its own pixel copy (the source bytes may go away).
fn decode(wic: &IWICImagingFactory, bytes: &[u8]) -> Option<IWICBitmap> {
    unsafe {
        let st = wic.CreateStream().ok()?;
        st.InitializeFromMemory(bytes).ok()?;
        let dec = wic.CreateDecoderFromStream(&st, std::ptr::null(), WICDecodeMetadataCacheOnLoad).ok()?;
        let fr = dec.GetFrame(0).ok()?;
        let cv = wic.CreateFormatConverter().ok()?;
        cv.Initialize(&fr, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeMedianCut).ok()?;
        wic.CreateBitmapFromSource(&cv, WICBitmapCacheOnLoad).ok()
    }
}
const PRESETS: [u32; 12]''')
# bitmaps on the render target
rep("            if self.cover_bmp.is_none() {", "            for i in 0..2 { if self.ai_bmp[i].is_none() { if let Some(w) = &self.ai_wic[i] { self.ai_bmp[i] = self.rt.CreateBitmapFromWicBitmap(w, None).ok(); } } }\n            if self.cover_bmp.is_none() {")
# content: chat bar while a chat is open
rep("                match self.tab { 0 => self.tab_translate(),", "                if self.ai.is_some() { self.ai_bar(); } else { match self.tab { 0 => self.tab_translate(),")
rep("7 => self.tab_system(), _ => self.tab_settings() }", "7 => self.tab_system(), _ => self.tab_settings() } }")
# header icons after the date
rep("        self.text(&date, 28.0, 58.0, 180.0, 18.0, 12.5, false, c(1.0, 1.0, 1.0, 0.6), 0);",
    "        self.text(&date, 28.0, 58.0, 180.0, 18.0, 12.5, false, c(1.0, 1.0, 1.0, 0.6), 0);\n        self.ai_icons(138.0, 24.0);")
# the selected tab only highlights when no chat is open
rep("        self.rr(24.0 + self.tabx.x * tw, 96.0, tw - 4.0, 32.0, 16.0, c(ar, ag, ab, 0.40));",
    "        if self.ai.is_none() { self.rr(24.0 + self.tabx.x * tw, 96.0, tw - 4.0, 32.0, 16.0, c(ar, ag, ab, 0.40)); }")
rep("let sel = (1.0 - (self.tabx.x - i as f32).abs()).clamp(0.0, 1.0);", "let sel = if self.ai.is_some() { 0.0 } else { (1.0 - (self.tabx.x - i as f32).abs()).clamp(0.0, 1.0) };")
# clicks
rep("            10..=18 => { self.tab = (id - 10) as usize;", "            10..=18 => { self.ai = None; self.tab = (id - 10) as usize;")
rep("            800 | 801 =>", """            950 | 951 => { let i = (id - 950) as usize; self.ai = if self.ai == Some(i) { None } else { Some(i) }; None }
            960..=962 => Some(Act::AiCmd((id - 960) as u8)),
            963 => { self.ai = None; None }
            800 | 801 =>""")
rep("    fn refresh_wins(&mut self) {", r'''    /// A service icon in a rounded tile (ChatGPT's black mark sits on white, like its app icon).
    fn ai_tile(&mut self, i: usize, x: f32, y: f32, s: f32, r: f32) {
        if i == 1 { self.rr(x, y, s, s, r, c(1.0, 1.0, 1.0, 1.0)); }
        let Some(bmp) = self.ai_bmp[i].clone() else { self.rr(x, y, s, s, r, if i == 0 { c(0.85, 0.47, 0.34, 1.0) } else { c(1.0, 1.0, 1.0, 1.0) }); return };
        let m = if i == 1 { s * 0.14 } else { 0.0 };
        unsafe {
            let sz = bmp.GetSize();
            let props = D2D1_BITMAP_BRUSH_PROPERTIES { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR };
            let bp = D2D1_BRUSH_PROPERTIES { opacity: self.alpha, transform: Matrix3x2::identity() };
            if let Ok(br) = self.rt.CreateBitmapBrush(&bmp, Some(&props), Some(&bp)) {
                let k = (s - 2.0 * m) / sz.width.max(1.0);
                br.SetTransform(&Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: x + m + self.ox, M32: y + m + self.oy });
                let rr = D2D1_ROUNDED_RECT { rect: rc(x + m + self.ox, y + m + self.oy, s - 2.0 * m, s - 2.0 * m), radiusX: if m > 0.0 { 0.0 } else { r }, radiusY: if m > 0.0 { 0.0 } else { r } };
                self.rt.FillRoundedRectangle(&rr, &br);
            }
        }
    }

    /// Claude and ChatGPT next to the clock; a click opens that chat over the tab area.
    fn ai_icons(&mut self, x: f32, y: f32) {
        for i in 0..2 {
            let s = 28.0; let ix = x + i as f32 * (s + 8.0);
            let t = self.reg(950 + i as u32, ix - 3.0, y - 3.0, s + 6.0, s + 6.0);
            let on = self.ai == Some(i);
            let g = s + 3.0 * t; let (gx, gy) = (ix - (g - s) / 2.0, y - (g - s) / 2.0);
            let (ar, ag, ab) = self.view.accent;
            if on { self.stroke(gx - 3.0, gy - 3.0, g + 6.0, g + 6.0, 11.0, c(ar.max(0.4), ag.max(0.3), ab.max(0.3), 0.95), 2.0); }
            self.ai_tile(i, gx, gy, g, 8.0);
            if !on { self.stroke(gx + 0.5, gy + 0.5, g - 1.0, g - 1.0, 8.0, c(1.0, 1.0, 1.0, 0.13), 1.0); }
        }
    }

    /// Replaces the tab content while a chat is open; the chat itself is a WebView popup over the card below.
    fn ai_bar(&mut self) {
        let i = self.ai.unwrap_or(0);
        self.ai_tile(i, 24.0, 144.0, 28.0, 8.0);
        self.text(crate::ai::NAMES[i], 62.0, 142.0, 200.0, 32.0, 16.0, true, c(1.0, 1.0, 1.0, 1.0), 0);
        self.button(960, 360.0, 142.0, 128.0, 32.0, self.tr("+ New chat", "+ Новый чат"));
        self.button(961, 494.0, 142.0, 40.0, 32.0, "↻");
        self.button(962, 540.0, 142.0, 128.0, 32.0, self.tr("Browser ↗", "Браузер ↗"));
        self.button(963, 674.0, 142.0, 46.0, 32.0, "✕");
        self.rr(20.0, AI_TOP, 700.0, 480.0 - AI_TOP - 12.0, 18.0, c(1.0, 1.0, 1.0, 0.05));
        let msg = if self.ai_failed { self.tr("Chats need Microsoft Edge WebView2 and WebView2Loader.dll next to CapyOS.exe", "Для чатов нужен Microsoft Edge WebView2 и WebView2Loader.dll рядом с CapyOS.exe") } else { self.tr("Opening…", "Открываю…") };
        self.text(msg, 40.0, 300.0, 660.0, 30.0, 13.0, false, c(1.0, 1.0, 1.0, 0.55), 1);
    }

    /// Where the chat popup goes (screen pixels): over the card, reaching below the panel, inside the work area.
    pub fn ai_want(&self) -> Option<(usize, RECT)> {
        let i = self.ai?;
        if !self.shown || self.open.x < 0.985 { return None; }
        unsafe {
            let mut wr = RECT::default();
            GetWindowRect(self.hwnd, &mut wr).ok()?;
            let s = self.scale;
            let ox = (PW - 740.0) / 2.0;
            let (x, y) = (wr.left + ((ox + 20.0) * s) as i32, wr.top + ((8.0 + AI_TOP) * s) as i32);
            let w = (700.0 * s) as i32;
            let mut h = (620.0 * s) as i32;
            let mon = MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            if GetMonitorInfoW(mon, &mut mi).as_bool() && y + h > mi.rcWork.bottom - 8 && wr.left >= mi.rcMonitor.left - 10 { h = (mi.rcWork.bottom - 8 - y).max((240.0 * s) as i32); }
            Some((i, RECT { left: x, top: y, right: x + w, bottom: y + h }))
        }
    }

    fn refresh_wins(&mut self) {''')
p.write_text(s, encoding='utf-8', newline='\n'); print('panel patched')

m = Path('src/main.rs'); t = m.read_text(encoding='utf-8')
def rep2(a, b):
    global t
    assert a in t, a[:110]; t = t.replace(a, b, 1)
rep2("mod calc;\n", "mod ai;\nmod calc;\n")
rep2("    panel: Option<panel::Panel>,", "    panel: Option<panel::Panel>,\n    ai: Option<ai::Ai>,")
rep2("upd_tx: upd_tx2, ptr: (-99999, -99999),", "upd_tx: upd_tx2, ptr: (-99999, -99999), ai: None,")
rep2("            PlayTrack(title, artist) =>", "            AiCmd(c) => { if let Some(a) = self.ai.as_mut() { a.cmd(c); if c == 2 { if let Some(p) = self.panel.as_mut() { p.close(); } } } }\n            PlayTrack(title, artist) =>")
rep2("            if p.animating || p.shown { p.render(); }", """            if p.animating || p.shown { p.render(); }
        }
        {
            let want = self.panel.as_ref().and_then(|p| p.ai_want());
            if want.is_some() && self.ai.is_none() { if let Some(p) = self.panel.as_ref() { self.ai = ai::Ai::new(p.hwnd); } }
            let acc = self.accent_hex();
            if let Some(a) = self.ai.as_mut() { a.sync(want, acc); let f = a.failed; if let Some(p) = self.panel.as_mut() { if p.ai_failed != f { p.ai_failed = f; p.animating = true; } } }""")
rep2("if m == WM_ACTIVATE { if (wp.0 >> 16) & 0xFFFF == 0 {", "if m == WM_ACTIVATE { if (wp.0 >> 16) & 0xFFFF == 0 && !ai::is(HWND(lp.0 as _)) {")
rep2("        WM_CLIPBOARDUPDATE => {", """        ai::WM_AI_DEACT => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() {
                let other = HWND(lp.0 as _);
                if let Some(p) = app.panel.as_mut() { if other != p.hwnd && !ai::is(other) && !std::env::args().any(|x| x == "--panel-dump") { p.close(); } }
            } });
            LRESULT(0)
        }
        WM_CLIPBOARDUPDATE => {""")
# harness: --ai N opens a chat; its page is dumped next to the panel PNG
rep2("p.test_fill(); p.show(); PD.with(|d| d.set(1)); }", "p.test_fill(); if let Some(k) = args.iter().position(|x| x == \"--ai\") { p.ai = args.get(k + 1).and_then(|x| x.parse().ok()); } p.show(); PD.with(|d| d.set(1)); }")
rep2("if let Some(f) = args.get(i + 3) { p.dump(f); } PD.with(|d| d.set(2)); }", "if let Some(f) = args.get(i + 3) { p.dump(f); if let Some(a) = self.ai.as_ref() { a.dump(&format!(\"{f}.ai.png\")); } } PD.with(|d| d.set(2)); }")
m.write_text(t, encoding='utf-8', newline='\n'); print('main patched')
