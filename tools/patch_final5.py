from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')
edit('tests/structural_test.py', [
 ("assert 'ratio < 0.85' in js                                              # tall clock: hours above minutes\n", ""),
 ("assert \"'PAUSE'\" in ps", "assert \"'PAUSE'\" in ps\n"
  "assert 'spotify_track_id' in ws and 'musicbrainz.org' in ws and 'spotify:track:%ls' in ws   # Spotify: the exact track, in the app\n"
  "assert 'MUSIC_VIDEO_TYPE_ATV' in ws and 'spotify_restore' in ws                          # YouTube Music: the song itself; apps stay in the background\n"
  "assert 'class=\"svcs\"' in js and \"'A|svc|'\" in js and 'static void ws_svc(' in ws         # dock: YouTube Music / Spotify / Apple Music / Amazon Music\n"
  "assert '.nolist #nbs .left{opacity:0;pointer-events:none}' in js                         # a hidden list does not show tooltips\n"
  "assert 'carOffT' in js                                                                     # covers on hover, lyrics back when the pointer leaves"),
])
edit('ПРОЧТИ.txt', [
 ("  в ширину; за верхний/нижний — в длину; за угол — в обе стороны. Если часы выше, чем шире, часы и минуты\n  встают друг над другом, как на iPhone. Двойной клик по часам — вернуть на место. Положение запоминается.",
  "  в ширину; за верхний/нижний — в длину (сами цифры становятся длиннее, как на iPhone); за угол — в обе стороны.\n  Двойной клик по часам — вернуть на место. Положение и размер запоминаются."),
 ("• Двойной клик по треку на рабочем столе включает его в вашем плеере, а не просто открывает браузер:\n  – YouTube Music, установленный из Chrome как приложение: трек запускается прямо в приложении,\n    старое окно приложения закрывается само (примерно через 10 секунд, когда новый трек уже заиграл);\n  – Spotify: открывается поиск трека в приложении Spotify.",
  "• Двойной клик по треку на рабочем столе включает именно этот трек в плеере, который сейчас играет:\n"
  "  – Spotify: трек сразу играет в приложении Spotify (его точный номер берётся из Deezer + MusicBrainz);\n"
  "    если номер не найден — открывается поиск в приложении, не в браузере;\n"
  "  – YouTube Music (приложение из Chrome): играет сама песня, а не караоке или каверы;\n"
  "  – окна плееров не выскакивают поверх того, что вы делаете.\n"
  "  Apple Music и Amazon Music: открывается поиск трека на их сайте.\n"
  "• Новая нижняя панель: обложка и трек, кнопки и полоса перемотки по центру, справа — выбор сервиса\n"
  "  (YouTube Music, Spotify, Apple Music, Amazon Music; зелёная точка — сервис запущен) и кнопки текста,\n"
  "  списка, звука и меню. Нажали на сервис — CapyOS управляет им, а если он не запущен — открывает его.\n"
  "• Обложки справа появляются при наведении и плавно уходят, когда курсор уходит, — снова текст песни.\n"
  "  Скрытый список слева больше не показывает подсказки."),
])
edit('README-3.13.txt', [
 ("  Double-click  src/webstage.inc ws_play_track: Spotify -> spotify: search.",
  "  Double-click  by the playing service (svc_now): Spotify -> Deezer ISRC (up to 4 releases) -> MusicBrainz url-rels ->\n"
  "                spotify:track:ID (plays in the app), else spotify:search:; the Spotify window is put back (minimized /\n"
  "                behind) for ~6 s. YouTube Music -> its search API, rows scored by type (ATV > OMV), exact title run and\n"
  "                artist. Apple / Amazon -> web search. Dock: A|svc|key picks the running session (PICK) or starts the app.\n"
  "                Older notes:"),
])
print('final5 ok')
