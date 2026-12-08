from pathlib import Path
p = Path('src/stage/stage.js'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:120]; s = s.replace(a, b, 1)
# anything inside a hidden or fading-out part of the scene is not a target: no hover, no tooltip, no click
rep("  function hitAt(x, y) { if (x < 0) return null; const e = document.elementFromPoint(x, y); return e && e.closest ? e.closest('.hit') : null; }",
    """  function hiddenPart(e) { for (let n = e; n && n !== root; n = n.parentElement) { const cs = getComputedStyle(n); if (+cs.opacity < .2 || cs.visibility === 'hidden' || (n !== e && cs.pointerEvents === 'none')) return true; } return false; }
  function hitAt(x, y) { if (x < 0) return null; const e = document.elementFromPoint(x, y); const h = e && e.closest ? e.closest('.hit') : null; return h && !hiddenPart(h) ? h : null; }""")
# the "double-click" hint under the covers only while a cover is under the pointer
rep("  #nbs .car.show .carhint{opacity:.7}", "  #nbs .car.show.oncard .carhint{opacity:.7}")
rep("    if (e !== hot) { hot && hot.classList.remove('hv'); hot = e; hot && hot.classList.add('hv'); tip(); }",
    "    if (e !== hot) { hot && hot.classList.remove('hv'); hot = e; hot && hot.classList.add('hv'); tip(); el.car.classList.toggle('oncard', !!(e && e.dataset.act === 'card')); }")
# zen / hidden list / hidden lyrics: the tooltip goes away with them
rep("      case 'zen': S.zen = !S.zen; root.classList.toggle('zen', S.zen); updateRight(inCarNow); tip(); break;",
    "      case 'zen': S.zen = !S.zen; root.classList.toggle('zen', S.zen); updateRight(inCarNow); setTimeout(() => setPointer(px, py), 650); break;")
rep("      case 'list': S.hideList = !S.hideList; renderPlayer(); send('A|list|' + (S.hideList ? 1 : 0)); break;",
    "      case 'list': S.hideList = !S.hideList; renderPlayer(); send('A|list|' + (S.hideList ? 1 : 0)); setTimeout(() => setPointer(px, py), 650); break;")
rep("  .zen #nbs .left,.zen #nbs .right,.zen #nbs .player{opacity:0;pointer-events:none}",
    "  .zen #nbs .left,.zen #nbs .right,.zen #nbs .player{opacity:0;pointer-events:none}\n  .zen #nbs .tip{opacity:0!important}")
p.write_text(s, encoding='utf-8', newline='\n'); print('tips ok')
