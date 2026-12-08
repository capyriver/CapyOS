from pathlib import Path
import re
p = Path('ПРОЧТИ.txt'); s = p.read_text(encoding='utf-8')
s = re.sub(r"• 16 языков интерфейса:.*?\n(  .*\n)*?  Новые языки переведены машинно, короткие слова проверены вручную\.\n",
 "• 15 языков интерфейса: English, Русский, 中文, Қазақша, Беларуская, Oʻzbekcha, Deutsch, Français,\n"
 "  Español, Italiano, Português, Türkçe, Polski, 日本語, 한국어 («Настройки» → «Язык интерфейса»).\n"
 "  Новые языки переведены машинно, короткие слова проверены вручную.\n"
 "• Переводчик: 39 языков. Сверху — основные (Авто, RU, EN, KK, DE, FR, ES, ZH), кнопка «Ещё…» открывает все.\n", s, flags=re.S)
assert '15 языков интерфейса' in s and 'Переводчик: 39 языков' in s
s = s.replace("  – Spotify: трек сразу играет в приложении Spotify (его точный номер берётся из Deezer + MusicBrainz);\n    если номер не найден — открывается поиск в приложении, не в браузере;",
 "  – Spotify: трек сразу играет в приложении Spotify (номер трека из Deezer + MusicBrainz, каждый проверяется\n    по названию); окно Spotify не выскакивает. Если точного номера нет — открывается поиск в Spotify;")
s = s.replace("  Скрытый список слева больше не показывает подсказки.", "  Скрытые части экрана (список, обложки, режим «только часы») больше не показывают подсказки.\n"
 "• Клип при запуске не мелькает: пока видео загружается, оно скрыто — сразу видна только сцена CapyOS.")
p.write_text(s, encoding='utf-8', newline='\n')
r = Path('README-3.13.txt'); t = r.read_text(encoding='utf-8')
t = t.replace("  Languages     16 UI languages.", "  Languages     15 UI languages (no Ukrainian). Translator: 39 target languages (LANGC/LANGN/LANGNN), a quick row + full grid.\n               ")
t = t.replace("  Tab bar       icons only;", "  Video view    hidden (put_IsVisible FALSE) from NavigationStarting until 300 ms after the page's READY; black default\n                background; the scene host window paints black. Nothing of the video site is ever on screen.\n  Spotify       candidates from MusicBrainz (ISRC, then recording search) are verified by title via open.spotify.com/oembed;\n                LockSetForegroundWindow while the URI is handed over, the window is re-minimized every 25 ms for 6 s.\n  Tab bar       icons only;")
r.write_text(t, encoding='utf-8', newline='\n')
q = Path('tests/structural_test.py'); u = q.read_text(encoding='utf-8')
u = u.replace("assert 'carOffT' in js", "assert 'carOffT' in js and 'function hiddenPart' in js and \"cs.pointerEvents\" not in js   # hidden parts: no hover, no tooltip\n"
 "assert 'put_IsVisible(gWs.ctl,FALSE)' in ws and 'gWs.showAt=now()+300' in ws                 # the video page is never shown while it loads\n"
 "assert 'spotify_title_ok' in ws and 'LockSetForegroundWindow' in ws                           # Spotify: verified track, no window in front\n"
 "assert '#define NLANG 40' in q1 and '\"uk\"' not in q1 and 'ID_LANG_MORE' in q1                 # translator: 39 languages, no Ukrainian")
q.write_text(u, encoding='utf-8', newline='\n'); print('final6 ok')
