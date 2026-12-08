import fs from 'node:fs';
const out = process.argv[2];
const list = await (await fetch('http://127.0.0.1:9333/json')).json(); const page = list.find(t => t.type === 'page');
const ws = new WebSocket(page.webSocketDebuggerUrl); let id = 0; const wait = new Map();
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id && wait.has(m.id)) { wait.get(m.id)(m); wait.delete(m.id); } }; await new Promise(r => ws.onopen = r);
const send = (method, params = {}) => new Promise(r => { const i = ++id; wait.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async e => (await send('Runtime.evaluate', { expression: e, returnByValue: true, awaitPromise: true })).result.result.value;
const shot = async name => { const d = (await send('Page.captureScreenshot', { format: 'jpeg', quality: 70, clip: { x: 0, y: 0, width: 1536, height: 864, scale: 0.5 } })).result.data; fs.writeFileSync(`${out}/${name}.jpg`, Buffer.from(d, 'base64')); };
const sleep = ms => new Promise(r => setTimeout(r, ms));
// 1. background: cover, then back to the wallpaper picture
const url = await ev(`document.querySelector('.bgi').getAttribute('src')`);
await ev(`__nbIn({type:'state',mode:2,file:''})`); await sleep(150);
const mid = await ev(`document.querySelector('.bgi').className + ' / cover ' + document.querySelector('.bgc').className`);
await ev(`__nbIn({type:'state',mode:0,file:${JSON.stringify(url)},bgk:'img'})`); await sleep(150);
console.log('bg after cover:', mid, '| back to wallpaper:', await ev(`document.querySelector('.bgi').className`));
// 2. a very long line must fit its box
await ev(`__nbIn({type:'lyrics',state:2,lines:[{t:0,w:"this is a deliberately very very long lyric line with many many words that would normally run far off the right side of the screen and keep going".split(' ')},{t:600000,w:['next']}]})`); await sleep(400);
console.log('fit:', await ev(`(()=>{const b=document.querySelector('#nbs .lyr .lbox');return {fz:b.style.getPropertyValue('--fz'), over: b.scrollHeight > b.clientHeight + 2 || b.scrollWidth > b.clientWidth + 2}})()`));
await shot('fit');
// 3. drag the lyrics block left by 300 px (device px)
const r = await ev(`(()=>{const b=document.querySelector('#nbs .lyr .lbox').getBoundingClientRect(),k=devicePixelRatio;return [(b.left+b.width/2)*k,(b.top+b.height/2)*k]})()`);
const before = await ev(`document.querySelector('#nbs .lyr').style.left`);
await ev(`__nbIn({type:'in',k:'down',x:${r[0]},y:${r[1]}})`); for (let i = 1; i <= 6; i++) await ev(`__nbIn({type:'in',k:'move',x:${r[0] - i * 60},y:${r[1]}})`); await ev(`__nbIn({type:'in',k:'up',x:${r[0] - 360},y:${r[1]}})`); await sleep(700);
console.log('lyrics left before/after:', before, await ev(`document.querySelector('#nbs .lyr').style.left`), '| player:', await ev(`document.querySelector('#nbs .mp').style.left`));
await shot('lydrag');
process.exit(0);
