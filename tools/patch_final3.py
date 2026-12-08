from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')
edit('src/stage/stage.js', [("      case 'video': send('L|video ' + (m.id || '-') + ' mode=' + S.mode + ' root=' + !!root); S.video = m.id || null;", "      case 'video': S.video = m.id || null;")])
edit('tests/structural_test.py', [
 ("assert 'videoRenderer' in cw and 'clip_sync' in cw", "assert 'MUSIC_VIDEO_TYPE_OMV' in cw and 'ytm_omv' in cw and 'clip_sync' in cw   # only the official video, from the YouTube Music catalogue"),
 ("assert 'NBSix' in js and 'backdrop-filter' in js and 'pickQuality' in js",
  "assert 'CLK_H' in js and 'ghi' in js and 'gdk' in js and 'backdrop-filter' in js and 'pickQuality' in js   # iPhone-style glass clock\n"
  "assert 'showMel' in js and 'class=\"mel\"' in js                         # melody sign where there are no words\n"
  "assert 'new MutationObserver((_, o)' in js                               # early style waits for the root element (it used to kill the scene)"),
])
edit('ПРОЧТИ.txt', [
 ("• Сцена рабочего стола неподвижна", """• Часы как на экране блокировки iPhone: высокие вытянутые цифры со скруглёнными краями, «стеклянные» —
  светлая кромка сверху-слева, мягкая тень снизу-справа, матовое стекло; список треков лежит поверх часов.
• Где в песне нет слов (вступление, проигрыш, конец) — знак мелодии ♪ с бегущими точками, как в Spotify.
  У трека без текста — тоже ♪, а не пустота.
• Клип берётся из каталога YouTube Music: только официальный клип трека (тот, что YouTube Music показывает в режиме
  «Видео»), без фан-видео и lyric-видео. Нет официального клипа — видео из Apple Music, иначе обложка.
  Исправлена причина, по которой клип иногда вообще не появлялся.
• Сцена рабочего стола неподвижна"""),
 ("• youtube.com — поиск клипа и его просмотр во встроенном движке (реклама блокируется);",
  "• music.youtube.com — поиск официального клипа; youtube.com — его показ во встроенном движке (реклама блокируется);"),
])
edit('README-3.13.txt', [
 ("  RGB studio", """  Clock         canvas masks: condensed Bahnschrift stretched vertically, corners rounded (blur + alpha threshold), lit and
                shaded edge masks over a frosted backdrop fill; the list sits above it in depth.
  Lyrics        a melody sign replaces the empty stage in intros, breaks and outros, and for tracks without lyrics.
  Music video   clip_web.inc ytm_omv: YouTube Music search API (WEB_REMIX); the first MUSIC_VIDEO_TYPE_OMV result is used,
                so only official videos play; then the Apple Music video preview; otherwise the cover.
                Fix: the early YouTube style insert ran before the document had a root element on some loads, threw, and
                stopped the whole scene script (no video). It now waits for the root element.
  RGB studio"""),
])
print('final3 ok')
