from pathlib import Path
p=Path('src/stage/stage.js'); s=p.read_text(encoding='utf-8')
def rep(a,b):
    global s
    assert a in s,a[:90]; s=s.replace(a,b,1)
# position keeps running even when the player reports no duration
rep("const posNow = () => S.dur > 0 ? Math.min(S.dur, S.pos + (S.playing ? now() - S.posAt : 0)) : 0;",
    "const posNow = () => { const p = S.pos + (S.playing ? now() - S.posAt : 0); return S.dur > 0 ? Math.min(S.dur, p) : p; };")
# the blurred cover is only the fallback background: hidden while the music video plays
rep("#nbx .fv{position:absolute;","#nbx.vid .bg{opacity:0}\n  #nbx.vid .shade{background:radial-gradient(120% 95% at 50% 45%,rgba(0,0,0,.05) 0%,rgba(0,0,0,.38) 55%,rgba(0,0,0,.8) 100%),linear-gradient(180deg,rgba(0,0,0,.2),rgba(0,0,0,0) 30%,rgba(0,0,0,.4))}\n  #nbx .fv{position:absolute;")
rep("      if (stt === 1) send('V|playing');","      root && root.classList.toggle('vid', stt === 1 || stt === 2 || stt === 3);\n      if (stt === 1) send('V|playing');")
rep("      const ad = p.classList.contains('ad-showing'); document.body.classList.toggle('nbad', ad);","      const ad = p.classList.contains('ad-showing'); document.body.classList.toggle('nbad', ad); if (ad && root) root.classList.remove('vid');")
rep("    if (onYT) document.body && document.body.classList.toggle('nbcover', !vid);","    if (onYT) document.body && document.body.classList.toggle('nbcover', !vid);\n    if (!vid) root.classList.remove('vid');\n    root.classList.toggle('vidfile', !!file);")
rep("#nbx.vid .bg{opacity:0}","#nbx.vid .bg,#nbx.vidfile .bg{opacity:0}")
# list: rebuild only when its content changes (the fade-in animation must not replay every second)
rep("  function renderList() {\n    const r = rowsData();","  let listSig = '';\n  function renderList() {\n    const r = rowsData(); const sig = lang + '|' + r.map(x => x.t + '\\u0001' + x.s + '\\u0001' + (x.img ? x.img.length + x.img.slice(-24) : '')).join('\\u0002');\n    if (sig === listSig) return; listSig = sig;")
p.write_text(s,encoding='utf-8',newline='\n'); print('ok')
