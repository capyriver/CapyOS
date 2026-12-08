import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
lines = s.split('\n')
a = next(i for i, l in enumerate(lines) if l.startswith('  /* 1 messages:'))
b = next(i for i, l in enumerate(lines) if l.startswith('  @keyframes nbpress{'))
lines[a:b + 1] = r"""  /* 1 messages: a phone chat with two people. My lines are typed into the input bar and sent; the other side types (dots) and answers */
  #nbs .st1 .lbox{justify-content:flex-end;bottom:58px;padding-bottom:96px}
  #nbs .st1 .chat{display:flex;flex-direction:column;gap:10px;padding-bottom:6px;-webkit-mask-image:linear-gradient(180deg,transparent 0,#000 22%);mask-image:linear-gradient(180deg,transparent 0,#000 22%)}
  #nbs .st1 .bub{position:relative;align-self:flex-end;max-width:84%;padding:15px 23px;border-radius:30px;font-size:calc(34px * var(--fz,1));font-weight:500;line-height:1.22;color:#fff;
    background:linear-gradient(180deg,#3aa6ff,#0a7cff);box-shadow:0 10px 26px rgba(0,0,0,.34);transform-origin:100% 100%;transition:opacity .5s,filter .5s}
  #nbs .st1 .bub::after{content:'';position:absolute;right:-6px;bottom:0;width:20px;height:20px;background:inherit;border-bottom-left-radius:16px;clip-path:polygon(0 0,100% 100%,0 100%)}
  #nbs .st1 .bub.them{align-self:flex-start;background:linear-gradient(180deg,#4a4a52,#36363c);transform-origin:0 100%}
  #nbs .st1 .bub.them::after{right:auto;left:-6px;border-bottom-left-radius:0;border-bottom-right-radius:16px;clip-path:polygon(100% 0,100% 100%,0 100%)}
  #nbs .st1 .bub.them .w{opacity:.45;transition:opacity .25s}#nbs .st1 .bub.them .w.on{opacity:1}
  #nbs .st1 .bub.old{opacity:.55;filter:saturate(.7)}
  #nbs .st1 .bub.sent{animation:nbsend .6s cubic-bezier(.2,1.3,.3,1) both}
  #nbs .st1 .bub.recv{animation:nbrecv .55s cubic-bezier(.2,1.35,.3,1) both}
  #nbs .st1 .bub.gone{animation:nbgone .4s ease-in both}
  #nbs .st1 .dots{align-self:flex-start;display:flex;gap:7px;padding:20px 24px;border-radius:30px;background:#3a3a40;box-shadow:0 10px 26px rgba(0,0,0,.3);animation:nbrecv .4s cubic-bezier(.2,1.4,.3,1) both;transform-origin:0 100%}
  #nbs .st1 .dots i{width:12px;height:12px;border-radius:50%;background:rgba(255,255,255,.75);animation:nbdot 1.1s ease-in-out infinite}
  #nbs .st1 .dots i:nth-child(2){animation-delay:.16s}#nbs .st1 .dots i:nth-child(3){animation-delay:.32s}
  #nbs .st1 .dots.out{animation:nbpop .22s ease-in both}
  @keyframes nbdot{0%,60%,100%{transform:translateY(0);opacity:.45}30%{transform:translateY(-9px);opacity:1}}
  #nbs .st1 .read{align-self:flex-end;margin:-4px 10px 0 0;font-size:15px;font-weight:600;color:rgba(255,255,255,.62);animation:nbin .4s .45s both}
  #nbs .st1 .read.rd{animation:nbflip .5s both}
  @keyframes nbflip{0%{opacity:0;transform:rotateX(90deg)}100%{opacity:1;transform:none}}
  #nbs .st1 .tb{position:absolute;top:-22px;right:-14px;width:44px;height:44px;border-radius:50%;display:flex;align-items:center;justify-content:center;font-size:22px;
    background:#2b2b30;border:3px solid rgba(0,0,0,.35);box-shadow:0 6px 16px rgba(0,0,0,.4);animation:nbtap .7s cubic-bezier(.2,1.6,.3,1) both}
  #nbs .st1 .bub:not(.them) .tb{right:auto;left:-14px;background:#0a7cff}
  @keyframes nbtap{0%{opacity:0;transform:scale(0) rotate(-40deg)}60%{opacity:1;transform:scale(1.3) rotate(8deg)}100%{transform:none}}
  #nbs .st1 .loc{padding:0;overflow:hidden;width:360px;background:#1c1c22}
  #nbs .st1 .bub.loc::after{display:none}
  #nbs .st1 .loc .map{height:180px;position:relative;overflow:hidden;background:#dfe9d8}
  #nbs .st1 .loc .mp2{position:absolute;inset:-40px;background:
    linear-gradient(90deg,transparent 46%,#fff 46%,#fff 49%,transparent 49%),linear-gradient(0deg,transparent 58%,#fff 58%,#fff 61%,transparent 61%),
    linear-gradient(25deg,transparent 30%,rgba(255,255,255,.85) 30%,rgba(255,255,255,.85) 32%,transparent 32%),linear-gradient(-35deg,transparent 70%,#f6d77a 70%,#f6d77a 72.5%,transparent 72.5%),
    radial-gradient(circle at 22% 30%,#b7dcae 0 14%,transparent 15%),radial-gradient(circle at 80% 75%,#a9d2ef 0 16%,transparent 17%),
    linear-gradient(135deg,#cfe6c9,#e8e2d0 60%,#d3e3f0);animation:nbpan 9s ease-in-out infinite alternate}
  @keyframes nbpan{from{transform:scale(1.05) translate(-10px,6px)}to{transform:scale(1.18) translate(12px,-8px)}}
  #nbs .st1 .loc .pin{position:absolute;left:50%;top:46%;width:30px;height:30px;margin:-15px 0 0 -15px;border-radius:50%;background:#0a7cff;border:5px solid #fff;animation:nbdrop .7s .2s cubic-bezier(.3,1.6,.4,1) both,nbping 1.6s 1s ease-out infinite}
  @keyframes nbdrop{0%{opacity:0;transform:translateY(-90px) scale(.6)}100%{opacity:1;transform:none}}
  @keyframes nbping{0%{box-shadow:0 0 0 0 rgba(10,124,255,.5)}100%{box-shadow:0 0 0 30px rgba(10,124,255,0)}}
  #nbs .st1 .loc .lt{padding:12px 18px 14px;font-size:calc(21px * var(--fz,1));line-height:1.25;color:rgba(255,255,255,.75)}
  #nbs .st1 .loc .lt b{display:block;font-size:24px;color:#fff;font-weight:700;margin-bottom:2px}
  #nbs .st1 .loc .lt small{display:block;font-size:15px;color:rgba(255,255,255,.5);font-weight:600;margin-bottom:4px}
  #nbs .st1 .inp{position:absolute;left:44px;right:44px;bottom:18px;height:62px;display:flex;align-items:center;gap:12px}
  #nbs .st1 .inp .fld{flex:1;min-width:0;height:54px;border-radius:27px;padding:0 22px;display:flex;align-items:center;font-size:24px;color:#fff;white-space:nowrap;overflow:hidden;
    background:rgba(20,20,26,.55);border:1.5px solid rgba(255,255,255,.22);-webkit-backdrop-filter:blur(14px);backdrop-filter:blur(14px);transition:border-color .3s,box-shadow .3s}
  #nbs .st1 .inp.typing .fld{border-color:rgba(10,124,255,.75);box-shadow:0 0 0 4px rgba(10,124,255,.16)}
  #nbs .st1 .inp .fld.ph{color:rgba(255,255,255,.45)}
  #nbs .st1 .inp .fld .nw{display:inline-block;animation:nbkey .22s cubic-bezier(.2,1.5,.3,1) both;white-space:pre}
  @keyframes nbkey{from{opacity:0;transform:translateY(10px) scale(.7)}to{opacity:1;transform:none}}
  #nbs .st1 .inp .fld .cur{display:inline-block;flex:none;width:2px;height:28px;margin-left:2px;background:#0a7cff;animation:nbblink 1s steps(1) infinite}
  #nbs .st1 .inp .snd{flex:none;width:50px;height:50px;border-radius:50%;background:#0a7cff;display:flex;align-items:center;justify-content:center;transform:scale(0) rotate(-90deg);transition:transform .3s cubic-bezier(.2,1.4,.3,1)}
  #nbs .st1 .inp.typing .snd{transform:none}
  #nbs .st1 .inp .snd svg{width:26px;height:26px;fill:#fff}
  #nbs .st1 .inp.go .snd{animation:nbpress .35s ease-out}
  #nbs .st1 .inp.go .fld{animation:nbwhoosh .35s ease-out}
  @keyframes nbwhoosh{40%{background:rgba(10,124,255,.28)}}
  #nbs .st1 .fx{position:absolute;inset:0;pointer-events:none;overflow:hidden}
  #nbs .st1 .fx i{position:absolute;bottom:-50px;font-style:normal;font-size:38px;animation:nbfloat 2.6s cubic-bezier(.3,.6,.4,1) both;filter:drop-shadow(0 6px 10px rgba(0,0,0,.35))}
  @keyframes nbfloat{0%{opacity:0;transform:translate(0,0) scale(.4) rotate(0)}12%{opacity:1}100%{opacity:0;transform:translate(var(--dx),-620px) scale(1.25) rotate(var(--rt))}}
  @keyframes nbsend{0%{opacity:0;transform:translate(-40px,90px) scale(.4)}55%{opacity:1}100%{opacity:1;transform:none}}
  @keyframes nbrecv{0%{opacity:0;transform:translate(-20px,30px) scale(.5)}100%{opacity:1;transform:none}}
  @keyframes nbpop{to{opacity:0;transform:scale(.6)}}
  @keyframes nbgone{to{opacity:0;transform:translateY(-40px) scale(.85)}}
  @keyframes nbpress{50%{transform:scale(.75)}}""".split('\n')
