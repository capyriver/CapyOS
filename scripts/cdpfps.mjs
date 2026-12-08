// measure the wallpaper page through its debugging port: frame rate, long frames, paint/layout share, what is on screen
const list = await (await fetch('http://127.0.0.1:9333/json')).json();
const page = list.find(t => t.type === 'page'); if (!page) { console.log('no page', list.map(t => t.type + ' ' + t.url)); process.exit(1); }
console.log('page:', page.url.slice(0, 80));
const ws = new WebSocket(page.webSocketDebuggerUrl); let id = 0; const wait = new Map();
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id && wait.has(m.id)) { wait.get(m.id)(m); wait.delete(m.id); } };
await new Promise(r => ws.onopen = r);
const send = (method, params = {}) => new Promise(r => { const i = ++id; wait.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async expr => (await send('Runtime.evaluate', { expression: expr, awaitPromise: true, returnByValue: true })).result.result.value;
await send('Performance.enable');
const before = (await send('Performance.getMetrics')).result.metrics;
const r = await ev(`new Promise(res => { const t = []; let last = performance.now(); const t0 = last; function f(n) { t.push(n - last); last = n; if (n - t0 < 6000) requestAnimationFrame(f); else { t.sort((a,b)=>a-b); const avg = t.reduce((a,b)=>a+b,0)/t.length; res({ fps: Math.round(1000/avg), frames: t.length, p50: t[t.length>>1].toFixed(1), p95: t[Math.floor(t.length*.95)].toFixed(1), worst: t[t.length-1].toFixed(1), over33: t.filter(x=>x>33).length, vid: !!document.querySelector('#nbx.vid'), w: innerWidth, h: innerHeight, dpr: devicePixelRatio, ytq: (document.getElementById('movie_player')||{}).getPlaybackQuality ? document.getElementById('movie_player').getPlaybackQuality() : '-' }); } } requestAnimationFrame(f); })`);
const after = (await send('Performance.getMetrics')).result.metrics;
const d = n => { const a = before.find(x => x.name === n), b = after.find(x => x.name === n); return b && a ? (b.value - a.value) : 0; };
console.log(JSON.stringify(r));
console.log('in 6 s: script', d('ScriptDuration').toFixed(2), 's | layout', d('LayoutDuration').toFixed(2), 's | style', d('RecalcStyleDuration').toFixed(2), 's | task', d('TaskDuration').toFixed(2), 's | JS heap MB', ((after.find(x=>x.name==='JSHeapUsedSize')||{value:0}).value/1048576).toFixed(0));
ws.close(); process.exit(0);
