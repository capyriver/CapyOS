from pathlib import Path
p = Path('src/panel.rs'); s = p.read_text(encoding='utf-8')
def rep(a, b, cnt=1):
    global s
    assert a in s, a[:120]; s = s.replace(a, b, cnt)

# ---- state ----
rep("pub enum Act { Prev,", "pub enum Act { Close, Prev,")
rep("    last: Instant, pub animating: bool, alpha: f32, ox: f32, oy: f32,\n    pub view: View,\n}",
    """    last: Instant, pub animating: bool, alpha: f32, ox: f32, oy: f32,
    pub view: View,
    eds: [crate::editor::Editor; 3], focus: usize, layouts: HashMap<usize, (IDWriteTextLayout, f32, f32)>, blink: Instant,
    tr_out: String, tr_from: String, tr_due: Option<Instant>, tr_busy: bool, tr_tx: std::sync::mpsc::Sender<(String, String)>, tr_rx: std::sync::mpsc::Receiver<(String, String)>,
    note_due: Option<Instant>, pub clip: crate::clip::History, calc_hist: Vec<(String, String)>, flash: Option<(u32, Instant)>,
}""")
rep("                view: View { title: String::new(),", """                eds: [crate::editor::Editor::new(true), crate::editor::Editor::new(true), crate::editor::Editor::new(false)], focus: 0, layouts: HashMap::new(), blink: Instant::now(),
                tr_out: String::new(), tr_from: String::new(), tr_due: None, tr_busy: false, tr_tx, tr_rx, note_due: None, clip: Default::default(), calc_hist: vec![], flash: None,
                view: View { title: String::new(),""")
rep("            let memdc = CreateCompatibleDC(None);\n            let bi = BITMAPINFO", "            let (tr_tx, tr_rx) = std::sync::mpsc::channel();\n            let memdc = CreateCompatibleDC(None);\n            let bi = BITMAPINFO")
# keyboard reaches the owner too
rep("        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSELEAVE | WM_ACTIVATE => {", "        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSELEAVE | WM_ACTIVATE | WM_CHAR | WM_KEYDOWN | WM_MOUSEWHEEL => {")
rep("            if let Ok(owner) = GetWindow(h, GW_OWNER) { let _ = SendMessageW(owner, WM_PANEL, WPARAM(m as usize | (wp.0 & 0xFFFF) << 16), lp); }",
    "            if let Ok(owner) = GetWindow(h, GW_OWNER) { let w = if m == WM_MOUSEWHEEL { (wp.0 >> 16) & 0xFFFF } else { wp.0 & 0xFFFF }; let _ = SendMessageW(owner, WM_PANEL, WPARAM(m as usize | w << 16), lp); }")

# ---- tabs: 7 ----
rep("""        let names = [self.tr("Settings", "Настройки"), self.tr("Wallpaper", "Обои"), self.tr("System", "Система")];
        self.rr(20.0, 92.0, 700.0, 40.0, 20.0, c(1.0, 1.0, 1.0, 0.05));
        let tw = 692.0 / 3.0;""", """        let names = [self.tr("Translate", "Перевод"), self.tr("Clipboard", "Буфер"), self.tr("Calculator", "Калькул."), self.tr("Notes", "Заметки"), self.tr("Wallpaper", "Обои"), self.tr("System", "Система"), self.tr("Settings", "Настройки")];
        self.rr(20.0, 92.0, 700.0, 40.0, 20.0, c(1.0, 1.0, 1.0, 0.05));
        let tw = 692.0 / 7.0;""")
rep("            self.text(n, x, 96.0, tw - 4.0, 32.0, 13.0, true, c(1.0, 1.0, 1.0, 0.6 + 0.25 * t + 0.4 * sel), 1);",
    "            self.text(n, x, 96.0, tw - 4.0, 32.0, 12.5, true, c(1.0, 1.0, 1.0, 0.6 + 0.25 * t + 0.4 * sel), 1);")
