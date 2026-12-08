from pathlib import Path
import sys, re
R = Path(sys.argv[1])
def ed(f, a, b, n=1):
    p = R / f; s = p.read_text(encoding='utf-8'); assert a in s, (f, a[:70]); p.write_text(s.replace(a, b, n), encoding='utf-8')
# 1. edge glow follows our own track's beat (120 BPM) during tours, not whatever the PC is playing
ed('nb-port/src/wall_a.rs', 'pub unsafe fn wall_peak() -> f32 {\n',
   'pub unsafe fn wall_peak() -> f32 {\n    if gTourT0 != 0 { let ms = now().wrapping_sub(gTourT0) as f32; let ph = (ms % 500.0) / 500.0; gWallPeak = 0.22 + 0.5 * (-ph * 5.0).exp(); return gWallPeak; }\n')
# 2. our own song "Holiday" by CapyOS, with original lyrics
t = (R / 'nb-port/src/tour.rs').read_text(encoding='utf-8')
i = t.index('const TOUR_LRC: &str = "'); j = t.index('";', i) + 2
lrc = ['[00:00.40]Pack the sun in your pocket', '[00:02.80]Leave the grey city behind', '[00:05.20]Every song is a postcard', '[00:07.60]Every road is a sign',
       '[00:10.00]It\'s a holiday, holiday', '[00:12.40]Turn the music up high', '[00:14.80]It\'s a holiday, holiday', '[00:17.20]Under one endless sky']
t = t[:i] + 'const TOUR_LRC: &str = "' + '\\n'.join(lrc) + '";' + t[j:]
t = t.replace('gTrack = w("Midnight Drive"); gArtist = w("Neon Coast");', 'gTrack = w("Holiday"); gArtist = w("CapyOS");')
t = t.replace('clip_hist_add(&w("Midnight Drive - Neon Coast"));', 'clip_hist_add(&w("Holiday - CapyOS"));')
t = t.replace('GdipCreateLineBrush(&a, &c, 0xFFFF375F, 0xFF3A1C9E, WrapModeTileFlipXY, &mut lg)', 'GdipCreateLineBrush(&a, &c, 0xFFFFB13B, 0xFFE8324F, WrapModeTileFlipXY, &mut lg)')
(R / 'nb-port/src/tour.rs').write_text(t, encoding='utf-8')
# 3. videos loop cleanly: no 3D swing, no fades (they showed black side bars on every loop)
v = (R / 'tools/make_video.py').read_text(encoding='utf-8')
i = v.index('def camera(dur):'); j = v.index('def encoder', i)
v = v[:i] + 'def camera(dur):   # plain frames: the site loops these videos, so no fly-in or fades\n    return "null"\n' + v[j:]
v = v.replace("'-af', f'afade=t=in:d=0.4,afade=t=out:st={dur - 1.0:.2f}:d=1.0', ", '')
(R / 'tools/make_video.py').write_text(v, encoding='utf-8')
# 4. sunny major-key arrangement for "Holiday"
m = (R / 'tools/make_music.py').read_text(encoding='utf-8')
m = m.replace('# chords: Am - F - C - G (2 bars each), voiced low and wide\nprog = [(57, 60, 64, 69), (53, 57, 60, 65), (55, 60, 64, 67), (55, 59, 62, 67)]',
              '# "Holiday": C - G - Am - F (2 bars each), bright and wide\nprog = [(60, 64, 67, 72), (55, 59, 62, 67), (57, 60, 64, 69), (53, 57, 60, 65)]')
m = m.replace('"""Original synthwave soundtrack', '"""Original song "Holiday" (synth-pop) as the soundtrack')
(R / 'tools/make_music.py').write_text(m, encoding='utf-8')
print('ok')
