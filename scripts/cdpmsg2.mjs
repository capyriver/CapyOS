import fs from 'node:fs';
const out = process.argv[2];
const list = await (await fetch('http://127.0.0.1:9333/json')).json(); const page = list.find(t => t.type === 'page');
const ws = new WebSocket(page.webSocketDebuggerUrl); let id = 0; const wait = new Map();
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id && wait.has(m.id)) { wait.get(m.id)(m); wait.delete(m.id); } }; await new Promise(r => ws.onopen = r);
const send = (method, params = {}) => new Promise(r => { const i = ++id; wait.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async e => (await send('Runtime.evaluate', { expression: e, returnByValue: true, awaitPromise: true })).result.result.value;
const sleep = ms => new Promise(r => setTimeout(r, ms));
const shot = async name => { const r = await ev(`(()=>{const b=document.querySelector('#nbs .lyr').getBoundingClientRect();return [b.left-30,b.top-30,b.width+60,b.height+60]})()`);
  const d = (await send('Page.captureScreenshot', { format: 'jpeg', quality: 80, clip: { x: Math.max(0, r[0]), y: Math.max(0, r[1]), width: r[2], height: r[3], scale: 1 } })).result.data; fs.writeFileSync(`${out}/${name}.jpg`, Buffer.from(d, 'base64')); };
const clickBtn = async () => { const b = await ev(`(()=>{const r=document.querySelector('#nbs .lbtn').getBoundingClientRect(),k=devicePixelRatio;return [(r.left+r.width/2)*k,(r.top+r.height/2)*k]})()`); await ev(`__nbIn({type:'in',k:'down',x:${b[0]},y:${b[1]}})`); await ev(`__nbIn({type:'in',k:'up',x:${b[0]},y:${b[1]}})`); };
const want = process.argv[3];
for (let i = 0; i < 8; i++) { const n = await ev(`document.querySelector('#nbs .lbtn span').textContent`); if (n === want) break; await clickBtn(); await sleep(300); }
console.log('style:', await ev(`document.querySelector('#nbs .lbtn span').textContent`));
// a fake song whose lines change every 2.5 s, starting now
await ev(`(()=>{const p=S0=Date.now();})()`).catch(() => {});
const lines = ["Baby I miss you every night", "I been thinking bout you too", "Meet me in London tonight", "I love the way you move", "Money on my mind all day", "Call me when you land"];
await ev(`__nbIn({type:'state',pos:0,dur:200000,playing:true}); __nbIn({type:'lyrics',state:2,lines:${JSON.stringify(lines.map((l, i) => ({ t: i * 2500, w: l.split(' ') })))}})`);
for (let i = 0; i < 12; i++) { await sleep(1250); await shot(want.replace(/\W/g, '') + i); }
process.exit(0);
