// which video card the scene's browser renders on
const ver = await (await fetch('http://127.0.0.1:9333/json/version')).json();
const ws = new WebSocket(ver.webSocketDebuggerUrl); let id = 0; const wait = new Map();
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id && wait.has(m.id)) { wait.get(m.id)(m); wait.delete(m.id); } }; await new Promise(r => ws.onopen = r);
const send = (method, params = {}) => new Promise(r => { const i = ++id; wait.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const info = (await send('SystemInfo.getInfo')).result.gpu;
for (const d of info.devices) console.log((d.active ? 'ACTIVE ' : '       ') + (d.deviceString || d.vendorString || ('vendor ' + d.vendorId + ' device ' + d.deviceId)));
const fb = info.featureStatus || {}; console.log('gpu compositing:', fb.gpu_compositing, '| video decode:', fb.video_decode, '| rasterization:', fb.rasterization);
process.exit(0);
