from pathlib import Path
p = Path('src/panel.rs'); s = p.read_text(encoding='utf-8')
def rep(a, b, cnt=1):
    global s
    assert a in s, a[:120]; s = s.replace(a, b, cnt)

FOCUS = "[1, 0, 0, 3, 2, 4, 0, 0, 0]"
rep("Volume(f32), Mute }", "Volume(f32), Mute, Activate(isize), PlayTrack(String, String), OpenUrl(String) }")
rep("    eds: [crate::editor::Editor; 3],", "    eds: [crate::editor::Editor; 4],")
rep("calc_hist: Vec<(String, String)>, flash: Option<(u32, Instant)>,\n}",
    "calc_hist: Vec<(String, String)>, flash: Option<(u32, Instant)>,\n"
    "    wins: Vec<crate::winlist::Win>, wins_at: Option<Instant>, s_music: bool, s_hits: Vec<crate::search::Hit>, s_busy: bool, s_gen: u32,\n"
    "    s_tx: std::sync::mpsc::Sender<(u32, Vec<crate::search::Hit>)>, s_rx: std::sync::mpsc::Receiver<(u32, Vec<crate::search::Hit>)>,\n}")
rep("crate::editor::Editor::new(false)], focus: 0,", "crate::editor::Editor::new(false), crate::editor::Editor::new(false)], focus: 0,")
rep("calc_hist: vec![], flash: None,\n", "calc_hist: vec![], flash: None,\n                wins: vec![], wins_at: None, s_music: false, s_hits: vec![], s_busy: false, s_gen: 0, s_tx, s_rx,\n")
rep("            let (tr_tx, tr_rx) = std::sync::mpsc::channel();", "            let (tr_tx, tr_rx) = std::sync::mpsc::channel();\n            let (s_tx, s_rx) = std::sync::mpsc::channel();")
rep("(900..=902).contains(&self.press)", "(900..=903).contains(&self.press)")
rep("            10..=16 => { self.tab = (id - 10) as usize; self.focus = [1, 0, 3, 2, 0, 0, 0][self.tab]; None }",
    "            10..=18 => { self.tab = (id - 10) as usize; self.focus = " + FOCUS + "[self.tab]; if self.tab == 1 { self.refresh_wins(); } None }")
rep("    pub fn set_tab(&mut self, t: usize) { self.tab = t.min(6); self.focus = [1, 0, 3, 2, 0, 0, 0][self.tab];",
    "    pub fn set_tab(&mut self, t: usize) { self.tab = t.min(8); self.focus = " + FOCUS + "[self.tab]; if self.tab == 1 { self.refresh_wins(); }")
rep("            720..=729 =>", """            800 | 801 => { self.s_music = id == 801; self.search(); None }
            810..=817 => { let Some(h) = self.s_hits.get((id - 810) as usize).cloned() else { return None }; if self.s_music { Some(Act::PlayTrack(h.title, h.artist)) } else { Some(Act::OpenUrl(h.url)) } }
            850..=861 => self.wins.get((id - 850) as usize).map(|w| Act::Activate(w.hwnd)),
            870..=881 => { if let Some(w) = self.wins.get((id - 870) as usize) { crate::winlist::close(w.hwnd); self.wins_at = Some(Instant::now() + std::time::Duration::from_millis(400)); } None }
            720..=729 =>""")
# tabs
rep("""self.tr("Translate", "Перевод"), self.tr("Clipboard", "Буфер"), self.tr("Calculator", "Калькул."), self.tr("Notes", "Заметки"), self.tr("Wallpaper", "Обои")""",
    """self.tr("Translate", "Перевод"), self.tr("Windows", "Окна"), self.tr("Clipboard", "Буфер"), self.tr("Calc", "Счёт"), self.tr("Notes", "Заметки"), self.tr("Search", "Поиск"), self.tr("Wallpaper", "Обои")""")
