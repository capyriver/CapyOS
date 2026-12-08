import sys, re
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
def ed(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:80]); s = s.replace(a, b, 1)

# 1. background: an image that is already loaded is shown again when its mode comes back (it stayed hidden -> black)
ed("    if (img) { if (el.bgi.getAttribute('src') !== S.file) {",
   "    if (img && el.bgi.getAttribute('src') === S.file && el.bgi.complete && el.bgi.naturalWidth > 0) { el.bgi.classList.add('on'); el.bgc.classList.remove('on'); }\n"
   "    else if (img) { if (el.bgi.getAttribute('src') !== S.file) {")
ed("    el.bgc.classList.toggle('on', !S.file || (img && !el.bgi.complete));",
   "    el.bgc.classList.toggle('on', !S.file || (img && !(el.bgi.complete && el.bgi.naturalWidth > 0)));")
# a video that was paused by the mode switch plays again
ed("    if (vid) { if (el.bgv.getAttribute('src') !== S.file) { el.bgv.src = S.file; el.bgv.play().catch(() => {}); } el.bgv.classList.add('on'); }",
   "    if (vid) { if (el.bgv.getAttribute('src') !== S.file) el.bgv.src = S.file; el.bgv.play().catch(() => {}); el.bgv.classList.add('on'); }")

# 2. lyric sizes scale with --fz so a long line shrinks to fit its box instead of running off the screen
a = s.index("  /* lyrics: a block next to the player with 8 switchable styles */"); b = s.index("  #nbs .mel{", a)
block = s[a:b]
block = re.sub(r'font-size:(\d+)px', lambda m: f'font-size:calc({m.group(1)}px * var(--fz,1))', block)
block = block.replace("#nbs .lbox{position:absolute;left:0;right:0;top:0;bottom:60px;display:flex;flex-direction:column;justify-content:center;overflow:hidden}",
                      "#nbs .lbox{position:absolute;left:0;right:0;top:0;bottom:60px;display:flex;flex-direction:column;justify-content:center;overflow:hidden;overflow-wrap:anywhere;pointer-events:auto;cursor:grab}\n  #nbs .lyr.drag .lbox{cursor:grabbing}")
# lbtn font keeps its size
block = block.replace("gap:9px;font-size:calc(15px * var(--fz,1))", "gap:9px;font-size:15px").replace("#nbs .lbtn b{font-family:Georgia,serif;font-size:calc(19px * var(--fz,1))}", "#nbs .lbtn b{font-family:Georgia,serif;font-size:19px}")
block = block.replace("font-size:calc(14px * var(--fz,1));font-weight:600;opacity:0", "font-size:14px;font-weight:600;opacity:0")
# 3a. apple music: a real scrolling list (all lines once per song, the list slides to the current one)
block = block.replace("  #nbs .st7 .am p{margin:0 0 18px;", "  #nbs .st7 .lbox{justify-content:flex-start}\n  #nbs .st7 .am{transition:transform .6s cubic-bezier(.2,.85,.25,1);will-change:transform}\n  #nbs .st7 .am p{transition:color .45s,filter .45s,font-size .45s,opacity .45s;margin:0 0 18px;")
block = block.replace("#nbs .st7 .am p.cur{", "#nbs .st7 .am p.far{opacity:0}#nbs .st7 .am p.cur{")
# 3b. messages: bubbles are added, old ones slide up instead of being redrawn
block = block.replace("  #nbs .st1 .bub.new{animation:nbbub .42s cubic-bezier(.2,1.3,.3,1) both}",
                      "  #nbs .st1 .bub{transition:opacity .4s}\n  #nbs .st1 .bub.new{animation:nbbub .45s cubic-bezier(.2,1.3,.3,1) both}\n  #nbs .st1 .bub.gone{animation:nbgone .35s ease-in both}\n  @keyframes nbgone{to{opacity:0;transform:translateY(-30px) scale(.9)}}")
s = s[:a] + block + s[b:]

# lyrics renderer: fit to the box, apple-music list, incremental chat
ed("    setH(el.lbox, h); el.lbox.classList.remove('swap'); if (swap) { void el.lbox.offsetWidth; el.lbox.classList.add('swap'); }",
   "    if (st === 7 || st === 1) { lineKeep(st, L, li); return; }\n"
   "    setH(el.lbox, h); el.lbox.classList.remove('swap'); if (swap) { void el.lbox.offsetWidth; el.lbox.classList.add('swap'); } fitLyr();")
