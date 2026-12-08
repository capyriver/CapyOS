from pathlib import Path
import sys
p = Path(sys.argv[1]); s = p.read_text(encoding='utf-8')
def ed(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:80])
    s = s.replace(a, b, 1)

ed("const WM_DONE: u32 = WM_APP + 2;",
   "const WM_DONE: u32 = WM_APP + 2;\nconst WM_ASK: u32 = WM_APP + 3;\n"
   "/// update prompt: 0 none, 1 waiting for the user, 2 update, 3 cancel\n"
   "static ASK: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);\n"
   "static mut gHot: i32 = 0;\n"
   "fn btn_rects() -> (RECT, RECT) { (RECT { left: 104, top: 112, right: 234, bottom: 146 }, RECT { left: 246, top: 112, right: 356, bottom: 146 }) }")

# the app always starts through the launcher, which passes this flag
ed('let args = w("--dev --offscreen --quit-after 4");',
   'let args = w(if test_root().is_some() { "--dev --offscreen --quit-after 4 --from-launcher" } else { "--from-launcher" });')
ed("ShellExecuteW(0, o.as_ptr(), exe.as_ptr(), if test_root().is_some() { args.as_ptr() } else { null() }, d.as_ptr(), SW_SHOWNORMAL as i32)",
   "ShellExecuteW(0, o.as_ptr(), exe.as_ptr(), args.as_ptr(), d.as_ptr(), SW_SHOWNORMAL as i32)")

# a new version: ask first; Cancel means CapyOS does not start
ed("    if !installed_ok(&dir, &m) {\n",
   "    if !installed_ok(&dir, &m) {\n"
   "        if have && !std::env::args().any(|a| a == \"--yes\") {\n"
   "            let cur = std::fs::read_to_string(dir.join(\"version.txt\")).unwrap_or_default();\n"
   "            let msg = if cur.trim().is_empty() { format!(\"CapyOS {} is available. Update to continue.\", m.version) } else { format!(\"CapyOS {} is available (you have {}). Update to continue.\", m.version, cur.trim()) };\n"
   "            ASK.store(1, std::sync::atomic::Ordering::SeqCst); unsafe { PostMessageW(gWnd, WM_ASK, 0, Box::into_raw(Box::new(msg)) as isize); }\n"
   "            while ASK.load(std::sync::atomic::Ordering::SeqCst) == 1 { unsafe { Sleep(50); } }\n"
   "            if ASK.load(std::sync::atomic::Ordering::SeqCst) != 2 { return Ok(()); }\n"
   "        }\n")

# paint: two buttons while asking, no progress bar
ed("    if !gError { let (x, y, wd) = (104, 112, rc.right - 128);",
   "    let asking = ASK.load(std::sync::atomic::Ordering::SeqCst) == 1;\n"
   "    if asking { let (b1, b2) = btn_rects(); let rr = |r: &RECT, c: u32, hot: bool| { let br = CreateSolidBrush(c); let pen = CreatePen(PS_SOLID as i32, 1, if hot { rgb(255, 255, 255) } else { c }); let ob = SelectObject(mdc, br); let op = SelectObject(mdc, pen); RoundRect(mdc, r.left, r.top, r.right, r.bottom, 16, 16); SelectObject(mdc, ob); SelectObject(mdc, op); DeleteObject(br); DeleteObject(pen); };\n"
   "        rr(&b1, if gHot == 1 { rgb(245, 70, 98) } else { rgb(232, 50, 79) }, gHot == 1); rr(&b2, if gHot == 2 { rgb(58, 58, 68) } else { rgb(40, 40, 48) }, gHot == 2);\n"
   "        SetTextColor(mdc, rgb(255, 255, 255)); let (mut c1, mut c2) = (b1, b2); let t1 = w(\"Update\"); let t2 = w(\"Cancel\"); DrawTextW(mdc, t1.as_ptr(), -1, &mut c1, DT_CENTER | DT_VCENTER | DT_SINGLELINE); DrawTextW(mdc, t2.as_ptr(), -1, &mut c2, DT_CENTER | DT_VCENTER | DT_SINGLELINE); }\n"
   "    if !gError && !asking { let (x, y, wd) = (104, 112, rc.right - 128);")

ed("        WM_DESTROY => { PostQuitMessage(0); 0 }",
   "        WM_ASK => { gStatus = *Box::from_raw(lp as *mut String); KillTimer(h, 1); ShowWindow(h, SW_SHOWNORMAL); SetForegroundWindow(h); InvalidateRect(h, null(), 0); 0 }\n"
   "        WM_MOUSEMOVE | WM_LBUTTONUP if ASK.load(std::sync::atomic::Ordering::SeqCst) == 1 => {\n"
   "            let pt = POINT { x: (lp & 0xFFFF) as i16 as i32, y: ((lp >> 16) & 0xFFFF) as i16 as i32 }; let (b1, b2) = btn_rects();\n"
   "            let hot = if PtInRect(&b1, pt) != 0 { 1 } else if PtInRect(&b2, pt) != 0 { 2 } else { 0 };\n"
   "            if m == WM_LBUTTONUP && hot != 0 { ASK.store(if hot == 1 { 2 } else { 3 }, std::sync::atomic::Ordering::SeqCst); gHot = 0; if hot == 1 { gStatus = \"Preparing the update…\".into(); } InvalidateRect(h, null(), 0); return 0; }\n"
   "            if hot != gHot { gHot = hot; InvalidateRect(h, null(), 0); } SetCursor(LoadCursorW(0, if hot != 0 { IDC_HAND } else { IDC_ARROW })); 0 }\n"
   "        WM_CLOSE if ASK.load(std::sync::atomic::Ordering::SeqCst) == 1 => { ASK.store(3, std::sync::atomic::Ordering::SeqCst); 0 }\n"
   "        WM_DESTROY => { PostQuitMessage(0); 0 }")
p.write_text(s, encoding='utf-8'); print('ok')
