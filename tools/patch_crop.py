from pathlib import Path
p = Path('src/stage/stage.js'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:120]; s = s.replace(a, b, 1)
rep("#movie_player video{position:fixed!important;left:0!important;top:0!important;width:100vw!important;height:100vh!important;object-fit:cover!important;transition:opacity .8s}",
    "#movie_player video{position:fixed!important;left:0!important;top:0!important;width:100vw!important;height:100vh!important;object-fit:cover!important;transition:opacity .8s,transform 1.2s cubic-bezier(.2,.8,.2,1)!important;transform-origin:50% 50%!important}\n"
    "  .ytp-autonav-endscreen-upnext-container,.html5-endscreen,.ytp-videowall-still,.ytp-caption-window-container,.ytp-iv-player-content,.ytp-autonav-overlay,.ytp-error,.ytp-offline-slate,.ytp-bezel,.ytp-doubletap-ui-legacy,.ytp-ad-overlay-container,.ytp-cued-thumbnail-overlay,.ytp-storyboard-framepreview{display:none!important}")
rep("  if (onYT) setInterval(ytTick, 2000);", r"""  if (onYT) setInterval(ytTick, 2000);
  /* Many music videos are widescreen films padded with black bars inside the 16:9 picture.
     Every few seconds a 64x36 copy of the frame is measured and the video is zoomed just enough to hide the bars. */
  const crop = { c: null, x: null, s: 1, dy: 0 };
  function cropTick() {
    const v = document.querySelector('#movie_player video'); if (!v || v.readyState < 2 || v.paused || !v.videoWidth) return;
    try {
      if (!crop.c) { crop.c = document.createElement('canvas'); crop.c.width = 64; crop.c.height = 36; crop.x = crop.c.getContext('2d', { willReadFrequently: true }); }
      crop.x.drawImage(v, 0, 0, 64, 36); const d = crop.x.getImageData(0, 0, 64, 36).data;
      const rowLit = y => { let n = 0; for (let x = 2; x < 62; x++) { const i = (y * 64 + x) * 4; if (d[i] + d[i + 1] + d[i + 2] > 75) n++; } return n > 3; };
      let lit = 0; for (let y = 0; y < 36; y++) if (rowLit(y)) lit++; if (lit < 8) return;           /* a dark scene says nothing about bars */
      let top = 0; while (top < 14 && !rowLit(top)) top++;
      let bot = 0; while (bot < 14 && !rowLit(35 - bot)) bot++;
      const vr = v.videoWidth / v.videoHeight, sr = innerWidth / innerHeight;
      /* object-fit:cover already removes part of the frame; the bars that remain on screen are what we zoom away */
      const visH = vr >= sr ? 36 : 36 * vr / sr, cut = (36 - visH) / 2;
      const t = Math.max(0, top - cut) / visH, b = Math.max(0, bot - cut) / visH;
      let sc = 1 / Math.max(.55, 1 - t - b); sc = Math.min(1.6, sc); if (sc < 1.03) sc = 1;
      const dy = (b - t) / 2 * 100 * sc;
      if (Math.abs(sc - crop.s) > .03 || Math.abs(dy - crop.dy) > 1.5) { crop.s = sc; crop.dy = dy; v.style.setProperty('transform', `translateY(${dy.toFixed(1)}%) scale(${sc.toFixed(3)})`, 'important'); }
    } catch (e) { /* frame not readable: leave the picture as it is */ }
  }
  if (onYT) setInterval(cropTick, 4000);""")
p.write_text(s, encoding='utf-8', newline='\n'); print('crop ok')
