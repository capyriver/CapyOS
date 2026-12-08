import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
def ed(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:80]); s = s.replace(a, b, 1)
lines = s.split('\n')
a = next(i for i, l in enumerate(lines) if l.startswith('  #nbs .st1 .lbox{'))
b = next(i for i, l in enumerate(lines) if l.startswith('  @keyframes nbdot{'))
lines[a:b + 1] = r"""  /* 1 messages: a phone chat; the line being sung is typed into the input bar, then sent as a bubble */
  #nbs .st1 .lbox{justify-content:flex-end;padding-bottom:44px}
  #nbs .st1 .chat{display:flex;flex-direction:column;gap:12px;padding-bottom:16px}
  #nbs .st1 .bub{align-self:flex-end;max-width:88%;padding:16px 24px;border-radius:30px;font-size:calc(36px * var(--fz,1));font-weight:500;line-height:1.22;color:#fff;
    background:linear-gradient(180deg,#36a3ff,#0a7cff);box-shadow:0 8px 22px rgba(0,0,0,.32);transform-origin:100% 100%;transition:opacity .4s}
  #nbs .st1 .bub.old{opacity:.62}
  #nbs .st1 .bub.sent{animation:nbsend .55s cubic-bezier(.2,1.25,.3,1) both}
  #nbs .st1 .bub.gone{animation:nbgone .35s ease-in both}
  #nbs .st1 .read{align-self:flex-end;margin:-6px 10px 0 0;font-size:15px;color:rgba(255,255,255,.6);animation:nbin .4s .35s both}
  #nbs .st1 .loc{padding:0;overflow:hidden;width:340px;background:#1c1c22}
  #nbs .st1 .loc .map{height:170px;position:relative;background:linear-gradient(135deg,#bfe3c3 0%,#d9ecc8 40%,#e8e2d0 70%,#cfe0ef 100%)}
  #nbs .st1 .loc .map::before{content:'';position:absolute;inset:0;background:linear-gradient(90deg,transparent 46%,#fff 46%,#fff 49%,transparent 49%),linear-gradient(0deg,transparent 58%,#fff 58%,#fff 61%,transparent 61%),linear-gradient(25deg,transparent 30%,rgba(255,255,255,.8) 30%,rgba(255,255,255,.8) 32%,transparent 32%)}
  #nbs .st1 .loc .pin{position:absolute;left:50%;top:44%;width:30px;height:30px;margin:-15px 0 0 -15px;border-radius:50%;background:#0a7cff;border:5px solid #fff;box-shadow:0 0 0 12px rgba(10,124,255,.25);animation:nbping 1.6s ease-out infinite}
  @keyframes nbping{0%{box-shadow:0 0 0 0 rgba(10,124,255,.45)}100%{box-shadow:0 0 0 26px rgba(10,124,255,0)}}
  #nbs .st1 .loc .lt{padding:12px 18px 14px;font-size:calc(22px * var(--fz,1));line-height:1.25}#nbs .st1 .loc .lt b{display:block;font-size:17px;color:rgba(255,255,255,.6);font-weight:600}
  #nbs .st1 .inp{position:absolute;left:44px;right:44px;bottom:0;height:62px;display:flex;align-items:center;gap:12px}
  #nbs .st1 .inp .fld{flex:1;min-width:0;height:54px;border-radius:27px;padding:0 22px;display:flex;align-items:center;font-size:24px;color:#fff;white-space:nowrap;overflow:hidden;
    background:rgba(20,20,26,.55);border:1.5px solid rgba(255,255,255,.22);-webkit-backdrop-filter:blur(14px);backdrop-filter:blur(14px)}
  #nbs .st1 .inp .fld.ph{color:rgba(255,255,255,.45)}
  #nbs .st1 .inp .fld .cur{display:inline-block;width:2px;height:28px;margin-left:2px;background:#0a7cff;animation:nbblink 1s steps(1) infinite}
  #nbs .st1 .inp .snd{flex:none;width:50px;height:50px;border-radius:50%;background:#0a7cff;display:flex;align-items:center;justify-content:center;transform:scale(.0);transition:transform .25s cubic-bezier(.2,1.4,.3,1)}
  #nbs .st1 .inp.typing .snd{transform:scale(1)}
  #nbs .st1 .inp .snd svg{width:26px;height:26px;fill:#fff}
  #nbs .st1 .inp.go .snd{animation:nbpress .3s ease-out}
  @keyframes nbsend{0%{opacity:0;transform:translateY(70px) scale(.55)}60%{opacity:1}100%{opacity:1;transform:none}}
  @keyframes nbgone{to{opacity:0;transform:translateY(-30px) scale(.9)}}
  @keyframes nbpress{50%{transform:scale(.8)}}""".split('\n')
