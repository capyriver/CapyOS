import sys
from pathlib import Path
D = Path(sys.argv[1])
p = D / 'webstage.rs'; s = p.read_text(encoding='utf-8')
a = 'let _ = wv.add_ProcessFailed(&webview2_com::ProcessFailedEventHandler::create(Box::new(|_s, _a| { st_log("stage process failed"); PostMessageW(gW, WM_WSFAIL, 1, 0); Ok(()) })), &mut 0i64 as *mut i64 as _);'
assert s.count(a) == 1
s = s.replace(a, '''/* only a dead browser needs a new scene; a dead or hung page is reloaded; GPU / utility / ad-frame processes are
       restarted by the browser itself and must not touch the scene (restarting on those made the wallpaper drop out) */
    let _ = wv.add_ProcessFailed(&webview2_com::ProcessFailedEventHandler::create(Box::new(|_s, a| {
        let mut k = sw2::COREWEBVIEW2_PROCESS_FAILED_KIND(-1); if let Some(a) = a { let _ = a.ProcessFailedKind(&mut k); }
        st_log(&format!("stage process failed, kind {}", k.0));
        match k.0 { 0 => { PostMessageW(gW, WM_WSFAIL, 1, 0); } 1 | 2 => { if let Some(w) = &gWs.wv { let _ = w.Reload(); } } _ => {} }
        Ok(()) })), &mut 0i64 as *mut i64 as _);''', 1)
p.write_text(s, encoding='utf-8')
p = D / 'q8.rs'; s = p.read_text(encoding='utf-8')
i = s.index('        WM_WSFAIL => { static mut CR: [u32; 3] = [0; 3];')
j = s.index('        WM_WALLCLICK =>', i)
s = s[:i] + '''        WM_WSFAIL => {
            /* the browser scene is the only scene: after a crash it is started again (spaced out if it keeps failing);
               the built-in scene is used only when this PC has no WebView2 at all */
            static mut CR: [u32; 4] = [0; 4];
            if wp == 1 || webview2_loader_ok() { let t = now(); CR.rotate_left(1); CR[3] = t; let burst = CR[0] != 0 && t.wrapping_sub(CR[0]) < 60000;
                st_log(&format!("web scene stopped, starting it again{}", if burst { " in 5 s" } else { "" }));
                if gWall.enabled != 0 { wall_disable(); if burst { SetTimer(gW, 24, 5000, None); } else { wall_enable(); kick(); } } return 0; }
            st_log("no WebView2 on this PC, using the built-in scene"); gWs.failed = 1; if gWall.enabled != 0 { wall_disable(); wall_enable(); } 0 }
''' + s[j:]
a = "            if wp == 1 { if gFast == 0 { tick(); }"
assert s.count(a) == 1
s = s.replace(a, "            if wp == 24 { KillTimer(gW, 24); if gWall.restore != 0 && gWall.enabled == 0 { if wall_enable() { kick(); } } return 0; }\n" + a, 1)
p.write_text(s, encoding='utf-8'); print('ok')
