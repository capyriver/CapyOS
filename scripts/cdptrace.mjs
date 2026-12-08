// 4-second trace of the scene browser; total duration per event name, per thread kind
const ver = await (await fetch('http://127.0.0.1:9333/json/version')).json();
const ws = new WebSocket(ver.webSocketDebuggerUrl); let id = 0; const wait = new Map(); const events = []; let done;
const finished = new Promise(r => done = r);
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.method === 'Tracing.dataCollected') events.push(...m.params.value); else if (m.method === 'Tracing.tracingComplete') done(); else if (m.id && wait.has(m.id)) { wait.get(m.id)(m); wait.delete(m.id); } };
await new Promise(r => ws.onopen = r);
const send = (method, params = {}) => new Promise(r => { const i = ++id; wait.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
await send('Tracing.start', { categories: 'devtools.timeline,disabled-by-default-devtools.timeline,blink,cc,gpu,media,v8,toplevel,viz', transferMode: 'ReportEvents' });
await new Promise(r => setTimeout(r, 4000)); await send('Tracing.end'); await finished;
const thr = {}; for (const e of events) if (e.ph === 'M' && e.name === 'thread_name') thr[e.pid + ':' + e.tid] = e.args.name;
const proc = {}; for (const e of events) if (e.ph === 'M' && e.name === 'process_name') proc[e.pid] = e.args.name;
const tot = {};
for (const e of events) { if (e.ph !== 'X' || !e.dur) continue; const t = (proc[e.pid] || e.pid) + '/' + (thr[e.pid + ':' + e.tid] || e.tid); const k = t + ' :: ' + e.name; tot[k] = (tot[k] || 0) + e.dur; }
const byThread = {}; for (const [k, v] of Object.entries(tot)) { const t = k.split(' :: ')[0]; byThread[t] = Math.max(byThread[t] || 0, v); }
console.log('--- busiest event per thread (ms in 4 s, nested events overlap)');
Object.entries(tot).sort((a, b) => b[1] - a[1]).slice(0, 26).forEach(([k, v]) => console.log((v / 1000).toFixed(0).padStart(6) + ' ms  ' + k));
process.exit(0);
