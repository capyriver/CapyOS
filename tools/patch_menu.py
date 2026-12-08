from pathlib import Path
p = Path('src/stage/stage.js'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:120]; s = s.replace(a, b, 1)
# ---- dock right side: panels + sound + menu only ----
i = s.index('          <div class="dk-right">'); j = s.index('        </div>\n', i)
rep(s[i:j], '''          <div class="dk-right">
            <div class="dk-tools"><div class="btn sm hit" data-act="panels" data-tip="panels">${I.panels}</div><div class="btn sm hit" data-act="mute" data-tip="vol"></div><div class="btn sm hit" data-act="more" data-tip="more">${I.more}</div></div>
          </div>
''')
rep("    more: '<svg", """    panels: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="3" y="4" width="7" height="16" rx="2"/><rect x="14" y="4" width="7" height="16" rx="2"/></svg>',
    more: '<svg""")
# ---- in-scene "..." menu ----
rep('        <div class="tip"></div>', '''        <div class="menu"><div class="mh" data-l="menuPlayer"></div><div class="msess"></div><div class="mh" data-l="menuSvc"></div><div class="msvc">${SVC.map(x => `<div class="mi hit" data-act="svc" data-k="${x.k}"><span class="mic">${x.i}</span><span class="mt2">${x.n}</span><i class="dot"></i></div>`).join('')}</div></div>
        <div class="tip"></div>''')
rep("  #nbs .dk-tools{display:flex;gap:4px}", r"""  #nbs .dk-tools{display:flex;gap:6px}
  #nbs .dk-right{justify-content:center}
  #nbs .btn.on{color:var(--acc);background:rgba(255,255,255,.10)}
  /* "..." menu: a glass sheet above the dock */
  #nbs .menu{position:absolute;left:1150px;top:470px;width:330px;padding:10px;border-radius:24px;z-index:6;display:none;transform-origin:85% 100%;
    background:linear-gradient(180deg,rgba(255,255,255,.14),rgba(255,255,255,.05)),rgba(20,19,26,.42);-webkit-backdrop-filter:blur(28px) saturate(1.6);backdrop-filter:blur(28px) saturate(1.6);
    box-shadow:inset 0 1px 0 rgba(255,255,255,.3),0 0 0 1px rgba(255,255,255,.12),0 24px 60px rgba(0,0,0,.45)}
  @keyframes nbmenu{from{opacity:0;transform:translateY(14px) scale(.96)}to{opacity:1;transform:none}}
  #nbs .menu.open{display:block;animation:nbmenu .28s cubic-bezier(.2,.9,.25,1.1) both}
  #nbs .menu .mh{font-size:11.5px;font-weight:700;letter-spacing:1px;text-transform:uppercase;opacity:.55;padding:8px 12px 6px}
  #nbs .menu .mi{display:flex;align-items:center;gap:12px;height:44px;padding:0 12px;border-radius:14px;font-size:15px;font-weight:600;position:relative;transition:background .15s}
  #nbs .menu .mi.hv{background:rgba(255,255,255,.12)}#nbs .menu .mi.dn{transform:scale(.98)}
  #nbs .menu .mic{width:28px;height:28px;flex:none;display:grid;place-items:center}#nbs .menu .mic svg{width:28px;height:28px;display:block}
  #nbs .menu .mic.gen{border-radius:50%;background:rgba(255,255,255,.14)}#nbs .menu .mic.gen svg{width:16px;height:16px}
  #nbs .menu .mt2{flex:1;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  #nbs .menu .mi .dot{width:8px;height:8px;border-radius:50%;background:#34d36a;display:none}#nbs .menu .mi.run .dot{display:block}
  #nbs .menu .mi.sel::after{content:'';position:absolute;right:12px;width:18px;height:18px;border-radius:50%;background:var(--acc) url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'%3E%3Cpath d='M6 12.5l4 4 8-9' fill='none' stroke='white' stroke-width='3' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E") center/12px no-repeat}
  #nbs .menu .mi.sel .dot{margin-right:28px}
  #nbs .menu .msess{border-bottom:1px solid rgba(255,255,255,.08);padding-bottom:6px;margin-bottom:4px}
  /* the right side opens with a click, not on hover */
  #nbs .rzone{position:absolute;inset:0}""")
rep('<div class="right"><div class="lyr"></div>', '<div class="right"><div class="rzone hit" data-act="covers"></div><div class="lyr"></div>')
# strings (other languages are generated from English)
rep("dbl: 'Double-click to play', noLyr: 'No lyrics for this track', looking: 'Looking for albums…' },",
    "dbl: 'Double-click to play', noLyr: 'No lyrics for this track', looking: 'Looking for albums…', panels: 'Show or hide the panels', menuPlayer: 'Player', menuAuto: 'Automatic — what is playing now', menuSvc: 'Services' },")
rep("dbl: 'Двойной клик — включить', noLyr: 'Текст не найден', looking: 'Ищу альбомы…' },",
    "dbl: 'Двойной клик — включить', noLyr: 'Текст не найден', looking: 'Ищу альбомы…', panels: 'Показать или скрыть панели', menuPlayer: 'Плеер', menuAuto: 'Автоматически — что играет сейчас', menuSvc: 'Сервисы' },")
rep("dbl: '双击播放', noLyr: '未找到歌词', looking: '正在查找专辑…' },",
    "dbl: '双击播放', noLyr: '未找到歌词', looking: '正在查找专辑…', panels: '显示或隐藏面板', menuPlayer: '播放器', menuAuto: '自动 — 正在播放的', menuSvc: '服务' },")
