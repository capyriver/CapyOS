from pathlib import Path
import sys
p = Path(sys.argv[1]); s = p.read_text(encoding='utf-8')
def ed(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:70])
    s = s.replace(a, b, 1)

# 1. clock above every part of the scene (menu and tips stay above it so they can still be read)
ed("#nbs .clock{position:absolute;left:700px;top:40px;width:520px;height:330px;z-index:1}",
   "#nbs .clock{position:absolute;left:700px;top:40px;width:520px;height:330px;z-index:20;transform:translateZ(200px)}")
ed("width:330px;padding:10px;border-radius:24px;z-index:6;", "width:330px;padding:10px;border-radius:24px;z-index:30;")
s = s.replace("#nbs .tip{position:absolute;", "#nbs .tip{position:absolute;z-index:31;", 1)

# 2. a light that runs around the screen edges (like the site's border), plus zone highlight on the clock frame
ed("  #nbx .dust{",
   "  @property --nbea{syntax:'<angle>';inherits:false;initial-value:0deg}\n"
   "  @keyframes nbedge{to{--nbea:360deg}}\n"
   "  #nbx .edgew{position:absolute;inset:0;pointer-events:none;filter:drop-shadow(0 0 6px var(--acc)) drop-shadow(0 0 16px color-mix(in srgb,var(--acc) 70%,transparent))}\n"
   "  #nbx .edge{position:absolute;inset:0;padding:3px;background:conic-gradient(from var(--nbea),transparent 0 62%,color-mix(in srgb,var(--acc) 35%,transparent) 74%,var(--acc) 84%,#fff 87.5%,var(--acc) 89%,transparent 91%,transparent 100%);-webkit-mask:linear-gradient(#000 0 0) content-box,linear-gradient(#000 0 0);-webkit-mask-composite:xor;mask-composite:exclude;animation:nbedge 7s linear infinite}\n"
   "  .paused #nbx .edge{animation-duration:18s}\n"
   "  #nbx .dust{")
ed(".no-glow .glow,.no-glow .glowp{display:none}", ".no-glow .glow,.no-glow .glowp,.no-glow .edgew{display:none}")
ed('<div class="glowp"></div>\n', '<div class="glowp"></div><div class="edgew"><div class="edge"></div></div>\n')
# frame sides light up for the part that a drag will stretch
ed("  #nbs .clock .rz{position:absolute;opacity:0;transition:opacity .25s}",
   "  #nbs .clock .rz{position:absolute;opacity:0;transition:opacity .25s}\n"
   "  #nbs .clock .frame::before{content:'';position:absolute;inset:-2px;border-radius:27px;border:0 solid rgba(255,255,255,.9);transition:border-width .15s}\n"
   "  #nbs .clock.zl .frame::before{border-left-width:4px}#nbs .clock.zr .frame::before{border-right-width:4px}#nbs .clock.zt .frame::before{border-top-width:4px}#nbs .clock.zb .frame::before{border-bottom-width:4px}\n"
   "  #nbs .lyr.underclk .mel{opacity:0;transition:opacity .2s}")

# 3. grab the clock anywhere; near an edge a drag stretches that edge (no need to hit the thin handles)
ed("  function clockDown(e, x, y) { clkDrag = { mode: e.dataset.act === 'rz' ? e.dataset.e : 'move', x0: x, y0: y, r: Object.assign({}, S.clk), moved: false }; el.clock.classList.add('drag'); }",
   "  /* which edges a drag from this point stretches: the outer quarter of each side, corners stretch both ways */\n"
   "  function clockZone(x, y) { const r = el.clock.getBoundingClientRect(); if (!r.width) return ''; const fx = (x - r.left) / r.width, fy = (y - r.top) / r.height; let z = '';\n"
   "    if (fx < .22) z += 'l'; else if (fx > .78) z += 'r'; if (fy < .22) z += 't'; else if (fy > .78) z += 'b'; return z; }\n"
   "  function showZone(z) { const c = el.clock; if (!c) return; for (const k of 'lrtb') c.classList.toggle('z' + k, z.includes(k)); }\n"
   "  function clockDown(e, x, y) { const z = e.dataset.act === 'rz' ? (e.dataset.e === 'br' ? 'rb' : e.dataset.e) : clockZone(x, y);\n"
   "    clkDrag = { mode: z || 'move', x0: x, y0: y, r: Object.assign({}, S.clk), moved: false }; showZone(z); el.clock.classList.add('drag'); }")
ed("""    if (g.mode === 'r' || g.mode === 'br') k.w = Math.max(MINW, Math.min(1900, r.w + dx));
    if (g.mode === 'l') { const nw = Math.max(MINW, Math.min(1900, r.w - dx)); k.x = r.x + (r.w - nw); k.w = nw; }
    if (g.mode === 'b' || g.mode === 'br') k.h = Math.max(MINH, Math.min(1000, r.h + dy));
    if (g.mode === 't') {""",
"""    const m = g.mode === 'move' ? '' : g.mode;
    if (m.includes('r')) k.w = Math.max(MINW, Math.min(1900, r.w + dx));
    if (m.includes('l')) { const nw = Math.max(MINW, Math.min(1900, r.w - dx)); k.x = r.x + (r.w - nw); k.w = nw; }
    if (m.includes('b')) k.h = Math.max(MINH, Math.min(1000, r.h + dy));
    if (m.includes('t')) {""")
ed("  function clockUp() { const g = clkDrag; clkDrag = null; el.clock.classList.remove('drag');",
   "  function clockUp() { const g = clkDrag; clkDrag = null; el.clock.classList.remove('drag'); showZone('');")
# hover shows which edge a drag would stretch
ed("    // tilt the whole scene a little towards the cursor\n    // album covers",
   "    if (!clkDrag) showZone(hotZone && hotZone === el.clock ? clockZone(x, y) : '');\n    // tilt the whole scene a little towards the cursor\n    // album covers")
# the clock wins the hit test even where another panel's area lies over it
ed("  function hitAt(x, y) { if (x < 0) return null; const e = document.elementFromPoint(x, y);",
   "  function hitAt(x, y) { if (x < 0) return null; if (el.clock && !clkDrag) { const r = el.clock.getBoundingClientRect(), pad = 14; if (x >= r.left - pad && x <= r.right + pad && y >= r.top - pad && y <= r.bottom + pad) { const t = document.elementFromPoint(x, y); const h0 = t && t.closest ? t.closest('.hit') : null; if (!(h0 && (h0.closest('.menu') || h0.dataset.act === 'rz'))) return el.clock; } }\n    const e = document.elementFromPoint(x, y);")

# 4. melody sign never sits on top of the clock
ed("  setInterval(publish, 1500);",
   "  setInterval(publish, 1500);\n"
   "  function melCheck() { if (!el.lyr || !el.clock) return; const m = el.lyr.querySelector('.mel'); let over = false;\n"
   "    if (m) { const a = m.getBoundingClientRect(), b = el.clock.getBoundingClientRect(); over = a.right > b.left && a.left < b.right && a.bottom > b.top && a.top < b.bottom; }\n"
   "    el.lyr.classList.toggle('underclk', over); }\n"
   "  setInterval(melCheck, 400);")
p.write_text(s, encoding='utf-8')
print('ok')
