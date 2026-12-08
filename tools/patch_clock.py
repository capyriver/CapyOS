from pathlib import Path
p = Path('src/stage/stage.js'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:120]; s = s.replace(a, b, 1)

# ---- CSS: iPhone lock-screen clock: tall rounded digits of frosted glass with lit / shaded edges ----
i = s.index("  #nbs .clock{position:absolute;"); j = s.index("  #nbs .glass .glow2{"); j = s.index('\n', j) + 1
rep(s[i:j], r"""  #nbs .clock{position:absolute;left:300px;top:0;width:500px;text-align:center;z-index:0;transform:translateZ(20px) rotateY(9deg);transition:opacity .6s,transform .8s cubic-bezier(.2,.8,.2,1)}
  #nbs .date{position:relative;z-index:2;font-size:21px;font-weight:600;letter-spacing:.3px;color:rgba(255,255,255,.92);text-shadow:0 1px 10px rgba(0,0,0,.45)}
  #nbs .glass{position:relative;margin:-2px auto 0;height:372px;width:240px}
  #nbs .glass>i{position:absolute;inset:0;-webkit-mask-size:100% 100%;mask-size:100% 100%;-webkit-mask-repeat:no-repeat;mask-repeat:no-repeat}
  #nbs .glass .gsh{background:rgba(0,0,0,.30);transform:translate(0,6px);filter:blur(10px)}
  #nbs .glass .gfill{-webkit-backdrop-filter:blur(14px) saturate(1.6) brightness(1.18);backdrop-filter:blur(14px) saturate(1.6) brightness(1.18);
    background:linear-gradient(180deg,rgba(235,242,255,.62) 0%,color-mix(in srgb,color-mix(in srgb,var(--acc) 22%,#cfdcff) 52%,transparent) 55%,color-mix(in srgb,color-mix(in srgb,var(--acc) 30%,#b8c8ff) 40%,transparent) 100%)}
  #nbs .glass .ghi{background:linear-gradient(160deg,#fff 0%,rgba(255,255,255,.85) 45%,rgba(255,255,255,.45) 100%);opacity:.95}
  #nbs .glass .gdk{background:color-mix(in srgb,var(--acc) 35%,#3a4a78);opacity:.55;mix-blend-mode:multiply}
  #nbs .glass .gshine{background:linear-gradient(115deg,transparent 30%,rgba(255,255,255,.28) 44%,transparent 56%)}
  #nbs .glass .glow2{background:color-mix(in srgb,var(--acc) 50%,#9fb6ff);filter:blur(26px);opacity:.22}
""")
rep('<div class="glass"><i class="glow2"></i><i class="gsh"></i><i class="gfill"></i><i class="gshine"></i><i class="grim"></i></div>',
    '<div class="glass"><i class="glow2"></i><i class="gsh"></i><i class="gfill"></i><i class="gdk"></i><i class="ghi"></i><i class="gshine"></i></div>')
# the list and everything else sits above the clock, like widgets over the iPhone clock
rep("  #nbs .left{position:absolute;left:392px;top:318px;", "  #nbs .left{position:absolute;z-index:3;left:392px;top:318px;")

# ---- JS: build the digit masks ----
i = s.index("  function clockMasks(str) {"); j = s.index("  function clock() {")
rep(s[i:j], r"""  /* Tall rounded digits: condensed system font stretched upwards, corners rounded (blur + threshold),
     then two edge masks lit from the top-left and shaded at the bottom-right. Built once a minute. */
  const CLK_H = 372;
  function clockMasks(str) {
    const K = 1.5, H = Math.round(CLK_H * K), F = 300, SY = 1.62, SX = 0.86, R = 7 * K, pad = Math.round(14 * K);
    const fam = "'Bahnschrift','Segoe UI Variable Display','Segoe UI',sans-serif";
    const m0 = document.createElement('canvas').getContext('2d'); m0.font = `600 ${F}px ${fam}`; try { m0.fontStretch = 'ultra-condensed'; } catch (e) {}
    const mt = m0.measureText(str), asc = mt.actualBoundingBoxAscent || F * .72, des = mt.actualBoundingBoxDescent || 0;
    const sc = (H - pad * 2) / ((asc + des) * SY), W = Math.ceil(mt.width * SX * sc) + pad * 2;
    const mk = () => { const c = document.createElement('canvas'); c.width = W; c.height = H; return c; };
    const a = mk(), ax = a.getContext('2d'); ax.font = m0.font; try { ax.fontStretch = 'ultra-condensed'; } catch (e) {}
    ax.fillStyle = '#fff'; ax.setTransform(SX * sc, 0, 0, SY * sc, pad, pad + asc * SY * sc); ax.fillText(str, 0, 0);
    /* round the corners: blur, then a steep alpha ramp */
    const b = mk(), bx = b.getContext('2d'); bx.filter = `blur(${R}px)`; bx.drawImage(a, 0, 0); bx.filter = 'none';
    const id = bx.getImageData(0, 0, W, H), d = id.data;
    for (let k = 3; k < d.length; k += 4) { const v = (d[k] / 255 - .5) * 7 + .5; d[k] = v <= 0 ? 0 : v >= 1 ? 255 : v * 255; }
    bx.putImageData(id, 0, 0);
    const edge = (dx, dy, bl, gain) => { const e = mk(), ex = e.getContext('2d'); ex.filter = `blur(${bl}px)`; ex.drawImage(b, dx, dy); ex.filter = 'none';
      const ed = ex.getImageData(0, 0, W, H), q = ed.data; for (let k = 3; k < q.length; k += 4) { const v = (d[k] / 255) * Math.min(1, (1 - q[k] / 255) * gain); q[k - 3] = q[k - 2] = q[k - 1] = 255; q[k] = v * 255; }
      ex.putImageData(ed, 0, 0); return e.toDataURL('image/png'); };
    return { fill: b.toDataURL('image/png'), hi: edge(5 * K, 6 * K, 5 * K, 2.4), dk: edge(-6 * K, -7 * K, 7 * K, 1.6), ar: W / H };
  }
  function setClock(str) {
    if (str === clockStr || clockBusy) return; clockBusy = true;
    const go = () => { const m = clockMasks(str); clockStr = str; clockBusy = false;
      el.glass.style.width = Math.round(CLK_H * m.ar) + 'px';
      el.glass.querySelectorAll('i').forEach(i => { const u = `url("${i.classList.contains('ghi') ? m.hi : i.classList.contains('gdk') ? m.dk : m.fill}")`; i.style.webkitMaskImage = u; i.style.maskImage = u; }); };
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(go, go); else go();
  }
""")
p.write_text(s, encoding='utf-8', newline='\n'); print('clock patched')
