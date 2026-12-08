import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
lines = s.split('\n')
a = next(i for i, l in enumerate(lines) if l.startswith("  .run>.rl{"))
b = next(i for i, l in enumerate(lines) if "animation:nbrot 3.6s linear infinite;will-change:transform}" in l)
lines[a:b + 1] = [
"  /* running light on the player / current row: two thin streaks along the top and bottom edges, moved by the compositor (no mask, no big rotating layer) */",
"  @keyframes nbrlt{0%{transform:translate3d(-100%,0,0)}50%,100%{transform:translate3d(340%,0,0)}}",
"  @keyframes nbrlb{0%,50%{transform:translate3d(340%,0,0)}100%{transform:translate3d(-100%,0,0)}}",
"  .run>.rl{position:absolute;inset:0;border-radius:inherit;pointer-events:none;overflow:hidden;opacity:var(--ro,1);transition:opacity .4s}",
"  .run>.rl::before,.run>.rl::after{content:'';position:absolute;left:0;width:30%;height:1.6px;will-change:transform;background:linear-gradient(90deg,transparent,color-mix(in srgb,var(--acc) 80%,transparent) 60%,#fff 88%,transparent)}",
"  .run>.rl::before{top:0;animation:nbrlt 3.6s linear infinite}.run>.rl::after{bottom:0;animation:nbrlb 3.6s linear infinite;background:linear-gradient(270deg,transparent,color-mix(in srgb,var(--acc) 80%,transparent) 60%,#fff 88%,transparent)}",
]
s = '\n'.join(lines)
s = s.replace(".paused .run>.rl::before{animation-play-state:paused}", ".paused .run>.rl::before,.paused .run>.rl::after{animation-play-state:paused}", 1)
a = "  #nbs .glass{position:absolute;inset:0}"
assert s.count(a) == 1
s = s.replace(a, "  #nbs .glass{position:absolute;inset:0;will-change:transform;contain:strict}", 1)
open(p, 'w', encoding='utf-8').write(s); print('ok')
