from pathlib import Path
p = Path('src/main.rs'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:100]; s = s.replace(a, b, 1)
rep("mod island;\nmod media;\n", "mod content;\nmod input;\nmod island;\nmod media;\nmod net;\nmod play;\n")
rep("    Apps(Vec<media::App>),\n}", "    Apps(Vec<media::App>),\n    /// (generation, ready-to-post JSON for the scene)\n    Page(u64, String),\n}")
rep("    tip: String,\n}", "    tip: String,\n    gen: u64,\n    content_key: String,\n    page_cache: Vec<String>,\n    upd_tx: Sender<Update>,\n    ptr: (i32, i32),\n}")
rep("        let (upd_tx, upd_rx) = mpsc::channel();", "        let (upd_tx, upd_rx) = mpsc::channel();\n        let upd_tx2 = upd_tx.clone();")
rep("            last_state: String::new(), last_state_at: Instant::now(), cfg, tip: String::new(),\n        }));",
    "            last_state: String::new(), last_state_at: Instant::now(), cfg, tip: String::new(),\n            gen: 0, content_key: String::new(), page_cache: vec![], upd_tx: upd_tx2, ptr: (-99999, -99999),\n        }));\n"
    "        APP.with(|a| if let Some(app) = a.borrow().as_ref() { if let Some(st) = &app.stage { input::start(hwnd, st.origin); } });")
# clip mode in the state
rep("\\\"mode\\\":0,", "\\\"mode\\\":2,")
# content per track, page messages, pointer
rep("                Update::Apps(a) => self.apps = a,", """                Update::Apps(a) => self.apps = a,
                Update::Page(g, json) => if g == self.gen { if self.ready { if let Some(st) = &self.stage { st.post(&json); } } self.page_cache.push(json); },""")
rep("        if let Some(i) = self.island.as_mut() { if i.animating { i.render(); } }",
    """        self.content();
        self.pointer();
        if let Some(i) = self.island.as_mut() { if i.animating { i.render(); } }""")
rep("                stage::PageMsg::Ready => { self.ready = true; self.show_at = Some(Instant::now() + Duration::from_millis(300)); self.send_state(true); }",
    """                stage::PageMsg::Ready => {
                    self.ready = true; self.show_at = Some(Instant::now() + Duration::from_millis(300)); self.send_state(true);
                    input::ENABLED.store(true, std::sync::atomic::Ordering::Relaxed);
                    if let Some(st) = &self.stage { for j in &self.page_cache { st.post(j); } }
                }
                stage::PageMsg::Rects(r) => input::set_rects(&r),""")
rep("    fn action(&mut self, a: &str, arg: &str) {", """    /// New song: lyrics, albums, top songs and the clip are fetched on a worker thread.
    fn content(&mut self) {
        let Some(t) = self.track.clone() else { return };
        if t.title.is_empty() { return; }
        let key = format!("{}\\n{}", t.artist, t.title);
        if key == self.content_key { return; }
        self.content_key = key;
        self.gen += 1;
        self.page_cache.clear();
        let (g, tx) = (self.gen, self.upd_tx.clone());
        let video_off = format!("{{\\"type\\":\\"video\\",\\"id\\":null,\\"url\\":\\"\\",\\"pos\\":{}}}", t.pos_ms.max(0));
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
                let _ = tx3.send(Update::Page(g, format!("{{\\"type\\":\\"video\\",\\"id\\":{},\\"url\\":\\"\\",\\"pos\\":{}}}", stage::js(&id), t3.pos_ms.max(0))));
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
            if !(k == "leave" && self.ptr.0 < 0) { st.post(&format!("{{\\"type\\":\\"in\\",\\"k\\":\\"{k}\\",\\"x\\":{},\\"y\\":{},\\"d\\":0}}", p.0, p.1)); }
            self.ptr = p;
        }
    }

    fn input(&mut self, k: usize, lp: LPARAM) {
        let Some(st) = &self.stage else { return };
        let (x, y) = ((lp.0 & 0xFFFF) as i16 as i32, ((lp.0 >> 16) & 0xFFFF) as i16 as i32);
        let (kind, d) = match k & 0xFF { 1 => ("down", 0), 2 => ("up", 0), _ => ("wheel", (k >> 8) as i16 as i32) };
        st.post(&format!("{{\\"type\\":\\"in\\",\\"k\\":\\"{kind}\\",\\"x\\":{x},\\"y\\":{y},\\"d\\":{d}}}"));
    }

    fn action(&mut self, a: &str, arg: &str) {
        if a == "playtrack" || a == "playalbum" {
            let mut it = arg.splitn(2, '\\t');
            let (title, artist) = (it.next().unwrap_or("").to_string(), it.next().unwrap_or("").to_string());
            let svc = self.track.as_ref().map(|t| svc_key(&t.app)).unwrap_or("");
            play::play(svc, &title, &artist, a == "playalbum");
            return;
        }""")
rep("        WM_TRAY => {", """        input::WM_STAGE_IN => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() { app.input(wp.0, lp); } });
            LRESULT(0)
        }
        WM_TRAY => {""")
p.write_text(s, encoding='utf-8', newline='\n'); print('content wired')
