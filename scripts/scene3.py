import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
def ed(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:80]); s = s.replace(a, b, 1)
def cut(a_mark, b_mark, new):
    global s
    a = s.index(a_mark); b = s.index(b_mark, a); s = s[:a] + new + s[b:]

# ---------- background: the cover is sharp unless "blur" is on
ed("  #nbx .bgc{position:absolute;inset:-6%;background:#0b0b10 center/cover no-repeat;filter:blur(46px) saturate(1.3) brightness(.55);opacity:0;transition:opacity .6s}",
   "  #nbx .bgc{position:absolute;inset:0;background:#0b0b10 center/cover no-repeat;filter:brightness(.8);opacity:0;transition:opacity .6s}\n"
   "  #nbx.blur .bgc{inset:-6%;filter:blur(46px) saturate(1.3) brightness(.55)}")
# ---------- player: placed by script, draggable
ed("#nbs .mp{position:absolute;left:755px;top:400px;width:410px;", "#nbs .mp{position:absolute;left:755px;top:400px;width:410px;cursor:grab;")
ed("  #nbx.idle #nbs .mp{opacity:0;transform:translateY(18px) scale(.97)}",
   "  #nbx.idle #nbs .mp{opacity:0;transform:translateY(18px) scale(.97)}\n"
   "  #nbs .mp.drag{transition:none;cursor:grabbing;box-shadow:0 34px 80px rgba(0,0,0,.6),inset 0 1px 0 rgba(255,255,255,.14)}\n"
   "  #nbs .anim{transition:left .5s cubic-bezier(.2,.9,.25,1),top .5s cubic-bezier(.2,.9,.25,1)!important}")
