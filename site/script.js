/* CapyOS website — animations. No trackers, no cookies, no third-party requests. */
(() => {
  const RM = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const hhmm = () => { const d = new Date(); return String(d.getHours()).padStart(2, '0') + ':' + String(d.getMinutes()).padStart(2, '0'); };

  /* clocks */
  const tick = () => { const t = hhmm(); $$('#iclock,#ptime,#dclock').forEach(e => e.textContent = t); };
  tick(); setInterval(tick, 5000);

  /* header + scroll progress */
  const top = $('#top'), prog = $('#progress');
  const onScroll = () => {
    const h = document.documentElement, p = h.scrollTop / Math.max(1, h.scrollHeight - h.clientHeight);
    if (prog) prog.style.transform = `scaleX(${p})`;
    if (top) top.classList.toggle('scrolled', h.scrollTop > 10);
  };
  addEventListener('scroll', onScroll, { passive: true }); onScroll();

  /* reveal on scroll */
  const io = new IntersectionObserver(es => es.forEach(e => {
    if (!e.isIntersecting) return;
    e.target.classList.add('in'); io.unobserve(e.target);
    if (e.target.id === 'steps' || e.target.closest?.('#steps')) { const s = $('#steps'); s.style.setProperty('--p', 1); s.classList.add('go'); }
    $$('[data-count]', e.target).forEach(countUp);
  }), { threshold: .14, rootMargin: '0px 0px -40px 0px' });
  $$('.rv, #steps').forEach(el => io.observe(el));

  /* counters */
  function countUp(el) {
    if (el.dataset.done) return; el.dataset.done = 1;
    const to = +el.dataset.count, from = +(el.dataset.from || 0), suf = el.dataset.suffix || '', dur = RM ? 1 : 1600, t0 = performance.now();
    const step = now => { const k = Math.min(1, (now - t0) / dur), e = 1 - Math.pow(1 - k, 4); el.textContent = Math.round(from + (to - from) * e) + suf; if (k < 1) requestAnimationFrame(step); };
    requestAnimationFrame(step);
  }

  /* island morph cycle */
  const isl = $('#island');
  if (isl) {
    const seq = [['clock', 1800], ['music', 3200], ['toast', 2200], ['music', 1800], ['panel', 4200]];
    const tracks = [['Midnight Drive', 'Neon Coast'], ['Golden Hour', 'Sunset Club'], ['Blue Static', 'Low Orbit'], ['Paper Planes', 'The Wires']];
    let i = 0, ti = 0;
    const tabs = $$('#ptabs span');
    const show = () => {
      const [s, ms] = seq[i % seq.length];
      if (s === 'music' && i % seq.length === 1) { ti++; const [a, b] = tracks[ti % tracks.length]; $('#itrack').textContent = a; $('#iartist').textContent = b; }
      isl.className = 'island s-' + s;
      $$('.st', isl).forEach(x => x.classList.toggle('on', x.dataset.s === s));
      if (s === 'panel') { let k = 0; const iv = setInterval(() => { tabs.forEach((t, j) => t.classList.toggle('on', j === k % tabs.length)); if (++k > tabs.length) clearInterval(iv); }, 750); }
      i++; setTimeout(show, RM ? ms * 2 : ms);
    };
    setTimeout(show, 1200);
  }

  /* marquee */
  const pills = [['Spotify', '#30d158'], ['YouTube Music', '#ff375f'], ['39 languages', '#0a84ff'], ['Clipboard with images', '#30d158'], ['Synced lyrics', '#bf5af2'], ['Screen recording', '#ff453a'], ['Glass clock', '#64d2ff'], ['Album carousel', '#ff9f0a'], ['Spell check', '#0a84ff'], ['Calculator', '#ff9f0a'], ['Quick notes', '#ffd60a'], ['Claude', '#d4a373'], ['ChatGPT', '#30d158'], ['Timers', '#ff375f'], ['Volume & brightness', '#8e8e93'], ['Auto-updates', '#bf5af2']];
  const fill = (el, list) => { if (!el) return; const html = list.map(([t, c]) => `<span class="pill" style="--c:${c}"><i></i>${t}</span>`).join(''); el.innerHTML = html + html; };
  fill($('#mq1'), pills); fill($('#mq2'), [...pills].reverse());

  /* album carousel */
  const ring = $('#ring');
  if (ring) {
    const cols = [['#ff375f', '#7d2ae8'], ['#ff9f0a', '#e85d04'], ['#0a84ff', '#64d2ff'], ['#30d158', '#0f8a5f'], ['#bf5af2', '#6a2ad8'], ['#ffd60a', '#ff9f0a'], ['#ff453a', '#d70015'], ['#64d2ff', '#3a4cff'], ['#d4a373', '#8a5a44'], ['#ff6b81', '#b44cff']];
    const n = cols.length, R = 210;
    ring.innerHTML = cols.map(([a, b], k) => `<div class="alb" style="--c1:${a};--c2:${b};transform:rotateY(${k * 360 / n}deg) translateZ(${R}px)"></div>`).join('');
  }

  /* lyrics */
  const lyr = $('#lyric');
  if (lyr) {
    const lines = ['drive into the night', 'city lights on fire', 'never looking back', 'we were born to fly'];
    let li = 0;
    const sing = () => {
      const words = lines[li++ % lines.length].split(' ');
      lyr.innerHTML = words.map(w => `<span>${w}</span>`).join(' ');
      $$('span', lyr).forEach((s, k) => setTimeout(() => s.classList.add('on'), RM ? 0 : 140 + k * 330));
      setTimeout(sing, 3400);
    };
    sing();
  }

  /* device tabs: auto-cycle, clickable */
  const dt = $$('#dtabs button'), dv = $$('.dscreen .dview');
  let cur = 0, auto;
  const sel = k => {
    cur = k; dt.forEach((b, j) => b.classList.toggle('on', j === k));
    dv.forEach((v, j) => v.classList.toggle('on', j === k));
    if (k === 0 && $('#trsrc')) typeTr(); if (k === 2 && $('#cexpr')) calcDemo();
  };
  const loop = () => { clearInterval(auto); auto = setInterval(() => sel((cur + 1) % dt.length), 6000); };
  dt.forEach((b, k) => b.addEventListener('click', () => { sel(k); loop(); }));

  const pairs = [['Where is the nearest train station?', 'Wo ist der nächste Bahnhof?'], ['This song is stuck in my head.', 'Dieses Lied geht mir nicht aus dem Kopf.'], ['See you tomorrow at nine.', 'Bis morgen um neun.']];
  let pi = 0, ttok = 0;
  function typeTr() {
    const tok = ++ttok, [a, b] = pairs[pi++ % pairs.length], s = $('#trsrc'), d = $('#trdst');
    if (!s) return; s.textContent = ''; d.textContent = ''; d.style.opacity = 0;
    let k = 0;
    const t = () => { if (tok !== ttok) return; s.textContent = a.slice(0, ++k); if (k < a.length) setTimeout(t, RM ? 0 : 38 + Math.random() * 40); else setTimeout(() => { if (tok !== ttok) return; d.textContent = b; d.style.transition = 'opacity .6s'; d.style.opacity = 1; }, 350); };
    t();
  }
  let ctok = 0;
  function calcDemo() {
    const tok = ++ctok, keys = $$('#ckeys span'), e = $('#cexpr'), r = $('#cres');
    const seq = ['C', '1', '2', '8', '×', '1', '2'], txt = { C: '', '×': ' × ' };
    let expr = '';
    seq.forEach((k, j) => setTimeout(() => {
      if (tok !== ctok) return;
      const el = keys.find(x => x.textContent === k); if (el) { el.classList.add('hit'); setTimeout(() => el.classList.remove('hit'), 180); }
      expr = k === 'C' ? '' : expr + (txt[k] ?? k); e.textContent = expr || '0'; r.textContent = '…';
      if (j === seq.length - 1) setTimeout(() => { if (tok === ctok) r.textContent = '1,536'; }, 400);
    }, 250 + j * 280));
  }
  if (dt.length) { sel(0); loop(); }

  /* pointer effects (desktop only) */
  if (!RM && matchMedia('(pointer: fine)').matches) {
    const spot = $('#spot'); let sx = innerWidth / 2, sy = innerHeight / 3, tx = sx, ty = sy;
    addEventListener('pointermove', e => { tx = e.clientX; ty = e.clientY; if (spot) spot.style.opacity = 1; }, { passive: true });
    const follow = () => { sx += (tx - sx) * .12; sy += (ty - sy) * .12; if (spot) spot.style.transform = `translate(${sx}px,${sy}px)`; requestAnimationFrame(follow); };
    follow();

    $$('.tilt').forEach(c => {
      c.addEventListener('pointermove', e => {
        const b = c.getBoundingClientRect(), x = (e.clientX - b.left) / b.width, y = (e.clientY - b.top) / b.height;
        c.style.setProperty('--ry', (x - .5) * 14 + 'deg'); c.style.setProperty('--rx', (.5 - y) * 12 + 'deg');
        c.style.setProperty('--gx', x * 100 + '%'); c.style.setProperty('--gy', y * 100 + '%');
      });
      c.addEventListener('pointerleave', () => { c.style.setProperty('--rx', '0deg'); c.style.setProperty('--ry', '0deg'); });
    });

  }

  /* click ripple on buttons */
  $$('.btn').forEach(b => b.addEventListener('pointerdown', e => {
    const r = b.getBoundingClientRect(), s = Math.max(r.width, r.height), x = document.createElement('span');
    x.className = 'rip'; x.style.cssText = `width:${s}px;height:${s}px;left:${e.clientX - r.left - s / 2}px;top:${e.clientY - r.top - s / 2}px`;
    b.appendChild(x); setTimeout(() => x.remove(), 800);
  }));

  /* confetti burst when the download starts */
  $$('a[download]').forEach(a => a.addEventListener('click', e => { if (!RM) burst(e.clientX, e.clientY); }));
  function burst(x, y) {
    const c = document.createElement('canvas'); c.style.cssText = 'position:fixed;inset:0;z-index:100;pointer-events:none';
    c.width = innerWidth * devicePixelRatio; c.height = innerHeight * devicePixelRatio; document.body.appendChild(c);
    const g = c.getContext('2d'), dp = devicePixelRatio, cols = ['#e8324f', '#9b3cf0', '#0a84ff', '#30d158', '#ff9f0a', '#fff'];
    const ps = Array.from({ length: 140 }, () => { const a = Math.random() * Math.PI * 2, v = 4 + Math.random() * 9; return { x: x * dp, y: y * dp, vx: Math.cos(a) * v * dp, vy: (Math.sin(a) * v - 6) * dp, r: (3 + Math.random() * 4) * dp, c: cols[Math.random() * cols.length | 0], rot: Math.random() * 6, vr: (Math.random() - .5) * .4, life: 1 }; });
    const f = () => {
      g.clearRect(0, 0, c.width, c.height); let alive = 0;
      ps.forEach(p => { p.vy += .32 * dp; p.vx *= .985; p.x += p.vx; p.y += p.vy; p.rot += p.vr; p.life -= .009; if (p.life > 0) { alive++; g.save(); g.globalAlpha = Math.max(0, p.life); g.translate(p.x, p.y); g.rotate(p.rot); g.fillStyle = p.c; g.fillRect(-p.r, -p.r / 2, p.r * 2, p.r); g.restore(); } });
      alive ? requestAnimationFrame(f) : c.remove();
    };
    f();
  }

  /* starfield with mouse parallax and shooting stars */
  const cv = $('#stars');
  if (cv && !RM) {
    const g = cv.getContext('2d'); let W, H, dp, stars = [], shoot = [], mx = 0, my = 0;
    const size = () => { dp = Math.min(1.5, devicePixelRatio || 1); W = cv.width = innerWidth * dp; H = cv.height = innerHeight * dp; cv.style.width = innerWidth + 'px'; cv.style.height = innerHeight + 'px';
      stars = Array.from({ length: Math.min(160, (innerWidth * innerHeight) / 8000 | 0) }, () => ({ x: Math.random() * W, y: Math.random() * H, z: .2 + Math.random() * .8, t: Math.random() * 6.28 })); };
    size(); addEventListener('resize', size);
    addEventListener('pointermove', e => { mx = e.clientX / innerWidth - .5; my = e.clientY / innerHeight - .5; }, { passive: true });
    let last = 0;
    const draw = now => {
      if (document.hidden || scrollY > innerHeight * 2.5) { requestAnimationFrame(draw); return; }
      g.clearRect(0, 0, W, H);
      const sc = scrollY * dp;
      for (const s of stars) {
        s.t += .02;
        const x = (s.x + mx * 40 * s.z * dp + W) % W, y = ((s.y + my * 30 * s.z * dp) % H + H) % H;
        g.globalAlpha = (.35 + .65 * Math.abs(Math.sin(s.t))) * s.z;
        g.fillStyle = '#fff'; g.beginPath(); g.arc(x, y, s.z * 1.3 * dp, 0, 6.28); g.fill();
      }
      if (now - last > 2600 && Math.random() < .02) { last = now; shoot.push({ x: Math.random() * W * .7, y: Math.random() * H * .4, v: (10 + Math.random() * 8) * dp, l: 1 }); }
      shoot = shoot.filter(s => s.l > 0);
      for (const s of shoot) {
        s.x += s.v; s.y += s.v * .45; s.l -= .018;
        const gr = g.createLinearGradient(s.x, s.y, s.x - 140 * dp, s.y - 63 * dp); gr.addColorStop(0, '#fff'); gr.addColorStop(1, 'transparent');
        g.globalAlpha = s.l; g.strokeStyle = gr; g.lineWidth = 1.6 * dp; g.beginPath(); g.moveTo(s.x, s.y); g.lineTo(s.x - 140 * dp, s.y - 63 * dp); g.stroke();
      }
      g.globalAlpha = 1;
      requestAnimationFrame(draw);
    };
    requestAnimationFrame(draw);
  }
})();

