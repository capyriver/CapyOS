/* CapyOS desktop scene (WebView2 on the desktop layer): edge light, clock, a small glass mini-player and lyrics
   over the Windows wallpaper or the user's own photo / video. Light by design: no web page behind it, a handful of layers.
   The host sends state with chrome.webview.postMessage and forwards the desktop mouse; the page answers with
   "A|name|arg" actions and "R|..." rectangles it wants clicks for. */
(function () {
  if (window.top !== window || window.__nbStage) return; window.__nbStage = 1;
  const host = window.chrome && chrome.webview;
  const send = s => { try { host && host.postMessage(s); } catch (e) {} };
  let TTP = null; try { if (window.trustedTypes && trustedTypes.createPolicy) TTP = trustedTypes.createPolicy('nbstage', { createHTML: x => x }); } catch (e) {}
  const setH = (e, x) => { e.innerHTML = TTP ? TTP.createHTML(x) : x; };
  window.addEventListener('error', e => send('E|' + (e.message || '') + ' @' + (e.lineno || '')));
  send('L|boot ' + location.href);

  const now = () => performance.now();
  const CLK_DEF = { x: 700, y: 40, w: 520, h: 330 };
  const S = { track: '', artist: '', album: '', art: '', playing: false, pos: 0, posAt: 0, dur: 0, accent: '#e8324f', mode: 0, file: '', bgk: 'img',
    glass: 1, edge: 3, blur: 0, date: '', lyrics: [], lyrState: 0, vis: true, clk: Object.assign({}, CLK_DEF), lst: 0, mp: { x: 755, y: 400 }, ly: { x: 1220, y: 400 } };
  const MP_DEF = { x: 755, y: 400 }, LY_DEF = { x: 1220, y: 400 }, LSTYLES = ['Karaoke', 'Messages', 'Wave', 'Typewriter', 'Cinema', 'Pop', 'Apple Music'], LSTY = [0, 1, 2, 3, 5, 6, 7];
  const posNow = () => { const p = S.pos + (S.playing ? now() - S.posAt : 0); return S.dur > 0 ? Math.min(S.dur, p) : p; };
  const esc = s => String(s == null ? '' : s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
  const fmt = ms => { const s = Math.max(0, Math.floor(ms / 1000)); return Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0'); };

  const faces = (window.__nbFontCap ? `@font-face{font-family:NBCap;src:url(${window.__nbFontCap}) format('truetype');}` : '') + (window.__nbFontSix ? `@font-face{font-family:NBSix;src:url(${window.__nbFontSix}) format('truetype');}` : '');
  const I = {
    prev: '<svg viewBox="0 0 24 24"><path d="M11.5 12 21 5.5v13zM2.5 12 12 5.5v13z"/></svg>',
    next: '<svg viewBox="0 0 24 24"><path d="M12.5 12 3 5.5v13zM21.5 12 12 5.5v13z"/></svg>',
    play: '<svg viewBox="0 0 24 24"><path d="M8 5.2v13.6L19 12z"/></svg>',
    pause: '<svg viewBox="0 0 24 24"><path d="M7 5h3.6v14H7zM13.4 5H17v14h-3.6z"/></svg>',
    note: '<svg viewBox="0 0 24 24"><path d="M10 3.5v10.1a3.9 3.9 0 1 0 2 3.4V8h5.5V3.5z"/></svg>',
  };
  const css = `${faces}
  html,body{margin:0;background:#000;overflow:hidden}
  #nbx{position:fixed;inset:0;overflow:hidden;color:#fff;font-family:'Segoe UI Variable Display','Segoe UI',system-ui,sans-serif;--acc:#e8324f;--pk:0;contain:strict;user-select:none}
  #nbx .bgw{position:absolute;inset:0;background:#06060a}
  #nbx .bgi,#nbx .bgv{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;opacity:0;transition:opacity .6s;color:transparent}
  #nbx .bgi.on,#nbx .bgv.on{opacity:1}
  #nbx .bgc{position:absolute;inset:0;background:#0b0b10 center/cover no-repeat;filter:brightness(.8);opacity:0;transition:opacity .6s}
  #nbx.blur .bgc{inset:-6%;filter:blur(46px) saturate(1.3) brightness(.55)}
  #nbx .bgc.on{opacity:1}
  #nbx.blur .bgi,#nbx.blur .bgv{filter:blur(28px) brightness(.8);transform:scale(1.06)}
  #nbx .vig{position:absolute;inset:0;pointer-events:none;background:radial-gradient(140% 110% at 50% 46%,transparent 55%,rgba(0,0,0,.38) 100%)}
  /* edge light: thin strips, transform-only animation */
  #nbx .gl,#nbx .glp,#nbx .run4{position:absolute;inset:0;pointer-events:none;contain:strict}
  #nbx .gl i,#nbx .glp i,#nbx .run4 i{position:absolute;display:block}
  #nbx .gl .t,#nbx .glp .t{left:0;right:0;top:0}#nbx .gl .b,#nbx .glp .b{left:0;right:0;bottom:0}#nbx .gl .l,#nbx .glp .l{top:0;bottom:0;left:0}#nbx .gl .r,#nbx .glp .r{top:0;bottom:0;right:0}
  #nbx .gl .t,#nbx .gl .b{height:40px}#nbx .gl .l,#nbx .gl .r{width:40px}
  #nbx .gl .t{background:linear-gradient(to bottom,color-mix(in srgb,var(--acc) 85%,#fff 15%) 0 2px,color-mix(in srgb,var(--acc) 50%,transparent) 2px,transparent)}
  #nbx .gl .b{background:linear-gradient(to top,color-mix(in srgb,var(--acc) 85%,#fff 15%) 0 2px,color-mix(in srgb,var(--acc) 55%,transparent) 2px,transparent)}
  #nbx .gl .l{background:linear-gradient(to right,color-mix(in srgb,var(--acc) 85%,#fff 15%) 0 2px,color-mix(in srgb,var(--acc) 45%,transparent) 2px,transparent)}
  #nbx .gl .r{background:linear-gradient(to left,color-mix(in srgb,var(--acc) 85%,#fff 15%) 0 2px,color-mix(in srgb,var(--acc) 45%,transparent) 2px,transparent)}
  #nbx .glp{opacity:0;will-change:opacity}
  #nbx .glp .t,#nbx .glp .b{height:120px}#nbx .glp .l,#nbx .glp .r{width:120px}
  #nbx .glp .t{background:linear-gradient(to bottom,var(--acc),transparent)}#nbx .glp .b{background:linear-gradient(to top,var(--acc),transparent)}#nbx .glp .l{background:linear-gradient(to right,var(--acc),transparent)}#nbx .glp .r{background:linear-gradient(to left,var(--acc),transparent)}
  @keyframes nbrun{0%{transform:translate3d(-100%,0,0)}25%,100%{transform:translate3d(286%,0,0)}}
  @keyframes nbrunv{0%{transform:translate3d(0,-100%,0)}25%,100%{transform:translate3d(0,286%,0)}}
  #nbx .run4 i{overflow:hidden}
  #nbx .run4 .t{left:0;right:0;top:0;height:4px}#nbx .run4 .b{left:0;right:0;bottom:0;height:4px;transform:scaleX(-1)}
  #nbx .run4 .r{top:0;bottom:0;right:0;width:4px}#nbx .run4 .l{top:0;bottom:0;left:0;width:4px;transform:scaleY(-1)}
  #nbx .run4 b{position:absolute;left:0;top:0;width:35%;height:100%;background:linear-gradient(90deg,transparent,color-mix(in srgb,var(--acc) 45%,transparent) 55%,var(--acc) 85%,#fff);animation:nbrun 3.2s linear infinite;will-change:transform;transform:translate3d(-100%,0,0)}
  #nbx .run4 .r b,#nbx .run4 .l b{width:100%;height:35%;background:linear-gradient(180deg,transparent,color-mix(in srgb,var(--acc) 45%,transparent) 55%,var(--acc) 85%,#fff);animation-name:nbrunv;transform:translate3d(0,-100%,0)}
  #nbx .run4 .r b{animation-delay:.8s}#nbx .run4 .b b{animation-delay:1.6s}#nbx .run4 .l b{animation-delay:2.4s}
  #nbx .run4.c2 .t b{animation-delay:1.6s}#nbx .run4.c2 .r b{animation-delay:2.4s}#nbx .run4.c2 .b b{animation-delay:0s}#nbx .run4.c2 .l b{animation-delay:.8s}
  #nbx.paused .run4 b{animation-duration:9s}#nbx.hid .run4 b{animation-play-state:paused}
  #nbx.noedge .gl,#nbx.noedge .glp,#nbx.noedge .run4{display:none}
  /* stage: 1920x1080 design, scaled to the screen */
  #nbs{position:absolute;left:50%;top:50%;width:1920px;height:1080px;transform-origin:50% 50%}
  .hit{cursor:pointer}
  /* clock: tall glass digits, drag it anywhere, pull an edge to resize */
  #nbs .clock{position:absolute;transform-origin:0 0}
  #nbs .date{position:absolute;left:0;right:0;bottom:100%;margin-bottom:2px;text-align:center;font-size:22px;font-weight:600;letter-spacing:.3px;color:rgba(255,255,255,.92);text-shadow:0 1px 10px rgba(0,0,0,.5)}
  #nbs .glass{position:absolute;inset:0;contain:strict;will-change:transform}
  #nbs .glass>i{position:absolute;inset:0;-webkit-mask-size:100% 100%;mask-size:100% 100%;-webkit-mask-repeat:no-repeat;mask-repeat:no-repeat}
  #nbs .glass .gsh{background:rgba(0,0,0,.18);transform:translate(0,5px);filter:blur(9px)}
  #nbs .glass .gfill{-webkit-backdrop-filter:blur(7px) saturate(1.9) brightness(1.32) contrast(1.06);backdrop-filter:blur(7px) saturate(1.9) brightness(1.32) contrast(1.06);
    background:linear-gradient(180deg,rgba(255,255,255,.16) 0%,rgba(255,255,255,.05) 45%,rgba(255,255,255,.02) 70%,rgba(255,255,255,.08) 100%)}
  #nbx.vbg #nbs .glass .gfill,#nbs .clock.drag .glass .gfill{-webkit-backdrop-filter:none;backdrop-filter:none;background:rgba(255,255,255,.2)}
  #nbs .glass .ghi{background:linear-gradient(165deg,#fff 0%,rgba(255,255,255,.9) 35%,rgba(255,255,255,.35) 75%,rgba(255,255,255,.6) 100%);opacity:.95}
  #nbs .glass .gdk{background:rgba(10,14,30,.9);opacity:.22;mix-blend-mode:multiply}
  #nbs .glass .gshine{background:linear-gradient(118deg,transparent 22%,rgba(255,255,255,.22) 36%,rgba(255,255,255,.05) 46%,transparent 54%,transparent 74%,rgba(255,255,255,.10) 82%,transparent 90%)}
  #nbs .clock .frame{position:absolute;inset:-12px;border-radius:26px;border:1.5px dashed transparent;pointer-events:none;transition:border-color .2s}
  #nbs .clock.hv .frame,#nbs .clock.drag .frame{border-color:rgba(255,255,255,.4)}
  #nbs .clock.zl .frame{border-left:4px solid #fff}#nbs .clock.zr .frame{border-right:4px solid #fff}#nbs .clock.zt .frame{border-top:4px solid #fff}#nbs .clock.zb .frame{border-bottom:4px solid #fff}
  /* player card: big cover on top, title, progress, controls */
  #nbs .mp{position:absolute;left:755px;top:400px;width:410px;cursor:grab;box-sizing:border-box;padding:22px 22px 20px;border-radius:38px;display:flex;flex-direction:column;align-items:stretch;
    background:linear-gradient(180deg,rgba(30,30,36,.88),rgba(14,14,18,.92));box-shadow:0 24px 60px rgba(0,0,0,.5),inset 0 1px 0 rgba(255,255,255,.12);border:1px solid rgba(255,255,255,.09);
    transition:opacity .5s,transform .5s cubic-bezier(.2,.8,.2,1)}
  #nbx.glass #nbs .mp{background:linear-gradient(180deg,rgba(255,255,255,.17),rgba(255,255,255,.06));-webkit-backdrop-filter:blur(28px) saturate(1.6);backdrop-filter:blur(28px) saturate(1.6);border-color:rgba(255,255,255,.2)}
  #nbx.glass.vbg #nbs .mp{-webkit-backdrop-filter:none;backdrop-filter:none;background:linear-gradient(180deg,rgba(60,60,70,.62),rgba(24,24,30,.72))}
  #nbx.idle #nbs .mp{opacity:0;transform:translateY(18px) scale(.97)}
  #nbs .mp.drag{transition:none;cursor:grabbing;box-shadow:0 34px 80px rgba(0,0,0,.6),inset 0 1px 0 rgba(255,255,255,.14)}
  #nbs .anim{transition:left .5s cubic-bezier(.2,.9,.25,1),top .5s cubic-bezier(.2,.9,.25,1)!important}
  #nbs .art{width:366px;height:366px;border-radius:26px;background:#1b1b22 center/cover no-repeat;box-shadow:0 14px 34px rgba(0,0,0,.5);position:relative;overflow:hidden}
  #nbs .art .ph{position:absolute;inset:0;display:flex;align-items:center;justify-content:center;color:rgba(255,255,255,.5)}
  #nbs .art .ph svg{width:96px;height:96px;fill:currentColor}
  #nbs .art.has .ph{display:none}
  #nbs .meta{margin-top:18px;min-width:0}
  #nbs .ti{font-size:25px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  #nbs .ar{margin-top:3px;font-size:17px;color:rgba(255,255,255,.66);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  #nbs .bar{position:relative;height:18px;margin-top:14px}
  #nbs .bar .tr{position:absolute;left:0;right:0;top:7px;height:4px;border-radius:2px;background:rgba(255,255,255,.2);transition:height .15s,top .15s}
  #nbs .bar .fl{position:absolute;left:0;right:0;top:7px;height:4px;border-radius:2px;background:#fff;transform-origin:0 50%;transform:scaleX(0);transition:height .15s,top .15s}
  #nbs .bar.hv .tr,#nbs .bar.hv .fl{top:5px;height:8px;border-radius:4px}
  #nbs .tm{display:flex;justify-content:space-between;margin-top:2px;font-size:13px;color:rgba(255,255,255,.55);font-variant-numeric:tabular-nums}
  #nbs .ctl{margin-top:10px;display:flex;align-items:center;justify-content:center;gap:26px}
  #nbs .btn{width:60px;height:60px;border-radius:50%;display:flex;align-items:center;justify-content:center;color:#fff;background:rgba(255,255,255,.07);box-shadow:inset 0 1px 0 rgba(255,255,255,.12);transition:background .15s,transform .14s}
  #nbs .btn svg{width:26px;height:26px;fill:currentColor;filter:drop-shadow(0 2px 6px rgba(0,0,0,.35))}
  #nbs .btn.hv{background:rgba(255,255,255,.16)}#nbs .btn.dn{transform:scale(.88)}
  #nbs .btn.big{width:80px;height:80px;background:linear-gradient(180deg,#fff,#e6e6ec);color:#0c0c10;box-shadow:0 10px 26px rgba(0,0,0,.4),inset 0 -2px 0 rgba(0,0,0,.08)}
  #nbs .btn.big svg{width:34px;height:34px;filter:none}#nbs .btn.big.hv{transform:scale(1.06)}#nbs .btn.big.dn{transform:scale(.92)}
  /* lyrics: a block next to the player with 8 switchable styles */
  #nbs .lyr{position:absolute;left:1220px;top:400px;width:640px;height:560px;pointer-events:none}
  #nbs .lbox{position:absolute;left:-44px;right:-44px;top:-44px;bottom:16px;padding:44px;box-sizing:border-box;display:flex;flex-direction:column;justify-content:center;overflow:hidden;overflow-wrap:break-word;pointer-events:auto;cursor:grab}
  #nbs .lyr.drag .lbox{cursor:grabbing}
  #nbs .lbtn{position:absolute;left:0;bottom:0;height:40px;padding:0 16px;border-radius:20px;display:flex;align-items:center;gap:9px;font-size:15px;font-weight:600;color:rgba(255,255,255,.85);
    background:rgba(0,0,0,.3);border:1px solid rgba(255,255,255,.16);pointer-events:auto;transition:background .15s,transform .12s}
  #nbs .lbtn b{font-family:Georgia,serif;font-size:19px}#nbs .lbtn.hv{background:rgba(255,255,255,.16)}#nbs .lbtn.dn{transform:scale(.94)}
  #nbx.idle #nbs .lbtn{opacity:0}
  #nbs .k2{margin-top:18px;font-size:calc(28px * var(--fz,1));font-weight:600;line-height:1.25;color:rgba(255,255,255,.48);text-shadow:0 2px 12px rgba(0,0,0,.6)}
  #nbs .swap>*{animation:nbin .45s cubic-bezier(.2,.9,.25,1) both}
  @keyframes nbin{from{opacity:0;transform:translateY(14px)}to{opacity:1;transform:none}}
  #nbs .w{display:inline-block;margin-right:.22em}
  /* 0 karaoke */
  #nbs .st0 .k1{font-family:NBCap,'Cooper Black',Georgia,serif;font-size:calc(64px * var(--fz,1));line-height:1.06;font-weight:700;text-shadow:0 4px 22px rgba(0,0,0,.55)}
  #nbs .st0 .k1 .w{color:rgba(255,255,255,.36);transition:color .18s,transform .25s cubic-bezier(.2,.9,.25,1.3)}
  #nbs .st0 .k1 .w.on{color:#fff;transform:translateY(-3px);text-shadow:0 0 22px color-mix(in srgb,var(--acc) 70%,transparent),0 4px 22px rgba(0,0,0,.55)}
  /* 1 messages: a phone chat with two people. My lines are typed into the input bar and sent; the other side types (dots) and answers */
  #nbs .st1 .lbox{justify-content:flex-end;bottom:58px;padding-bottom:96px}
  #nbs .st1 .chat{display:flex;flex-direction:column;gap:10px;padding-bottom:6px;-webkit-mask-image:linear-gradient(180deg,transparent 0,#000 22%);mask-image:linear-gradient(180deg,transparent 0,#000 22%)}
  #nbs .st1 .bub{position:relative;align-self:flex-end;max-width:84%;padding:15px 23px;border-radius:30px;font-size:calc(34px * var(--fz,1));font-weight:500;line-height:1.22;color:#fff;
    background:linear-gradient(180deg,#3aa6ff,#0a7cff);box-shadow:0 10px 26px rgba(0,0,0,.34);transform-origin:100% 100%;transition:opacity .5s,filter .5s}
  #nbs .st1 .bub::after{content:'';position:absolute;right:-6px;bottom:0;width:20px;height:20px;background:inherit;border-bottom-left-radius:16px;clip-path:polygon(0 0,100% 100%,0 100%)}
  #nbs .st1 .bub.them{align-self:flex-start;background:linear-gradient(180deg,#4a4a52,#36363c);transform-origin:0 100%}
  #nbs .st1 .bub.them::after{right:auto;left:-6px;border-bottom-left-radius:0;border-bottom-right-radius:16px;clip-path:polygon(100% 0,100% 100%,0 100%)}
  #nbs .st1 .bub.them .w{opacity:.45;transition:opacity .25s}#nbs .st1 .bub.them .w.on{opacity:1}
  #nbs .st1 .bub.old{opacity:.55;filter:saturate(.7)}
  #nbs .st1 .bub.sent{animation:nbsend .6s cubic-bezier(.2,1.3,.3,1) both}
  #nbs .st1 .bub.recv{animation:nbrecv .55s cubic-bezier(.2,1.35,.3,1) both}
  #nbs .st1 .bub.gone{animation:nbgone .4s ease-in both}
  #nbs .st1 .dots{align-self:flex-start;display:flex;gap:7px;padding:20px 24px;border-radius:30px;background:#3a3a40;box-shadow:0 10px 26px rgba(0,0,0,.3);animation:nbrecv .4s cubic-bezier(.2,1.4,.3,1) both;transform-origin:0 100%}
  #nbs .st1 .dots i{width:12px;height:12px;border-radius:50%;background:rgba(255,255,255,.75);animation:nbdot 1.1s ease-in-out infinite}
  #nbs .st1 .dots i:nth-child(2){animation-delay:.16s}#nbs .st1 .dots i:nth-child(3){animation-delay:.32s}
  #nbs .st1 .dots.out{animation:nbpop .22s ease-in both}
  @keyframes nbdot{0%,60%,100%{transform:translateY(0);opacity:.45}30%{transform:translateY(-9px);opacity:1}}
  #nbs .st1 .read{align-self:flex-end;margin:-4px 10px 0 0;font-size:15px;font-weight:600;color:rgba(255,255,255,.62);animation:nbin .4s .45s both}
  #nbs .st1 .read.rd{animation:nbflip .5s both}
  @keyframes nbflip{0%{opacity:0;transform:rotateX(90deg)}100%{opacity:1;transform:none}}
  #nbs .st1 .tb{position:absolute;top:-22px;right:-14px;width:44px;height:44px;border-radius:50%;display:flex;align-items:center;justify-content:center;font-size:22px;
    background:#2b2b30;border:3px solid rgba(0,0,0,.35);box-shadow:0 6px 16px rgba(0,0,0,.4);animation:nbtap .7s cubic-bezier(.2,1.6,.3,1) both}
  #nbs .st1 .bub:not(.them) .tb{right:auto;left:-14px;background:#0a7cff}
  @keyframes nbtap{0%{opacity:0;transform:scale(0) rotate(-40deg)}60%{opacity:1;transform:scale(1.3) rotate(8deg)}100%{transform:none}}
  #nbs .st1 .loc{padding:0;overflow:hidden;width:360px;background:#1c1c22}
  #nbs .st1 .bub.loc::after{display:none}
  #nbs .st1 .loc .map{height:180px;position:relative;overflow:hidden;background:#dfe9d8}
  #nbs .st1 .loc .mp2{position:absolute;inset:-40px;background:
    linear-gradient(90deg,transparent 46%,#fff 46%,#fff 49%,transparent 49%),linear-gradient(0deg,transparent 58%,#fff 58%,#fff 61%,transparent 61%),
    linear-gradient(25deg,transparent 30%,rgba(255,255,255,.85) 30%,rgba(255,255,255,.85) 32%,transparent 32%),linear-gradient(-35deg,transparent 70%,#f6d77a 70%,#f6d77a 72.5%,transparent 72.5%),
    radial-gradient(circle at 22% 30%,#b7dcae 0 14%,transparent 15%),radial-gradient(circle at 80% 75%,#a9d2ef 0 16%,transparent 17%),
    linear-gradient(135deg,#cfe6c9,#e8e2d0 60%,#d3e3f0);animation:nbpan 9s ease-in-out infinite alternate}
  @keyframes nbpan{from{transform:scale(1.05) translate(-10px,6px)}to{transform:scale(1.18) translate(12px,-8px)}}
  #nbs .st1 .loc .pin{position:absolute;left:50%;top:46%;width:30px;height:30px;margin:-15px 0 0 -15px;border-radius:50%;background:#0a7cff;border:5px solid #fff;animation:nbdrop .7s .2s cubic-bezier(.3,1.6,.4,1) both,nbping 1.6s 1s ease-out infinite}
  @keyframes nbdrop{0%{opacity:0;transform:translateY(-90px) scale(.6)}100%{opacity:1;transform:none}}
  @keyframes nbping{0%{box-shadow:0 0 0 0 rgba(10,124,255,.5)}100%{box-shadow:0 0 0 30px rgba(10,124,255,0)}}
  #nbs .st1 .loc .lt{padding:12px 18px 14px;font-size:calc(21px * var(--fz,1));line-height:1.25;color:rgba(255,255,255,.75)}
  #nbs .st1 .loc .lt b{display:block;font-size:24px;color:#fff;font-weight:700;margin-bottom:2px}
  #nbs .st1 .loc .lt small{display:block;font-size:15px;color:rgba(255,255,255,.5);font-weight:600;margin-bottom:4px}
  #nbs .st1 .inp{position:absolute;left:44px;right:44px;bottom:18px;height:62px;display:flex;align-items:center;gap:12px}
  #nbs .st1 .inp .fld{flex:1;min-width:0;height:54px;border-radius:27px;padding:0 22px;display:flex;align-items:center;font-size:24px;color:#fff;white-space:nowrap;overflow:hidden;
    background:rgba(20,20,26,.55);border:1.5px solid rgba(255,255,255,.22);-webkit-backdrop-filter:blur(14px);backdrop-filter:blur(14px);transition:border-color .3s,box-shadow .3s}
  #nbs .st1 .inp.typing .fld{border-color:rgba(10,124,255,.75);box-shadow:0 0 0 4px rgba(10,124,255,.16)}
  #nbs .st1 .inp .fld.ph{color:rgba(255,255,255,.45)}
  #nbs .st1 .inp .fld .nw{display:inline-block;animation:nbkey .22s cubic-bezier(.2,1.5,.3,1) both;white-space:pre}
  @keyframes nbkey{from{opacity:0;transform:translateY(10px) scale(.7)}to{opacity:1;transform:none}}
  #nbs .st1 .inp .fld .cur{display:inline-block;flex:none;width:2px;height:28px;margin-left:2px;background:#0a7cff;animation:nbblink 1s steps(1) infinite}
  #nbs .st1 .inp .snd{flex:none;width:50px;height:50px;border-radius:50%;background:#0a7cff;display:flex;align-items:center;justify-content:center;transform:scale(0) rotate(-90deg);transition:transform .3s cubic-bezier(.2,1.4,.3,1)}
  #nbs .st1 .inp.typing .snd{transform:none}
  #nbs .st1 .inp .snd svg{width:26px;height:26px;fill:#fff}
  #nbs .st1 .inp.go .snd{animation:nbpress .35s ease-out}
  #nbs .st1 .inp.go .fld{animation:nbwhoosh .35s ease-out}
  @keyframes nbwhoosh{40%{background:rgba(10,124,255,.28)}}
  #nbs .st1 .fx{position:absolute;inset:0;pointer-events:none;overflow:hidden}
  #nbs .st1 .fx i{position:absolute;bottom:-50px;font-style:normal;font-size:38px;animation:nbfloat 2.6s cubic-bezier(.3,.6,.4,1) both;filter:drop-shadow(0 6px 10px rgba(0,0,0,.35))}
  @keyframes nbfloat{0%{opacity:0;transform:translate(0,0) scale(.4) rotate(0)}12%{opacity:1}100%{opacity:0;transform:translate(var(--dx),-620px) scale(1.25) rotate(var(--rt))}}
  @keyframes nbsend{0%{opacity:0;transform:translate(-40px,90px) scale(.4)}55%{opacity:1}100%{opacity:1;transform:none}}
  @keyframes nbrecv{0%{opacity:0;transform:translate(-20px,30px) scale(.5)}100%{opacity:1;transform:none}}
  @keyframes nbpop{to{opacity:0;transform:scale(.6)}}
  @keyframes nbgone{to{opacity:0;transform:translateY(-40px) scale(.85)}}
  @keyframes nbpress{50%{transform:scale(.75)}}
  /* 2 wave: letters rise one after another */
  #nbs .st2 .wv{font-weight:800;font-size:calc(64px * var(--fz,1));line-height:1.12;text-shadow:0 4px 22px rgba(0,0,0,.5)}
  #nbs .st2 .wv .wd{white-space:nowrap;font-weight:inherit}
  #nbs .st2 .wv i{display:inline-block;font-style:normal;animation:nbwave .6s cubic-bezier(.2,1.4,.3,1) both}
  @keyframes nbwave{from{opacity:0;transform:translateY(42px) rotate(10deg)}to{opacity:1;transform:none}}
  /* 3 typewriter */
  #nbs .st3 .tw{font-family:Consolas,'Cascadia Mono',monospace;font-size:calc(44px * var(--fz,1));line-height:1.3;color:#f1fff1;text-shadow:0 0 16px color-mix(in srgb,var(--acc) 55%,transparent)}
  #nbs .st3 .tw .wd{white-space:nowrap;font-weight:inherit}
  #nbs .st3 .tw u{text-decoration:none;display:none}#nbs .st3 .tw u.on{display:inline}
  #nbs .st3 .caret{display:inline-block;width:.55em;height:1em;margin-left:2px;background:var(--acc);vertical-align:-.12em;animation:nbblink 1s steps(1) infinite}
  @keyframes nbblink{50%{opacity:0}}
  /* 4 neon */
  #nbs .st4 .ne{font-family:NBCap,'Cooper Black',Georgia,serif;font-size:calc(70px * var(--fz,1));line-height:1.08;color:#fff;text-shadow:0 0 6px #fff,0 0 18px var(--acc),0 0 40px var(--acc),0 0 80px var(--acc);animation:nbflick 1s ease-out both}
  @keyframes nbflick{0%{opacity:0}8%{opacity:1}12%{opacity:.15}20%{opacity:1}28%{opacity:.35}38%,100%{opacity:1}}
  /* 5 cinema */
  #nbs .st5 .ci{font-family:Georgia,'Times New Roman',serif;font-style:italic;font-size:calc(56px * var(--fz,1));line-height:1.2;text-shadow:0 4px 30px rgba(0,0,0,.75);animation:nbcine 1.1s cubic-bezier(.2,.8,.2,1) both}
  #nbs .st5 .k2{font-family:Georgia,serif;font-style:italic}
  @keyframes nbcine{from{opacity:0;filter:blur(14px);letter-spacing:.28em}to{opacity:1;filter:none;letter-spacing:0}}
  /* 6 pop: each word pops in when it is sung */
  #nbs .st6 .po{font-family:NBCap,'Cooper Black',Georgia,serif;font-size:calc(66px * var(--fz,1));line-height:1.12;text-shadow:0 4px 22px rgba(0,0,0,.5)}
  #nbs .st6 .po .w{opacity:0;transform:scale(.3) rotate(-10deg)}
  #nbs .st6 .po .w.on{animation:nbpop .5s cubic-bezier(.2,1.7,.3,1) forwards}
  @keyframes nbpop{to{opacity:1;transform:none}}
  /* 7 apple music: the current line big, the others dim around it */
  #nbs .st7 .lbox{justify-content:flex-start}
  #nbs .st7 .am{transition:transform .6s cubic-bezier(.2,.85,.25,1);will-change:transform}
  #nbs .st7 .am p{transition:color .45s,filter .45s,font-size .45s,opacity .45s;margin:0 0 18px;font-weight:800;font-size:calc(38px * var(--fz,1));line-height:1.15;color:rgba(255,255,255,.26);filter:blur(1.2px)}
  #nbs .st7 .am p.far{opacity:0}#nbs .st7 .am p.cur{font-size:calc(52px * var(--fz,1));color:rgba(255,255,255,.5);filter:none}
  #nbs .st7 .am p.cur .w{transition:color .2s}#nbs .st7 .am p.cur .w.on{color:#fff}
  #nbs .ltoast{position:absolute;left:0;top:-52px;padding:6px 14px;border-radius:14px;background:rgba(0,0,0,.55);font-size:14px;font-weight:600;opacity:0;transform:translateY(6px);transition:opacity .25s,transform .25s}
  #nbs .ltoast.on{opacity:1;transform:none}
  #nbs .mel{display:inline-flex;align-items:center;gap:14px;color:color-mix(in srgb,var(--acc) 70%,#fff);font-size:30px}
  #nbs .mel svg{width:44px;height:44px;fill:currentColor;animation:nbbob 1.8s ease-in-out infinite}
  @keyframes nbbob{0%,100%{transform:translateY(0) rotate(-6deg)}50%{transform:translateY(-8px) rotate(5deg)}}
  #nbx.hid .mel svg{animation-play-state:paused}`;

  let root, el = {};
  function build() {
    if (root) return;
    const st = document.createElement('style'); st.textContent = css; (document.head || document.documentElement).appendChild(st);
    root = document.createElement('div'); root.id = 'nbx';
    setH(root, `<div class="bgw"><div class="bgc"></div><img class="bgi" alt=""><video class="bgv" muted loop playsinline></video></div><div class="vig"></div>
      <div class="gl"><i class="t"></i><i class="b"></i><i class="l"></i><i class="r"></i></div><div class="glp"><i class="t"></i><i class="b"></i><i class="l"></i><i class="r"></i></div>
      <div class="run4"><i class="t"><b></b></i><i class="r"><b></b></i><i class="b"><b></b></i><i class="l"><b></b></i></div><div class="run4 c2"><i class="t"><b></b></i><i class="r"><b></b></i><i class="b"><b></b></i><i class="l"><b></b></i></div>
      <div id="nbs">
        <div class="clock hit" data-act="clock"><div class="date"></div><div class="glass"><i class="gsh"></i><i class="gfill"></i><i class="gdk"></i><i class="ghi"></i><i class="gshine"></i></div><i class="frame"></i></div>
        <div class="mp hit" data-act="mp"><div class="art"><div class="ph">${I.note}</div></div>
          <div class="meta"><div class="ti"></div><div class="ar"></div><div class="bar hit" data-act="seek"><i class="tr"></i><i class="fl"></i></div><div class="tm"><span class="a"></span><span class="b"></span></div></div>
          <div class="ctl"><div class="btn hit" data-act="prev">${I.prev}</div><div class="btn big hit" data-act="play"></div><div class="btn hit" data-act="next">${I.next}</div></div></div>
        <div class="lyr st0"><div class="lbox hit" data-act="ly"></div><div class="ltoast"></div><div class="lbtn hit" data-act="lst"><b>Aa</b><span></span></div></div>
      </div>`);
    (document.body || document.documentElement).appendChild(root);
    const q = s => root.querySelector(s);
    el = { stage: q('#nbs'), bgc: q('.bgc'), bgi: q('.bgi'), bgv: q('.bgv'), glp: q('.glp'), clock: q('.clock'), date: q('.date'), glass: q('.glass'), art: q('.art'), ti: q('.ti'), ar: q('.ar'),
      bar: q('.bar'), fl: q('.fl'), tmA: q('.tm .a'), tmB: q('.tm .b'), play: q('[data-act=play]'), lyr: q('.lyr'), lbox: q('.lyr .lbox'), lbtn: q('.lbtn span'), ltoast: q('.ltoast'), mp: q('.mp') };
    fit(); window.addEventListener('resize', () => { fit(); publishSoon(); });
    placeClock(); placeMp(); placeLy(); tickClock(); renderAll();
    setInterval(tickClock, 1000); setInterval(frame, 50); setInterval(publish, 4000); publishSoon();
    send('READY');
  }
  const scale = () => Math.min(innerWidth / 1920, innerHeight / 1080);
  function fit() { el.stage.style.transform = `translate(-50%,-50%) scale(${scale()})`; }

  /* ---------------- clock: move it anywhere, pull an edge to resize, double-click puts it back ---------------- */
  function placeClock() { const c = el.clock, k = S.clk; c.style.left = k.x + 'px'; c.style.top = k.y + 'px'; c.style.width = k.w + 'px'; c.style.height = k.h + 'px'; }
  function tickClock() { const d = new Date(); setClock(d.getHours() + ':' + String(d.getMinutes()).padStart(2, '0')); if (S.date) el.date.textContent = S.date; }
  /* tall rounded digits: condensed font stretched up, corners rounded (blur + threshold), lit and shaded edges */
  function clockMasks(str, ratio) {
    const K = 1.4, H = Math.round(Math.min(620, Math.max(220, S.clk.h)) * K), W = Math.round(H * ratio), F = 300, pad = Math.round(Math.min(W, H) * 0.045);
    const fam = "'Bahnschrift','Segoe UI Variable Display','Segoe UI',sans-serif";
    const m0 = document.createElement('canvas').getContext('2d'); m0.font = `600 ${F}px ${fam}`; try { m0.fontStretch = 'ultra-condensed'; } catch (e) {}
    const mk = () => { const c = document.createElement('canvas'); c.width = W; c.height = H; return c; };
    const a = mk(), ax = a.getContext('2d'); ax.font = m0.font; try { ax.fontStretch = 'ultra-condensed'; } catch (e) {}
    ax.fillStyle = '#fff'; const mt = m0.measureText(str), asc = mt.actualBoundingBoxAscent || F * .72, des = mt.actualBoundingBoxDescent || 0;
    const sy = (H - pad * 2) / (asc + des), sx = (W - pad * 2) / mt.width, thin = Math.min(sx, sy);
    ax.setTransform(sx, 0, 0, sy, pad, pad + asc * sy); ax.fillText(str, 0, 0); ax.setTransform(1, 0, 0, 1, 0, 0);
    const R = Math.max(3, F * 0.034 * thin);
    const b = mk(), bx = b.getContext('2d'); bx.filter = `blur(${R}px)`; bx.drawImage(a, 0, 0); bx.filter = 'none';
    const id = bx.getImageData(0, 0, W, H), d = id.data; for (let k = 3; k < d.length; k += 4) { const v = (d[k] / 255 - .5) * 7 + .5; d[k] = v <= 0 ? 0 : v >= 1 ? 255 : v * 255; } bx.putImageData(id, 0, 0);
    const u = H / 420;
    const edge = (dx, dy, bl, gain) => { const e = mk(), ex = e.getContext('2d'); ex.filter = `blur(${bl}px)`; ex.drawImage(b, dx, dy); ex.filter = 'none';
      const ed = ex.getImageData(0, 0, W, H), q = ed.data; for (let k = 3; k < q.length; k += 4) { const v = (d[k] / 255) * Math.min(1, (1 - q[k] / 255) * gain); q[k - 3] = q[k - 2] = q[k - 1] = 255; q[k] = v * 255; }
      ex.putImageData(ed, 0, 0); return e.toDataURL('image/png'); };
    return { fill: b.toDataURL('image/png'), hi: edge(3.5 * u, 4.2 * u, 3 * u, 3.2), dk: edge(-4.2 * u, -5.6 * u, 4.2 * u, 2.2) };
  }
  let clockStr = '', clockKey = '', clockBusy = false;
  function setClock(str, force) {
    const key = str + '|' + Math.round(S.clk.w) + 'x' + Math.round(S.clk.h); if ((key === clockKey && !force) || clockBusy) return; clockBusy = true;
    const go = () => { const m = clockMasks(str, S.clk.w / S.clk.h); clockStr = str; clockKey = key; clockBusy = false;
      el.glass.querySelectorAll('i').forEach(i => { const u = `url("${i.classList.contains('ghi') ? m.hi : i.classList.contains('gdk') ? m.dk : m.fill}")`; i.style.webkitMaskImage = u; i.style.maskImage = u; }); };
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(go, go); else go();
  }
  let drag = null;
  function zoneAt(x, y) { const r = el.clock.getBoundingClientRect(); if (!r.width) return ''; const fx = (x - r.left) / r.width, fy = (y - r.top) / r.height; let z = '';
    if (fx < .2) z += 'l'; else if (fx > .8) z += 'r'; if (fy < .2) z += 't'; else if (fy > .8) z += 'b'; return z; }
  function showZone(z) { for (const k of 'lrtb') el.clock.classList.toggle('z' + k, z.includes(k)); }
  function clockDown(x, y) { const z = zoneAt(x, y); drag = { z, x0: x, y0: y, r: Object.assign({}, S.clk), moved: false }; el.clock.classList.add('drag'); showZone(z); }
  function clockMove(x, y) {
    const g = drag, s = scale(), dx = (x - g.x0) / s, dy = (y - g.y0) / s, r = g.r, k = S.clk; if (Math.abs(dx) + Math.abs(dy) > 3) g.moved = true;
    if (!g.z) { k.x = Math.max(-r.w * .5, Math.min(1920 - r.w * .5, r.x + dx)); k.y = Math.max(0, Math.min(1080 - r.h * .4, r.y + dy)); }
    if (g.z.includes('r')) k.w = Math.max(160, Math.min(1900, r.w + dx)); if (g.z.includes('l')) { const nw = Math.max(160, Math.min(1900, r.w - dx)); k.x = r.x + (r.w - nw); k.w = nw; }
    if (g.z.includes('b')) k.h = Math.max(90, Math.min(800, r.h + dy)); if (g.z.includes('t')) { const nh = Math.max(90, Math.min(800, r.h - dy)); k.y = r.y + (r.h - nh); k.h = nh; }
    el.clock.style.transform = `translate(${k.x - r.x}px,${k.y - r.y}px) scale(${k.w / r.w},${k.h / r.h})`;   // GPU only while dragging
  }
  function clockUp() { const g = drag; drag = null; el.clock.classList.remove('drag'); showZone(''); el.clock.style.transform = ''; placeClock(); if (!g || !g.moved) return false;
    const k = S.clk; ['x', 'y', 'w', 'h'].forEach(n => k[n] = Math.round(k[n])); send('A|clock|' + [k.x, k.y, k.w, k.h].join(',')); if (g.z) setClock(clockStr, true); resolve('clock'); return true; }

  /* ---------------- background: Windows wallpaper, own photo / video, or the blurred cover when neither is there ---------------- */
  let bgSig = '';
  function renderBg() {
    const F = (S.mode === 2 && S.art) ? '' : S.file;   // cover mode: the album cover; the wallpaper only when the track has no cover
    root.style.setProperty('--acc', S.accent); root.classList.toggle('blur', !!S.blur); root.classList.toggle('glass', !!S.glass); root.classList.toggle('noedge', S.edge === 0); root.classList.toggle('vbg', !!F && S.bgk === 'video');
    const sig = [F, S.bgk, S.mode].join('|'); if (sig === bgSig) { el.bgc.style.backgroundImage = S.art ? `url("${S.art}")` : ''; return; } bgSig = sig;
    const vid = F && S.bgk === 'video', img = F && !vid;
    if (img && el.bgi.getAttribute('src') === F && el.bgi.complete && el.bgi.naturalWidth > 0) { el.bgi.classList.add('on'); el.bgc.classList.remove('on'); }
    else if (img) { if (el.bgi.getAttribute('src') !== F) { el.bgi.classList.remove('on'); el.bgi.onload = () => { el.bgi.classList.add('on'); el.bgc.classList.remove('on'); }; el.bgi.onerror = () => { el.bgi.classList.remove('on'); el.bgc.classList.add('on'); }; el.bgi.src = F; } } else { el.bgi.classList.remove('on'); }
    if (vid) { if (el.bgv.getAttribute('src') !== F) el.bgv.src = F; el.bgv.play().catch(() => {}); el.bgv.classList.add('on'); } else { el.bgv.classList.remove('on'); if (el.bgv.getAttribute('src')) { el.bgv.pause(); el.bgv.removeAttribute('src'); el.bgv.load(); } }
    el.bgc.classList.toggle('on', !F || (img && !(el.bgi.complete && el.bgi.naturalWidth > 0))); el.bgc.style.backgroundImage = S.art ? `url("${S.art}")` : '';
  }
  function renderPlayer() {
    root.classList.toggle('idle', !S.track); root.classList.toggle('paused', !S.playing);
    el.ti.textContent = S.track || ''; el.ar.textContent = [S.artist, S.album].filter(Boolean).join(' — ');
    setH(el.play, S.playing ? I.pause : I.play);
    if (S.art) { el.art.style.backgroundImage = `url("${S.art}")`; el.art.classList.add('has'); } else { el.art.style.backgroundImage = ''; el.art.classList.remove('has'); }
  }
  function renderAll() { renderBg(); renderPlayer(); renderLyrics(true); }

  /* ---------------- lyrics: 8 styles ---------------- */
  let lyrLine = -9, lyrWords = [], lyrChars = [], lyrSty = -1;
  const words = ln => ln.w.map(w => `<span class="w">${esc(w)}</span>`).join(' ');
  const text = ln => ln ? esc(ln.w.join(' ')) : '';
  function lineBuild(st, L, li) {
    const cur = L[li]; let nx = null, nx2 = null; for (let i = li + 1; i < L.length; i++) if (L[i].w.length) { if (!nx) nx = L[i]; else { nx2 = L[i]; break; } }
    let pv = null; for (let i = li - 1; i >= 0; i--) if (L[i].w.length) { pv = L[i]; break; }
    let h = '', swap = false;
    if (st === 0) { h = `<div class="k1">${words(cur)}</div><div class="k2">${text(nx)}</div>`; swap = true; }
    else if (st === 1) { const idx = []; for (let i = li; i >= 0 && idx.length < 4; i--) if (L[i].w.length) idx.unshift(i);
      h = idx.map(i => `<div class="bub${idx.indexOf(i) % 2 ? ' me' : ''}${i === li ? ' new' : ' old'}">${text(L[i])}</div>`).join('') + (nx && nx.t - posNow() > 2500 ? '<div class="dots"><i></i><i></i><i></i></div>' : ''); }
    else if (st === 2) { let n = 0; h = '<div class="wv">' + cur.w.map(w => '<b class="wd">' + Array.from(w).map(c => `<i style="animation-delay:${(n++) * 24}ms">${esc(c)}</i>`).join('') + '</b>').join(' ') + `</div><div class="k2">${text(nx)}</div>`; }
    else if (st === 3) { h = '<div class="tw">' + cur.w.map(w => '<b class="wd">' + Array.from(w).map(c => `<u>${esc(c)}</u>`).join('') + '</b>').join('<u> </u>') + '<span class="caret"></span></div>'; }
    else if (st === 4) { h = `<div class="ne">${text(cur)}</div>`; }
    else if (st === 5) { h = `<div class="ci">${text(cur)}</div><div class="k2">${text(nx)}</div>`; }
    else if (st === 6) { h = `<div class="po">${words(cur)}</div><div class="k2">${text(nx)}</div>`; }
    else { h = `<div class="am">${pv ? `<p>${text(pv)}</p>` : ''}<p class="cur">${words(cur)}</p>${nx ? `<p>${text(nx)}</p>` : ''}${nx2 ? `<p>${text(nx2)}</p>` : ''}</div>`; swap = true; }
    if (st === 7 || st === 1) { lineKeep(st, L, li); return; }
    setH(el.lbox, h); el.lbox.classList.remove('swap'); if (swap) { void el.lbox.offsetWidth; el.lbox.classList.add('swap'); } fitLyr();
    lyrWords = Array.from(el.lbox.querySelectorAll(st === 7 ? '.cur .w' : '.w')); lyrChars = Array.from(el.lbox.querySelectorAll('.tw u'));
  }
  /* shrink the text until it fits the box (long lines no longer run off the screen) */
  function fitLyr() { const b = el.lbox; let z = 1; b.style.setProperty('--fz', 1);
    for (let i = 0; i < 9 && (b.scrollHeight > b.clientHeight + 2 || b.scrollWidth > b.clientWidth + 2); i++) { z -= .08; b.style.setProperty('--fz', z.toFixed(2)); } }
  let keepSig = '', keepIdx = [];
  function lineKeep(st, L, li) {
    const sig = st + '|' + L.length + '|' + (L[0] ? L[0].t : 0);
    if (st === 7) {   /* apple music: every line of the song in one list that slides */
      if (keepSig !== sig) { keepSig = sig; keepIdx = []; let h = '<div class="am">'; L.forEach((ln, i) => { if (ln.w.length) { keepIdx.push(i); h += `<p data-i="${i}">${words(ln)}</p>`; } }); setH(el.lbox, h + '</div>'); el.lbox.style.setProperty('--fz', 1); }
      const am = el.lbox.querySelector('.am'); if (!am) return; const ps = Array.from(am.children); const k = keepIdx.indexOf(li);
      ps.forEach((p, i) => { p.classList.toggle('cur', i === k); p.classList.toggle('far', Math.abs(i - k) > 3); });
      const cur = ps[k]; if (cur) am.style.transform = `translateY(${Math.round(el.lbox.clientHeight * .38 - cur.offsetTop)}px)`;
      lyrWords = cur ? Array.from(cur.querySelectorAll('.w')) : []; lyrChars = []; return; }
    /* messages: lines alternate between me and the other person.
       my line is typed into the input bar while it is sung and sent when the next line starts;
       the other person "types" (three dots) and their bubble pops in, words lighting up as they are sung */
    if (keepSig !== sig || !el.lbox.querySelector('.chat')) { keepSig = sig; keepIdx = []; msgLast = '';
      setH(el.lbox, `<div class="fx"></div><div class="chat"></div><div class="inp"><div class="fld ph">iMessage</div><div class="snd"><svg viewBox="0 0 24 24"><path d="M12 4l7 7-1.4 1.4L13 7.8V20h-2V7.8l-4.6 4.6L5 11z"/></svg></div></div>`); }
    if (keepIdx.length && keepIdx[keepIdx.length - 1] === li) return;
    if (keepIdx.length && keepIdx[keepIdx.length - 1] > li) { el.lbox.querySelector('.chat').textContent = ''; keepIdx = []; }   // seek backwards
    const chat = el.lbox.querySelector('.chat'), inp = el.lbox.querySelector('.inp');
    const prev = keepIdx.length ? keepIdx[keepIdx.length - 1] : -1;
    clearTimeout(msgT); chat.querySelectorAll('.dots').forEach(e => e.remove());
    const flip = msgFlip(chat);
    if (prev >= 0 && msgMine(L, prev)) {   // send my line that was being typed
      chat.querySelectorAll('.read').forEach(e => e.remove());
      const b = msgBubble(L[prev].w.join(' '), true, prev); b.classList.add('sent'); chat.appendChild(b);
      const rd = document.createElement('div'); rd.className = 'read'; rd.textContent = 'Delivered'; chat.appendChild(rd);
      inp.classList.remove('go'); void inp.offsetWidth; inp.classList.add('go'); msgEffect(L[prev].w.join(' '));
    }
    msgType(0, null);
    if (!msgMine(L, li)) {   // the other person: typing dots, then the bubble
      const rd = chat.querySelector('.read'); if (rd) { rd.textContent = 'Read'; rd.classList.add('rd'); }
      const d = document.createElement('div'); d.className = 'dots'; d.innerHTML = TTP ? TTP.createHTML('<i></i><i></i><i></i>') : '<i></i><i></i><i></i>'; chat.appendChild(d);
      const nx = L.slice(li + 1).find(x => x.w.length), wait = Math.max(250, Math.min(700, ((nx ? nx.t : L[li].t + 3000) - L[li].t) * .18));
      const me = li; msgT = setTimeout(() => { if (lyrLine !== me) return; const fl = msgFlip(chat); d.remove();
        const b = msgBubble(L[me].w.join(' '), false, me); b.classList.add('recv'); chat.appendChild(b); fl();
        lyrWords = Array.from(b.querySelectorAll('.w')); msgEffect(L[me].w.join(' ')); msgTrim(chat); }, wait);
    }
    keepIdx.push(li); msgTrim(chat); flip(); lyrWords = []; lyrChars = []; el.lbox.style.setProperty('--fz', 1);
  }
  let msgLast = '', msgT = 0;
  /* who sings this line: lines alternate, me first */
  const msgMine = (L, i) => { let n = 0; for (let k = 0; k < i; k++) if (L[k].w.length) n++; return n % 2 === 0; };
  /* the input bar shows my words as they are sung, each new word popping in, with a blinking caret */
  function msgType(f, ln) { const fld = el.lbox.querySelector('.inp .fld'), inp = el.lbox.querySelector('.inp'); if (!fld) return;
    const n = ln ? Math.min(ln.w.length, Math.floor(f * ln.w.length) + 1) : 0, t = !ln || f <= 0 ? '' : ln.w.slice(0, n).join(' '); if (t === msgLast) return;
    const grow = msgLast && t.startsWith(msgLast) && fld.querySelector('.cur'); const add = grow ? t.slice(msgLast.length) : ''; msgLast = t;
    if (!t) { fld.classList.add('ph'); setH(fld, 'iMessage'); inp.classList.remove('typing'); return; }
    fld.classList.remove('ph'); inp.classList.add('typing');
    if (grow) { const sp = document.createElement('span'); sp.className = 'nw'; sp.textContent = add; fld.insertBefore(sp, fld.querySelector('.cur')); }
    else setH(fld, `<span>${esc(t)}</span><i class="cur"></i>`);
    fld.scrollLeft = fld.scrollWidth; }
  /* keep at most 4 messages; the oldest floats away */
  function msgTrim(chat) { const all = chat.querySelectorAll('.bub:not(.gone)'); all.forEach((e, i) => e.classList.toggle('old', i < all.length - 1));
    if (all.length > 4) { const g = all[0]; g.classList.add('gone'); setTimeout(() => g.remove(), 420); } }
  /* smooth shift of the earlier messages when a new one arrives */
  function msgFlip(chat) { const ks = Array.from(chat.children), y0 = ks.map(k => k.getBoundingClientRect().top);
    return () => ks.forEach((k, i) => { if (!k.isConnected) return; const dy = y0[i] - k.getBoundingClientRect().top; if (Math.abs(dy) < 1) return;
      k.animate([{ transform: `translateY(${dy}px)` }, { transform: 'none' }], { duration: 420, easing: 'cubic-bezier(.2,1.1,.3,1)', composite: 'add' }); }); }
  /* places: anything about a location is shared as a map card */
  const PLACE_RE = /\b(location|locations|address|gps|coordinates|map|maps|outside|pull(?:in'?|ing)? up|on my way|omw|i'?m here|come over|come through|slide through|home|house|crib|my place|your place|downtown|uptown|midtown|street|streets|st\.|avenue|ave|boulevard|blvd|road|highway|freeway|block|hood|city|town|village|country|state|coast|east side|west side|north side|south side|beach|club|airport|station|hotel|motel|apartment|corner|lobby|parking lot|neighborhood|zip code|area code|where (?:you|u) at|where are you|meet me|i'?ll be there|over there|across the|in the city|international|overseas|abroad|flight|landed|улиц\w*|город\w*|адрес\w*|район\w*|дом[ау]?|домой|подъезд\w*|локаци\w*|геолокаци\w*|на районе|приезжай|подъеду|я тут|я здесь|жду тебя у|возле)\b/i;
  const PLACES = ['London','Paris','Berlin','Rome','Madrid','Barcelona','Lisbon','Amsterdam','Prague','Vienna','Warsaw','Kyiv','Kiev','Moscow','Москва','Москве','Москву','Питер','Петербург','Санкт-Петербург','Казань','Сочи','Новосибирск','Екатеринбург','Минск','Алматы','Ташкент','Tbilisi','Тбилиси','Istanbul','Стамбул','Dubai','Дубай','Tokyo','Токио','Seoul','Beijing','Shanghai','Hong Kong','Bangkok','Bali','Singapore','Sydney','Melbourne','New York','NYC','Brooklyn','Bronx','Harlem','Queens','Manhattan','LA','L.A.','Los Angeles','Hollywood','Compton','Malibu','Vegas','Las Vegas','Miami','Atlanta','ATL','Houston','Dallas','Texas','Chicago','Detroit','Memphis','Nashville','New Orleans','Philly','Philadelphia','Boston','Seattle','Oakland','San Francisco','Bay Area','Toronto','the 6','Vancouver','Montreal','Mexico','Rio','Brazil','Paris','Ibiza','Cali','California','Florida','Jamaica','Hawaii','Tokyo','Africa','Lagos','Cairo','Europe','Asia','America','England','UK','France','Spain','Italy','Germany','Russia','Россия','России','Ukraine','Japan','China','Korea','India','Canada','Australia','Brazil','Argentina','Colombia','Medellin','Cuba','Havana','Paris','Monaco','Milan','Venice','Florence','Athens','Dublin','Scotland','Ireland','Berlin','Москва'];
  const PLACE_LIST_RE = new RegExp('(^|[^\\p{L}])(' + [...new Set(PLACES)].sort((a, b) => b.length - a.length).map(x => x.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|') + ')(?![\\p{L}])', 'u');
  function msgPlace(t) { const m = t.match(PLACE_LIST_RE); if (m) return m[2]; return PLACE_RE.test(t) ? '' : null; }
  function msgBubble(t, mine, li) { const b = document.createElement('div'); const pl = msgPlace(t);
    if (pl !== null) { b.className = 'bub loc' + (mine ? '' : ' them');
      setH(b, `<div class="map"><div class="mp2"></div><i class="pin"></i></div><div class="lt"><small>📍 ${mine ? 'My Location' : 'Shared Location'}</small><b>${esc(pl || 'Current Location')}</b>${esc(t)}</div>`); }
    else if (mine) { b.className = 'bub'; b.textContent = t; }
    else { b.className = 'bub them'; setH(b, t.split(' ').map(w => `<span class="w">${esc(w)}</span>`).join(' ')); }
    /* a tapback now and then (the same lines every time, so it does not flicker on a rebuild) */
    if (li % 5 === 3) { const tb = document.createElement('div'); tb.className = 'tb'; tb.textContent = ['❤️', '😂', '‼️', '👍', '🔥'][(li >> 1) % 5]; tb.style.animationDelay = '.7s'; b.appendChild(tb); }
    return b; }
  /* screen effects, like iMessage: hearts, fire, money, confetti */
  const FX = [[/\b(love|lovin'?|heart|kiss|baby|babe|люблю|любовь|сердце|целую)\b/i, ['❤️', '💖', '💕']], [/\b(fire|lit|hot|burn|flame|огонь|горит|жара)\b/i, ['🔥', '🔥', '✨']],
    [/\b(money|cash|rich|bands|racks|bag|dollars?|деньги|бабки|кэш)\b/i, ['💸', '💵', '💰']], [/\b(party|celebrate|birthday|dance|night|tonight|туса|праздник|танцуй)\b/i, ['🎉', '✨', '🎊']],
    [/\b(cry|tears|rain|sad|alone|плачу|слёзы|слезы|дождь|один)\b/i, ['💧', '💧', '🌧️']], [/\b(star|stars|sky|moon|sun|звёзды|звезды|небо|луна)\b/i, ['⭐', '🌙', '✨']]];
  function msgEffect(t) { const fx = el.lbox.querySelector('.fx'); if (!fx || document.hidden) return; const hit = FX.find(([re]) => re.test(t)); if (!hit) return;
    for (let i = 0; i < 9; i++) { const e = document.createElement('i'); e.textContent = hit[1][i % hit[1].length];
      e.style.left = (8 + Math.random() * 84) + '%'; e.style.setProperty('--dx', ((Math.random() - .5) * 160) + 'px'); e.style.setProperty('--rt', ((Math.random() - .5) * 70) + 'deg');
      e.style.animationDelay = (i * 90) + 'ms'; e.style.fontSize = (30 + Math.random() * 22) + 'px'; fx.appendChild(e); setTimeout(() => e.remove(), 3000 + i * 90); } }
  function renderLyrics(force) {
    const L = S.lyrics, ms = posNow(), st = LSTY[((S.lst | 0) % LSTY.length + LSTY.length) % LSTY.length];
    if (st !== lyrSty) { lyrSty = st; keepSig = ''; setH(el.lbox, ''); el.lyr.classList.remove('st0', 'st1', 'st2', 'st3', 'st4', 'st5', 'st6', 'st7'); el.lyr.classList.add('st' + st); el.lbtn.textContent = LSTYLES[LSTY.indexOf(st)]; force = true; }
    if (!L.length) { const mel = S.track && S.lyrState === 3; const key = mel ? -3 : -2; if (force || lyrLine !== key) { lyrLine = key; lyrWords = []; lyrChars = []; setH(el.lbox, mel ? `<span class="mel">${I.note}</span>` : ''); } return; }
    let li = -1; for (let i = 0; i < L.length; i++) { if (L[i].t <= ms) li = i; else break; }
    while (li >= 0 && !L[li].w.length) li--;
    if (li !== lyrLine || force) { lyrLine = li; if (li >= 0) lineBuild(st, L, li); else { setH(el.lbox, ''); lyrWords = []; lyrChars = []; } }
    if (li < 0) return;
    const ln = L[li]; let nt = ln.t + ln.w.length * 900 + 600; for (let i = li + 1; i < L.length; i++) { nt = L[i].t; break; }
    const dur = Math.min(Math.max(nt - ln.t - 250, 300), ln.w.length * 900 + 600), f = Math.max(0, Math.min(1, (ms - ln.t) / dur));
    if (st === 1) msgType(f, msgMine(L, li) ? ln : null);
    if (lyrWords.length) { const wi = Math.floor(f * lyrWords.length); lyrWords.forEach((w, i) => { const on = i <= wi; if (on !== w.classList.contains('on')) w.classList.toggle('on', on); }); }
    if (lyrChars.length) { const ci = Math.ceil(f * lyrChars.length); lyrChars.forEach((c, i) => { const on = i < ci; if (on !== c.classList.contains('on')) c.classList.toggle('on', on); }); }
  }
  let toastT = 0;
  function styleToast() { el.ltoast.textContent = LSTYLES[((S.lst | 0) % LSTY.length + LSTY.length) % LSTY.length]; el.ltoast.classList.add('on'); clearTimeout(toastT); toastT = setTimeout(() => el.ltoast.classList.remove('on'), 1400); }

  /* ---------------- player and lyrics placement; whatever the player lands on moves out of its way ---------------- */
  function placeMp() { el.mp.style.left = S.mp.x + 'px'; el.mp.style.top = S.mp.y + 'px'; }
  function placeLy() { S.ly.x = Math.max(0, Math.min(1920 - 640, S.ly.x)); S.ly.y = Math.max(0, Math.min(1080 - 560, S.ly.y)); el.lyr.style.left = S.ly.x + 'px'; el.lyr.style.top = S.ly.y + 'px'; }
  let ldrag = null;
  function lyDown(x, y) { ldrag = { x0: x, y0: y, r: Object.assign({}, S.ly), moved: false }; el.lyr.classList.add('drag'); }
  function lyMove(x, y) { const s = scale(), dx = (x - ldrag.x0) / s, dy = (y - ldrag.y0) / s; if (Math.abs(dx) + Math.abs(dy) > 3) ldrag.moved = true;
    S.ly.x = Math.max(0, Math.min(1920 - 640, ldrag.r.x + dx)); S.ly.y = Math.max(0, Math.min(1080 - 560, ldrag.r.y + dy)); el.lyr.style.transform = `translate(${S.ly.x - ldrag.r.x}px,${S.ly.y - ldrag.r.y}px)`; }
  function lyUp() { const g = ldrag; ldrag = null; el.lyr.classList.remove('drag'); el.lyr.style.transform = ''; S.ly.x = Math.round(S.ly.x); S.ly.y = Math.round(S.ly.y); placeLy(); if (!g || !g.moved) return false;
    send('A|ly|' + [S.ly.x, S.ly.y].join(',')); resolve('ly'); return true; }
  const boxOf = { mp: () => ({ x: S.mp.x, y: S.mp.y, w: el.mp.offsetWidth || 410, h: el.mp.offsetHeight || 630 }), clock: () => ({ x: S.clk.x, y: S.clk.y - 30, w: S.clk.w, h: S.clk.h + 30 }), ly: () => ({ x: S.ly.x, y: S.ly.y, w: 640, h: 560 }) };
  const overlap = (a, b, m = 16) => a.x < b.x + b.w + m && b.x < a.x + a.w + m && a.y < b.y + b.h + m && b.y < a.y + a.h + m;
  function freeSpot(r, avoid) { let best = null, bd = 1e18;
    for (let y = 8; y <= 1080 - r.h - 8; y += 16) for (let x = 8; x <= 1920 - r.w - 8; x += 16) { const c = { x, y, w: r.w, h: r.h }; if (avoid.some(a => overlap(c, a))) continue; const d = (x - r.x) ** 2 + (y - r.y) ** 2; if (d < bd) { bd = d; best = c; } }
    return best; }
  function bounce(el2) { el2.classList.add('anim'); setTimeout(() => el2.classList.remove('anim'), 560); }
  function resolve(mover) {
    const fixed = [boxOf[mover]()];
    for (const key of ['clock', 'ly', 'mp']) { if (key === mover) continue; const r = boxOf[key](); const others = fixed.concat(['clock', 'ly', 'mp'].filter(k => k !== key && k !== mover).map(k => boxOf[k]()));
      if (!others.some(o => overlap(r, o))) { fixed.push(r); continue; }
      const sp = freeSpot(r, others); if (!sp) { fixed.push(r); continue; }
      if (key === 'clock') { S.clk.x = sp.x; S.clk.y = sp.y + 30; bounce(el.clock); placeClock(); send('A|clock|' + [S.clk.x, S.clk.y, S.clk.w, S.clk.h].map(Math.round).join(',')); }
      else if (key === 'ly') { S.ly = { x: sp.x, y: sp.y }; bounce(el.lyr); placeLy(); send('A|ly|' + [sp.x, sp.y].join(',')); }
      else { S.mp = { x: sp.x, y: sp.y }; bounce(el.mp); placeMp(); send('A|mp|' + [sp.x, sp.y].join(',')); }
      fixed.push(boxOf[key]()); }
    publishSoon();
  }
  let mdrag = null;
  function mpDown(x, y) { mdrag = { x0: x, y0: y, r: Object.assign({}, S.mp), moved: false }; el.mp.classList.add('drag'); }
  function mpMove(x, y) { const s = scale(), dx = (x - mdrag.x0) / s, dy = (y - mdrag.y0) / s; if (Math.abs(dx) + Math.abs(dy) > 3) mdrag.moved = true;
    const w = el.mp.offsetWidth, h = el.mp.offsetHeight; S.mp.x = Math.max(0, Math.min(1920 - w, mdrag.r.x + dx)); S.mp.y = Math.max(0, Math.min(1080 - h, mdrag.r.y + dy));
    el.mp.style.transform = `translate(${S.mp.x - mdrag.r.x}px,${S.mp.y - mdrag.r.y}px)`; }
  function mpUp() { const g = mdrag; mdrag = null; el.mp.classList.remove('drag'); el.mp.style.transform = ''; S.mp.x = Math.round(S.mp.x); S.mp.y = Math.round(S.mp.y); placeMp(); if (!g || !g.moved) return false;
    send('A|mp|' + [S.mp.x, S.mp.y].join(',')); resolve('mp'); return true; }
  let lastF = '';
  function frame() {
    if (!root || !S.vis) return;
    renderLyrics(false);
    const f = S.dur > 0 ? posNow() / S.dur : 0, fs = f.toFixed(3); if (fs !== lastF) { lastF = fs; el.fl.style.transform = `scaleX(${fs})`; }
    const a = fmt(posNow()), b = S.dur > 0 ? fmt(S.dur) : ''; if (el.tmA.textContent !== a) el.tmA.textContent = a; if (el.tmB.textContent !== b) el.tmB.textContent = b;
  }

  /* ---------------- desktop mouse from the host ---------------- */
  const dpr = () => window.devicePixelRatio || 1;
  let hot = null, downEl = null, lastClick = { el: null, t: 0 };
  function hitAt(x, y) { if (x < 0) return null; const e = document.elementFromPoint(x, y); const h = e && e.closest ? e.closest('.hit') : null; if (h && h.closest('.mp') && root.classList.contains('idle')) return null; return h; }
  function setPointer(x, y) { const e = hitAt(x, y); if (e !== hot) { hot && hot.classList.remove('hv'); hot = e; hot && hot.classList.add('hv'); }
    if (!drag) showZone(hot === el.clock ? zoneAt(x, y) : ''); }
  function click(e, dbl, x) {
    const a = e.dataset.act;
    if (a === 'play') { S.playing = !S.playing; S.pos = posNow(); S.posAt = now(); renderPlayer(); send('A|play'); }
    else if (a === 'prev' || a === 'next') send('A|' + a);
    else if (a === 'seek') { const r = e.getBoundingClientRect(); const f = Math.min(1, Math.max(0, (x - r.left) / r.width)); const ms = Math.round(f * S.dur); S.pos = ms; S.posAt = now(); send('A|seek|' + ms); }
    else if (a === 'lst') { S.lst = ((S.lst | 0) + 1) % LSTYLES.length; send('A|lyrstyle|' + S.lst); renderLyrics(true); styleToast(); }
    else if (a === 'mp' && dbl) { S.mp = Object.assign({}, MP_DEF); bounce(el.mp); placeMp(); send('A|mp|0,0'); resolve('mp'); }
    else if (a === 'clock' && dbl) { S.clk = Object.assign({}, CLK_DEF); placeClock(); setClock(clockStr, true); send('A|clock|0,0,0,0'); publishSoon(); }
  }
  function input(type, x, y, d) {
    x /= dpr(); y /= dpr();
    if (type === 'move') { if (drag) { clockMove(x, y); return; } if (mdrag) { mpMove(x, y); return; } if (ldrag) { lyMove(x, y); return; } setPointer(x, y); return; }
    if (type === 'leave') { setPointer(-1, -1); return; }
    const e = hitAt(x, y);
    if (type === 'down') { if (e === el.clock) clockDown(x, y); else if (e === el.mp) mpDown(x, y); else if (e === el.lbox) lyDown(x, y); downEl = e; e && e.classList.add('dn'); return; }
    if (type === 'up') { if ((drag && clockUp()) || (mdrag && mpUp()) || (ldrag && lyUp())) { downEl && downEl.classList.remove('dn'); downEl = null; return; }
      downEl && downEl.classList.remove('dn'); if (e && e === downEl) { const t = now(), dbl = lastClick.el === e && t - lastClick.t < 450; lastClick = { el: dbl ? null : e, t }; click(e, dbl, x); } downEl = null; return; }
  }
  /* clickable rectangles for the host's mouse hook */
  let pubT = 0;
  function publishSoon() { if (pubT) return; pubT = setTimeout(publish, 120); }
  function publish() {
    pubT = 0; if (!root) return; const k = dpr(), out = [], idle = root.classList.contains('idle');
    root.querySelectorAll('.hit').forEach(e => { if (idle && e.closest('.mp')) return; if (e === el.lbox && !el.lbox.textContent.trim()) return; const r = e.getBoundingClientRect(); if (r.width < 2 || r.height < 2) return; out.push([Math.round(r.left * k), Math.round(r.top * k), Math.round(r.width * k), Math.round(r.height * k)].join(',')); });
    const r = el.stage.querySelector('.mp').getBoundingClientRect(); out.push('W' + [Math.round(r.left * k), Math.round(r.top * k), Math.round(r.width * k), Math.round(r.height * k)].join(','));
    send('R|' + out.join(';'));
  }

  /* ---------------- messages from CapyOS ---------------- */
  function onMsg(m) {
    if (!m || typeof m !== 'object') return;
    if (window.__nbRec && !m.rec && m.type !== 'in' && m.type !== 'vis') return;   // site recordings: only the scripted song
    switch (m.type) {
      case 'state': {
        if (Array.isArray(m.clock) && m.clock.length === 4 && !drag && m.clock[2] > 0) { const [x, y, w, h] = m.clock; if (x !== S.clk.x || y !== S.clk.y || w !== S.clk.w || h !== S.clk.h) { S.clk = { x, y, w, h }; root && (placeClock(), clockStr && setClock(clockStr, true), publishSoon()); } }
        const trackChanged = (m.track !== undefined && m.track !== S.track) || (m.artist !== undefined && m.artist !== S.artist);
        for (const k of ['track', 'artist', 'album', 'playing', 'dur', 'accent', 'mode', 'file', 'bgk', 'glass', 'edge', 'date']) if (m[k] !== undefined) S[k] = m[k];
        if (m.blur !== undefined) S.blur = !!m.blur; if (m.art !== undefined) S.art = m.art;
        if (m.lst !== undefined && !(root && root.__lstLocal && now() - root.__lstLocal < 1500)) S.lst = m.lst | 0;
        if (Array.isArray(m.mp) && !mdrag) { const v = m.mp[0] || m.mp[1] ? { x: m.mp[0], y: m.mp[1] } : Object.assign({}, MP_DEF); if (v.x !== S.mp.x || v.y !== S.mp.y) { S.mp = v; root && placeMp(); } }
        if (Array.isArray(m.ly) && !ldrag) { const v = m.ly[0] || m.ly[1] ? { x: m.ly[0], y: m.ly[1] } : Object.assign({}, LY_DEF); if (v.x !== S.ly.x || v.y !== S.ly.y) { S.ly = v; root && placeLy(); } }
        if (m.pos !== undefined) { S.pos = m.pos; S.posAt = now(); }
        if (trackChanged) { S.lyrics = []; S.lyrState = 1; }
        if (!root) return; renderBg(); renderPlayer(); renderLyrics(trackChanged); if (m.date) el.date.textContent = m.date; publishSoon(); break; }
      case 'lyrics': S.lyrics = m.lines || []; S.lyrState = m.state || 0; root && renderLyrics(true); break;
      case 'pk': el.glp && (el.glp.style.opacity = Math.min(1, (+m.v) * 1.4).toFixed(2)); break;
      case 'vis': S.vis = !!m.on; root && root.classList.toggle('hid', !S.vis); if (el.bgv) { if (S.vis && el.bgv.classList.contains('on')) el.bgv.play().catch(() => {}); else el.bgv.pause(); } break;
      case 'in': input(m.k, m.x, m.y, m.d); break;
    }
  }
  if (host) host.addEventListener('message', e => onMsg(e.data));
  window.__nbIn = onMsg;
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', build); else build();
})();
