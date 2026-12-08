import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
def cut(a_mark, b_mark, new):
    global s
    a = s.index(a_mark); b = s.index(b_mark, a); s = s[:a] + new + s[b:]
def ed(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:70]); s = s.replace(a, b, 1)

# ---- CSS: glass clock (as before) + vertical player card + lyrics column on the right
cut("  /* clock */", "  #nbs .mel{", r"""  /* clock: tall glass digits, drag it anywhere, pull an edge to resize */
  #nbs .clock{position:absolute;transform-origin:0 0}
  #nbs .date{position:absolute;left:0;right:0;bottom:100%;margin-bottom:2px;text-align:center;font-size:22px;font-weight:600;letter-spacing:.3px;color:rgba(255,255,255,.92);text-shadow:0 1px 10px rgba(0,0,0,.5)}
  #nbs .glass{position:absolute;inset:0;contain:strict;will-change:transform}
  #nbs .glass>i{position:absolute;inset:0;-webkit-mask-size:100% 100%;mask-size:100% 100%;-webkit-mask-repeat:no-repeat;mask-repeat:no-repeat}
  #nbs .glass .gsh{background:rgba(0,0,0,.18);transform:translate(0,5px);filter:blur(9px)}
  #nbs .glass .gfill{-webkit-backdrop-filter:blur(7px) saturate(1.9) brightness(1.32) contrast(1.06);backdrop-filter:blur(7px) saturate(1.9) brightness(1.32) contrast(1.06);
    background:linear-gradient(180deg,rgba(255,255,255,.16) 0%,rgba(255,255,255,.05) 45%,rgba(255,255,255,.02) 70%,rgba(255,255,255,.08) 100%)}
  #nbx.vbg #nbs .glass .gfill,#nbs .clock.drag .glass .gfill{-webkit-backdrop-filter:none;backdrop-filter:none;background:rgba(255,255,255,.2)}
  #nbs .glass .ghi{background:linear-gradient(165deg,#fff 0%,rgba(255,255,255,.9) 35%,rgba(255,255,255,.35) 75%,rgba(255,255,255,.6) 100%);opacity:.95}
  #nbs .glass .gdk{background:rgba(10,14,30,.9);opacity:.22;mix-blend-mode:multiply}
  #nbs .glass .gshine{background:linear-gradient(118deg,transparent 22%,rgba(255,255,255,.22) 36%,rgba(255,255,255,.05) 46%,transparent 54%,transparent 74%,rgba(255,255,255,.10) 82%,transparent 90%)}
  #nbs .clock .frame{position:absolute;inset:-12px;border-radius:26px;border:1.5px dashed transparent;pointer-events:none;transition:border-color .2s}
  #nbs .clock.hv .frame,#nbs .clock.drag .frame{border-color:rgba(255,255,255,.4)}
  #nbs .clock.zl .frame{border-left:4px solid #fff}#nbs .clock.zr .frame{border-right:4px solid #fff}#nbs .clock.zt .frame{border-top:4px solid #fff}#nbs .clock.zb .frame{border-bottom:4px solid #fff}
  /* player card: big cover on top, title, progress, controls */
  #nbs .mp{position:absolute;left:755px;top:400px;width:410px;box-sizing:border-box;padding:22px 22px 20px;border-radius:38px;display:flex;flex-direction:column;align-items:stretch;
    background:linear-gradient(180deg,rgba(30,30,36,.88),rgba(14,14,18,.92));box-shadow:0 24px 60px rgba(0,0,0,.5),inset 0 1px 0 rgba(255,255,255,.12);border:1px solid rgba(255,255,255,.09);
    transition:opacity .5s,transform .5s cubic-bezier(.2,.8,.2,1)}
  #nbx.glass #nbs .mp{background:linear-gradient(180deg,rgba(255,255,255,.17),rgba(255,255,255,.06));-webkit-backdrop-filter:blur(28px) saturate(1.6);backdrop-filter:blur(28px) saturate(1.6);border-color:rgba(255,255,255,.2)}
  #nbx.glass.vbg #nbs .mp{-webkit-backdrop-filter:none;backdrop-filter:none;background:linear-gradient(180deg,rgba(60,60,70,.62),rgba(24,24,30,.72))}
  #nbx.idle #nbs .mp{opacity:0;transform:translateY(18px) scale(.97)}
  #nbs .art{width:366px;height:366px;border-radius:26px;background:#1b1b22 center/cover no-repeat;box-shadow:0 14px 34px rgba(0,0,0,.5);position:relative;overflow:hidden}
  #nbs .art .ph{position:absolute;inset:0;display:flex;align-items:center;justify-content:center;color:rgba(255,255,255,.5)}
  #nbs .art .ph svg{width:96px;height:96px;fill:currentColor}
  #nbs .art.has .ph{display:none}
  #nbs .meta{margin-top:18px;min-width:0}
  #nbs .ti{font-size:25px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  #nbs .ar{margin-top:3px;font-size:17px;color:rgba(255,255,255,.66);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  #nbs .bar{position:relative;height:18px;margin-top:14px}
  #nbs .bar .tr{position:absolute;left:0;right:0;top:7px;height:4px;border-radius:2px;background:rgba(255,255,255,.2);transition:height .15s,top .15s}
  #nbs .bar .fl{position:absolute;left:0;right:0;top:7px;height:4px;border-radius:2px;background:#fff;transform-origin:0 50%;transform:scaleX(0);transition:height .15s,top .15s}
  #nbs .bar.hv .tr,#nbs .bar.hv .fl{top:5px;height:8px;border-radius:4px}
  #nbs .tm{display:flex;justify-content:space-between;margin-top:2px;font-size:13px;color:rgba(255,255,255,.55);font-variant-numeric:tabular-nums}
  #nbs .ctl{margin-top:10px;display:flex;align-items:center;justify-content:center;gap:26px}
  #nbs .btn{width:60px;height:60px;border-radius:50%;display:flex;align-items:center;justify-content:center;color:#fff;background:rgba(255,255,255,.07);box-shadow:inset 0 1px 0 rgba(255,255,255,.12);transition:background .15s,transform .14s}
  #nbs .btn svg{width:26px;height:26px;fill:currentColor;filter:drop-shadow(0 2px 6px rgba(0,0,0,.35))}
  #nbs .btn.hv{background:rgba(255,255,255,.16)}#nbs .btn.dn{transform:scale(.88)}
  #nbs .btn.big{width:80px;height:80px;background:linear-gradient(180deg,#fff,#e6e6ec);color:#0c0c10;box-shadow:0 10px 26px rgba(0,0,0,.4),inset 0 -2px 0 rgba(0,0,0,.08)}
  #nbs .btn.big svg{width:34px;height:34px;filter:none}#nbs .btn.big.hv{transform:scale(1.06)}#nbs .btn.big.dn{transform:scale(.92)}
  /* lyrics: big lines in a column to the right of the player */
  #nbs .lyr{position:absolute;left:1220px;width:640px;top:400px;height:540px;display:flex;flex-direction:column;justify-content:center;pointer-events:none}
  #nbs .l1{font-family:NBCap,'Cooper Black',Georgia,serif;font-size:64px;line-height:1.06;font-weight:700;text-shadow:0 4px 22px rgba(0,0,0,.55)}
  #nbs .l1 .w{display:inline-block;margin-right:.22em;color:rgba(255,255,255,.36);transition:color .18s,transform .25s cubic-bezier(.2,.9,.25,1.3)}
  #nbs .l1 .w.on{color:#fff;transform:translateY(-3px);text-shadow:0 0 22px color-mix(in srgb,var(--acc) 70%,transparent),0 4px 22px rgba(0,0,0,.55)}
  #nbs .l2{margin-top:18px;font-size:28px;font-weight:600;line-height:1.25;color:rgba(255,255,255,.48);text-shadow:0 2px 12px rgba(0,0,0,.6)}
  #nbs .lyr.swap .l1,#nbs .lyr.swap .l2{animation:nbin .45s cubic-bezier(.2,.9,.25,1) both}
  @keyframes nbin{from{opacity:0;transform:translateY(14px)}to{opacity:1;transform:none}}
""")
ed('<div class="clock hit" data-act="clock"><div class="date"></div><div class="time"></div><i class="frame"></i></div>',
   '<div class="clock hit" data-act="clock"><div class="date"></div><div class="glass"><i class="gsh"></i><i class="gfill"></i><i class="gdk"></i><i class="ghi"></i><i class="gshine"></i></div><i class="frame"></i></div>')
