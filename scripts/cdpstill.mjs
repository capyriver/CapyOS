// records the wallpaper scene for the website: a scripted song, every lyric style in turn
import fs from 'node:fs';
const out = process.argv[2], art = process.argv[3]; fs.mkdirSync(out, { recursive: true });
const list = await (await fetch('http://127.0.0.1:9333/json')).json(); const page = list.find(t => t.type === 'page');
const ws = new WebSocket(page.webSocketDebuggerUrl); let id = 0; const wait = new Map(); const frames = [];
const send = (method, params = {}) => new Promise(r => { const i = ++id; wait.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
ws.onmessage = e => { const m = JSON.parse(e.data);
  if (m.id && wait.has(m.id)) { wait.get(m.id)(m); wait.delete(m.id); }
  if (m.method === 'Page.screencastFrame') { const n = frames.length; fs.writeFileSync(`${out}/f${String(n).padStart(5, '0')}.jpg`, Buffer.from(m.params.data, 'base64')); frames.push(m.params.metadata.timestamp); send('Page.screencastFrameAck', { sessionId: m.params.sessionId }); } };
await new Promise(r => ws.onopen = r);
const ev = async e => (await send('Runtime.evaluate', { expression: e, returnByValue: true, awaitPromise: true })).result.result.value;
const sleep = ms => new Promise(r => setTimeout(r, ms));
const artUrl = 'data:image/jpeg;base64,' + fs.readFileSync(art).toString('base64');
const L = ["Amazing grace, how sweet the sound", "That saved a wretch like me", "I once was lost, but now am found", "Was blind, but now I see",
  "'Twas grace that taught my heart to fear", "And grace my fears relieved", "How precious did that grace appear", "The hour I first believed",
  "Through many dangers, toils and snares", "I have already come", "'Tis grace hath brought me safe thus far", "And grace will lead me home",
  "The Lord has promised good to me", "His word my hope secures", "He will my shield and portion be", "As long as life endures",
  "When we've been there ten thousand years", "Bright shining as the sun"];
const GAP = 2900;
await ev(`(()=>{const D=Date,T=new D(); T.setHours(20,24,10,0); const off=T.getTime()-D.now(); window.Date=class extends D{constructor(...a){if(a.length)super(...a);else super(D.now()+off);} static now(){return D.now()+off}};})()`); await sleep(1500);
await ev(`window.__nbRec = 1; __nbIn({rec:1,type:'state',track:'Amazing Grace',artist:'Traditional',album:'Hymns',file:'https://capyos.scene/bg/rec.jpg',bgk:'img',mp:[755,400],ly:[1220,400],clock:[700,40,520,330],playing:true,pos:0,dur:${L.length * GAP + 20000},art:${JSON.stringify(artUrl)},mode:0,glass:1,edge:3,blur:0,lst:0});
  __nbIn({rec:1,type:'lyrics',state:2,lines:${JSON.stringify(L.map((l, i) => ({ t: 1200 + i * GAP, w: l.split(' ') })))}})`);
const clickBtn = async () => { const b = await ev(`(()=>{const r=document.querySelector('#nbs .lbtn').getBoundingClientRect(),k=devicePixelRatio;return [(r.left+r.width/2)*k,(r.top+r.height/2)*k]})()`); await ev(`__nbIn({type:'in',k:'down',x:${b[0]},y:${b[1]}})`); await ev(`__nbIn({type:'in',k:'up',x:${b[0]},y:${b[1]}})`); };
const goto = async name => { for (let i = 0; i < 8; i++) { if (await ev(`document.querySelector('#nbs .lbtn span').textContent`) === name) return; await clickBtn(); await sleep(60); } };
await goto('Karaoke'); await sleep(5200);
const d = (await send('Page.captureScreenshot', { format: 'png' })).result.data; fs.writeFileSync(out + '/desk.png', Buffer.from(d, 'base64'));
console.log('still ok'); process.exit(0);
