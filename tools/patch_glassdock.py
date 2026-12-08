from pathlib import Path
p = Path('src/stage/stage.js'); s = p.read_text(encoding='utf-8')
lines = s.split('\n')
def setline(prefix, new):
    for i, l in enumerate(lines):
        if l.startswith(prefix):
            lines[i] = new; return
    raise SystemExit('missing ' + prefix)
# clear glass dock, lifted out of the edge-light band (the pulsing glow reaches ~130px in from the screen edge)
setline("  #nbs .player{position:absolute;", "  #nbs .player{position:absolute;left:430px;top:830px;width:1060px;height:112px;border-radius:32px;display:grid;grid-template-columns:300px 1fr 300px;align-items:center;gap:10px;padding:0 20px;")
for i, l in enumerate(lines):
    if l.startswith("  #nbs .player{position:absolute;"):
        # the next line holds the old dark background: replace it with clear glass
        lines[i + 1] = "    background:linear-gradient(180deg,rgba(255,255,255,.10) 0%,rgba(255,255,255,.02) 55%,rgba(255,255,255,.05) 100%);-webkit-backdrop-filter:blur(22px) saturate(1.7) brightness(1.08);backdrop-filter:blur(22px) saturate(1.7) brightness(1.08);"
        lines[i + 2] = "    box-shadow:inset 0 1px 0 rgba(255,255,255,.32),inset 0 -1px 0 rgba(255,255,255,.06),inset 1px 0 0 rgba(255,255,255,.08),inset -1px 0 0 rgba(255,255,255,.08),0 0 0 1px rgba(255,255,255,.10),0 18px 40px rgba(0,0,0,.18);transform:translateZ(30px);transition:background .3s,box-shadow .3s,opacity .6s;--ro:.35}"
        break
setline("  #nbs .player.hv{", "  #nbs .player.hv{background:linear-gradient(180deg,rgba(255,255,255,.14) 0%,rgba(255,255,255,.04) 55%,rgba(255,255,255,.07) 100%);box-shadow:inset 0 1px 0 rgba(255,255,255,.4),inset 0 -1px 0 rgba(255,255,255,.08),0 0 0 1px rgba(255,255,255,.16),0 18px 44px rgba(0,0,0,.22);--ro:.8}")
setline("  #nbs .svcs{", "  #nbs .svcs{display:flex;gap:8px;padding:4px;border-radius:22px;background:rgba(255,255,255,.07);box-shadow:inset 0 1px 0 rgba(255,255,255,.14)}")
setline("  #nbs .tools{position:absolute;", "  #nbs .tools{position:absolute;left:1352px;top:770px;display:flex;gap:14px;transform:translateZ(30px);transition:opacity .6s}")
s = '\n'.join(lines)
# text on clear glass needs a soft shadow to stay readable over bright video
s = s.replace("  #nbs .dk-txt{min-width:0}", "  #nbs .dk-txt{min-width:0;text-shadow:0 1px 8px rgba(0,0,0,.45)}#nbs .dk-prog .tm{text-shadow:0 1px 6px rgba(0,0,0,.5)}#nbs .player .btn:not(.big){filter:drop-shadow(0 1px 4px rgba(0,0,0,.45))}", 1)
p.write_text(s, encoding='utf-8', newline='\n'); print('glass dock ok')