# player markup: cover on top, then title/progress, then controls
a = s.index('<div class="mp">'); b = s.index('<div class="lyr">', a)
s = s[:a] + '''<div class="mp"><div class="art"><div class="ph">${I.note}</div></div>
          <div class="meta"><div class="ti"></div><div class="ar"></div><div class="bar hit" data-act="seek"><i class="tr"></i><i class="fl"></i></div><div class="tm"><span class="a"></span><span class="b"></span></div></div>
          <div class="ctl"><div class="btn hit" data-act="prev">${I.prev}</div><div class="btn big hit" data-act="play"></div><div class="btn hit" data-act="next">${I.next}</div></div></div>
        ''' + s[b:]
ed("clock: q('.clock'), date: q('.date'), time: q('.time'),", "clock: q('.clock'), date: q('.date'), glass: q('.glass'),")
ed("  const CLK_DEF = { x: 610, y: 60, w: 700, h: 250 };", "  const CLK_DEF = { x: 700, y: 40, w: 520, h: 330 };")
# clock drawing: the glass digit masks, rebuilt once a minute or after a resize
ed("  function placeClock() { const c = el.clock, k = S.clk; c.style.left = k.x + 'px'; c.style.top = k.y + 'px'; c.style.width = k.w + 'px'; c.style.height = k.h + 'px'; el.time.style.fontSize = Math.round(k.h * .86) + 'px'; }\n"
   "  function tickClock() { const d = new Date(); el.time.textContent = d.getHours() + ':' + String(d.getMinutes()).padStart(2, '0'); if (S.date) el.date.textContent = S.date; }",
   r"""  function placeClock() { const c = el.clock, k = S.clk; c.style.left = k.x + 'px'; c.style.top = k.y + 'px'; c.style.width = k.w + 'px'; c.style.height = k.h + 'px'; }
  function tickClock() { const d = new Date(); setClock(d.getHours() + ':' + String(d.getMinutes()).padStart(2, '0')); if (S.date) el.date.textContent = S.date; }
  /* tall rounded digits: condensed font stretched up, corners rounded (blur + threshold), lit and shaded edges */
  function clockMasks(str, ratio) {
    const K = 1.4, H = Math.round(Math.min(620, Math.max(220, S.clk.h)) * K), W = Math.round(H * ratio), F = 300, pad = Math.round(Math.min(W, H) * 0.045);
    const fam = "'Bahnschrift','Segoe UI Variable Display','Segoe UI',sans-serif";
    const m0 = document.createElement('canvas').getContext('2d'); m0.font = `600 ${F}px ${fam}`; try { m0.fontStretch = 'ultra-condensed'; } catch (e) {}
    const mk = () => { const c = document.createElement('canvas'); c.width = W; c.height = H; return c; };
    const a = mk(), ax = a.getContext('2d'); ax.font = m0.font; try { ax.fontStretch = 'ultra-condensed'; } catch (e) {}
    ax.fillStyle = '#fff'; const mt = m0.measureText(str), asc = mt.actualBoundingBoxAscent || F * .72, des = mt.actualBoundingBoxDescent || 0;
    const sy = (H - pad * 2) / (asc + des), sx = (W - pad * 2) / mt.width, thin = Math.min(sx, sy);
    ax.setTransform(sx, 0, 0, sy, pad, pad + asc * sy); ax.fillText(str, 0, 0); ax.setTransform(1, 0, 0, 1, 0, 0);
    const R = Math.max(3, F * 0.034 * thin);
    const b = mk(), bx = b.getContext('2d'); bx.filter = `blur(${R}px)`; bx.drawImage(a, 0, 0); bx.filter = 'none';
    const id = bx.getImageData(0, 0, W, H), d = id.data; for (let k = 3; k < d.length; k += 4) { const v = (d[k] / 255 - .5) * 7 + .5; d[k] = v <= 0 ? 0 : v >= 1 ? 255 : v * 255; } bx.putImageData(id, 0, 0);
    const u = H / 420;
    const edge = (dx, dy, bl, gain) => { const e = mk(), ex = e.getContext('2d'); ex.filter = `blur(${bl}px)`; ex.drawImage(b, dx, dy); ex.filter = 'none';
      const ed = ex.getImageData(0, 0, W, H), q = ed.data; for (let k = 3; k < q.length; k += 4) { const v = (d[k] / 255) * Math.min(1, (1 - q[k] / 255) * gain); q[k - 3] = q[k - 2] = q[k - 1] = 255; q[k] = v * 255; }
      ex.putImageData(ed, 0, 0); return e.toDataURL('image/png'); };
    return { fill: b.toDataURL('image/png'), hi: edge(3.5 * u, 4.2 * u, 3 * u, 3.2), dk: edge(-4.2 * u, -5.6 * u, 4.2 * u, 2.2) };
  }
  let clockStr = '', clockKey = '', clockBusy = false;
  function setClock(str, force) {
    const key = str + '|' + Math.round(S.clk.w) + 'x' + Math.round(S.clk.h); if ((key === clockKey && !force) || clockBusy) return; clockBusy = true;
    const go = () => { const m = clockMasks(str, S.clk.w / S.clk.h); clockStr = str; clockKey = key; clockBusy = false;
      el.glass.querySelectorAll('i').forEach(i => { const u = `url("${i.classList.contains('ghi') ? m.hi : i.classList.contains('gdk') ? m.dk : m.fill}")`; i.style.webkitMaskImage = u; i.style.maskImage = u; }); };
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(go, go); else go();
  }""")