# ---------- lyrics: 8 styles
cut("  /* lyrics: big lines in a column to the right of the player */", "  #nbs .mel{", r"""  /* lyrics: a block next to the player with 8 switchable styles */
  #nbs .lyr{position:absolute;left:1220px;top:400px;width:640px;height:560px;pointer-events:none}
  #nbs .lbox{position:absolute;left:0;right:0;top:0;bottom:60px;display:flex;flex-direction:column;justify-content:center;overflow:hidden}
  #nbs .lbtn{position:absolute;left:0;bottom:0;height:40px;padding:0 16px;border-radius:20px;display:flex;align-items:center;gap:9px;font-size:15px;font-weight:600;color:rgba(255,255,255,.85);
    background:rgba(0,0,0,.3);border:1px solid rgba(255,255,255,.16);pointer-events:auto;transition:background .15s,transform .12s}
  #nbs .lbtn b{font-family:Georgia,serif;font-size:19px}#nbs .lbtn.hv{background:rgba(255,255,255,.16)}#nbs .lbtn.dn{transform:scale(.94)}
  #nbx.idle #nbs .lbtn{opacity:0}
  #nbs .k2{margin-top:18px;font-size:28px;font-weight:600;line-height:1.25;color:rgba(255,255,255,.48);text-shadow:0 2px 12px rgba(0,0,0,.6)}
  #nbs .swap>*{animation:nbin .45s cubic-bezier(.2,.9,.25,1) both}
  @keyframes nbin{from{opacity:0;transform:translateY(14px)}to{opacity:1;transform:none}}
  #nbs .w{display:inline-block;margin-right:.22em}
  /* 0 karaoke */
  #nbs .st0 .k1{font-family:NBCap,'Cooper Black',Georgia,serif;font-size:64px;line-height:1.06;font-weight:700;text-shadow:0 4px 22px rgba(0,0,0,.55)}
  #nbs .st0 .k1 .w{color:rgba(255,255,255,.36);transition:color .18s,transform .25s cubic-bezier(.2,.9,.25,1.3)}
  #nbs .st0 .k1 .w.on{color:#fff;transform:translateY(-3px);text-shadow:0 0 22px color-mix(in srgb,var(--acc) 70%,transparent),0 4px 22px rgba(0,0,0,.55)}
  /* 1 messages: chat bubbles like a phone */
  #nbs .st1 .lbox{justify-content:flex-end;gap:12px;padding-bottom:6px}
  #nbs .st1 .bub{align-self:flex-start;max-width:86%;padding:13px 20px;border-radius:26px;font-size:29px;font-weight:500;line-height:1.25;background:rgba(62,62,72,.94);color:#fff;box-shadow:0 6px 18px rgba(0,0,0,.3);transform-origin:0 100%}
  #nbs .st1 .bub.me{align-self:flex-end;background:linear-gradient(180deg,#36a3ff,#0a7cff);transform-origin:100% 100%}
  #nbs .st1 .bub.old{opacity:.6}
  #nbs .st1 .bub.new{animation:nbbub .42s cubic-bezier(.2,1.3,.3,1) both}
  #nbs .st1 .dots{align-self:flex-start;display:flex;gap:6px;padding:16px 20px;border-radius:24px;background:rgba(62,62,72,.94)}
  #nbs .st1 .dots i{width:10px;height:10px;border-radius:50%;background:rgba(255,255,255,.7);animation:nbdot 1.2s ease-in-out infinite}
  #nbs .st1 .dots i:nth-child(2){animation-delay:.15s}#nbs .st1 .dots i:nth-child(3){animation-delay:.3s}
  @keyframes nbbub{from{opacity:0;transform:scale(.4) translateY(24px)}to{opacity:1;transform:none}}
  @keyframes nbdot{0%,100%{opacity:.3;transform:translateY(0)}40%{opacity:1;transform:translateY(-5px)}}
  /* 2 wave: letters rise one after another */
  #nbs .st2 .wv{font-weight:800;font-size:64px;line-height:1.12;text-shadow:0 4px 22px rgba(0,0,0,.5)}
  #nbs .st2 .wv i{display:inline-block;font-style:normal;animation:nbwave .6s cubic-bezier(.2,1.4,.3,1) both}
  @keyframes nbwave{from{opacity:0;transform:translateY(42px) rotate(10deg)}to{opacity:1;transform:none}}
  /* 3 typewriter */
  #nbs .st3 .tw{font-family:Consolas,'Cascadia Mono',monospace;font-size:44px;line-height:1.3;color:#f1fff1;text-shadow:0 0 16px color-mix(in srgb,var(--acc) 55%,transparent)}
  #nbs .st3 .tw u{text-decoration:none;opacity:0}#nbs .st3 .tw u.on{opacity:1}
  #nbs .st3 .caret{display:inline-block;width:.55em;height:1em;margin-left:2px;background:var(--acc);vertical-align:-.12em;animation:nbblink 1s steps(1) infinite}
  @keyframes nbblink{50%{opacity:0}}
  /* 4 neon */
  #nbs .st4 .ne{font-family:NBCap,'Cooper Black',Georgia,serif;font-size:70px;line-height:1.08;color:#fff;text-shadow:0 0 6px #fff,0 0 18px var(--acc),0 0 40px var(--acc),0 0 80px var(--acc);animation:nbflick 1s ease-out both}
  @keyframes nbflick{0%{opacity:0}8%{opacity:1}12%{opacity:.15}20%{opacity:1}28%{opacity:.35}38%,100%{opacity:1}}
  /* 5 cinema */
  #nbs .st5 .ci{font-family:Georgia,'Times New Roman',serif;font-style:italic;font-size:56px;line-height:1.2;text-shadow:0 4px 30px rgba(0,0,0,.75);animation:nbcine 1.1s cubic-bezier(.2,.8,.2,1) both}
  #nbs .st5 .k2{font-family:Georgia,serif;font-style:italic}
  @keyframes nbcine{from{opacity:0;filter:blur(14px);letter-spacing:.28em}to{opacity:1;filter:none;letter-spacing:0}}
  /* 6 pop: each word pops in when it is sung */
  #nbs .st6 .po{font-family:NBCap,'Cooper Black',Georgia,serif;font-size:66px;line-height:1.12;text-shadow:0 4px 22px rgba(0,0,0,.5)}
  #nbs .st6 .po .w{opacity:0;transform:scale(.3) rotate(-10deg)}
  #nbs .st6 .po .w.on{animation:nbpop .5s cubic-bezier(.2,1.7,.3,1) forwards}
  @keyframes nbpop{to{opacity:1;transform:none}}
  /* 7 apple music: the current line big, the others dim around it */
  #nbs .st7 .am p{margin:0 0 18px;font-weight:800;font-size:38px;line-height:1.15;color:rgba(255,255,255,.26);filter:blur(1.2px)}
  #nbs .st7 .am p.cur{font-size:52px;color:rgba(255,255,255,.5);filter:none}
  #nbs .st7 .am p.cur .w{transition:color .2s}#nbs .st7 .am p.cur .w.on{color:#fff}
  #nbs .ltoast{position:absolute;left:0;bottom:48px;padding:6px 14px;border-radius:14px;background:rgba(0,0,0,.55);font-size:14px;font-weight:600;opacity:0;transform:translateY(6px);transition:opacity .25s,transform .25s}
  #nbs .ltoast.on{opacity:1;transform:none}
""")
# ---------- markup
ed('<div class="mp"><div class="art">', '<div class="mp hit" data-act="mp"><div class="art">')
ed('<div class="lyr"><div class="l1"></div><div class="l2"></div></div>', '<div class="lyr st0"><div class="lbox"></div><div class="ltoast"></div><div class="lbtn hit" data-act="lst"><b>Aa</b><span></span></div></div>')
ed("lyr: q('.lyr'), l1: q('.l1'), l2: q('.l2') };", "lyr: q('.lyr'), lbox: q('.lbox'), lbtn: q('.lbtn span'), ltoast: q('.ltoast'), mp: q('.mp') };")
ed("    placeClock(); tickClock(); renderAll();", "    placeClock(); placeMp(); placeLy(); tickClock(); renderAll();")
# ---------- state defaults
ed("glass: 1, edge: 3, blur: 0, date: '', lyrics: [], lyrState: 0, vis: true, clk: Object.assign({}, CLK_DEF) };",
   "glass: 1, edge: 3, blur: 0, date: '', lyrics: [], lyrState: 0, vis: true, clk: Object.assign({}, CLK_DEF), lst: 0, mp: { x: 755, y: 400 }, ly: { x: 1220, y: 400 } };\n"
   "  const MP_DEF = { x: 755, y: 400 }, LY_DEF = { x: 1220, y: 400 }, LSTYLES = ['Karaoke', 'Messages', 'Wave', 'Typewriter', 'Neon', 'Cinema', 'Pop', 'Apple Music'];")
