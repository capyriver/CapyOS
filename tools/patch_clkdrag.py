from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:110]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')

# ---------- host: remember the clock rectangle ----------
w = Path('src/wall.inc'); s = w.read_text(encoding='utf-8')
a = 'static void wall_save(void){ HKEY k=open_key(); if(!k) return;'
assert a in s
s = s.replace(a, 'static int gClk[4]; /* desktop clock x,y,w,h in scene units (1920x1080); w==0: default place */\n' + a + ' for(int i=0;i<4;i++){ static const WCHAR* const N[4]={L"StageClockX",L"StageClockY",L"StageClockW",L"StageClockH"}; wr_dw(k,N[i],(DWORD)gClk[i]); }', 1)
a = '  gSt.carousel=rd_dw(k,L"StageCarousel",0)?1:0;'
assert a in s
s = s.replace(a, '  { static const WCHAR* const N[4]={L"StageClockX",L"StageClockY",L"StageClockW",L"StageClockH"}; for(int i=0;i<4;i++) gClk[i]=(int)rd_dw(k,N[i],0); if(gClk[2]<80||gClk[3]<60) gClk[2]=gClk[3]=0; }\n' + a, 1)
w.write_text(s, encoding='utf-8', newline='\n')
edit('src/webstage.inc', [
 ('  else if(!wcscmp(a,L"carousel")&&arg){', '  else if(!wcscmp(a,L"clock")&&arg){ int v[4]={0}; if(swscanf(arg,L"%d,%d,%d,%d",&v[0],&v[1],&v[2],&v[3])==4){ memcpy(gClk,v,sizeof v); wall_save(); } }\n  else if(!wcscmp(a,L"carousel")&&arg){'),
 ('  jb_s(&j,L",\\"date\\":"); jb_q(&j,date);', '  jb_s(&j,L",\\"date\\":"); jb_q(&j,date);\n  if(gClk[2]>0){ jb_s(&j,L",\\"clock\\":["); for(int i=0;i<4;i++){ if(i) jb_s(&j,L","); jb_i(&j,gClk[i]); } jb_s(&j,L"]"); }'),
])

# ---------- scene ----------
p = Path('src/stage/stage.js'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:120]; s = s.replace(a, b, 1)
# the clock leaves the 3D world: a flat glass object the user moves and stretches
rep('      <div id="nbs"><div class="world">\n        <div class="clock"><div class="date"></div><div class="glass"><i class="glow2"></i><i class="gsh"></i><i class="gfill"></i><i class="gdk"></i><i class="ghi"></i><i class="gshine"></i></div></div>\n',
    '      <div id="nbs"><div class="clock hit" data-act="clock" data-zone="clock"><div class="date"></div><div class="glass"><i class="glow2"></i><i class="gsh"></i><i class="gfill"></i><i class="gdk"></i><i class="ghi"></i><i class="gshine"></i></div>'
    '<i class="frame"></i><i class="rz hit" data-act="rz" data-e="l"></i><i class="rz hit" data-act="rz" data-e="r"></i><i class="rz hit" data-act="rz" data-e="t"></i><i class="rz hit" data-act="rz" data-e="b"></i><i class="rz hit" data-act="rz" data-e="br"></i></div><div class="world">\n')
