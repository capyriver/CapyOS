from pathlib import Path
p=Path('src/stage/stage.js'); s=p.read_text(encoding='utf-8')
def rep(a,b):
    global s
    assert a in s,a[:100]; s=s.replace(a,b,1)
# running light: a rotating layer under a static border mask = compositor work only, no repaint per frame
a=s[s.index("  /* running light on borders */"):s.index("  /* lyrics + carousel")]
rep(a,"""  /* running light on borders: static conic gradient rotated by the compositor under a fixed border mask */
  @keyframes nbrot{to{transform:translate(-50%,-50%) rotate(360deg)}}
  .run{position:relative}
  .run>.rl{position:absolute;inset:-1.5px;border-radius:inherit;padding:1.6px;pointer-events:none;overflow:hidden;
    -webkit-mask:linear-gradient(#000 0 0) content-box,linear-gradient(#000 0 0);-webkit-mask-composite:xor;mask-composite:exclude;opacity:var(--ro,1);transition:opacity .4s}
  .run>.rl::before{content:'';position:absolute;left:50%;top:50%;width:160%;aspect-ratio:1;transform:translate(-50%,-50%);
    background:conic-gradient(from 0deg,transparent 0deg,transparent 250deg,color-mix(in srgb,var(--acc) 80%,transparent) 300deg,#fff 330deg,color-mix(in srgb,var(--acc) 80%,transparent) 345deg,transparent 360deg);
    animation:nbrot 3.6s linear infinite;will-change:transform}
  .paused .run>.rl::before{animation-play-state:paused}
""")
# insert the light layer into running elements
rep('<div class="player run hit" data-zone="player">','<div class="player run hit" data-zone="player"><i class="rl"></i>')
rep("${img(x.img)}<div class=\"rt\"><b>${esc(x.t)}</b>","${x.cur ? '<i class=\"rl\"></i>' : ''}${img(x.img)}<div class=\"rt\"><b>${esc(x.t)}</b>")
rep("<div class=\"card hit\" data-act=\"card\" data-k=\"${i}\">${img(a.img)}","<div class=\"card hit\" data-act=\"card\" data-k=\"${i}\"><i class=\"rl\"></i>${img(a.img)}")
rep("  #nbs .card.run::before{border-radius:24px}\n","  #nbs .card>.rl{opacity:0}#nbs .card.run>.rl{opacity:1}\n")
# no floating particles, no animated glare: they forced a full repaint/recomposite every frame
rep('<div class="shade"></div><div class="dust"></div>','<div class="shade"></div>')
rep("dust: q('.dust'),","")
rep("    for (let i = 0; i < 26; i++) { const d = h('i'); d.style.left = (Math.random() * 100) + '%'; d.style.setProperty('--dx', ((Math.random() - .5) * 30) + 'vw'); d.style.animationDuration = (14 + Math.random() * 22) + 's'; d.style.animationDelay = (-Math.random() * 30) + 's'; d.style.opacity = .3 + Math.random() * .7; el.dust.appendChild(d); }\n","")
rep("  #nbs .glass .gshine{background:linear-gradient(105deg,transparent 35%,rgba(255,255,255,.65) 47%,rgba(255,255,255,.15) 52%,transparent 60%);background-size:260% 100%;animation:nbshine 7s ease-in-out infinite;mix-blend-mode:screen}",
    "  #nbs .glass .gshine{background:linear-gradient(105deg,transparent 28%,rgba(255,255,255,.5) 42%,rgba(255,255,255,.12) 50%,transparent 58%)}")
# glass only where it matters (the clock); everything else uses plain translucent fills
rep("-webkit-backdrop-filter:blur(16px) saturate(1.9) brightness(1.25);backdrop-filter:blur(16px) saturate(1.9) brightness(1.25);","-webkit-backdrop-filter:blur(9px) saturate(1.7) brightness(1.25);backdrop-filter:blur(9px) saturate(1.7) brightness(1.25);")
rep("rgba(30,28,34,.55);\n    -webkit-backdrop-filter:blur(18px) saturate(1.5);backdrop-filter:blur(18px) saturate(1.5);","rgba(26,24,30,.78);\n    ")
rep("background:linear-gradient(180deg,rgba(255,255,255,.22),rgba(255,255,255,.06)),rgba(36,36,42,.72);-webkit-backdrop-filter:blur(14px);backdrop-filter:blur(14px);","background:linear-gradient(180deg,rgba(255,255,255,.2),rgba(255,255,255,.05)),rgba(30,30,36,.92);")
rep("#nbs .player.hv{background:rgba(14,13,18,.62);-webkit-backdrop-filter:blur(20px) saturate(1.4);backdrop-filter:blur(20px) saturate(1.4);","#nbs .player.hv{background:rgba(14,13,18,.82);")
rep("  #nbs .card .refl{","  #nbs .card .refl{display:none;")
p.write_text(s,encoding='utf-8',newline='\n')
q=Path('src/webstage.inc'); t=q.read_text(encoding='utf-8')
a="  if(!gWs.ready) return;\n  { static int lm=-1;"
assert a in t
t=t.replace(a,"  if(!gWs.ready) return;\n  { static DWORD ls; if(t-ls<250) goto pointer; ls=t; }\n  { static int lm=-1;")
a="  ws_state(0);\n  if(gSt.covered) return;"
assert a in t
t=t.replace(a,"  ws_state(0);\n pointer:\n  if(gSt.covered) return;")
q.write_text(t,encoding='utf-8',newline='\n')
print('perf2 patched')
