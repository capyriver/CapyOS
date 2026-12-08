import sys
p = sys.argv[1]; s = open(p, encoding='utf-8').read()
def ed(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:70]); s = s.replace(a, b, 1)
# 1. the YouTube page around the video is not laid out at all (it was only made invisible, so the browser kept laying out thousands of nodes)
ed("  #masthead-container,ytd-popup-container,tp-yt-iron-overlay-backdrop,ytd-consent-bump-v2-lightbox,ytd-miniplayer{display:none!important}",
   "  #masthead-container,ytd-popup-container,tp-yt-iron-overlay-backdrop,ytd-consent-bump-v2-lightbox,ytd-miniplayer{display:none!important}\n"
   "  #secondary,#below,#comments,ytd-comments,#related,#chat,#chat-container,ytd-watch-metadata,#guide,tp-yt-app-drawer,ytd-mini-guide-renderer,#panels,ytd-engagement-panel-section-list-renderer,#frosted-glass,ytd-merch-shelf-renderer{display:none!important}\n"
   "  .ytp-chrome-bottom,.ytp-chrome-top,.ytp-gradient-bottom,.ytp-gradient-top,.ytp-ce-element,.ytp-paid-content-overlay,.ytp-spinner,.ytp-cards-teaser,.ytp-iv-video-content,.annotation{display:none!important}")
# 2. our layer is isolated from the page: its changes never re-layout YouTube and the other way round
ed("  #nbx{position:fixed;inset:0;z-index:2147483646;overflow:hidden;pointer-events:none;color:#fff;",
   "  #nbx{position:fixed;inset:0;z-index:2147483646;overflow:hidden;pointer-events:none;color:#fff;contain:strict;")
# 3. background only when something it shows changed
ed("  function renderBg() { ST.bg++;",
   "  let bgSig = '';\n  function renderBg() { const sig = [S.art, S.mode, S.file, S.video, S.vurl, ytBad, onYT].join('|'); if (sig === bgSig) { ST.bgSkip++; root.style.setProperty('--acc', S.accent); return; } bgSig = sig; ST.bg++;")
# melody sign check only while the sign is showing
ed("  function melCheck() { if (!el.lyr || !el.clock) return; const m = el.lyr.querySelector('.mel');",
   "  function melCheck() { if (!el.lyr || !el.clock || lyrLine !== -3) { el.lyr && el.lyr.classList.remove('underclk'); return; } const m = el.lyr.querySelector('.mel');")
ed("  setInterval(melCheck, 400);", "  setInterval(melCheck, 900);")
# clickable areas: re-sent after interactions (publishSoon) and every 4 s, not every 1.5 s
ed("  setInterval(publish, 1500);", "  setInterval(publish, 4000);")
open(p, 'w', encoding='utf-8').write(s); print('ok')