rep("        let tw = 692.0 / 7.0;", "        let tw = 692.0 / 9.0;")
rep("self.text(n, x, 96.0, tw - 4.0, 32.0, 12.5, true,", "self.text(n, x, 96.0, tw - 4.0, 32.0, 12.0, true,")
rep("match self.tab { 0 => self.tab_translate(), 1 => self.tab_clip(), 2 => self.tab_calc(), 3 => self.tab_notes(), 4 => self.tab_wall(), 5 => self.tab_system(), _ => self.tab_settings() }",
    "match self.tab { 0 => self.tab_translate(), 1 => self.tab_windows(), 2 => self.tab_clip(), 3 => self.tab_calc(), 4 => self.tab_notes(), 5 => self.tab_search(), 6 => self.tab_wall(), 7 => self.tab_system(), _ => self.tab_settings() }")
# keyboard / tick
rep("            (3, KeyResult::Enter) => self.calc_key(\"=\"),", "            (3, KeyResult::Enter) => self.calc_key(\"=\"),\n            (4, KeyResult::Enter) => self.search(),")
rep("        if let Some(d) = self.note_due {", """        while let Ok((g, hits)) = self.s_rx.try_recv() { if g == self.s_gen { self.s_hits = hits; self.s_busy = false; self.animating = true; } }
        if let Some(d) = self.wins_at { if Instant::now() >= d { self.wins_at = None; self.refresh_wins(); } }
        if let Some(d) = self.note_due {""")
# new tabs
rep("    fn tab_settings(&mut self) {", r'''    fn refresh_wins(&mut self) { self.wins = crate::winlist::list(std::process::id()); self.wins.truncate(12); self.animating = true; }

    fn tab_windows(&mut self) {
        if self.wins.is_empty() { self.text(self.tr("No open windows", "Открытых окон нет"), 24.0, 260.0, 696.0, 30.0, 13.0, false, c(1.0, 1.0, 1.0, 0.5), 1); return; }
        let wins = self.wins.clone();
        for (i, w) in wins.iter().enumerate() {
            let (x, y) = (24.0 + (i % 2) as f32 * 350.0, 142.0 + (i / 2) as f32 * 52.0);
            let id = 850 + i as u32;
            let t = self.reg(id, x, y, 342.0, 46.0);
            let (ar, ag, ab) = self.view.accent;
            self.rr(x, y, 342.0, 46.0, 14.0, c(1.0, 1.0, 1.0, 0.05 + 0.07 * t));
            self.rr(x + 8.0, y + 8.0, 30.0, 30.0, 9.0, c(ar, ag, ab, 0.35 + 0.25 * t));
            let ini: String = w.app.chars().next().map(|ch| ch.to_uppercase().collect()).unwrap_or_else(|| "?".into());
            self.text(&ini, x + 8.0, y + 8.0, 30.0, 30.0, 14.0, true, c(1.0, 1.0, 1.0, 1.0), 1);
            self.text(&w.title, x + 48.0, y + 5.0, 250.0, 20.0, 13.0, true, c(1.0, 1.0, 1.0, if w.minimized { 0.6 } else { 0.95 }), 0);
            let sub = if w.minimized { format!("{} · {}", w.app, self.tr("minimized", "свёрнуто")) } else { w.app.clone() };
            self.text(&sub, x + 48.0, y + 24.0, 250.0, 16.0, 11.0, false, c(1.0, 1.0, 1.0, 0.5), 0);
            let ct = self.reg(870 + i as u32, x + 306.0, y + 9.0, 28.0, 28.0);
            if t > 0.01 || ct > 0.01 {
                self.circle(x + 320.0, y + 23.0, 13.0, c(0.95, 0.25, 0.3, 0.25 + 0.6 * ct));
                self.text("✕", x + 306.0, y + 9.0, 28.0, 28.0, 12.0, true, c(1.0, 1.0, 1.0, 0.6 + 0.4 * t.max(ct)), 1);
            }
        }
    }

    fn search(&mut self) {
        let q = self.eds[3].string();
        if q.trim().is_empty() { return; }
        self.s_gen += 1; self.s_busy = true; self.s_hits.clear();
        let (g, music, ru, tx) = (self.s_gen, self.s_music, self.ru(), self.s_tx.clone());
        std::thread::spawn(move || { let r = if music { crate::search::music(&q) } else { crate::search::web(&q, ru) }; let _ = tx.send((g, r)); });
    }

    fn tab_search(&mut self) {
        let hint = self.tr("Search the web or music — Enter", "Поиск в интернете или музыки — Enter").to_string();
        self.editor(4, 24.0, 142.0, 470.0, 44.0, 15.0, &hint);
        let m = self.s_music;
        self.chip(800, 504.0, 148.0, 104.0, 32.0, self.tr("Web", "Интернет"), !m);
        self.chip(801, 614.0, 148.0, 104.0, 32.0, self.tr("Music", "Музыка"), m);
        if self.s_busy { self.text(self.tr("Searching…", "Ищу…"), 24.0, 260.0, 696.0, 30.0, 13.0, false, c(1.0, 1.0, 1.0, 0.5), 1); return; }
        if self.s_hits.is_empty() {
            let msg = if self.s_gen == 0 { self.tr("Music results play in your player on click.", "Клик по треку — включится в вашем плеере.") } else { self.tr("Nothing found", "Ничего не найдено") };
            self.text(msg, 24.0, 260.0, 696.0, 30.0, 13.0, false, c(1.0, 1.0, 1.0, 0.5), 1); return;
        }
        let hits = self.s_hits.clone();
        for (i, h) in hits.iter().take(6).enumerate() {
            let y = 196.0 + i as f32 * 44.0;
            let t = self.reg(810 + i as u32, 24.0, y, 696.0, 40.0);
            let (ar, ag, ab) = self.view.accent;
            self.rr(24.0, y, 696.0, 40.0, 13.0, c(1.0, 1.0, 1.0, 0.04 + 0.07 * t));
            if m { self.circle(46.0, y + 20.0, 12.0, c(ar, ag, ab, 0.4 + 0.4 * t)); self.tri(47.5, y + 20.0, 9.0, 1.0, c(1.0, 1.0, 1.0, 1.0)); }
            let tx = if m { 66.0 } else { 38.0 };
            self.text(&h.title, tx, y + 3.0, 680.0 - tx, 19.0, 13.0, true, c(1.0, 1.0, 1.0, 0.95), 0);
            let sub = if m || h.sub.is_empty() { if m { h.sub.clone() } else { h.url.clone() } } else { h.sub.clone() };
            self.text(&sub, tx, y + 21.0, 680.0 - tx, 16.0, 11.0, false, c(1.0, 1.0, 1.0, 0.5), 0);
        }
    }

    fn tab_settings(&mut self) {''')
