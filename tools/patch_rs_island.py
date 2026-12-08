from pathlib import Path
p = Path('src/main.rs'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:100]; s = s.replace(a, b, 1)
rep("mod media;\n", "mod island;\nmod media;\n")
rep("struct App {\n    hwnd: HWND,\n", "struct App {\n    hwnd: HWND,\n    island: Option<island::Island>,\n")
rep("        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);",
    "        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);\n        let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);")
rep("        let (page_tx, page_rx) = mpsc::channel();",
    "        let island = match island::Island::create(hwnd) { Ok(i) => Some(i), Err(e) => { eprintln!(\"island: {e}\"); None } };\n        let (page_tx, page_rx) = mpsc::channel();")
rep("            hwnd, stage, page_rx,", "            hwnd, island, stage, page_rx,")
rep("        SetTimer(hwnd, TIMER_PUMP, 33, None);", "        SetTimer(hwnd, TIMER_PUMP, 16, None);")
rep("""                Update::Track(t) => self.track = t,
                Update::Cover(c) => {""", """                Update::Track(t) => {
                    if let (Some(i), Some(tr)) = (self.island.as_mut(), t.as_ref()) {
                        if i.title != tr.title || i.artist != tr.artist || i.playing != tr.playing {
                            i.title = tr.title.clone(); i.artist = tr.artist.clone(); i.playing = tr.playing; i.animating = true;
                        }
                    }
                    self.track = t;
                }
                Update::Cover(c) => {
                    if let Some(i) = self.island.as_mut() { i.set_cover(&c); }""")
rep("        if let Some(at) = self.show_at {", "        if let Some(i) = self.island.as_mut() { if i.animating { i.render(); } }\n        if let Some(at) = self.show_at {")
rep("        WM_TRAY => {", """        island::WM_ISLAND_CLICK => {
            APP.with(|a| if let Ok(mut g) = a.try_borrow_mut() { if let Some(app) = g.as_mut() {
                let hit = app.island.as_mut().and_then(|i| i.mouse(wp.0 as u32, lp));
                if let Some(b) = hit { let _ = app.cmd_tx.send(match b { 0 => media::Cmd::Prev, 1 => media::Cmd::PlayPause, _ => media::Cmd::Next }); }
            } });
            LRESULT(0)
        }
        WM_TRAY => {""")
p.write_text(s, encoding='utf-8', newline='\n'); print('island wired')