# rebuild the digits after a resize / reset / position from the host
ed("const k = S.clk; ['x', 'y', 'w', 'h'].forEach(n => k[n] = Math.round(k[n])); send('A|clock|' + [k.x, k.y, k.w, k.h].join(',')); publishSoon(); return true; }",
   "const k = S.clk; ['x', 'y', 'w', 'h'].forEach(n => k[n] = Math.round(k[n])); send('A|clock|' + [k.x, k.y, k.w, k.h].join(',')); if (g.z) setClock(clockStr, true); publishSoon(); return true; }")
ed("else if (a === 'clock' && dbl) { S.clk = Object.assign({}, CLK_DEF); placeClock(); send('A|clock|0,0,0,0'); publishSoon(); }",
   "else if (a === 'clock' && dbl) { S.clk = Object.assign({}, CLK_DEF); placeClock(); setClock(clockStr, true); send('A|clock|0,0,0,0'); publishSoon(); }")
ed("S.clk = { x, y, w, h }; root && (placeClock(), publishSoon()); }", "S.clk = { x, y, w, h }; root && (placeClock(), clockStr && setClock(clockStr, true), publishSoon()); }")
# min sizes as before
ed("k.w = Math.max(220, Math.min(1900, r.w + dx)); if (g.z.includes('l')) { const nw = Math.max(220,", "k.w = Math.max(160, Math.min(1900, r.w + dx)); if (g.z.includes('l')) { const nw = Math.max(160,")
# video background flag (no live blur over a moving video)
ed("root.classList.toggle('noedge', S.edge === 0);", "root.classList.toggle('noedge', S.edge === 0); root.classList.toggle('vbg', !!S.file && S.bgk === 'video');")
open(p, 'w', encoding='utf-8').write(s); print('ok')
