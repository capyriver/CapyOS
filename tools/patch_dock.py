from pathlib import Path
p = Path('src/stage/stage.js'); s = p.read_text(encoding='utf-8')
def rep(a, b, cnt=1):
    global s
    assert a in s, a[:120]; s = s.replace(a, b, cnt)

# ---------- 1) clock: pulling it longer makes the digits longer (no stacking) ----------
rep("const parts = str.split(':'), lines = ratio < 0.85 && parts.length === 2 ? [parts[0].padStart(2, '0'), parts[1]] : [str];", "const lines = [str]; /* stretched as a whole: pull it down and the digits get longer, like on the iPhone */")
rep("    /* taller than wide: hours above minutes, like the iPhone's stacked clock */\n", "")

# ---------- 2) a new bottom dock ----------
i = s.index('        <div class="player run hit" data-zone="player">'); j = s.index('        <div class="tip"></div>')
rep(s[i:j], '''        <div class="player run hit" data-zone="player"><i class="rl"></i>
          <div class="dk-now"><div class="dk-artw"><img class="dk-art" alt=""><i class="dk-src"></i></div><div class="dk-txt"><b></b><span></span></div></div>
          <div class="dk-mid">
            <div class="dk-ctl"><div class="btn hit" data-act="shuf">${I.shuf}</div><div class="btn hit" data-act="prev" data-tip="prev">${I.prev}</div><div class="btn big hit" data-act="play"></div><div class="btn hit" data-act="next" data-tip="next">${I.next}</div><div class="btn hit" data-act="rep">${I.rep}</div></div>
            <div class="dk-prog"><span class="tm a"></span><div class="prog hit" data-act="seek" data-tip="seek"><div class="tr"></div><div class="fl"></div></div><span class="tm b"></span></div>
          </div>
          <div class="dk-right">
            <div class="svcs">${SVC.map(x => `<div class="svc hit" data-act="svc" data-k="${x.k}" data-tip="${x.n}">${x.i}<i class="on"></i></div>`).join('')}</div>
            <div class="dk-tools"><div class="btn sm hit" data-act="lyrics" data-tip="lyr">${I.lyr}</div><div class="btn sm hit" data-act="list" data-tip="list">${I.list}</div><div class="btn sm hit" data-act="mute" data-tip="vol"></div><div class="btn sm hit" data-act="more" data-tip="more">${I.more}</div></div>
          </div>
        </div>
''')
rep("  const I = {", r"""  /* streaming services in the dock: pick one to control it (or start it) */
  const SVC = [
    { k: 'ytm', n: 'YouTube Music', i: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="12" fill="#FF0033"/><circle cx="12" cy="12" r="6.3" fill="none" stroke="#fff" stroke-width="1.4"/><path d="M10.3 9.3v5.4l4.5-2.7z" fill="#fff"/></svg>' },
    { k: 'spotify', n: 'Spotify', i: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="12" fill="#1ED760"/><path d="M6.6 9.4c3.7-1.1 7.9-.8 11 1.1M7.2 12.5c3-.9 6.4-.6 9 .9M7.8 15.4c2.4-.6 4.9-.4 6.9.7" fill="none" stroke="#000" stroke-width="1.7" stroke-linecap="round"/></svg>' },
    { k: 'apple', n: 'Apple Music', i: '<svg viewBox="0 0 24 24"><defs><linearGradient id="nbam" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FA6176"/><stop offset="1" stop-color="#FA233B"/></linearGradient></defs><rect width="24" height="24" rx="6.5" fill="url(#nbam)"/><path d="M15.7 6.1v8.6a2.15 2.15 0 1 1-1.3-2V8.9l-4.7 1v6a2.15 2.15 0 1 1-1.3-2V8.2z" fill="#fff"/></svg>' },
    { k: 'amazon', n: 'Amazon Music', i: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="12" fill="#14222E"/><path d="M8 11V8.6m2.7 2.4V7.7m2.7 3.3V8.7m2.7 2.3V8.1" stroke="#fff" stroke-width="1.6" stroke-linecap="round"/><path d="M6.4 13.6c3.4 2.3 7.8 2.4 11.2.2" fill="none" stroke="#25D1DA" stroke-width="1.7" stroke-linecap="round"/><path d="M15.7 13.1l2 .5-.5 2" fill="none" stroke="#25D1DA" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>' }];
  const I = {""")