rep("                match self.tab { 0 => self.tab_settings(), 1 => self.tab_wall(), _ => self.tab_system() }",
    "                match self.tab { 0 => self.tab_translate(), 1 => self.tab_clip(), 2 => self.tab_calc(), 3 => self.tab_notes(), 4 => self.tab_wall(), 5 => self.tab_system(), _ => self.tab_settings() }")
rep("            10..=12 => { self.tab = (id - 10) as usize; None }", "            10..=16 => { self.tab = (id - 10) as usize; self.focus = [1, 0, 3, 2, 0, 0, 0][self.tab]; None }")
rep("    pub fn set_tab(&mut self, t: usize) { self.tab = t.min(2);", "    pub fn set_tab(&mut self, t: usize) { self.tab = t.min(6); self.focus = [1, 0, 3, 2, 0, 0, 0][self.tab];")

# ---- mouse: clicks place the caret, wheel scrolls nothing yet ----
rep("            WM_LBUTTONDOWN => { self.press = hit(self, x, y);",
    "            WM_LBUTTONDOWN => { self.press = hit(self, x, y); if (900..=902).contains(&self.press) { self.focus = (self.press - 899) as usize; self.place_caret(x, y); }")
# clicks for the new tabs
rep("            602 => { self.view.muted = !self.view.muted; Some(Act::Mute) }",
    """            602 => { self.view.muted = !self.view.muted; Some(Act::Mute) }
            400..=408 => { self.view_tr_lang = (id - 400) as usize; self.tr_due = Some(Instant::now()); None }
            410 => { if let Some(t) = crate::clip::get_text() { self.eds[0].set(&t); self.tr_due = Some(Instant::now()); } None }
            411 => { self.eds[0].set(""); self.tr_out.clear(); None }
            412 => { if !self.tr_out.is_empty() { crate::clip::set_text(&self.tr_out); self.flash = Some((412, Instant::now())); } None }
            500..=529 => { if let Some((t, _)) = self.clip.items.get((id - 500) as usize) { crate::clip::set_text(&t.clone()); self.flash = Some((id, Instant::now())); } None }
            530 => { self.clip.items.clear(); None }
            700..=719 => { self.calc_key(CALC_KEYS[(id - 700) as usize]); None }
            720..=729 => { if let Some((e, _)) = self.calc_hist.get((id - 720) as usize).cloned() { self.eds[2].set(&e); } None }""")
rep("pub struct View {", "pub struct View {\n    pub tr_lang_init: usize,")
rep("                view: View { title: String::new(),", "                view_tr_lang: 2,\n                view: View { tr_lang_init: 2, title: String::new(),")
rep("    eds: [crate::editor::Editor; 3],", "    view_tr_lang: usize,\n    eds: [crate::editor::Editor; 3],")

