from pathlib import Path
p=Path('src/stage/stage.js'); s=p.read_text(encoding='utf-8')
def rep(a,b):
    global s
    assert a in s,a[:100]; s=s.replace(a,b,1)
# 1) hide YouTube instantly at document creation (it used to flash before our styles arrived)
rep("  if (window.top !== window || window.__nbStage) return; window.__nbStage = 1;","""  if (/(^|\\.)youtube\\.com$/.test(location.hostname) && window.top === window && !window.__nbEarly) {
    window.__nbEarly = 1; const e = document.createElement('style');
    e.textContent = 'html,body{background:#000!important}ytd-app *,body>*:not(#nbx):not(ytd-app){visibility:hidden!important}#movie_player,#movie_player .html5-video-container,#movie_player video{visibility:visible!important}';
    (document.head || document.documentElement).appendChild(e); }
  if (window.top !== window || window.__nbStage) return; window.__nbStage = 1;""")
# 2) no pointer tilt: the scene stays perfectly still
rep("  #nbs .world{position:absolute;inset:0;transform-style:preserve-3d;transform:rotateX(calc(var(--py,0)*-2.2deg)) rotateY(calc(var(--px,0)*3deg));transition:transform .5s cubic-bezier(.2,.8,.2,1)}",
    "  #nbs .world{position:absolute;inset:0;transform-style:preserve-3d}")
rep("    if (x >= 0) { root.style.setProperty('--px', ((x / innerWidth) * 2 - 1).toFixed(3)); root.style.setProperty('--py', ((y / innerHeight) * 2 - 1).toFixed(3)); }\n","")
# 3) audio glow: a fixed shadow plus a pulse layer whose opacity changes (compositor only, no repaint)
rep("  #nbx .glow{position:absolute;inset:0;pointer-events:none;box-shadow:inset 0 0 calc(34px + var(--pk)*70px) calc(4px + var(--pk)*14px) color-mix(in srgb,var(--acc) calc(55% + var(--pk)*40%),transparent),inset 0 0 0 calc(2px + var(--pk)*2px) color-mix(in srgb,var(--acc) 85%,#fff 15%);transition:box-shadow .08s linear}",
    "  #nbx .glow{position:absolute;inset:0;pointer-events:none;box-shadow:inset 0 0 36px 4px color-mix(in srgb,var(--acc) 60%,transparent),inset 0 0 0 2px color-mix(in srgb,var(--acc) 85%,#fff 15%)}\n  #nbx .glowp{position:absolute;inset:0;pointer-events:none;box-shadow:inset 0 0 110px 18px color-mix(in srgb,var(--acc) 90%,transparent),inset 0 0 0 4px color-mix(in srgb,var(--acc) 70%,#fff);opacity:0;transition:opacity .12s linear;will-change:opacity}")
rep('<div class="dust"></div><div class="glow"></div>','<div class="dust"></div><div class="glow"></div><div class="glowp"></div>')
rep("glow: q('.glow'),","glow: q('.glow'), glowp: q('.glowp'),")
rep("      case 'pk': root && root.style.setProperty('--pk', (+m.v).toFixed(3)); break;","      case 'pk': if (el.glowp) el.glowp.style.opacity = Math.min(1, (+m.v) * 1.4).toFixed(2); break;")
rep("#nbs .cur{position:relative;height:94px;margin:4px -14px 10px;padding:0 16px;border-radius:20px;background:linear-gradient(180deg,rgba(255,255,255,.2),rgba(255,255,255,.05)),rgba(30,28,34,.55);\n    -webkit-backdrop-filter:blur(18px) saturate(1.5);backdrop-filter:blur(18px) saturate(1.5);box-shadow:0 0 0 1.5px color-mix(in srgb,var(--acc) 60%,#fff 40%),0 0 calc(18px + var(--pk)*30px) color-mix(in srgb,var(--acc) 55%,transparent),0 18px 40px rgba(0,0,0,.4)}",
    "#nbs .cur{position:relative;height:94px;margin:4px -14px 10px;padding:0 16px;border-radius:20px;background:linear-gradient(180deg,rgba(255,255,255,.2),rgba(255,255,255,.05)),rgba(30,28,34,.55);\n    -webkit-backdrop-filter:blur(18px) saturate(1.5);backdrop-filter:blur(18px) saturate(1.5);box-shadow:0 0 0 1.5px color-mix(in srgb,var(--acc) 60%,#fff 40%),0 0 24px color-mix(in srgb,var(--acc) 55%,transparent),0 18px 40px rgba(0,0,0,.4)}")