i = s.index("  #nbs .player{position:absolute;"); j = s.index("  #nbs .tools{")
rep(s[i:j], r"""  /* bottom dock: now playing | controls + progress | services + tools */
  #nbs .player{position:absolute;left:430px;top:936px;width:1060px;height:112px;border-radius:32px;display:grid;grid-template-columns:300px 1fr 300px;align-items:center;gap:10px;padding:0 20px;
    background:linear-gradient(180deg,rgba(255,255,255,.10),rgba(255,255,255,.03)),rgba(16,15,20,.58);-webkit-backdrop-filter:blur(26px) saturate(1.5);backdrop-filter:blur(26px) saturate(1.5);
    box-shadow:inset 0 1px 0 rgba(255,255,255,.18),0 0 0 1px rgba(255,255,255,.08),0 24px 60px rgba(0,0,0,.5);transform:translateZ(30px);transition:background .3s,box-shadow .3s,opacity .6s;--ro:.55}
  #nbs .player.hv{box-shadow:inset 0 1px 0 rgba(255,255,255,.22),0 0 0 1px color-mix(in srgb,var(--acc) 45%,rgba(255,255,255,.2)),0 24px 70px rgba(0,0,0,.55),0 0 40px color-mix(in srgb,var(--acc) 22%,transparent);--ro:1}
  #nbs .dk-now{display:flex;align-items:center;gap:14px;min-width:0}
  #nbs .dk-artw{position:relative;flex:none}
  #nbs .dk-art{width:72px;height:72px;border-radius:16px;object-fit:cover;background:#34303a;display:block;box-shadow:0 8px 22px rgba(0,0,0,.45)}
  #nbs .dk-src{position:absolute;right:-6px;bottom:-6px;width:24px;height:24px;border-radius:50%;box-shadow:0 0 0 2.5px rgba(16,15,20,.9);display:none}
  #nbs .dk-src svg{width:100%;height:100%;display:block}#nbs .dk-src.on{display:block}
  #nbs .dk-txt{min-width:0}#nbs .dk-txt b{display:block;font-size:17px;font-weight:650;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  #nbs .dk-txt span{display:block;font-size:13.5px;opacity:.68;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-top:2px}
  #nbs .dk-mid{display:flex;flex-direction:column;align-items:center;gap:8px;min-width:0}
  #nbs .dk-ctl{display:flex;align-items:center;gap:14px}
  #nbs .dk-prog{display:flex;align-items:center;gap:10px;width:100%;max-width:400px}
  #nbs .dk-prog .tm{position:static;font-size:11.5px;opacity:.6;width:38px;font-variant-numeric:tabular-nums}#nbs .dk-prog .tm.a{text-align:right}
  #nbs .dk-prog .prog{flex:1;margin:0}
  #nbs .btn{width:42px;height:42px;border-radius:50%;display:grid;place-items:center;flex:none;position:relative;transition:background .2s,transform .15s,color .2s;color:#fff}
  #nbs .btn svg{width:21px;height:21px}
  #nbs .btn.hv{background:rgba(255,255,255,.14)}#nbs .btn.dn{transform:scale(.86)}
  #nbs .btn.act{color:var(--acc)}
  #nbs .btn.big{width:54px;height:54px;background:#fff;color:#111;box-shadow:0 6px 20px rgba(0,0,0,.35)}#nbs .btn.big svg{width:24px;height:24px}
  #nbs .btn.big.hv{background:#fff;transform:scale(1.07)}
  #nbs .btn.sm{width:34px;height:34px}#nbs .btn.sm svg{width:18px;height:18px}
  #nbs .dk-right{display:flex;flex-direction:column;align-items:flex-end;gap:10px}
  #nbs .svcs{display:flex;gap:8px;padding:4px;border-radius:22px;background:rgba(255,255,255,.06)}
  #nbs .svc{position:relative;width:34px;height:34px;border-radius:50%;opacity:.55;filter:saturate(.6);transition:opacity .2s,filter .2s,transform .2s}
  #nbs .svc svg{width:100%;height:100%;display:block}
  #nbs .svc.hv{opacity:1;filter:none;transform:translateY(-2px)}
  #nbs .svc.cur{opacity:1;filter:none;box-shadow:0 0 0 2px rgba(16,15,20,.9),0 0 0 4px color-mix(in srgb,var(--acc) 80%,#fff)}
  #nbs .svc .on{position:absolute;right:-1px;top:-1px;width:9px;height:9px;border-radius:50%;background:#34d36a;box-shadow:0 0 0 2px rgba(16,15,20,.95);display:none}
  #nbs .svc.run .on{display:block}
  #nbs .dk-tools{display:flex;gap:4px}
""")
s = s.replace("  #nbs .meta{display:flex;align-items:center;gap:12px;margin:0 14px 0 18px;min-width:0;flex:1}\n", "")
rep("metaImg: q('.meta img'), mtB: q('.mt b'), mtS: q('.mt span'),", "metaImg: q('.dk-art'), mtB: q('.dk-txt b'), mtS: q('.dk-txt span'), dkSrc: q('.dk-src'),")
rep("        if (pointerIn('prog')) { el.tmA.textContent = fmt(posNow()); el.tmB.textContent = fmt(S.dur); } }",
    "        { const a = fmt(posNow()), b = S.dur > 0 ? fmt(S.dur) : ''; if (el.tmA.textContent !== a) el.tmA.textContent = a; if (el.tmB.textContent !== b) el.tmB.textContent = b; } }")