# ---------- lyrics renderer
cut("  /* ---------------- lyrics: the current line word by word, the next line under it ---------------- */", "  let lastF = '';", r"""  /* ---------------- lyrics: 8 styles ---------------- */
  let lyrLine = -9, lyrWords = [], lyrChars = [], lyrSty = -1;
  const words = ln => ln.w.map(w => `<span class="w">${esc(w)}</span>`).join(' ');
  const text = ln => ln ? esc(ln.w.join(' ')) : '';
  function lineBuild(st, L, li) {
    const cur = L[li]; let nx = null, nx2 = null; for (let i = li + 1; i < L.length; i++) if (L[i].w.length) { if (!nx) nx = L[i]; else { nx2 = L[i]; break; } }
    let pv = null; for (let i = li - 1; i >= 0; i--) if (L[i].w.length) { pv = L[i]; break; }
    let h = '', swap = false;
    if (st === 0) { h = `<div class="k1">${words(cur)}</div><div class="k2">${text(nx)}</div>`; swap = true; }
    else if (st === 1) { const idx = []; for (let i = li; i >= 0 && idx.length < 4; i--) if (L[i].w.length) idx.unshift(i);
      h = idx.map(i => `<div class="bub${idx.indexOf(i) % 2 ? ' me' : ''}${i === li ? ' new' : ' old'}">${text(L[i])}</div>`).join('') + (nx && nx.t - posNow() > 2500 ? '<div class="dots"><i></i><i></i><i></i></div>' : ''); }
    else if (st === 2) { let n = 0; h = '<div class="wv">' + cur.w.map(w => Array.from(w).map(c => `<i style="animation-delay:${(n++) * 24}ms">${esc(c)}</i>`).join('')).join(' ') + `</div><div class="k2">${text(nx)}</div>`; }
    else if (st === 3) { h = '<div class="tw">' + Array.from(cur.w.join(' ')).map(c => `<u>${c === ' ' ? '&nbsp;' : esc(c)}</u>`).join('') + '<span class="caret"></span></div>'; }
    else if (st === 4) { h = `<div class="ne">${text(cur)}</div>`; }
    else if (st === 5) { h = `<div class="ci">${text(cur)}</div><div class="k2">${text(nx)}</div>`; }
    else if (st === 6) { h = `<div class="po">${words(cur)}</div><div class="k2">${text(nx)}</div>`; }
    else { h = `<div class="am">${pv ? `<p>${text(pv)}</p>` : ''}<p class="cur">${words(cur)}</p>${nx ? `<p>${text(nx)}</p>` : ''}${nx2 ? `<p>${text(nx2)}</p>` : ''}</div>`; swap = true; }
    setH(el.lbox, h); el.lbox.classList.remove('swap'); if (swap) { void el.lbox.offsetWidth; el.lbox.classList.add('swap'); }
    lyrWords = Array.from(el.lbox.querySelectorAll(st === 7 ? '.cur .w' : '.w')); lyrChars = Array.from(el.lbox.querySelectorAll('.tw u'));
  }
  function renderLyrics(force) {
    const L = S.lyrics, ms = posNow(), st = S.lst | 0;
    if (st !== lyrSty) { lyrSty = st; el.lyr.classList.remove('st0', 'st1', 'st2', 'st3', 'st4', 'st5', 'st6', 'st7'); el.lyr.classList.add('st' + st); el.lbtn.textContent = LSTYLES[st]; force = true; }
    if (!L.length) { const mel = S.track && S.lyrState === 3; const key = mel ? -3 : -2; if (force || lyrLine !== key) { lyrLine = key; lyrWords = []; lyrChars = []; setH(el.lbox, mel ? `<span class="mel">${I.note}</span>` : ''); } return; }
    let li = -1; for (let i = 0; i < L.length; i++) { if (L[i].t <= ms) li = i; else break; }
    while (li >= 0 && !L[li].w.length) li--;
    if (li !== lyrLine || force) { lyrLine = li; if (li >= 0) lineBuild(st, L, li); else { setH(el.lbox, ''); lyrWords = []; lyrChars = []; } }
    if (li < 0) return;
    const ln = L[li]; let nt = ln.t + ln.w.length * 900 + 600; for (let i = li + 1; i < L.length; i++) { nt = L[i].t; break; }
    const dur = Math.min(Math.max(nt - ln.t - 250, 300), ln.w.length * 900 + 600), f = Math.max(0, Math.min(1, (ms - ln.t) / dur));
    if (lyrWords.length) { const wi = Math.floor(f * lyrWords.length); lyrWords.forEach((w, i) => { const on = i <= wi; if (on !== w.classList.contains('on')) w.classList.toggle('on', on); }); }
    if (lyrChars.length) { const ci = Math.ceil(f * lyrChars.length); lyrChars.forEach((c, i) => { const on = i < ci; if (on !== c.classList.contains('on')) c.classList.toggle('on', on); }); }
  }
  let toastT = 0;
  function styleToast() { el.ltoast.textContent = LSTYLES[S.lst | 0]; el.ltoast.classList.add('on'); clearTimeout(toastT); toastT = setTimeout(() => el.ltoast.classList.remove('on'), 1400); }

  /* ---------------- player and lyrics placement; whatever the player lands on moves out of its way ---------------- */
  function placeMp() { el.mp.style.left = S.mp.x + 'px'; el.mp.style.top = S.mp.y + 'px'; }
  function placeLy() { el.lyr.style.left = S.ly.x + 'px'; el.lyr.style.top = S.ly.y + 'px'; }
  const boxOf = { mp: () => ({ x: S.mp.x, y: S.mp.y, w: el.mp.offsetWidth || 410, h: el.mp.offsetHeight || 630 }), clock: () => ({ x: S.clk.x, y: S.clk.y - 30, w: S.clk.w, h: S.clk.h + 30 }), ly: () => ({ x: S.ly.x, y: S.ly.y, w: 640, h: 560 }) };
  const overlap = (a, b, m = 16) => a.x < b.x + b.w + m && b.x < a.x + a.w + m && a.y < b.y + b.h + m && b.y < a.y + a.h + m;
  function freeSpot(r, avoid) { let best = null, bd = 1e18;
    for (let y = 8; y <= 1080 - r.h - 8; y += 16) for (let x = 8; x <= 1920 - r.w - 8; x += 16) { const c = { x, y, w: r.w, h: r.h }; if (avoid.some(a => overlap(c, a))) continue; const d = (x - r.x) ** 2 + (y - r.y) ** 2; if (d < bd) { bd = d; best = c; } }
    return best; }
  function bounce(el2) { el2.classList.add('anim'); setTimeout(() => el2.classList.remove('anim'), 560); }
  function resolve(mover) {
    const fixed = [boxOf[mover]()];
    for (const key of ['clock', 'ly', 'mp']) { if (key === mover) continue; const r = boxOf[key](); const others = fixed.concat(['clock', 'ly', 'mp'].filter(k => k !== key && k !== mover).map(k => boxOf[k]()));
      if (!others.some(o => overlap(r, o))) { fixed.push(r); continue; }
      const sp = freeSpot(r, others); if (!sp) { fixed.push(r); continue; }
      if (key === 'clock') { S.clk.x = sp.x; S.clk.y = sp.y + 30; bounce(el.clock); placeClock(); send('A|clock|' + [S.clk.x, S.clk.y, S.clk.w, S.clk.h].map(Math.round).join(',')); }
      else if (key === 'ly') { S.ly = { x: sp.x, y: sp.y }; bounce(el.lyr); placeLy(); send('A|ly|' + [sp.x, sp.y].join(',')); }
      else { S.mp = { x: sp.x, y: sp.y }; bounce(el.mp); placeMp(); send('A|mp|' + [sp.x, sp.y].join(',')); }
      fixed.push(boxOf[key]()); }
    publishSoon();
  }
  let mdrag = null;
  function mpDown(x, y) { mdrag = { x0: x, y0: y, r: Object.assign({}, S.mp), moved: false }; el.mp.classList.add('drag'); }
  function mpMove(x, y) { const s = scale(), dx = (x - mdrag.x0) / s, dy = (y - mdrag.y0) / s; if (Math.abs(dx) + Math.abs(dy) > 3) mdrag.moved = true;
    const w = el.mp.offsetWidth, h = el.mp.offsetHeight; S.mp.x = Math.max(0, Math.min(1920 - w, mdrag.r.x + dx)); S.mp.y = Math.max(0, Math.min(1080 - h, mdrag.r.y + dy));
    el.mp.style.transform = `translate(${S.mp.x - mdrag.r.x}px,${S.mp.y - mdrag.r.y}px)`; }
  function mpUp() { const g = mdrag; mdrag = null; el.mp.classList.remove('drag'); el.mp.style.transform = ''; S.mp.x = Math.round(S.mp.x); S.mp.y = Math.round(S.mp.y); placeMp(); if (!g || !g.moved) return false;
    send('A|mp|' + [S.mp.x, S.mp.y].join(',')); resolve('mp'); return true; }
""")
# clock dropped on something: the others make room too
ed("send('A|clock|' + [k.x, k.y, k.w, k.h].join(',')); if (g.z) setClock(clockStr, true); publishSoon(); return true; }",
   "send('A|clock|' + [k.x, k.y, k.w, k.h].join(',')); if (g.z) setClock(clockStr, true); resolve('clock'); return true; }")