i = s.index("  #nbs .clock{position:absolute;"); j = s.index("  #nbs .glass{")
rep(s[i:j], r"""  #nbs .clock{position:absolute;left:700px;top:40px;width:520px;height:330px;z-index:1}
  #nbs .world{z-index:2}
  #nbs .date{position:absolute;left:0;right:0;bottom:100%;margin-bottom:2px;text-align:center;font-size:21px;font-weight:600;letter-spacing:.3px;color:rgba(255,255,255,.92);text-shadow:0 1px 10px rgba(0,0,0,.45)}
  /* edit frame + handles: visible while the pointer is on the clock */
  #nbs .clock .frame{position:absolute;inset:-10px;border-radius:26px;border:1.5px dashed rgba(255,255,255,.0);transition:border-color .25s,background .25s;pointer-events:none}
  #nbs .clock.hv .frame,#nbs .clock.drag .frame{border-color:rgba(255,255,255,.35);background:rgba(255,255,255,.03)}
  #nbs .clock .rz{position:absolute;opacity:0;transition:opacity .25s}
  #nbs .clock.hv .rz,#nbs .clock.drag .rz{opacity:1}
  #nbs .clock .rz::after{content:'';position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);border-radius:6px;background:rgba(255,255,255,.85);box-shadow:0 2px 10px rgba(0,0,0,.4)}
  #nbs .clock .rz[data-e=l]{left:-26px;top:20%;width:32px;height:60%}#nbs .clock .rz[data-e=r]{right:-26px;top:20%;width:32px;height:60%}
  #nbs .clock .rz[data-e=l]::after,#nbs .clock .rz[data-e=r]::after{width:6px;height:56px}
  #nbs .clock .rz[data-e=t]{top:-26px;left:20%;height:32px;width:60%}#nbs .clock .rz[data-e=b]{bottom:-26px;left:20%;height:32px;width:60%}
  #nbs .clock .rz[data-e=t]::after,#nbs .clock .rz[data-e=b]::after{width:56px;height:6px}
  #nbs .clock .rz[data-e=br]{right:-30px;bottom:-30px;width:40px;height:40px}#nbs .clock .rz[data-e=br]::after{width:16px;height:16px;border-radius:50%}
  #nbs .clock.drag .glass{transition:none}
""")
rep("  #nbs .glass{position:relative;margin:0 auto;height:290px;width:200px}", "  #nbs .glass{position:absolute;inset:0}")
s = s.replace("  .zen #nbs .clock{transform:translateZ(120px) translateX(530px) translateY(220px) scale(1.35)}\n", "")
# masks are built for the clock's current proportions, so stretched digits stay crisp and round
i = s.index("  const CLK_H = 290;"); j = s.index("  function clock() {")
rep(s[i:j], r"""  const CLK_DEF = { x: 700, y: 40, w: 520, h: 330 };
  S.clk = Object.assign({}, CLK_DEF);
  function clockMasks(str, ratio) {
    const K = 1.4, H = Math.round(Math.min(560, Math.max(220, S.clk.h)) * K), W = Math.round(H * ratio), F = 300, R = Math.max(5, H * 0.022), pad = Math.round(H * 0.045);
    const fam = "'Bahnschrift','Segoe UI Variable Display','Segoe UI',sans-serif";
    const m0 = document.createElement('canvas').getContext('2d'); m0.font = `600 ${F}px ${fam}`; try { m0.fontStretch = 'ultra-condensed'; } catch (e) {}
    const mt = m0.measureText(str), asc = mt.actualBoundingBoxAscent || F * .72, des = mt.actualBoundingBoxDescent || 0;
    const sy = (H - pad * 2) / (asc + des), sx = (W - pad * 2) / mt.width;
    const mk = () => { const c = document.createElement('canvas'); c.width = W; c.height = H; return c; };
    const a = mk(), ax = a.getContext('2d'); ax.font = m0.font; try { ax.fontStretch = 'ultra-condensed'; } catch (e) {}
    ax.fillStyle = '#fff'; ax.setTransform(sx, 0, 0, sy, pad, pad + asc * sy); ax.fillText(str, 0, 0);
    /* round the corners: blur, then a steep alpha ramp */
    const b = mk(), bx = b.getContext('2d'); bx.filter = `blur(${R}px)`; bx.drawImage(a, 0, 0); bx.filter = 'none';
    const id = bx.getImageData(0, 0, W, H), d = id.data;
    for (let k = 3; k < d.length; k += 4) { const v = (d[k] / 255 - .5) * 7 + .5; d[k] = v <= 0 ? 0 : v >= 1 ? 255 : v * 255; }
    bx.putImageData(id, 0, 0);
    const u = H / 420;
    const edge = (dx, dy, bl, gain) => { const e = mk(), ex = e.getContext('2d'); ex.filter = `blur(${bl}px)`; ex.drawImage(b, dx, dy); ex.filter = 'none';
      const ed = ex.getImageData(0, 0, W, H), q = ed.data; for (let k = 3; k < q.length; k += 4) { const v = (d[k] / 255) * Math.min(1, (1 - q[k] / 255) * gain); q[k - 3] = q[k - 2] = q[k - 1] = 255; q[k] = v * 255; }
      ex.putImageData(ed, 0, 0); return e.toDataURL('image/png'); };
    return { fill: b.toDataURL('image/png'), hi: edge(3.5 * u, 4.2 * u, 3 * u, 3.2), dk: edge(-4.2 * u, -5.6 * u, 4.2 * u, 2.2) };
  }
  let clockKey = '';
  function setClock(str, force) {
    const key = str + '|' + Math.round(S.clk.w) + 'x' + Math.round(S.clk.h);
    if ((key === clockKey && !force) || clockBusy) return; clockBusy = true;
    const go = () => { const m = clockMasks(str, S.clk.w / S.clk.h); clockStr = str; clockKey = key; clockBusy = false;
      el.glass.querySelectorAll('i').forEach(i => { const u = `url("${i.classList.contains('ghi') ? m.hi : i.classList.contains('gdk') ? m.dk : m.fill}")`; i.style.webkitMaskImage = u; i.style.maskImage = u; }); };
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(go, go); else go();
  }
  function placeClock() { const c = el.clock; if (!c) return; const k = S.clk; c.style.left = k.x + 'px'; c.style.top = k.y + 'px'; c.style.width = k.w + 'px'; c.style.height = k.h + 'px'; }
  /* drag to move, pull an edge to stretch, double-click to put it back in the middle */
  let clkDrag = null;
  function stageScale() { return stage.getBoundingClientRect().width / 1920; }
  function clockDown(e, x, y) { clkDrag = { mode: e.dataset.act === 'rz' ? e.dataset.e : 'move', x0: x, y0: y, r: Object.assign({}, S.clk), moved: false }; el.clock.classList.add('drag'); }
  function clockMove(x, y) {
    const g = clkDrag, s = stageScale(), dx = (x - g.x0) / s, dy = (y - g.y0) / s, r = g.r, k = S.clk; if (Math.abs(dx) + Math.abs(dy) > 3) g.moved = true;
    const MINW = 160, MINH = 110;
    if (g.mode === 'move') { k.x = Math.max(-r.w * .5, Math.min(1920 - r.w * .5, r.x + dx)); k.y = Math.max(0, Math.min(1080 - r.h * .4, r.y + dy)); }
    if (g.mode === 'r' || g.mode === 'br') k.w = Math.max(MINW, Math.min(1900, r.w + dx));
    if (g.mode === 'l') { const nw = Math.max(MINW, Math.min(1900, r.w - dx)); k.x = r.x + (r.w - nw); k.w = nw; }
    if (g.mode === 'b' || g.mode === 'br') k.h = Math.max(MINH, Math.min(1000, r.h + dy));
    if (g.mode === 't') { const nh = Math.max(MINH, Math.min(1000, r.h - dy)); k.y = r.y + (r.h - nh); k.h = nh; }
    placeClock();
  }
  function clockUp() { const g = clkDrag; clkDrag = null; el.clock.classList.remove('drag'); if (!g || !g.moved) return false;
    const k = S.clk; k.x = Math.round(k.x); k.y = Math.round(k.y); k.w = Math.round(k.w); k.h = Math.round(k.h);
    send('A|clock|' + [k.x, k.y, k.w, k.h].join(',')); if (g.mode !== 'move') setClock(clockStr, true); publishSoon(); return true; }
""")
rep("    setClock(d.getHours() + ':' + String(d.getMinutes()).padStart(2, '0'));", "    setClock(d.getHours() + ':' + String(d.getMinutes()).padStart(2, '0'));")
rep("date: q('.date'), glass: q('.glass'),", "date: q('.date'), glass: q('.glass'), clock: q('.clock'),")
rep("    fit(); window.addEventListener('resize', fit);", "    placeClock(); fit(); window.addEventListener('resize', fit);")
# input: drags on the clock
rep("    if (type === 'move') { setPointer(x, y); return; }", "    if (type === 'move') { if (clkDrag) { clockMove(x, y); return; } setPointer(x, y); return; }")
rep("    if (type === 'down') { downEl = e; e && e.classList.add('dn'); return; }",
    "    if (type === 'down') { if (e && (e.dataset.act === 'clock' || e.dataset.act === 'rz')) clockDown(e, x, y); downEl = e; e && e.classList.add('dn'); return; }")