rep("const t = k => (L[lang] || L.en)[k] || k;", "const t = k => (L[lang] || L.en)[k] || L.en[k] || k;")
# element refs: both old toggles point at the one panels button
rep("lyrB: q('[data-act=lyrics]'), listB: q('[data-act=list]'),", "lyrB: q('[data-act=panels]'), listB: q('[data-act=panels]'), menu: q('.menu'), msess: q('.msess'),")
# hover no longer opens the covers
rep("""    if (inCar) { clearTimeout(carOffT); carOffT = 0; inCarNow = true; updateRight(true); }
    else if (inCarNow && !carOffT) carOffT = setTimeout(() => { carOffT = 0; inCarNow = false; updateRight(false); }, 380);""",
    "    void inCar; inCarNow = false; /* covers open with a click (or the panels button), not on hover */")
rep("    if (type === 'wheel') { const r = el.right.getBoundingClientRect(); if (x >= r.left - 40 && x <= r.right + 40 && S.albums.length) {",
    "    if (type === 'wheel') { const r = el.right.getBoundingClientRect(); if (S.carousel && x >= r.left - 40 && x <= r.right + 40 && S.albums.length) {")
# panels button state
rep("    el.listB.classList.toggle('act', !S.hideList); root.classList.toggle('nolist', !!S.hideList);",
    "    root.classList.toggle('nolist', !!S.hideList); el.listB.classList.remove('act'); el.listB.classList.toggle('on', !S.hideList || !!S.carousel);")
rep("el.lyrB.classList.toggle('act', !show);", "")
# actions
rep("      case 'prev': case 'next': case 'shuf': case 'rep': case 'more': case 'search': case 'settings': send('A|' + a); break;",
    """      case 'prev': case 'next': case 'shuf': case 'rep': case 'search': case 'settings': send('A|' + a); break;
      case 'more': menuOpen(!el.menu.classList.contains('open')); break;
      case 'panels': { const on = !(!S.hideList || S.carousel); S.hideList = !on; S.carousel = on; renderPlayer(); updateRight(false); send('A|list|' + (S.hideList ? 1 : 0)); send('A|carousel|' + (S.carousel ? 1 : 0)); setTimeout(() => setPointer(px, py), 650); break; }
      case 'covers': S.carousel = !S.carousel; renderPlayer(); updateRight(false); send('A|carousel|' + (S.carousel ? 1 : 0)); break;
      case 'pick': send('A|pick|' + k); S.pick = k; renderMenu(); setTimeout(() => menuOpen(false), 220); break;""")
rep("      case 'svc': S.svc = e.dataset.k; renderPlayer(); send('A|svc|' + e.dataset.k); break;",
    "      case 'svc': S.svc = e.dataset.k; renderPlayer(); renderMenu(); send('A|svc|' + e.dataset.k); setTimeout(() => menuOpen(false), 220); break;")
# any click outside the menu closes it
rep("  function click(e, dbl) {\n    const a = e.dataset.act, k = +e.dataset.k;",
    "  function click(e, dbl) {\n    const a = e.dataset.act, k = +e.dataset.k;\n    if (a !== 'more' && !e.closest('.menu') && el.menu.classList.contains('open')) menuOpen(false);")
# render the menu
rep("  function renderPlayer() {", r"""  function menuOpen(on) { el.menu.classList.toggle('open', on); if (on) renderMenu(); publishSoon(); }
  function renderMenu() {
    if (!el.menu) return;
    el.menu.querySelectorAll('[data-l]').forEach(e => e.textContent = t(e.dataset.l));
    const ss = S.sessions || [], run = (S.svcs || '').split(',');
    const gen = '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M10 3.5v10.1a3.9 3.9 0 1 0 2 3.4V8h5.5V3.5z"/></svg>';
    let h = `<div class="mi hit${S.pick < 0 ? ' sel' : ''}" data-act="pick" data-k="-1"><span class="mic gen">${gen}</span><span class="mt2">${esc(t('menuAuto'))}</span></div>`;
    ss.forEach((x, i) => { const sv = SVC.find(v => v.k === x[1]); h += `<div class="mi hit${S.pick === i ? ' sel' : ''}${x[2] ? ' run' : ''}" data-act="pick" data-k="${i}"><span class="mic${sv ? '' : ' gen'}">${sv ? sv.i : gen}</span><span class="mt2">${esc(x[0])}</span><i class="dot"></i></div>`; });
    setH(el.msess, h);
    el.menu.querySelectorAll('.msvc .mi').forEach(e => { e.classList.toggle('run', run.includes(e.dataset.k)); e.classList.toggle('sel', e.dataset.k === S.svc); });
  }
  function renderPlayer() {""")
rep("        for (const k of ['track', 'artist', 'album', 'playing', 'dur', 'shuffle', 'repeat', 'mute', 'accent', 'mode', 'file', 'svc', 'svcs']) if (m[k] !== undefined) S[k] = m[k];",
    "        for (const k of ['track', 'artist', 'album', 'playing', 'dur', 'shuffle', 'repeat', 'mute', 'accent', 'mode', 'file', 'svc', 'svcs', 'sessions', 'pick']) if (m[k] !== undefined) S[k] = m[k];\n        if (el.menu && el.menu.classList.contains('open')) renderMenu();")
# old dock service icons are gone from the dock
s = s.replace("    const run = (S.svcs || '').split(','); root.querySelectorAll('.svc').forEach(e => { e.classList.toggle('cur', e.dataset.k === S.svc); e.classList.toggle('run', run.includes(e.dataset.k)); });\n", "")
p.write_text(s, encoding='utf-8', newline='\n'); print('menu ok')
