// CPU time of the scene's browser processes (renderer, GPU, browser) over 10 s, plus frame pacing of the page
const ver = await (await fetch('http://127.0.0.1:9333/json/version')).json();
const ws = new WebSocket(ver.webSocketDebuggerUrl); let id = 0; const wait = new Map();
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id && wait.has(m.id)) { wait.get(m.id)(m); wait.delete(m.id); } }; await new Promise(r => ws.onopen = r);
const send = (method, params = {}, sessionId) => new Promise(r => { const i = ++id; wait.set(i, r); ws.send(JSON.stringify({ id: i, method, params, ...(sessionId ? { sessionId } : {}) })); });
const pi = async () => (await send('SystemInfo.getProcessInfo')).result.processInfo;
const tg = (await send('Target.getTargets')).result.targetInfos.find(t => t.type === 'page');
const sid = (await send('Target.attachToTarget', { targetId: tg.targetId, flatten: true })).result.sessionId;
const a = await pi();
const fr = (await send('Runtime.evaluate', { expression: `new Promise(res => { const t = []; let last = performance.now(); const t0 = last; function f(n) { t.push(n - last); last = n; if (n - t0 < 10000) requestAnimationFrame(f); else { t.sort((a,b)=>a-b); res({ frames: t.length, fps: Math.round(t.length / 10), p95: +t[Math.floor(t.length*.95)].toFixed(1), over33: t.filter(x=>x>33).length }); } } requestAnimationFrame(f); })`, awaitPromise: true, returnByValue: true }, sid)).result.result.value;
const b = await pi();
const by = {}; for (const p of b) { const q = a.find(x => x.id === p.id); const d = p.cpuTime - (q ? q.cpuTime : 0); by[p.type] = (by[p.type] || 0) + d; }
console.log(JSON.stringify(fr), '| CPU % of one core over 10 s:', Object.entries(by).map(([k, v]) => k + ' ' + (v * 10).toFixed(0) + '%').join(', '));
process.exit(0);