rep("    if (type === 'up') { downEl && downEl.classList.remove('dn');",
    "    if (type === 'up') { if (clkDrag && clockUp()) { downEl && downEl.classList.remove('dn'); downEl = null; setPointer(x, y); return; }\n      downEl && downEl.classList.remove('dn');")
rep("      case 'refresh': send('A|refresh'); break;",
    "      case 'refresh': send('A|refresh'); break;\n      case 'clock': if (dbl) { S.clk = Object.assign({}, CLK_DEF); placeClock(); setClock(clockStr, true); send('A|clock|0,0,0,0'); publishSoon(); } break;")
# the host remembers where the clock is
rep("      case 'state': { if (m.date && m.date !== S.dateTxt) {",
    "      case 'state': { if (Array.isArray(m.clock) && m.clock.length === 4 && !clkDrag) { const [cx, cy, cw, ch] = m.clock; if (cx !== S.clk.x || cy !== S.clk.y || cw !== S.clk.w || ch !== S.clk.h) { S.clk = { x: cx, y: cy, w: cw, h: ch }; placeClock(); clockStr && setClock(clockStr, true); publishSoon(); } }\n        if (m.date && m.date !== S.dateTxt) {")
# publish: the clock is a hit target only where it is drawn (its own box + handles)
rep("    root.querySelectorAll('.hit').forEach(e => { const cs = getComputedStyle(e.closest('.left,.right,.player,.tools,.car') || e);",
    "    root.querySelectorAll('.hit').forEach(e => { if (e.classList.contains('rz') && !el.clock.classList.contains('hv') && !clkDrag) { /* handles count only around a hovered clock */ }\n      const cs = getComputedStyle(e.closest('.left,.right,.player,.tools,.car') || e);")
p.write_text(s, encoding='utf-8', newline='\n')
print('clock drag patched')
