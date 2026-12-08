from pathlib import Path
import sys
D = Path(sys.argv[1])
def patch(p, pairs):
    s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert s.count(a) == 1, (p.name, s.count(a), a[:80])
        s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8')

ws = D / 'nb-port' / 'src' / 'webstage.rs'
patch(ws, [
 ('    if nb_contains_ci(id, "amazon") { return "amazon"; }\n',
  '    if nb_contains_ci(id, "amazon") { return "amazon"; }\n    if nb_contains_ci(id, "soundcloud") { return "soundcloud"; }\n'),
 # switching the service in our menu: the song that was playing continues in the chosen service, in the background
 ('unsafe fn ws_svc(k: &str) {\n',
  'unsafe fn ws_svc(k: &str) {\n'
  '    let from = svc_now(); let (t, a) = (wcap(&gTrack, 300), wcap(&gArtist, 200));\n'
  '    if !t.is_empty() && !from.is_empty() && from != k && ["spotify", "ytm", "soundcloud", "apple", "amazon"].contains(&k) {\n'
  '        if gPlaying != 0 { media_send("PAUSE"); }\n'
  '        if k == "spotify" { gPlatform = PLATFORM_SPOTIFY; } else if k == "ytm" { gPlatform = PLATFORM_YTMUSIC; } platform_save();\n'
  '        for i in 0..(gSessN as usize).min(8) { if svc_key(&gSessId[i]) == k { gMediaPick = wcap(&gSessId[i], 200); let pk = gMediaPick.clone(); media_pick_send(Some(&pk)); break; } }\n'
  '        st_log(&format!("svc {} -> {}: continue \'{}\'", from, k, rs(&t)));\n'
  '        let job = WsPlay { q: wcap(&cf!("%ls %ls", &a, &t), 600), artist: a, title: t, album: false, svc: k.to_string() }; spawn(move || unsafe { ws_playtrack_thread(job) }); return;\n'
  '    }\n'),
 ('struct WsPlay { q: WS, artist: WS, title: WS, album: bool }', 'struct WsPlay { q: WS, artist: WS, title: WS, album: bool, svc: String }'),
 ('    let mut svk = svc_now().to_string();\n', '    let mut svk = if !job.svc.is_empty() { job.svc.clone() } else { svc_now().to_string() };\n'),
 ('    let job = WsPlay { q: wcap(&cf!("%ls %ls", artist, title), 600), artist: wcap(artist, 200), title: wcap(title, 300), album };',
  '    let job = WsPlay { q: wcap(&cf!("%ls %ls", artist, title), 600), artist: wcap(artist, 200), title: wcap(title, 300), album, svc: String::new() };'),
 ('    else if svk == "amazon" { let url = format!("https://music.amazon.com/search/{}", e);',
  '    else if svk == "soundcloud" { let url = format!("https://soundcloud.com/search/sounds?q={}", e); if noexec() { st_log(&format!("would open: {}", url)); } else { open_bg(&w(&url)); } }\n'
  '    else if svk == "amazon" { let url = format!("https://music.amazon.com/search/{}", e);'),
 ('unsafe fn noexec() -> bool {',
  '/// open without taking the screen: the window stays behind what the user is doing\n'
  'unsafe fn open_bg(what: &[u16]) -> bool { let fg = GetForegroundWindow(); let o = zs("open"); let z0 = z(what); let ok = ShellExecuteW(0, o.as_ptr(), z0.as_ptr(), null(), null(), SW_SHOWMINNOACTIVE as i32) as isize > 32; if ok && fg != 0 { for _ in 0..12 { Sleep(250); if GetForegroundWindow() != fg { SetForegroundWindow(fg); } } } ok }\n'
  'unsafe fn noexec() -> bool {'),
 ('    else if k == "amazon" { let mut exe = env_var("LOCALAPPDATA");',
  '    else if k == "soundcloud" { open_quiet(&w("https://soundcloud.com/discover")); }\n'
  '    else if k == "amazon" { let mut exe = env_var("LOCALAPPDATA");'),
])

st = D / 'nb' / 'src' / 'stage' / 'stage.js'
patch(st, [
 ("    { k: 'amazon', n: 'Amazon Music',",
  "    { k: 'soundcloud', n: 'SoundCloud', i: '<svg viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"12\" fill=\"#FF5500\"/><path d=\"M5 15.2v-2.6M6.6 15.6v-4.2M8.2 15.6v-5.1M9.8 15.6V9.2\" stroke=\"#fff\" stroke-width=\"1.1\" stroke-linecap=\"round\"/><path d=\"M11.2 15.6V8.7a4.1 4.1 0 0 1 4.1 3 2.25 2.25 0 1 1 .9 3.9z\" fill=\"#fff\"/></svg>' },\n"
  "    { k: 'amazon', n: 'Amazon Music',"),
])
print('ok')