s = '\n'.join(lines)
# messages logic: chat + input bar; the finished line is sent, the current one is typed
a = s.index("    /* messages: one new bubble per line; the oldest fades away upwards */")
b = s.index("    lyrWords = []; lyrChars = []; fitLyr();\n  }", a) + len("    lyrWords = []; lyrChars = []; fitLyr();\n  }")
s = s[:a] + r"""    /* messages: the line being sung is typed into the input bar; when the next line starts it is sent as a bubble */
    if (keepSig !== sig || !el.lbox.querySelector('.chat')) { keepSig = sig; keepIdx = [];
      setH(el.lbox, `<div class="chat"></div><div class="inp"><div class="fld ph">iMessage</div><div class="snd"><svg viewBox="0 0 24 24"><path d="M12 4l7 7-1.4 1.4L13 7.8V20h-2V7.8l-4.6 4.6L5 11z"/></svg></div></div>`); }
    if (keepIdx.length && keepIdx[keepIdx.length - 1] === li) return;
    if (keepIdx.length && keepIdx[keepIdx.length - 1] > li) { el.lbox.querySelector('.chat').textContent = ''; keepIdx = []; }   // seek backwards
    const chat = el.lbox.querySelector('.chat'), inp = el.lbox.querySelector('.inp');
    const prev = keepIdx.length ? keepIdx[keepIdx.length - 1] : -1;
    if (prev >= 0) {   // send the line that was being typed
      chat.querySelectorAll('.read,.bub.gone').forEach(e => e.remove()); chat.querySelectorAll('.bub').forEach(e => { e.classList.remove('sent'); e.classList.add('old'); });
      const t = L[prev].w.join(' '), b = document.createElement('div');
      if (/\b(location|address|outside|pull up|pullin'? up|on my way|omw|i'?m here|come over|home|my place|your place|downtown|street|block|city|map)\b/i.test(t)) {
        b.className = 'bub loc sent'; b.innerHTML = TTP ? TTP.createHTML(`<div class="map"><i class="pin"></i></div><div class="lt"><b>📍 Location</b>${esc(t)}</div>`) : `<div class="map"><i class="pin"></i></div><div class="lt"><b>📍 Location</b>${esc(t)}</div>`;
      } else { b.className = 'bub sent'; b.textContent = t; }
      chat.appendChild(b); const rd = document.createElement('div'); rd.className = 'read'; rd.textContent = 'Delivered'; chat.appendChild(rd);
      inp.classList.remove('go'); void inp.offsetWidth; inp.classList.add('go');
      const all = chat.querySelectorAll('.bub:not(.gone)'); if (all.length > 3) { const g = all[0]; g.classList.add('gone'); setTimeout(() => g.remove(), 360); }
    }
    keepIdx.push(li); msgType(0, L[li]); lyrWords = []; lyrChars = []; fitLyr();
  }
  /* the input bar shows the words sung so far, with a blinking caret */
  let msgLast = '';
  function msgType(f, ln) { const fld = el.lbox.querySelector('.inp .fld'), inp = el.lbox.querySelector('.inp'); if (!fld || !ln) return;
    const n = Math.min(ln.w.length, Math.floor(f * ln.w.length) + 1), t = f <= 0 ? '' : ln.w.slice(0, n).join(' '); if (t === msgLast) return; msgLast = t;
    if (!t) { fld.classList.add('ph'); setH(fld, 'iMessage'); inp.classList.remove('typing'); return; }
    fld.classList.remove('ph'); setH(fld, esc(t) + '<i class="cur"></i>'); inp.classList.add('typing'); fld.scrollLeft = fld.scrollWidth; }""" + s[b:]
# progress drives the typing
ed("    if (lyrWords.length) { const wi = Math.floor(f * lyrWords.length);",
   "    if (st === 1) msgType(f, ln);\n    if (lyrWords.length) { const wi = Math.floor(f * lyrWords.length);")
# typewriter: unwritten letters take no space, so the block caret sits right after the last typed letter
ed("  #nbs .st3 .tw u{text-decoration:none;opacity:0}#nbs .st3 .tw u.on{opacity:1}", "  #nbs .st3 .tw u{text-decoration:none;display:none}#nbs .st3 .tw u.on{display:inline}")
open(p, 'w', encoding='utf-8').write(s); print('ok')