rep("        self.eds[2].set(\"2^10/4\");", "        self.eds[2].set(\"2^10/4\");\n        self.eds[3].set(if std::env::args().any(|a| a == \"--music\") { \"Daft Punk Get Lucky\" } else { \"Rust programming language\" });\n        self.s_music = std::env::args().any(|a| a == \"--music\");\n        self.search();")
p.write_text(s, encoding='utf-8', newline='\n'); print('panel patched')

m = Path('src/main.rs'); t = m.read_text(encoding='utf-8')
def rep2(a, b):
    global t
    assert a in t, a[:110]; t = t.replace(a, b, 1)
rep2("mod sysctl;\n", "mod search;\nmod sysctl;\n")
rep2("mod stage;\n", "mod stage;\nmod winlist;\n")
rep2("            Close => { if let Some(p) = self.panel.as_mut() { p.close(); } }",
     """            Close => { if let Some(p) = self.panel.as_mut() { p.close(); } }
            Activate(h) => { if let Some(p) = self.panel.as_mut() { p.close(); } winlist::activate(h); }
            OpenUrl(u) => { if let Some(p) = self.panel.as_mut() { p.close(); } play::open(&u); }
            PlayTrack(title, artist) => { let svc = self.track.as_ref().map(|t| svc_key(&t.app)).unwrap_or(""); play::play(svc, &title, &artist, false); }""")
m.write_text(t, encoding='utf-8', newline='\n'); print('main patched')

q = Path('src/play.rs'); u = q.read_text(encoding='utf-8')
assert "\nfn open(target: &str) -> bool" in u
q.write_text(u.replace("\nfn open(target: &str) -> bool", "\npub fn open(target: &str) -> bool", 1), encoding='utf-8', newline='\n')
c = Path('Cargo.toml'); v = c.read_text(encoding='utf-8')
if 'Win32_Graphics_Dwm' not in v: v = v.replace('  "Win32_Graphics_Gdi",', '  "Win32_Graphics_Dwm",\n  "Win32_Graphics_Gdi",', 1)
c.write_text(v, encoding='utf-8', newline='\n'); print('ok')