rep("    el.listB.classList.toggle('act', !S.hideList); root.classList.toggle('nolist', !!S.hideList);\n  }",
    """    el.listB.classList.toggle('act', !S.hideList); root.classList.toggle('nolist', !!S.hideList);
    const run = (S.svcs || '').split(','); root.querySelectorAll('.svc').forEach(e => { e.classList.toggle('cur', e.dataset.k === S.svc); e.classList.toggle('run', run.includes(e.dataset.k)); });
    const cs = SVC.find(x => x.k === S.svc); if (cs) { if (el.dkSrc.dataset.k !== cs.k) { setH(el.dkSrc, cs.i); el.dkSrc.dataset.k = cs.k; } el.dkSrc.classList.add('on'); } else el.dkSrc.classList.remove('on');
  }""")
rep("        for (const k of ['track', 'artist', 'album', 'playing', 'dur', 'shuffle', 'repeat', 'mute', 'accent', 'mode', 'file']) if (m[k] !== undefined) S[k] = m[k];",
    "        for (const k of ['track', 'artist', 'album', 'playing', 'dur', 'shuffle', 'repeat', 'mute', 'accent', 'mode', 'file', 'svc', 'svcs']) if (m[k] !== undefined) S[k] = m[k];")
rep("      case 'refresh': send('A|refresh'); break;", "      case 'refresh': send('A|refresh'); break;\n      case 'svc': S.svc = e.dataset.k; renderPlayer(); send('A|svc|' + e.dataset.k); break;")
# tooltips: brand names are not translated
rep("    el.tip.textContent = t(k);", "    el.tip.textContent = a === 'svc' ? k : t(k);")
# tools row sits above the dock's right end
rep("  #nbs .tools{position:absolute;left:1340px;top:780px;", "  #nbs .tools{position:absolute;left:1352px;top:876px;")

# ---------- 3) hidden list / hidden covers do not react to the pointer ----------
rep("  .nolist #nbs .left{opacity:0}", "  .nolist #nbs .left{opacity:0;pointer-events:none}\n  #nbs .car:not(.show) .card,#nbs .car:not(.show) .carhint{pointer-events:none}")

# ---------- 4) covers on hover, lyrics when the pointer leaves (smooth, no flicker) ----------
rep("    inCarNow = inCar; updateRight(inCar);", """    if (inCar) { clearTimeout(carOffT); carOffT = 0; inCarNow = true; updateRight(true); }
    else if (inCarNow && !carOffT) carOffT = setTimeout(() => { carOffT = 0; inCarNow = false; updateRight(false); }, 380);""")
rep("  let carShown = false, inCarNow = false;", "  let carShown = false, inCarNow = false, carOffT = 0;")
rep("  #nbs .car.show{opacity:1;transform:none}", """  #nbs .car.show{opacity:1;transform:none}
  @keyframes nbcardin{from{opacity:0;filter:blur(10px) brightness(1.6)}to{opacity:1;filter:none}}
  #nbs .car.show .card{animation:nbcardin .55s cubic-bezier(.2,.9,.25,1) both}
  #nbs .car.show .card:nth-child(2n){animation-delay:.05s}#nbs .car.show .card:nth-child(3n){animation-delay:.1s}
  #nbs .lyr{filter:none}#nbs .lyr.out{filter:blur(12px)}""")
p.write_text(s, encoding='utf-8', newline='\n'); print('dock patched')