s = '\n'.join(lines)

a = s.index("    /* messages: the line being sung is typed into the input bar; when the next line starts it is sent as a bubble */")
b = s.index("  function renderLyrics(force) {", a)
s = s[:a] + r"""    /* messages: lines alternate between me and the other person.
       my line is typed into the input bar while it is sung and sent when the next line starts;
       the other person "types" (three dots) and their bubble pops in, words lighting up as they are sung */
    if (keepSig !== sig || !el.lbox.querySelector('.chat')) { keepSig = sig; keepIdx = []; msgLast = '';
      setH(el.lbox, `<div class="fx"></div><div class="chat"></div><div class="inp"><div class="fld ph">iMessage</div><div class="snd"><svg viewBox="0 0 24 24"><path d="M12 4l7 7-1.4 1.4L13 7.8V20h-2V7.8l-4.6 4.6L5 11z"/></svg></div></div>`); }
    if (keepIdx.length && keepIdx[keepIdx.length - 1] === li) return;
    if (keepIdx.length && keepIdx[keepIdx.length - 1] > li) { el.lbox.querySelector('.chat').textContent = ''; keepIdx = []; }   // seek backwards
    const chat = el.lbox.querySelector('.chat'), inp = el.lbox.querySelector('.inp');
    const prev = keepIdx.length ? keepIdx[keepIdx.length - 1] : -1;
    clearTimeout(msgT); chat.querySelectorAll('.dots').forEach(e => e.remove());
    const flip = msgFlip(chat);
    if (prev >= 0 && msgMine(L, prev)) {   // send my line that was being typed
      chat.querySelectorAll('.read').forEach(e => e.remove());
      const b = msgBubble(L[prev].w.join(' '), true, prev); b.classList.add('sent'); chat.appendChild(b);
      const rd = document.createElement('div'); rd.className = 'read'; rd.textContent = 'Delivered'; chat.appendChild(rd);
      inp.classList.remove('go'); void inp.offsetWidth; inp.classList.add('go'); msgEffect(L[prev].w.join(' '));
    }
    msgType(0, null);
    if (!msgMine(L, li)) {   // the other person: typing dots, then the bubble
      const rd = chat.querySelector('.read'); if (rd) { rd.textContent = 'Read'; rd.classList.add('rd'); }
      const d = document.createElement('div'); d.className = 'dots'; d.innerHTML = TTP ? TTP.createHTML('<i></i><i></i><i></i>') : '<i></i><i></i><i></i>'; chat.appendChild(d);
      const nx = L.slice(li + 1).find(x => x.w.length), wait = Math.max(250, Math.min(700, ((nx ? nx.t : L[li].t + 3000) - L[li].t) * .18));
      const me = li; msgT = setTimeout(() => { if (lyrLine !== me) return; const fl = msgFlip(chat); d.remove();
        const b = msgBubble(L[me].w.join(' '), false, me); b.classList.add('recv'); chat.appendChild(b); fl();
        lyrWords = Array.from(b.querySelectorAll('.w')); msgEffect(L[me].w.join(' ')); msgTrim(chat); }, wait);
    }
    keepIdx.push(li); msgTrim(chat); flip(); lyrWords = []; lyrChars = []; el.lbox.style.setProperty('--fz', 1);
  }
  let msgLast = '', msgT = 0;
  /* who sings this line: lines alternate, me first */
  const msgMine = (L, i) => { let n = 0; for (let k = 0; k < i; k++) if (L[k].w.length) n++; return n % 2 === 0; };
  /* the input bar shows my words as they are sung, each new word popping in, with a blinking caret */
  function msgType(f, ln) { const fld = el.lbox.querySelector('.inp .fld'), inp = el.lbox.querySelector('.inp'); if (!fld) return;
    const n = ln ? Math.min(ln.w.length, Math.floor(f * ln.w.length) + 1) : 0, t = !ln || f <= 0 ? '' : ln.w.slice(0, n).join(' '); if (t === msgLast) return;
    const grow = msgLast && t.startsWith(msgLast) && fld.querySelector('.cur'); const add = grow ? t.slice(msgLast.length) : ''; msgLast = t;
    if (!t) { fld.classList.add('ph'); setH(fld, 'iMessage'); inp.classList.remove('typing'); return; }
    fld.classList.remove('ph'); inp.classList.add('typing');
    if (grow) { const sp = document.createElement('span'); sp.className = 'nw'; sp.textContent = add; fld.insertBefore(sp, fld.querySelector('.cur')); }
    else setH(fld, `<span>${esc(t)}</span><i class="cur"></i>`);
    fld.scrollLeft = fld.scrollWidth; }
  /* keep at most 4 messages; the oldest floats away */
  function msgTrim(chat) { const all = chat.querySelectorAll('.bub:not(.gone)'); all.forEach((e, i) => e.classList.toggle('old', i < all.length - 1));
    if (all.length > 4) { const g = all[0]; g.classList.add('gone'); setTimeout(() => g.remove(), 420); } }
  /* smooth shift of the earlier messages when a new one arrives */
  function msgFlip(chat) { const ks = Array.from(chat.children), y0 = ks.map(k => k.getBoundingClientRect().top);
    return () => ks.forEach((k, i) => { if (!k.isConnected) return; const dy = y0[i] - k.getBoundingClientRect().top; if (Math.abs(dy) < 1) return;
      k.animate([{ transform: `translateY(${dy}px)` }, { transform: 'none' }], { duration: 420, easing: 'cubic-bezier(.2,1.1,.3,1)', composite: 'add' }); }); }
  /* places: anything about a location is shared as a map card */
  const PLACE_RE = /\b(location|locations|address|gps|coordinates|map|maps|outside|pull(?:in'?|ing)? up|on my way|omw|i'?m here|come over|come through|slide through|home|house|crib|my place|your place|downtown|uptown|midtown|street|streets|st\.|avenue|ave|boulevard|blvd|road|highway|freeway|block|hood|city|town|village|country|state|coast|east side|west side|north side|south side|beach|club|airport|station|hotel|motel|apartment|corner|lobby|parking lot|neighborhood|zip code|area code|where (?:you|u) at|where are you|meet me|i'?ll be there|over there|across the|in the city|international|overseas|abroad|flight|landed|улиц\w*|город\w*|адрес\w*|район\w*|дом[ау]?|домой|подъезд\w*|локаци\w*|геолокаци\w*|на районе|приезжай|подъеду|я тут|я здесь|жду тебя у|возле)\b/i;
  const PLACES = ['London','Paris','Berlin','Rome','Madrid','Barcelona','Lisbon','Amsterdam','Prague','Vienna','Warsaw','Kyiv','Kiev','Moscow','Москва','Москве','Москву','Питер','Петербург','Санкт-Петербург','Казань','Сочи','Новосибирск','Екатеринбург','Минск','Алматы','Ташкент','Tbilisi','Тбилиси','Istanbul','Стамбул','Dubai','Дубай','Tokyo','Токио','Seoul','Beijing','Shanghai','Hong Kong','Bangkok','Bali','Singapore','Sydney','Melbourne','New York','NYC','Brooklyn','Bronx','Harlem','Queens','Manhattan','LA','L.A.','Los Angeles','Hollywood','Compton','Malibu','Vegas','Las Vegas','Miami','Atlanta','ATL','Houston','Dallas','Texas','Chicago','Detroit','Memphis','Nashville','New Orleans','Philly','Philadelphia','Boston','Seattle','Oakland','San Francisco','Bay Area','Toronto','the 6','Vancouver','Montreal','Mexico','Rio','Brazil','Paris','Ibiza','Cali','California','Florida','Jamaica','Hawaii','Tokyo','Africa','Lagos','Cairo','Europe','Asia','America','England','UK','France','Spain','Italy','Germany','Russia','Россия','России','Ukraine','Japan','China','Korea','India','Canada','Australia','Brazil','Argentina','Colombia','Medellin','Cuba','Havana','Paris','Monaco','Milan','Venice','Florence','Athens','Dublin','Scotland','Ireland','Berlin','Москва'];
  const PLACE_LIST_RE = new RegExp('(^|[^\\p{L}])(' + [...new Set(PLACES)].sort((a, b) => b.length - a.length).map(x => x.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|') + ')(?![\\p{L}])', 'u');
  function msgPlace(t) { const m = t.match(PLACE_LIST_RE); if (m) return m[2]; return PLACE_RE.test(t) ? '' : null; }
  function msgBubble(t, mine, li) { const b = document.createElement('div'); const pl = msgPlace(t);
    if (pl !== null) { b.className = 'bub loc' + (mine ? '' : ' them');
      setH(b, `<div class="map"><div class="mp2"></div><i class="pin"></i></div><div class="lt"><small>📍 ${mine ? 'My Location' : 'Shared Location'}</small><b>${esc(pl || 'Current Location')}</b>${esc(t)}</div>`);
      if (!mine) b.querySelectorAll('.lt').forEach(x => { x.innerHTML = x.innerHTML; }); }
    else if (mine) { b.className = 'bub'; b.textContent = t; }
    else { b.className = 'bub them'; setH(b, t.split(' ').map(w => `<span class="w">${esc(w)}</span>`).join(' ')); }
    /* a tapback now and then (the same lines every time, so it does not flicker on a rebuild) */
    if (li % 5 === 3) { const tb = document.createElement('div'); tb.className = 'tb'; tb.textContent = ['❤️', '😂', '‼️', '👍', '🔥'][li % 5 === 3 ? (li >> 1) % 5 : 0]; tb.style.animationDelay = '.7s'; b.appendChild(tb); }
    return b; }
  /* screen effects, like iMessage: hearts, fire, money, confetti */
  const FX = [[/\b(love|lovin'?|heart|kiss|baby|babe|люблю|любовь|сердце|целую)\b/i, ['❤️', '💖', '💕']], [/\b(fire|lit|hot|burn|flame|огонь|горит|жара)\b/i, ['🔥', '🔥', '✨']],
    [/\b(money|cash|rich|bands|racks|bag|dollars?|деньги|бабки|кэш)\b/i, ['💸', '💵', '💰']], [/\b(party|celebrate|birthday|dance|night|tonight|туса|праздник|танцуй)\b/i, ['🎉', '✨', '🎊']],
    [/\b(cry|tears|rain|sad|alone|плачу|слёзы|слезы|дождь|один)\b/i, ['💧', '💧', '🌧️']], [/\b(star|stars|sky|moon|sun|звёзды|звезды|небо|луна)\b/i, ['⭐', '🌙', '✨']]];
  function msgEffect(t) { const fx = el.lbox.querySelector('.fx'); if (!fx || document.hidden) return; const hit = FX.find(([re]) => re.test(t)); if (!hit) return;
    for (let i = 0; i < 9; i++) { const e = document.createElement('i'); e.textContent = hit[1][i % hit[1].length];
      e.style.left = (8 + Math.random() * 84) + '%'; e.style.setProperty('--dx', ((Math.random() - .5) * 160) + 'px'); e.style.setProperty('--rt', ((Math.random() - .5) * 70) + 'deg');
      e.style.animationDelay = (i * 90) + 'ms'; e.style.fontSize = (30 + Math.random() * 22) + 'px'; fx.appendChild(e); setTimeout(() => e.remove(), 3000 + i * 90); } }
""" + s[b:]

old = "    if (st === 1) msgType(f, ln);"
assert s.count(old) == 1
s = s.replace(old, "    if (st === 1) msgType(f, msgMine(L, li) ? ln : null);")
open(p, 'w', encoding='utf-8').write(s); print('ok')
