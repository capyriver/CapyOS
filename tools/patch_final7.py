from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')
edit('tests/structural_test.py', [
 ("assert 'class=\"svcs\"' in js and \"'A|svc|'\" in js and 'static void ws_svc(' in ws         # dock: YouTube Music / Spotify / Apple Music / Amazon Music",
  "assert 'class=\"menu\"' in js and \"'A|svc|'\" in js and \"'A|pick|'\" in js and 'static void ws_svc(' in ws and 'class=\"svcs\"' not in js   # services live in the \"...\" menu, not the dock\n"
  "assert \"data-act=\\\"panels\\\"\" in js and 'data-act=\"lyrics\"' not in js and \"data-act=\\\"covers\\\"\" in js   # one panels button; covers open with a click\n"
  "sp = (src / 'spotify_api.inc').read_text(encoding='utf-8')\n"
  "assert 'code_challenge_method=S256' in sp and '/v1/me/player/play' in sp and 'CryptProtectData' in sp and '127.0.0.1:8721/callback' in sp   # Spotify player API, PKCE, DPAPI\n"
  "assert 'cropTick' in js and 'getImageData' in js                                       # widescreen bars in clips are zoomed away\n"
  "assert '$sameArt' in ps and '$artTries' in ps                                           # the cover follows the track (players update it late)"),
 ("assert 'spotify_title_ok' in ws and 'LockSetForegroundWindow' in ws", "assert 'spotify_title_ok' in ws and 'WS_EX_LAYERED|WS_EX_TRANSPARENT' in ws"),
])
p = Path('ПРОЧТИ.txt'); s = p.read_text(encoding='utf-8')
s = s.replace("Новое в 3.13\n", """Новое в 3.13
• Spotify: переключение трека двойным кликом без всяких окон. Spotify больше не включает трек по ссылке,
  поэтому CapyOS переключает его через официальный Spotify Web API (нужен Premium). Один раз:
  1) зайдите на developer.spotify.com/dashboard → Create app;
  2) Redirect URI: http://127.0.0.1:8721/callback, отметьте «Web API», сохраните;
  3) скопируйте Client ID (32 символа);
  4) в CapyOS на рабочем столе: «⋯» → «Подключить Spotify», подтвердите вход в браузере.
  Вход запоминается (зашифрован Windows). Без этого двойной клик открывает трек/поиск в самом Spotify.
• Обложка берётся из самого плеера и меняется вместе с треком (Spotify / YouTube Music присылают её с задержкой —
  CapyOS дожидается настоящей).
• Клип всегда на весь экран: чёрные полосы внутри широкоформатных клипов автоматически срезаются.
• Часы — прозрачное стекло: сквозь цифры видно размытый фон, светлая кромка и блик.
• Нижняя панель: только управление, кнопка «панели» (показать/скрыть список и обложки разом), звук и «⋯».
  В «⋯» — выбор плеера (авто или любое запущенное приложение) и сервисы с настоящими значками.
  Обложки справа открываются по клику, а не при наведении.
""", 1)
p.write_text(s, encoding='utf-8', newline='\n')
r = Path('README-3.13.txt'); t = r.read_text(encoding='utf-8')
t = t.replace("CHANGES 3.12 -> 3.13\n", """CHANGES 3.12 -> 3.13
  Spotify API   src/spotify_api.inc: Spotify now only shows a track opened through a spotify: link, so double-click uses
                the Web API (PUT /v1/me/player/play, search by title/artist). Authorization Code + PKCE with the user's own
                Client ID (read from the clipboard on "Connect Spotify"), loopback redirect http://127.0.0.1:8721/callback
                served by a one-shot Winsock listener; the refresh token is stored with CryptProtectData. Fallback: the
                spotify: link, with the window made transparent/click-through while it takes the link.
  Cover         media-session.ps1 re-reads the thumbnail for ~5 s after a track change and never sends the previous
                track's picture for the new one (players update covers after the title).
  Clip          stage.js cropTick: a 64x36 frame copy finds the black bars inside widescreen videos; the video is scaled
                to hide them. More YouTube overlays hidden.
  Dock / menu   the dock keeps transport, panels (list + covers together), volume and "...". The "..." menu is drawn in
                the scene: player choice (A|pick|n) and services (A|svc|key) with their icons. Covers open on click.
""", 1)
r.write_text(t, encoding='utf-8', newline='\n')
print('final7 ok')
