// screenshot of the scene page + any page errors
import fs from 'node:fs';
const list = await (await fetch('http://127.0.0.1:9333/json')).json(); const page = list.find(t => t.type === 'page');
const ws = new WebSocket(page.webSocketDebuggerUrl); let id = 0; const wait = new Map();
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id && wait.has(m.id)) { wait.get(m.id)(m); wait.delete(m.id); } }; await new Promise(r => ws.onopen = r);
const send = (method, params = {}) => new Promise(r => { const i = ++id; wait.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async e => (await send('Runtime.evaluate', { expression: e, returnByValue: true })).result.result.value;
console.log('state:', await ev(`JSON.stringify({ track: document.querySelector('#nbs .ti')?.textContent, l1: document.querySelector('#nbs .l1')?.textContent.slice(0,60), l2: document.querySelector('#nbs .l2')?.textContent.slice(0,60), bg: document.querySelector('.bgi.on') ? 'image ' + document.querySelector('.bgi').src.slice(0,60) : document.querySelector('.bgv.on') ? 'video' : 'cover', art: !!document.querySelector('.art.has'), glass: document.getElementById('nbx').className })`));
const shot = (await send('Page.captureScreenshot', { format: 'jpeg', quality: 80 })).result.data;
fs.writeFileSync(process.argv[2], Buffer.from(shot, 'base64')); console.log('saved');
process.exit(0);