# ---- the new tabs and the editor drawing ----
rep("    fn tab_settings(&mut self) {", r'''    fn edit_format(&mut self, size: f32) -> IDWriteTextFormat {
        let key = ((size * 10.0) as u32 + 100000, false);
        if let Some(f) = self.fonts.get(&key) { return f.clone(); }
        unsafe {
            let f = self.dw.CreateTextFormat(w!("Segoe UI Variable Text"), None, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("")).unwrap();
            let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP);
            self.fonts.insert(key, f.clone());
            f
        }
    }

    /// A text field: frame, text with selection, blinking caret; `slot` 1..3 (translate, notes, calculator).
    fn editor(&mut self, slot: usize, x: f32, y: f32, w: f32, h: f32, size: f32, hint: &str) {
        let id = 899 + slot as u32;
        let t = self.reg(id, x, y, w, h);
        let foc = self.focus == slot;
        let (ar, ag, ab) = self.view.accent;
        self.rr(x, y, w, h, 16.0, c(1.0, 1.0, 1.0, 0.05 + 0.03 * t));
        if foc { self.stroke(x + 0.75, y + 0.75, w - 1.5, h - 1.5, 16.0, c(ar, ag, ab, 0.7), 1.5); }
        let ed = self.eds[slot - 1].clone();
        let fmt = self.edit_format(size);
        let (tx, ty, tw, th) = (x + 14.0, y + 12.0, w - 28.0, h - 24.0);
        if ed.text.is_empty() { self.text(hint, tx, ty, tw, size * 1.6, size, false, c(1.0, 1.0, 1.0, 0.35), 0); }
        unsafe {
            let Ok(lay) = self.dw.CreateTextLayout(&ed.text, &fmt, tw, th) else { return };
            let (ox, oy) = (tx + self.ox, ty + self.oy);
            if let Some((a, b)) = ed.selection() {
                let mut n = 0u32;
                let _ = lay.HitTestTextRange(a as u32, (b - a) as u32, 0.0, 0.0, None, &mut n);
                let mut ms = vec![DWRITE_HIT_TEST_METRICS::default(); n as usize];
                if lay.HitTestTextRange(a as u32, (b - a) as u32, 0.0, 0.0, Some(&mut ms), &mut n).is_ok() {
                    if let Some(br) = self.brush(c(ar, ag, ab, 0.45)) { for m in &ms { self.rt.FillRectangle(&rc(ox + m.left, oy + m.top, m.width.max(3.0), m.height), &br); } }
                }
            }
            if let Some(br) = self.brush(c(1.0, 1.0, 1.0, 0.95)) { self.rt.DrawTextLayout(D2D_POINT_2F { x: ox, y: oy }, &lay, &br, D2D1_DRAW_TEXT_OPTIONS_CLIP); }
            if foc && (self.blink.elapsed().as_millis() / 530) % 2 == 0 {
                let (mut px, mut py) = (0f32, 0f32);
                let mut m = DWRITE_HIT_TEST_METRICS::default();
                if lay.HitTestTextPosition(ed.cur as u32, false, &mut px, &mut py, &mut m).is_ok() {
                    if let Some(br) = self.brush(c(1.0, 1.0, 1.0, 1.0)) { self.rt.FillRectangle(&rc(ox + px, oy + py, 1.6, m.height.max(size * 1.2)), &br); }
                }
            }
            self.layouts.insert(slot, (lay, ox, oy));
        }
    }

    fn place_caret(&mut self, x: f32, y: f32) {
        let slot = self.focus;
        let Some((lay, ox, oy)) = self.layouts.get(&slot).cloned() else { return };
        unsafe {
            let (mut trailing, mut inside) = (Default::default(), Default::default());
            let mut m = DWRITE_HIT_TEST_METRICS::default();
            if lay.HitTestPoint(x - ox, y - oy, &mut trailing, &mut inside, &mut m).is_ok() {
                let e = &mut self.eds[slot - 1];
                e.cur = (m.textPosition as usize + if trailing.as_bool() { 1 } else { 0 }).min(e.text.len());
                if windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState(0x10) >= 0 { e.anc = e.cur; }
            }
        }
        self.blink = Instant::now();
    }

    /// Keyboard for the focused field; Esc closes the panel.
    pub fn key(&mut self, msg: u32, code: u16) -> Option<Act> {
        use crate::editor::KeyResult;
        if msg == WM_KEYDOWN && code == 0x1B { return Some(Act::Close); }
        if self.focus == 0 { return None; }
        let r = { let e = &mut self.eds[self.focus - 1]; if msg == WM_CHAR { e.char(code) } else { e.key(code) } };
        self.blink = Instant::now(); self.animating = true;
        match (self.focus, r) {
            (1, KeyResult::Changed) => self.tr_due = Some(Instant::now() + std::time::Duration::from_millis(450)),
            (2, KeyResult::Changed) => self.note_due = Some(Instant::now() + std::time::Duration::from_millis(1000)),
            (3, KeyResult::Enter) => self.calc_key("="),
            (_, KeyResult::Escape) => return Some(Act::Close),
            _ => {}
        }
        None
    }

    /// Background work: translation results, debounced translate and note saving.
    fn tick(&mut self) {
        while let Ok((out, from)) = self.tr_rx.try_recv() { self.tr_out = out; self.tr_from = from; self.tr_busy = false; self.animating = true; }
        if let Some(d) = self.tr_due { if Instant::now() >= d { self.tr_due = None; self.translate(); } }
        if let Some(d) = self.note_due { if Instant::now() >= d { self.note_due = None; let _ = std::fs::write(notes_path(), self.eds[1].string()); } }
    }

    fn translate(&mut self) {
        let text = self.eds[0].string();
        if text.trim().is_empty() { self.tr_out.clear(); return; }
        let mut tl = TR_LANGS[self.view_tr_lang].0.to_string();
        if tl.is_empty() { tl = if text.chars().filter(|c| ('а'..='я').contains(&c.to_lowercase().next().unwrap_or(' '))).count() * 2 > text.chars().filter(|c| c.is_alphabetic()).count() { "en".into() } else { "ru".into() }; }
        self.tr_busy = true;
        let tx = self.tr_tx.clone();
        std::thread::spawn(move || {
            let body = format!("q={}", crate::net::enc(&text));
            let path = format!("/translate_a/single?client=gtx&sl=auto&tl={tl}&dt=t");
            let r = crate::net::request("POST", "translate.googleapis.com", &path, "Content-Type: application/x-www-form-urlencoded;charset=UTF-8\r\n", Some(&body));
            let (out, from) = match r {
                Some(r) if r.code == 200 => {
                    let v: serde_json::Value = serde_json::from_str(&r.body).unwrap_or_default();
                    let out: String = v[0].as_array().map(|a| a.iter().filter_map(|s| s[0].as_str()).collect()).unwrap_or_default();
                    (out, v[2].as_str().unwrap_or("").to_string())
                }
                Some(r) if r.code == 429 => ("Google Translate refused the request (429 — too many requests from this network). Try again later.".into(), String::new()),
                _ => ("No connection to the translator.".into(), String::new()),
            };
            let _ = tx.send((out, from));
        });
    }

    fn tab_translate(&mut self) {
        let mut x = 24.0;
        for (i, (_, label)) in TR_LANGS.iter().enumerate() {
            let w = if i == 0 { 62.0 } else { 46.0 };
            let lab = if i == 0 { self.tr("Auto", "Авто").to_string() } else { label.to_string() };
            self.chip(400 + i as u32, x, 142.0, w, 28.0, &lab, self.view_tr_lang == i);
            x += w + 5.0;
        }
        if !self.tr_from.is_empty() { let f = format!("{} → {}", self.tr_from.to_uppercase(), TR_LANGS[self.view_tr_lang].1); self.text(&f, 560.0, 142.0, 160.0, 28.0, 11.5, true, c(1.0, 1.0, 1.0, 0.55), 2); }
        let hint = self.tr("Type or paste text", "Введите или вставьте текст").to_string();
        self.editor(1, 24.0, 180.0, 340.0, 232.0, 15.0, &hint);
        self.rr(376.0, 180.0, 344.0, 232.0, 16.0, c(1.0, 1.0, 1.0, 0.035));
        let out = if self.tr_busy && self.tr_out.is_empty() { "…".to_string() } else if self.tr_out.is_empty() { self.tr("Translation", "Перевод").to_string() } else { self.tr_out.clone() };
        let f = self.edit_format(15.0);
        let col = c(1.0, 1.0, 1.0, if self.tr_out.is_empty() { 0.35 } else { 0.95 });
        unsafe { let t: Vec<u16> = out.encode_utf16().collect(); if let Some(b) = self.brush(col) { self.rt.DrawText(&t, &f, &rc(390.0 + self.ox, 192.0 + self.oy, 316.0, 210.0), &b, D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL); } }
        self.button(410, 24.0, 424.0, 110.0, 34.0, self.tr("Paste", "Вставить"));
        self.button(411, 140.0, 424.0, 110.0, 34.0, self.tr("Clear", "Очистить"));
        let copied = self.flash.map_or(false, |(i, t)| i == 412 && t.elapsed().as_millis() < 1200);
        self.button(412, 586.0, 424.0, 134.0, 34.0, if copied { self.tr("Copied ✓", "Скопировано ✓") } else { self.tr("Copy", "Копировать") });
    }

    fn tab_notes(&mut self) {
        let hint = self.tr("Notes — saved automatically", "Заметки — сохраняются сами").to_string();
        self.editor(2, 24.0, 142.0, 696.0, 316.0, 15.0, &hint);
    }

    fn tab_clip(&mut self) {
        if self.clip.items.is_empty() {
            self.text(self.tr("Copy any text — it shows up here. Click an entry to copy it again.", "Скопируйте любой текст — он появится здесь. Клик по записи — снова скопировать."), 24.0, 240.0, 696.0, 30.0, 13.0, false, c(1.0, 1.0, 1.0, 0.5), 1);
            return;
        }
        let items: Vec<(String, std::time::SystemTime)> = self.clip.items.iter().take(6).cloned().collect();
        for (i, (t, when)) in items.iter().enumerate() {
            let y = 142.0 + i as f32 * 48.0;
            let id = 500 + i as u32;
            let h = self.reg(id, 24.0, y, 696.0, 42.0);
            let flash = self.flash.map_or(false, |(f, at)| f == id && at.elapsed().as_millis() < 900);
            let (ar, ag, ab) = self.view.accent;
            self.rr(24.0, y, 696.0, 42.0, 14.0, if flash { c(ar, ag, ab, 0.4) } else { c(1.0, 1.0, 1.0, 0.05 + 0.07 * h) });
            let one: String = t.split_whitespace().collect::<Vec<_>>().join(" ");
            self.text(&one, 40.0, y, 560.0, 42.0, 13.5, false, c(1.0, 1.0, 1.0, 0.92), 0);
            let ago = when.elapsed().map(|d| d.as_secs()).unwrap_or(0);
            let a = if ago < 60 { self.tr("now", "сейчас").to_string() } else if ago < 3600 { format!("{} {}", ago / 60, self.tr("min", "мин")) } else { format!("{} {}", ago / 3600, self.tr("h", "ч")) };
            self.text(&a, 610.0, y, 96.0, 42.0, 11.5, false, c(1.0, 1.0, 1.0, 0.45), 2);
        }
        self.button(530, 586.0, 434.0, 134.0, 30.0, self.tr("Clear all", "Очистить всё"));
    }

    fn calc_key(&mut self, k: &str) {
        let e = &mut self.eds[2];
        match k {
            "C" => e.set(""),
            "=" => { let s = e.string(); if let Some(v) = crate::calc::eval(&s) { let r = crate::calc::fmt(v); self.calc_hist.insert(0, (s, r.clone())); self.calc_hist.truncate(5); self.eds[2].set(&r); } }
            "⌫" => { let _ = e.char(8); }
            k => { let w: Vec<u16> = k.encode_utf16().collect(); e.insert(&w); }
        }
        self.focus = 3; self.animating = true;
    }

    fn tab_calc(&mut self) {
        self.editor(3, 24.0, 142.0, 420.0, 54.0, 22.0, "0");
        let live = crate::calc::eval(&self.eds[2].string()).map(crate::calc::fmt).unwrap_or_default();
        if !live.is_empty() { self.text(&format!("= {live}"), 24.0, 204.0, 420.0, 30.0, 18.0, true, c(1.0, 1.0, 1.0, 0.7), 2); }
        let hist = self.calc_hist.clone();
        for (i, (e, r)) in hist.iter().enumerate() {
            let y = 244.0 + i as f32 * 42.0;
            let h = self.reg(720 + i as u32, 24.0, y, 420.0, 36.0);
            self.rr(24.0, y, 420.0, 36.0, 12.0, c(1.0, 1.0, 1.0, 0.04 + 0.06 * h));
            self.text(&format!("{e} = {r}"), 38.0, y, 392.0, 36.0, 13.5, false, c(1.0, 1.0, 1.0, 0.8), 0);
        }
        for (i, k) in CALC_KEYS.iter().enumerate() {
            let (x, y) = (460.0 + (i % 4) as f32 * 65.0, 142.0 + (i / 4) as f32 * 64.0);
            let id = 700 + i as u32;
            let t = self.reg(id, x, y, 60.0, 58.0);
            let (ar, ag, ab) = self.view.accent;
            let op = matches!(*k, "÷" | "×" | "−" | "+" | "=");
            self.rr(x, y, 60.0, 58.0, 18.0, if op { c(ar, ag, ab, 0.45 + 0.25 * t) } else { c(1.0, 1.0, 1.0, 0.07 + 0.08 * t) });
            self.text(k, x, y, 60.0, 58.0, 19.0, true, c(1.0, 1.0, 1.0, 0.95), 1);
        }
    }

    fn tab_settings(&mut self) {''')