/* ---------- video captions ---------- */
(() => {
  document.querySelectorAll('.film').forEach(f => { const v = f.querySelector('video'), cap = f.querySelector('.cap');
    if (!v || !cap || !v.textTracks || !v.textTracks[0]) return; const tr = v.textTracks[0]; tr.mode = 'hidden';
    tr.addEventListener('cuechange', () => { const c = tr.activeCues && tr.activeCues[0]; if (c) { cap.textContent = c.text; cap.classList.add('on'); } else cap.classList.remove('on'); }); });
})();
/* ---------- playable calculator in the panel demo ---------- */
(() => {
  const keys = document.querySelectorAll('#ckeys span'), e = document.getElementById('cexpr'), r = document.getElementById('cres');
  if (!keys.length) return; let expr = '';
  const fmt = n => Number.isFinite(n) ? (Math.abs(n) >= 1e12 ? n.toExponential(4) : (+n.toFixed(8)).toLocaleString('en-US', { maximumFractionDigits: 8 })) : 'Error';
  const calc = s => { // tiny + - * / parser (no eval: the site's CSP forbids it)
    const t = s.replace(/×/g, '*').replace(/÷/g, '/').replace(/−/g, '-').match(/\d*\.?\d+|[+\-*/]/g); if (!t) return NaN;
    let i = 0; const num = () => { let sg = 1; while (t[i] === '-' || t[i] === '+') { if (t[i] === '-') sg = -sg; i++; } const v = parseFloat(t[i++]); return sg * v; };
    const term = () => { let v = num(); while (t[i] === '*' || t[i] === '/') { const op = t[i++]; const w = num(); v = op === '*' ? v * w : v / w; } return v; };
    let v = term(); while (t[i] === '+' || t[i] === '-') { const op = t[i++]; const w = term(); v = op === '+' ? v + w : v - w; } return i === t.length ? v : NaN; };
  keys.forEach(k => { k.style.cursor = 'pointer'; k.addEventListener('click', () => {
    const t = k.textContent; k.classList.add('hit'); setTimeout(() => k.classList.remove('hit'), 160);
    if (t === 'C') expr = ''; else if (t === '±') expr = expr.startsWith('−') ? expr.slice(1) : '−' + expr; else if (t === '%') expr = String(calc(expr) / 100);
    else expr += t;
    e.textContent = expr || '0'; const v = calc(expr); r.textContent = expr ? fmt(v) : '0';
  }); });
})();


