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
await ev(`window.__nbRec = 1; __nbIn({rec:1,type:'state',track:'Amazing Grace',artist:'Traditional',album:'Hymns',file:'https://capyos.scene/bg/rec.jpg',bgk:'img',mp:[755,400],ly:[1220,400],clock:[700,40,520,330],playing:true,pos:0,dur:${L.length * GAP + 20000},art:${JSON.stringify(artUrl)},mode:0,glass:1,edge:3,blur:0,lst:0});
  __nbIn({rec:1,type:'lyrics',state:2,lines:${JSON.stringify(L.map((l, i) => ({ t: 1200 + i * GAP, w: l.split(' ') })))}})`);
const clickBtn = async () => { const b = await ev(`(()=>{const r=document.querySelector('#nbs .lbtn').getBoundingClientRect(),k=devicePixelRatio;return [(r.left+r.width/2)*k,(r.top+r.height/2)*k]})()`); await ev(`__nbIn({type:'in',k:'down',x:${b[0]},y:${b[1]}})`); await ev(`__nbIn({type:'in',k:'up',x:${b[0]},y:${b[1]}})`); };
const goto = async name => { for (let i = 0; i < 8; i++) { if (await ev(`document.querySelector('#nbs .lbtn span').textContent`) === name) return; await clickBtn(); await sleep(60); } };
await goto('Apple Music'); await sleep(800);
await send('Page.startScreencast', { format: 'jpeg', quality: 88, maxWidth: 1920, maxHeight: 1080, everyNthFrame: 1 });
const order = [['Apple Music', 7500], ['Messages', 12500], ['Karaoke', 6500], ['Wave', 6000], ['Typewriter', 6500], ['Cinema', 6000], ['Pop', 6000]];
for (const [n, ms] of order) { await goto(n); await sleep(ms); }
await send('Page.stopScreencast'); await sleep(300);
// ffmpeg concat list with real frame durations
let txt = ''; for (let i = 0; i < frames.length; i++) { const d = i + 1 < frames.length ? frames[i + 1] - frames[i] : 0.033; txt += `file 'f${String(i).padStart(5, '0')}.jpg'\nduration ${Math.max(0.001, d).toFixed(4)}\n`; }
txt += `file 'f${String(frames.length - 1).padStart(5, '0')}.jpg'\n`; fs.writeFileSync(`${out}/list.txt`, txt);
console.log('frames', frames.length, 'seconds', (frames[frames.length - 1] - frames[0]).toFixed(1));
process.exit(0);

