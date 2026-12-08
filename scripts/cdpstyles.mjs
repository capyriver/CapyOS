// screenshots of the scene in each lyrics style, then a drag of the player onto the clock
import fs from 'node:fs';
const out = process.argv[2];
const list = await (await fetch('http://127.0.0.1:9333/json')).json(); const page = list.find(t => t.type === 'page');
const ws = new WebSocket(page.webSocketDebuggerUrl); let id = 0; const wait = new Map();
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id && wait.has(m.id)) { wait.get(m.id)(m); wait.delete(m.id); } }; await new Promise(r => ws.onopen = r);
const send = (method, params = {}) => new Promise(r => { const i = ++id; wait.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async e => (await send('Runtime.evaluate', { expression: e, returnByValue: true, awaitPromise: true })).result.result.value;
const shot = async name => { const d = (await send('Page.captureScreenshot', { format: 'jpeg', quality: 70, clip: { x: 0, y: 0, width: 1536, height: 864, scale: 0.5 } })).result.data; fs.writeFileSync(`${out}/${name}.jpg`, Buffer.from(d, 'base64')); };
const clickBtn = async () => { const b = await ev(`(()=>{const r=document.querySelector('#nbs .lbtn').getBoundingClientRect(),k=devicePixelRatio;return [(r.left+r.width/2)*k,(r.top+r.height/2)*k]})()`); await ev(`__nbIn({type:'in',k:'down',x:${b[0]},y:${b[1]}})`); await ev(`__nbIn({type:'in',k:'up',x:${b[0]},y:${b[1]}})`); };
let names = [];
for (let st = 0; st < 8; st++) { await new Promise(r => setTimeout(r, 1700)); names.push(await ev(`document.querySelector('#nbs .lbtn span').textContent`)); await shot('st' + st); await clickBtn(); }
console.log('styles seen:', names.join(', '));
const before = await ev(`JSON.stringify({clk: document.querySelector('#nbs .clock').style.left + ',' + document.querySelector('#nbs .clock').style.top})`);
// drag the player up onto the clock through the host's input messages (device pixels)
const r = await ev(`(()=>{const r=document.querySelector('#nbs .mp').getBoundingClientRect(),c=document.querySelector('#nbs .clock').getBoundingClientRect(),k=devicePixelRatio;return [(r.left+r.width/2)*k,(r.top+40)*k,(c.left+c.width/2)*k,(c.top+c.height/2)*k]})()`);
await ev(`__nbIn({type:'in',k:'down',x:${r[0]},y:${r[1]}})`);
for (let i = 1; i <= 10; i++) await ev(`__nbIn({type:'in',k:'move',x:${r[0] + (r[2] - r[0]) * i / 10},y:${r[1] + (r[3] - r[1]) * i / 10}})`);
await ev(`__nbIn({type:'in',k:'up',x:${r[2]},y:${r[3]}})`); await new Promise(r => setTimeout(r, 900));
const after = await ev(`JSON.stringify({clk: document.querySelector('#nbs .clock').style.left + ',' + document.querySelector('#nbs .clock').style.top, mp: document.querySelector('#nbs .mp').style.left + ',' + document.querySelector('#nbs .mp').style.top, ly: document.querySelector('#nbs .lyr').style.left + ',' + document.querySelector('#nbs .lyr').style.top})`);
await shot('drag'); console.log('before', before, '\nafter ', after); process.exit(0);