/* ---------- motion, 3D scroll, video quality, performance ---------- */
(() => {
  const RM = matchMedia('(prefers-reduced-motion: reduce)').matches;
  // letter-by-letter headings
  document.querySelectorAll('h2.split').forEach(h => {
    let ci = 0; const walk = n => { [...n.childNodes].forEach(c => {
      if (c.nodeType === 3) { const frag = document.createDocumentFragment(); c.textContent.split(/(\s+)/).forEach(w => { if (!w) return; if (/^\s+$/.test(w)) { frag.appendChild(document.createTextNode(w)); return; }
          const wd = document.createElement('span'); wd.className = 'wd'; [...w].forEach(ch => { const s = document.createElement('span'); s.className = 'ch'; s.style.setProperty('--ci', ci++); s.textContent = ch; wd.appendChild(s); }); frag.appendChild(wd); }); c.replaceWith(frag); }
      else if (c.nodeType === 1 && c.tagName !== 'BR' && !c.classList.contains('grad')) walk(c);
      else if (c.nodeType === 1 && c.classList.contains('grad')) { c.classList.add('gline'); c.style.setProperty('--ci', ci); ci += 6; } }); };
    walk(h);
  });
  // pick 4K for big screens, 1080p otherwise; play only while visible
  const big = Math.max(screen.width, screen.height) * (devicePixelRatio || 1) >= 2000 && !/Mobi|Android/i.test(navigator.userAgent) && !(navigator.connection && navigator.connection.saveData);
  // iPhone/Safari: muted must be set as a property; if autoplay is refused (Low Power Mode) show the poster with a play button
  document.querySelectorAll('video').forEach(v => { v.muted = true; v.defaultMuted = true; v.playsInline = true; v.setAttribute('playsinline', ''); v.setAttribute('webkit-playsinline', ''); });
  document.querySelectorAll('video.hq').forEach(v => {
    v.src = big ? v.dataset.big : v.dataset.hd; v.load();
    const film = v.closest('.film');
    if (film) {
      const play = document.createElement('button'); play.className = 'vplay'; play.setAttribute('aria-label', 'Play video'); play.innerHTML = '<svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg>'; film.appendChild(play);
      const snd = document.createElement('button'); snd.className = 'vsound'; snd.textContent = 'Sound on'; if (!v.hasAttribute('data-silent')) film.appendChild(snd);   // the wallpaper clip has no sound
      play.onclick = () => { v.play().then(() => film.classList.remove('tap')).catch(() => {}); };
      snd.onclick = () => { v.muted = !v.muted; snd.textContent = v.muted ? 'Sound on' : 'Sound off'; if (!v.muted) document.querySelectorAll('video').forEach(o => { if (o !== v) o.muted = true; }); v.play().catch(() => {}); film.classList.remove('tap'); };
      v.addEventListener('playing', () => film.classList.remove('tap'));
    }
    const tryPlay = () => v.play().catch(() => film && film.classList.add('tap'));
    new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) tryPlay(); else v.pause(); }), { threshold: .2 }).observe(v); });
  document.querySelectorAll('.stage video').forEach(v => v.play().catch(() => {}));
  // pause heavy infinite animations while they are off screen
  const io = new IntersectionObserver(es => es.forEach(e => e.target.classList.toggle('paused', !e.isIntersecting)), { rootMargin: '200px' });
  document.querySelectorAll('.desk, .marquee, .kinetic, .device, .stage, .final, .stats').forEach(el => io.observe(el));
  // back button: real back when we came from this site
  const back = document.getElementById('back');
  if (back && document.referrer && new URL(document.referrer).origin === location.origin) back.addEventListener('click', e => { e.preventDefault(); history.back(); });
})();