rep("#nbs .glass .glow2{background:color-mix(in srgb,var(--acc) 70%,transparent);filter:blur(18px);opacity:calc(.25 + var(--pk)*.6)}","#nbs .glass .glow2{background:color-mix(in srgb,var(--acc) 70%,transparent);filter:blur(18px);opacity:.35}")
# 4) idle = no work: decorative animations stop while nothing plays or the desktop is hidden
rep("  .paused .run::before{animation-play-state:paused}","  .paused .run::before,.paused #nbx .dust i,#nbx.paused .dust i,.paused #nbs .glass .gshine{animation-play-state:paused}\n  #nbx.paused .dust{opacity:.25}")
# 5) 20 Hz timer instead of a per-frame loop for lyrics/progress (CSS does the animation itself)
rep("    renderAll(); requestAnimationFrame(frame); setInterval(clock, 1000); clock();","    renderAll(); setInterval(frame, 50); setInterval(clock, 1000); clock();")
rep("  let last = 0;\n  function frame(ts) {\n    if (!root) return;\n    if (S.vis) {\n      if (ts - last > 33) { last = ts; renderLyrics(false);",
    "  function frame() {\n    if (!root) return;\n    if (S.vis) {\n      { renderLyrics(false);")
rep("        if (pointerIn('prog')) { el.tmA.textContent = fmt(posNow()); el.tmB.textContent = fmt(S.dur); } }\n    }\n    requestAnimationFrame(frame);\n  }",
    "        if (pointerIn('prog')) { el.tmA.textContent = fmt(posNow()); el.tmB.textContent = fmt(S.dur); } }\n    }\n  }")
# 6) video: quality matched to the screen (no wasted 4K decode), gentle sync (no seek storms while buffering)
rep("      const d = p.getDuration ? p.getDuration() : 0; if (d > 0 && S.dur > 0) { const tt = (posNow() / 1000) % d, c = p.getCurrentTime(); if (Math.abs(c - tt) > 1.6) p.seekTo(tt, true); }",
    "      const d = p.getDuration ? p.getDuration() : 0; if (d > 0 && S.dur > 0 && stt === 1 && now() - lastSeek > 8000) { const tt = (posNow() / 1000) % d, c = p.getCurrentTime(); if (Math.abs(c - tt) > 3) { lastSeek = now(); p.seekTo(tt, true); } }")
rep("      if (++ytQ % 3 === 1 && p.getAvailableQualityLevels) { const q = p.getAvailableQualityLevels(); if (q && q.length && p.getPlaybackQuality && p.getPlaybackQuality() !== q[0]) { p.setPlaybackQualityRange && p.setPlaybackQualityRange(q[0], q[0]); p.setPlaybackQuality && p.setPlaybackQuality(q[0]); } }",
    "      if (++ytQ % 3 === 1 && p.getAvailableQualityLevels) { const q = p.getAvailableQualityLevels(); const best = pickQuality(q); if (best && p.getPlaybackQuality && p.getPlaybackQuality() !== best) { p.setPlaybackQualityRange && p.setPlaybackQualityRange(best, best); p.setPlaybackQuality && p.setPlaybackQuality(best); } }")
rep("  let ytId = '', ytQ = 0;","""  let ytId = '', ytQ = 0, lastSeek = 0;
  const QH = { highres: 4320, hd2880: 2880, hd2160: 2160, hd1440: 1440, hd1080: 1080, hd720: 720, large: 480, medium: 360, small: 240, tiny: 144 };
  /* the smallest stream that is still sharp on this screen: decoding a bigger one only costs power */
  function pickQuality(q) { if (!q || !q.length) return null; const need = Math.round(screen.height * (window.devicePixelRatio || 1)); let best = null;
    for (const k of q) { const h = QH[k]; if (!h) continue; if (h >= need) best = k; else { if (!best) best = k; break; } } return best; }""")
rep("  if (onYT) setInterval(ytTick, 1000);","  if (onYT) setInterval(ytTick, 2000);")
# 7) layout: the clock no longer overlaps the list
rep("  #nbs .clock{position:absolute;left:330px;top:58px;","  #nbs .clock{position:absolute;left:330px;top:22px;")
rep("  #nbs .glass{position:relative;margin:6px auto 0;height:272px;width:200px}","  #nbs .glass{position:relative;margin:4px auto 0;height:250px;width:200px}")
rep("      el.glass.style.width = Math.round(272 * m.ar * 1.0) + 'px';","      el.glass.style.width = Math.round(250 * m.ar) + 'px';")
p.write_text(s,encoding='utf-8',newline='\n')
q=Path('src/webstage.inc'); t=q.read_text(encoding='utf-8')
a="  if(t-gWs.lastPk>=33){"; assert a in t; t=t.replace(a,"  if(t-gWs.lastPk>=50){")
a="  if(gPlaying) gSt.fallbackMs+=16;"; assert a in t; t=t.replace(a,"  if(gPlaying) gSt.fallbackMs+=33;")
q.write_text(t,encoding='utf-8',newline='\n')
w=Path('src/wall.inc'); u=w.read_text(encoding='utf-8')
a="SetTimer(gWall.window,1,web?16:15,NULL);"; assert a in u; u=u.replace(a,"SetTimer(gWall.window,1,web?33:15,NULL);")
w.write_text(u,encoding='utf-8',newline='\n')
print('perf patched')