# ---------- input
ed("    if (type === 'move') { if (drag) { clockMove(x, y); return; } setPointer(x, y); return; }",
   "    if (type === 'move') { if (drag) { clockMove(x, y); return; } if (mdrag) { mpMove(x, y); return; } setPointer(x, y); return; }")
ed("    if (type === 'down') { if (e === el.clock) clockDown(x, y); downEl = e; e && e.classList.add('dn'); return; }",
   "    if (type === 'down') { if (e === el.clock) clockDown(x, y); else if (e === el.mp) mpDown(x, y); downEl = e; e && e.classList.add('dn'); return; }")
ed("    if (type === 'up') { if (drag && clockUp()) { downEl && downEl.classList.remove('dn'); downEl = null; return; }",
   "    if (type === 'up') { if ((drag && clockUp()) || (mdrag && mpUp())) { downEl && downEl.classList.remove('dn'); downEl = null; return; }")
ed("    else if (a === 'clock' && dbl) {", "    else if (a === 'lst') { S.lst = ((S.lst | 0) + 1) % LSTYLES.length; send('A|lyrstyle|' + S.lst); renderLyrics(true); styleToast(); }\n    else if (a === 'mp' && dbl) { S.mp = Object.assign({}, MP_DEF); bounce(el.mp); placeMp(); send('A|mp|0,0'); resolve('mp'); }\n    else if (a === 'clock' && dbl) {")
# ---------- messages
ed("        if (m.blur !== undefined) S.blur = !!m.blur; if (m.art !== undefined) S.art = m.art;",
   "        if (m.blur !== undefined) S.blur = !!m.blur; if (m.art !== undefined) S.art = m.art;\n"
   "        if (m.lst !== undefined && !(root && root.__lstLocal && now() - root.__lstLocal < 1500)) S.lst = m.lst | 0;\n"
   "        if (Array.isArray(m.mp) && !mdrag) { const v = m.mp[0] || m.mp[1] ? { x: m.mp[0], y: m.mp[1] } : Object.assign({}, MP_DEF); if (v.x !== S.mp.x || v.y !== S.mp.y) { S.mp = v; root && placeMp(); } }\n"
   "        if (Array.isArray(m.ly)) { const v = m.ly[0] || m.ly[1] ? { x: m.ly[0], y: m.ly[1] } : Object.assign({}, LY_DEF); if (v.x !== S.ly.x || v.y !== S.ly.y) { S.ly = v; root && placeLy(); } }")
ed("if (!root) return; renderBg(); renderPlayer(); if (trackChanged) renderLyrics(true);", "if (!root) return; renderBg(); renderPlayer(); renderLyrics(trackChanged);")
open(p, 'w', encoding='utf-8').write(s); print('ok')