rep("const PRESETS: [u32; 12]", """const TR_LANGS: [(&str, &str); 9] = [("", "AUTO"), ("ru", "RU"), ("en", "EN"), ("kk", "KK"), ("de", "DE"), ("fr", "FR"), ("es", "ES"), ("zh-CN", "ZH"), ("tr", "TR")];
const CALC_KEYS: [&str; 20] = ["C", "(", ")", "÷", "7", "8", "9", "×", "4", "5", "6", "−", "1", "2", "3", "+", "0", ".", "⌫", "="];
pub fn notes_path() -> std::path::PathBuf { let d = std::path::PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("CapyOS"); let _ = std::fs::create_dir_all(&d); d.join("notes.txt") }
const PRESETS: [u32; 12]""")
# per-frame work, notes loaded once
rep("    pub fn render(&mut self) -> bool {\n", "    pub fn render(&mut self) -> bool {\n        self.tick();\n")
rep("    pub fn show(&mut self) {\n        self.shown = true; self.animating = true;",
    "    pub fn show(&mut self) {\n        if self.eds[1].text.is_empty() { if let Ok(n) = std::fs::read_to_string(notes_path()) { self.eds[1].set(&n); self.eds[1].changed = false; } }\n        self.shown = true; self.animating = true;")
p.write_text(s, encoding='utf-8', newline='\n'); print('tabs patched')

