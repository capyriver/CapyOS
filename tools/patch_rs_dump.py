from pathlib import Path
p = Path('src/stage.rs'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:100]; s = s.replace(a, b, 1)
# test window can live off-screen: nothing appears on the user's monitor
rep("                let h = CreateWindowExW(WS_EX_TOOLWINDOW, w!(\"CapyOSRsStage\"), w!(\"CapyOS Stage (Rust)\"), WS_POPUP | WS_VISIBLE, mr.left + 40, mr.top + 40, pw, ph, None, None, inst, None)?;\n                (h, (mr.left + 40, mr.top + 40))",
    "                let off = std::env::args().any(|a| a == \"--offscreen\");\n"
    "                let (px, py) = if off { (-pw - 4000, 0) } else { (mr.left + 40, mr.top + 40) };\n"
    "                let h = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!(\"CapyOSRsStage\"), w!(\"CapyOS Stage (Rust)\"), WS_POPUP | WS_VISIBLE, px, py, pw, ph, None, None, inst, None)?;\n"
    "                (h, (px, py))")
rep("    pub fn navigate(&self, url: &str) {", r'''    /// Test harness: the page as a PNG file, straight from WebView2 (no screen capture).
    pub fn dump(&self, path: &str) {
        unsafe {
            use windows::Win32::UI::Shell::SHCreateStreamOnFileEx;
            use windows::Win32::System::Com::{STGM_CREATE, STGM_WRITE};
            if let Ok(stream) = SHCreateStreamOnFileEx(&HSTRING::from(path), (STGM_CREATE | STGM_WRITE).0, 0x80, true, None) {
                let st2 = stream.clone();
                let _ = self.webview.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &stream,
                    &webview2_com::CapturePreviewCompletedHandler::create(Box::new(move |_| { let _ = &st2; Ok(()) })));
            }
        }
    }

    pub fn navigate(&self, url: &str) {''')
p.write_text(s, encoding='utf-8', newline='\n')
m = Path('src/main.rs'); t = m.read_text(encoding='utf-8')
a = "        if let Some(at) = self.show_at {"
assert a in t
t = t.replace(a, r'''        // test harness: --dump SECONDS FILE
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
''' + a, 1)
# page log lines for debugging (L|..., V|..., E|...)
a = "                stage::PageMsg::Rects(r) => input::set_rects(&r),"
assert a in t
t = t.replace(a, a + "\n                stage::PageMsg::Other(o) => { if std::env::args().any(|x| x == \"--dev\") { let _ = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join(\"nb_rs.log\")).and_then(|mut f| { use std::io::Write; writeln!(f, \"page: {o}\") }); } }", 1)
m.write_text(t, encoding='utf-8', newline='\n')
print('dump ok')