ed("  function renderLyrics(force) {",
   r"""  /* shrink the text until it fits the box (long lines no longer run off the screen) */
  function fitLyr() { const b = el.lbox; let z = 1; b.style.setProperty('--fz', 1);
    for (let i = 0; i < 9 && (b.scrollHeight > b.clientHeight + 2 || b.scrollWidth > b.clientWidth + 2); i++) { z -= .08; b.style.setProperty('--fz', z.toFixed(2)); } }
  let keepSig = '', keepIdx = [];
  function lineKeep(st, L, li) {
    const sig = st + '|' + L.length + '|' + (L[0] ? L[0].t : 0);
    if (st === 7) {   /* apple music: every line of the song in one list that slides */
      if (keepSig !== sig) { keepSig = sig; keepIdx = []; let h = '<div class="am">'; L.forEach((ln, i) => { if (ln.w.length) { keepIdx.push(i); h += `<p data-i="${i}">${words(ln)}</p>`; } }); setH(el.lbox, h + '</div>'); el.lbox.style.setProperty('--fz', 1); }
      const am = el.lbox.querySelector('.am'); if (!am) return; const ps = Array.from(am.children); const k = keepIdx.indexOf(li);
      ps.forEach((p, i) => { p.classList.toggle('cur', i === k); p.classList.toggle('far', Math.abs(i - k) > 3); });
      const cur = ps[k]; if (cur) am.style.transform = `translateY(${Math.round(el.lbox.clientHeight * .38 - cur.offsetTop)}px)`;
      lyrWords = cur ? Array.from(cur.querySelectorAll('.w')) : []; lyrChars = []; return; }
    /* messages: one new bubble per line; the oldest fades away upwards */
    if (keepSig !== sig) { keepSig = sig; setH(el.lbox, ''); keepIdx = []; }
    if (keepIdx.length && keepIdx[keepIdx.length - 1] === li) return;
    if (keepIdx.length && keepIdx[keepIdx.length - 1] > li) { setH(el.lbox, ''); keepIdx = []; }   // seek backwards
    el.lbox.querySelectorAll('.dots,.bub.gone').forEach(e => e.remove());
    el.lbox.querySelectorAll('.bub.new').forEach(e => { e.classList.remove('new'); e.classList.add('old'); });
    const b = document.createElement('div'); b.className = 'bub new' + (keepIdx.length % 2 ? ' me' : ''); b.textContent = L[li].w.join(' '); el.lbox.appendChild(b); keepIdx.push(li);
    const all = el.lbox.querySelectorAll('.bub:not(.gone)'); if (all.length > 4) { const g = all[0]; g.classList.add('gone'); setTimeout(() => g.remove(), 360); }
    lyrWords = []; lyrChars = []; fitLyr();
  }
  function renderLyrics(force) {""")
ed("if (st !== lyrSty) { lyrSty = st;", "if (st !== lyrSty) { lyrSty = st; keepSig = ''; setH(el.lbox, '');")

# 4. lyrics block draggable, kept on screen, others make room
ed("  function placeLy() { el.lyr.style.left = S.ly.x + 'px'; el.lyr.style.top = S.ly.y + 'px'; }",
   "  function placeLy() { S.ly.x = Math.max(0, Math.min(1920 - 640, S.ly.x)); S.ly.y = Math.max(0, Math.min(1080 - 560, S.ly.y)); el.lyr.style.left = S.ly.x + 'px'; el.lyr.style.top = S.ly.y + 'px'; }\n"
   "  let ldrag = null;\n"
   "  function lyDown(x, y) { ldrag = { x0: x, y0: y, r: Object.assign({}, S.ly), moved: false }; el.lyr.classList.add('drag'); }\n"
   "  function lyMove(x, y) { const s = scale(), dx = (x - ldrag.x0) / s, dy = (y - ldrag.y0) / s; if (Math.abs(dx) + Math.abs(dy) > 3) ldrag.moved = true;\n"
   "    S.ly.x = Math.max(0, Math.min(1920 - 640, ldrag.r.x + dx)); S.ly.y = Math.max(0, Math.min(1080 - 560, ldrag.r.y + dy)); el.lyr.style.transform = `translate(${S.ly.x - ldrag.r.x}px,${S.ly.y - ldrag.r.y}px)`; }\n"
   "  function lyUp() { const g = ldrag; ldrag = null; el.lyr.classList.remove('drag'); el.lyr.style.transform = ''; S.ly.x = Math.round(S.ly.x); S.ly.y = Math.round(S.ly.y); placeLy(); if (!g || !g.moved) return false;\n"
   "    send('A|ly|' + [S.ly.x, S.ly.y].join(',')); resolve('ly'); return true; }")
ed('<div class="lyr st0"><div class="lbox"></div>', '<div class="lyr st0"><div class="lbox hit" data-act="ly"></div>')
ed("    if (type === 'move') { if (drag) { clockMove(x, y); return; } if (mdrag) { mpMove(x, y); return; } setPointer(x, y); return; }",
   "    if (type === 'move') { if (drag) { clockMove(x, y); return; } if (mdrag) { mpMove(x, y); return; } if (ldrag) { lyMove(x, y); return; } setPointer(x, y); return; }")
ed("else if (e === el.mp) mpDown(x, y);", "else if (e === el.mp) mpDown(x, y); else if (e === el.lbox) lyDown(x, y);")
ed("if ((drag && clockUp()) || (mdrag && mpUp())) {", "if ((drag && clockUp()) || (mdrag && mpUp()) || (ldrag && lyUp())) {")
ed("lyr: q('.lyr'), lbox: q('.lbox'),", "lyr: q('.lyr'), lbox: q('.lyr .lbox'),")
ed("if (Array.isArray(m.ly)) {", "if (Array.isArray(m.ly) && !ldrag) {")
# publish: the lyric box only while it shows text (an empty box must not swallow desktop clicks)
ed("root.querySelectorAll('.hit').forEach(e => { if (idle && e.closest('.mp')) return;",
   "root.querySelectorAll('.hit').forEach(e => { if (idle && e.closest('.mp')) return; if (e === el.lbox && !el.lbox.textContent.trim()) return;")
open(p, 'w', encoding='utf-8').write(s); print('ok')
