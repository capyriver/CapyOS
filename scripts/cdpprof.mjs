// 5-second CPU profile of the wallpaper page, self time grouped by script and by function
const list = await (await fetch('http://127.0.0.1:9333/json')).json();
const page = list.find(t => t.type === 'page');
const ws = new WebSocket(page.webSocketDebuggerUrl); let id = 0; const wait = new Map();
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id && wait.has(m.id)) { wait.get(m.id)(m); wait.delete(m.id); } };
await new Promise(r => ws.onopen = r);
const send = (method, params = {}) => new Promise(r => { const i = ++id; wait.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
await send('Profiler.enable'); await send('Profiler.setSamplingInterval', { interval: 500 }); await send('Profiler.start');
await new Promise(r => setTimeout(r, 5000));
const prof = (await send('Profiler.stop')).result.profile;
const byNode = new Map(prof.nodes.map(n => [n.id, n])); const self = new Map();
const dts = prof.timeDeltas; for (let i = 0; i < prof.samples.length; i++) self.set(prof.samples[i], (self.get(prof.samples[i]) || 0) + (dts[i] || 0));
const byUrl = {}, byFn = {}; let total = 0;
for (const [nid, us] of self) { const n = byNode.get(nid); const cf = n.callFrame; const name = cf.functionName || '(anon)'; total += us;
  if (['(idle)', '(program)', '(garbage collector)'].includes(name)) { byUrl[name] = (byUrl[name] || 0) + us; continue; }
  const u = (cf.url || '(native)').replace(/^https?:\/\//, '').slice(0, 70); byUrl[u] = (byUrl[u] || 0) + us; const k = name + ' @ ' + u.slice(-40) + ':' + cf.lineNumber; byFn[k] = (byFn[k] || 0) + us; }
const top = o => Object.entries(o).sort((a, b) => b[1] - a[1]).slice(0, 12).map(([k, v]) => (v / 1000).toFixed(0).padStart(6) + ' ms  ' + k).join('\n');
console.log('total sampled ' + (total / 1000).toFixed(0) + ' ms in 5 s\n--- by script\n' + top(byUrl) + '\n--- by function\n' + top(byFn));
ws.close(); process.exit(0);
