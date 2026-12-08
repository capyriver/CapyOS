import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
lines = s.split('\n')
def find(prefix): return next(i for i, l in enumerate(lines) if l.startswith(prefix))
a = find("  #nbx .glow{"); b = find("  #nbx .edge{")
acc = "var(--acc)"
new = [
"  /* edge light: thin strips along the borders instead of full-screen layers (far fewer pixels for the video card to blend each frame) */",
"  #nbx .gl,#nbx .glp,#nbx .run4{position:absolute;inset:0;pointer-events:none;contain:strict}",
"  #nbx .gl i,#nbx .glp i,#nbx .run4 i{position:absolute;display:block}",
"  #nbx .gl .t,#nbx .glp .t{left:0;right:0;top:0}#nbx .gl .b,#nbx .glp .b{left:0;right:0;bottom:0}#nbx .gl .l,#nbx .glp .l{top:0;bottom:0;left:0}#nbx .gl .r,#nbx .glp .r{top:0;bottom:0;right:0}",
"  #nbx .gl .t,#nbx .gl .b{height:44px}#nbx .gl .l,#nbx .gl .r{width:44px}",
"  #nbx .gl .t{background:linear-gradient(to bottom,color-mix(in srgb,var(--acc) 85%,#fff 15%) 0 2px,color-mix(in srgb,var(--acc) 55%,transparent) 2px,transparent 100%)}",
"  #nbx .gl .b{background:linear-gradient(to top,color-mix(in srgb,var(--acc) 85%,#fff 15%) 0 2px,color-mix(in srgb,var(--acc) 62%,transparent) 2px,transparent 100%)}",
"  #nbx .gl .l{background:linear-gradient(to right,color-mix(in srgb,var(--acc) 85%,#fff 15%) 0 2px,color-mix(in srgb,var(--acc) 50%,transparent) 2px,transparent 100%)}",
"  #nbx .gl .r{background:linear-gradient(to left,color-mix(in srgb,var(--acc) 85%,#fff 15%) 0 2px,color-mix(in srgb,var(--acc) 50%,transparent) 2px,transparent 100%)}",
"  #nbx .glp{opacity:0;will-change:opacity}",
"  #nbx .glp .t,#nbx .glp .b{height:130px}#nbx .glp .l,#nbx .glp .r{width:130px}",
"  #nbx .glp .t{background:linear-gradient(to bottom,var(--acc),transparent)}#nbx .glp .b{background:linear-gradient(to top,var(--acc),transparent)}#nbx .glp .l{background:linear-gradient(to right,var(--acc),transparent)}#nbx .glp .r{background:linear-gradient(to left,var(--acc),transparent)}",
"  /* running light: a streak slides along each edge in turn (transform only, done by the compositor) */",
"  @keyframes nbrun{0%{transform:translate3d(-100%,0,0)}25%{transform:translate3d(286%,0,0)}25.01%,100%{transform:translate3d(286%,0,0)}}",
"  #nbx .run4 i{overflow:hidden}",
"  #nbx .run4 .t{left:0;right:0;top:0;height:4px}#nbx .run4 .b{left:0;right:0;bottom:0;height:4px;transform:scaleX(-1)}",
"  #nbx .run4 .r{top:0;bottom:0;right:0;width:4px}#nbx .run4 .l{top:0;bottom:0;left:0;width:4px;transform:scaleY(-1)}",
"  @keyframes nbrunv{0%{transform:translate3d(0,-100%,0)}25%{transform:translate3d(0,286%,0)}25.01%,100%{transform:translate3d(0,286%,0)}}",
"  #nbx .run4 b{position:absolute;left:0;top:0;width:35%;height:100%;background:linear-gradient(90deg,transparent,color-mix(in srgb,var(--acc) 45%,transparent) 55%,var(--acc) 85%,#fff);animation:nbrun 3.2s linear infinite;will-change:transform;transform:translate3d(-100%,0,0)}",
"  #nbx .run4 .r b,#nbx .run4 .l b{width:100%;height:35%;background:linear-gradient(180deg,transparent,color-mix(in srgb,var(--acc) 45%,transparent) 55%,var(--acc) 85%,#fff);animation-name:nbrunv;transform:translate3d(0,-100%,0)}",
"  #nbx .run4 .r b{animation-delay:.8s}#nbx .run4 .b b{animation-delay:1.6s}#nbx .run4 .l b{animation-delay:2.4s}",
"  #nbx .run4.c2 .t b{animation-delay:1.6s}#nbx .run4.c2 .r b{animation-delay:2.4s}#nbx .run4.c2 .b b{animation-delay:0s}#nbx .run4.c2 .l b{animation-delay:.8s}",
"  #nbx.paused .run4 b{animation-duration:9s}#nbx.hid .run4 b{animation-play-state:paused}",
]
lines[a:b + 1] = new
s = '\n'.join(lines)
def ed(x, y):
    global s
    assert s.count(x) == 1, (s.count(x), x[:70]); s = s.replace(x, y, 1)
# markup: two glow layers + two comet sets
import re
m = re.search(r'<div class="glow"></div><div class="glowp"></div>.*?</div></div>(?:<div class="edgew">.*?</div></div>)?', s)
assert m, 'markup'
s = s[:m.start()] + '<div class="gl"><i class="t"></i><i class="b"></i><i class="l"></i><i class="r"></i></div><div class="glp"><i class="t"></i><i class="b"></i><i class="l"></i><i class="r"></i></div><div class="run4"><i class="t"><b></b></i><i class="r"><b></b></i><i class="b"><b></b></i><i class="l"><b></b></i></div><div class="run4 c2"><i class="t"><b></b></i><i class="r"><b></b></i><i class="b"><b></b></i><i class="l"><b></b></i></div>' + s[m.end():]
ed("glow: q('.glow'), glowp: q('.glowp'),", "glow: q('.gl'), glowp: q('.glp'),")
s = s.replace(".no-glow .glow,.no-glow .glowp,.no-glow .edgew{display:none}", ".no-glow .gl,.no-glow .glp,.no-glow .run4{display:none}")
s = s.replace("  #nbx.hid .edge{animation-play-state:paused}\n", "")
s = s.replace("  #nbx.paused .edge{animation-duration:9s}\n", "")
# hidden cover: off the page entirely while a clip plays
ed("  #nbx.vid .bg,#nbx.vidfile .bg{opacity:0}", "  #nbx.vid .bg,#nbx.vidfile .bg{display:none}")
open(p, 'w', encoding='utf-8').write(s); print('ok', s.count('edgew'), s.count('glowp'))
