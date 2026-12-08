from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')
edit('src/spotify_api.inc', [("  gSpa.busy=0; PostMessageW(gW,WM_WSIN+0,0x7F,0); return 0; }", "  gSpa.busy=0; return 0; }")])
edit('src/webstage.inc', [
 ("static DWORD WINAPI ws_playtrack_thread(void* p){", '#include "spotify_api.inc"\nstatic DWORD WINAPI ws_playtrack_thread(void* p){'),
 # Spotify with a login: the player API switches the track, nothing else is touched
 ('  if(job->album){ /* an album: its first track */',
  '  if(!wcscmp(svk,L"spotify")&&!noexec()&&spa_connected()){ if(spa_play(job->title,job->artist,job->album)){ free(job); return 0; } st_log("spotify api: not played, using the app link"); }\n'
  '  if(job->album){ /* an album: its first track */'),
 ('  else if(!wcscmp(a,L"svc")&&arg){ ws_svc(arg); ws_state(1); }',
  '  else if(!wcscmp(a,L"svc")&&arg){ ws_svc(arg); ws_state(1); }\n  else if(!wcscmp(a,L"spconnect")){ if(spa_connected()&&arg&&!wcscmp(arg,L"off")) spa_disconnect(); else spa_connect(); ws_state(1); }'),
 ('    jb_s(&j,L"],\\"pick\\":"); jb_i(&j,pk); }', '    jb_s(&j,L"],\\"pick\\":"); jb_i(&j,pk); jb_s(&j,L",\\"spapi\\":"); jb_i(&j,spa_connected()?2:gSpa.busy?1:0); }'),
 ("static const WCHAR* svc_now(void); static void svc_running(WCHAR* out,int n); static const WCHAR* svc_key(const WCHAR* id);",
  "static const WCHAR* svc_now(void); static void svc_running(WCHAR* out,int n); static const WCHAR* svc_key(const WCHAR* id); static int spa_connected(void); static struct SpaFwd* spa_fwd; extern int spa_busy_flag(void);"),
])
# the struct forward hack is not needed: gSpa is declared before use only if the include comes earlier -> move the include up instead
p = Path('src/webstage.inc'); s = p.read_text(encoding='utf-8')
s = s.replace(" static struct SpaFwd* spa_fwd; extern int spa_busy_flag(void);", "")
s = s.replace('#include "spotify_api.inc"\nstatic DWORD WINAPI ws_playtrack_thread(void* p){', 'static DWORD WINAPI ws_playtrack_thread(void* p){', 1)
a = "/* MusicBrainz allows about one request per second"
s = s.replace(a, "static int norm_title_fwd;\n" + a, 1)
p.write_text(s, encoding='utf-8', newline='\n')
# spotify_api.inc needs js_str/norm_title, ws_state needs gSpa: put the include right after norm_title, and declare gSpa users early
s = p.read_text(encoding='utf-8')
s = s.replace("static int norm_title_fwd;\n", "", 1)
i = s.index("static int spotify_title_ok(")
s = s[:i] + '#include "spotify_api.inc"\n' + s[i:]
p.write_text(s, encoding='utf-8', newline='\n')
edit('build.sh', [("-lcomdlg32 -lcrypt32", "-lcomdlg32 -lcrypt32 -lws2_32")])
# scene menu: connect item
j = Path('src/stage/stage.js'); t = j.read_text(encoding='utf-8')
a = "<div class=\"mh\" data-l=\"menuSvc\"></div><div class=\"msvc\">"
assert a in t
t = t.replace("<div class=\"msvc\">${SVC.map(", "<div class=\"msvc\">${SVC.map(", 1)
a = "`).join('')}</div></div>\n        <div class=\"tip\"></div>"
assert a in t
t = t.replace(a, "`).join('')}<div class=\"mi hit spc\" data-act=\"spconnect\"><span class=\"mic gen\">${I.link}</span><span class=\"mt2\"></span></div><div class=\"mnote\"></div></div></div>\n        <div class=\"tip\"></div>", 1)
a = "    panels: '<svg"
assert a in t
t = t.replace(a, "    link: '<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\"><path d=\"M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1\"/><path d=\"M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1\"/></svg>',\n" + a, 1)
a = "    el.menu.querySelectorAll('.msvc .mi').forEach(e => {"
assert a in t
t = t.replace(a, """    { const sp = el.menu.querySelector('.spc'), st = S.spapi || 0; sp.querySelector('.mt2').textContent = t(st === 2 ? 'spOn' : st === 1 ? 'spWait' : 'spConnect'); sp.classList.toggle('sel', st === 2);
      el.menu.querySelector('.mnote').textContent = st === 2 ? '' : t('spHelp'); }
    el.menu.querySelectorAll('.msvc .mi[data-act=svc]').forEach(e => {""", 1)