m = Path('src/main.rs'); t = m.read_text(encoding='utf-8')
def rep2(a, b):
    global t
    assert a in t, a[:110]; t = t.replace(a, b, 1)
rep2("mod content;\n", "mod calc;\nmod clip;\nmod content;\nmod editor;\n")
rep2("            Mute => sysctl::toggle_mute(),", "            Mute => sysctl::toggle_mute(),\n            Close => { if let Some(p) = self.panel.as_mut() { p.close(); } }")
rep2("                else if let Some(act) = app.panel.as_mut().and_then(|p| p.mouse(m, lp)) { app.panel_act(act); }",
     "                else if m == WM_CHAR || m == WM_KEYDOWN { if let Some(act) = app.panel.as_mut().and_then(|p| p.key(m, ((wp.0 >> 16) & 0xFFFF) as u16)) { app.panel_act(act); } }\n"
     "                else if m == WM_MOUSEWHEEL { }\n"
     "                else if let Some(act) = app.panel.as_mut().and_then(|p| p.mouse(m, lp)) { app.panel_act(act); }")
rep2("        WM_HOTKEY => {", """        WM_CLIPBOARDUPDATE => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() { if let Some(p) = app.panel.as_mut() { if p.clip.changed() { p.animating = true; } } } });
            LRESULT(0)
        }
        WM_HOTKEY => {""")
rep2("        SetTimer(hwnd, TIMER_PUMP, 16, None);", "        SetTimer(hwnd, TIMER_PUMP, 16, None);\n        let _ = windows::Win32::System::DataExchange::AddClipboardFormatListener(hwnd);")
m.write_text(t, encoding='utf-8', newline='\n'); print('main patched')
