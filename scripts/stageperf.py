import sys, re
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
lines = s.split('\n')
# 1. edge light: a big conic square rotated by the compositor inside a border-only mask (no repaint per frame)
start = next(i for i, l in enumerate(lines) if "@property --nbea" in l)
end = next(i for i, l in enumerate(lines) if "#nbx .edge.e2{" in l)
new = [
"  @keyframes nbspin{to{transform:translate(-50%,-50%) rotate(360deg)}}",
"  #nbx .edgew{position:absolute;inset:0;pointer-events:none;padding:3px;-webkit-mask:linear-gradient(#000 0 0) content-box,linear-gradient(#000 0 0);-webkit-mask-composite:xor;mask-composite:exclude;overflow:hidden;contain:strict}",
"  #nbx .edgew.e2{padding:9px;opacity:.3}",
"  #nbx .edge{position:absolute;left:50%;top:50%;width:150vmax;height:150vmax;transform:translate(-50%,-50%);background:conic-gradient(transparent 0 22%,color-mix(in srgb,var(--acc) 30%,transparent) 34%,var(--acc) 45%,#fff 49%,transparent 50%,transparent 72%,color-mix(in srgb,var(--acc) 30%,transparent) 84%,var(--acc) 95%,#fff 99%,transparent 100%);animation:nbspin 3.2s linear infinite;will-change:transform}",
]
lines[start:end + 1] = new
s = '\n'.join(lines)
s = s.replace('<div class="edgew"><div class="edge e2"></div><div class="edge"></div></div>', '<div class="edgew e2"><div class="edge"></div></div><div class="edgew"><div class="edge"></div></div>', 1)
s = s.replace("  #nbx.paused .edge{animation-duration:9s}", "  #nbx.paused .edge{animation-duration:9s}\n  #nbx.hid .edge{animation-play-state:paused}")
# 2. no live backdrop blur over a playing video: a translucent fill looks the same and costs nothing
s = s.replace("  #nbx.vid .bg,#nbx.vidfile .bg{opacity:0}",
  "  #nbx.vid .bg,#nbx.vidfile .bg{opacity:0}\n"
  "  #nbx.vid .gfill,#nbx.vidfile .gfill{-webkit-backdrop-filter:none!important;backdrop-filter:none!important;background:rgba(255,255,255,.2)!important}\n"
  "  #nbx.vid #nbs .player,#nbx.vidfile #nbs .player,#nbx.vid #nbs .menu,#nbx.vidfile #nbs .menu{-webkit-backdrop-filter:none!important;backdrop-filter:none!important;background:linear-gradient(180deg,rgba(40,40,48,.72),rgba(16,16,20,.78))!important}", 1)
# 3. background clip: 1080p is plenty behind the shade
s = s.replace("const need = Math.round(screen.height * (window.devicePixelRatio || 1));", "const need = Math.min(1080, Math.round(screen.height * (window.devicePixelRatio || 1)));", 1)
open(p, 'w', encoding='utf-8').write(s); print('ok', s.count('nbspin'), s.count('--nbea'))