t = t.replace("    el.menu.querySelectorAll('.msvc .mi').forEach(e => { e.classList.toggle('run', run.includes(e.dataset.k)); e.classList.toggle('sel', e.dataset.k === S.svc); });", "", 1)
t = t.replace("""    el.menu.querySelectorAll('.msvc .mi[data-act=svc]').forEach(e => {""", """    el.menu.querySelectorAll('.msvc .mi[data-act=svc]').forEach(e => { e.classList.toggle('run', run.includes(e.dataset.k)); e.classList.toggle('sel', e.dataset.k === S.svc); });""", 1)
a = "      case 'pick': send('A|pick|' + k);"
assert a in t
t = t.replace(a, "      case 'spconnect': send('A|spconnect|' + ((S.spapi || 0) === 2 && dbl ? 'off' : 'on')); S.spapi = 1; renderMenu(); break;\n" + a, 1)
t = t.replace("'svc', 'svcs', 'sessions', 'pick']", "'svc', 'svcs', 'sessions', 'pick', 'spapi']", 1)
t = t.replace("  #nbs .menu .msess{", "  #nbs .menu .mnote{font-size:11.5px;line-height:1.35;opacity:.6;padding:4px 12px 6px}#nbs .menu .mnote:empty{display:none}\n  #nbs .menu .msess{", 1)
t = t.replace("panels: 'Show or hide the panels', menuPlayer: 'Player', menuAuto: 'Automatic — what is playing now', menuSvc: 'Services' },",
 "panels: 'Show or hide the panels', menuPlayer: 'Player', menuAuto: 'Automatic — what is playing now', menuSvc: 'Services', spConnect: 'Connect Spotify (switch without windows)', spWait: 'Waiting for Spotify in the browser…', spOn: 'Spotify connected', spHelp: 'Once: create an app at developer.spotify.com with redirect URI http://127.0.0.1:8721/callback, copy its Client ID, then press Connect.' },", 1)
t = t.replace("panels: 'Показать или скрыть панели', menuPlayer: 'Плеер', menuAuto: 'Автоматически — что играет сейчас', menuSvc: 'Сервисы' },",
 "panels: 'Показать или скрыть панели', menuPlayer: 'Плеер', menuAuto: 'Автоматически — что играет сейчас', menuSvc: 'Сервисы', spConnect: 'Подключить Spotify (без окон)', spWait: 'Жду подтверждения Spotify в браузере…', spOn: 'Spotify подключён', spHelp: 'Один раз: создайте приложение на developer.spotify.com, Redirect URI http://127.0.0.1:8721/callback, скопируйте его Client ID и нажмите «Подключить».' },", 1)
t = t.replace("panels: '显示或隐藏面板', menuPlayer: '播放器', menuAuto: '自动 — 正在播放的', menuSvc: '服务' },",
 "panels: '显示或隐藏面板', menuPlayer: '播放器', menuAuto: '自动 — 正在播放的', menuSvc: '服务', spConnect: '连接 Spotify（无窗口切歌）', spWait: '等待浏览器中的 Spotify 授权…', spOn: 'Spotify 已连接', spHelp: '一次性：在 developer.spotify.com 创建应用，回调地址 http://127.0.0.1:8721/callback，复制 Client ID 后点击连接。' },", 1)
j.write_text(t, encoding='utf-8', newline='\n')
print('spa wired')
