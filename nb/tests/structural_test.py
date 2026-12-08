# NotchBar 3.13 structural checks (source-level; they do not exercise Win32 behaviour).
# Run from the project root:  python tests/structural_test.py
from pathlib import Path
src = Path('src')
w = (src / 'wall.inc').read_text(encoding='utf-8')
q1 = (src / 'q1.c').read_text(encoding='utf-8')
q3 = (src / 'q3.c').read_text(encoding='utf-8')
q6 = (src / 'q6.c').read_text(encoding='utf-8')
q7 = (src / 'q7.c').read_text(encoding='utf-8')
mb = (src / 'media_bridge.inc').read_text(encoding='utf-8')
cw = (src / 'clip_web.inc').read_text(encoding='utf-8')
q3b = (src / 'q3b.c').read_text(encoding='utf-8')
pp = (src / 'platform_player.inc').read_text(encoding='utf-8')
rc = (src / 'res.rc').read_text(encoding='utf-8')
ps = Path('media-session.ps1').read_text(encoding='utf-8')

# main.c is generated from the parts (build.sh does it)
parts = ['q1.c', 'q2.c', 'q3.c', 'q3b.c', 'q4.c', 'q5.c', 'q6.c', 'q6b.c', 'q7.c', 'q8.c']
if (src / 'main.c').exists():
    assert b''.join((src / p).read_bytes() for p in parts) == (src / 'main.c').read_bytes(), 'main.c is stale: run build.sh'

# desktop scene never touches the real wallpaper; online clip search never resumes silently
assert 'SPI_SETDESKWALLPAPER' not in w and 'SPI_GETDESKWALLPAPER' in w
assert 'rd_dw(k,L"WallMode",2)' in w   # default background: the track's music video
# scene parts from the reference video
for f in ('st_draw_clock', 'st_draw_list', 'st_draw_lyrics', 'st_draw_carousel', 'st_draw_player', 'st_glow', 'st_warp', 'st_blend'):
    assert 'static void ' + f in w, f
assert 'WH_MOUSE_LL' in w and 'st_hit_screen' in w            # clicks/wheel on the desktop itself
assert 'lrclib.net' in w and 'api.deezer.com' in w            # synced lyrics, albums and top songs
assert 'if(gSt.covered){ Sleep(120)' in w                     # decoder pauses under maximized windows
assert '410 RCDATA "fonts/SixCaps.ttf"' in rc and '411 RCDATA "fonts/Caprasimo-Regular.ttf"' in rc
assert all((src / 'fonts' / n).is_file() for n in ('SixCaps.ttf', 'Caprasimo-Regular.ttf', 'OFL-SixCaps.txt', 'OFL-Caprasimo.txt'))
# playback position from the Windows media session
assert 'GetTimelineProperties' in ps and 'media_split(' in mb
# playback control through the session (works for any player, including a YouTube Music tab/app)
for c in ('TrySkipNextAsync','TrySkipPreviousAsync','TryTogglePlayPauseAsync','TryChangeShuffleActiveAsync','TryChangeAutoRepeatModeAsync','TryChangePlaybackPositionAsync'):
    assert c in ps, c
assert 'OpenStandardInput' in ps and 'ReadLineAsync()' not in ps  # ReadLineAsync blocks in PowerShell 5.1
assert "notlike '*msedgewebview2*'" in ps                          # NotchBar's own clip view is never "the player"
assert 'gMediaIn=iwr' in mb and 'static void music_cmd' in (src / 'q3.c').read_text(encoding='utf-8')
assert 'PM_AUTO' in pp and 'media_pick_send' in pp and 'platform_auto' in pp
# music video: found on YouTube, played muted in an invisible WebView2, frames drawn by the scene
assert '#include "clip_web.inc"' in w and 'CreateCoreWebView2EnvironmentWithOptions' in cw
assert '--mute-audio' in cw and 'HardwareMediaKeyHandling' in cw and 'MediaSessionService' in cw
assert 'MUSIC_VIDEO_TYPE_OMV' in cw and 'ytm_omv' in cw and 'clip_sync' in cw   # only the official video, from the YouTube Music catalogue
assert (src / 'webview2' / 'WebView2.h').is_file() and (src / 'webview2' / 'LICENSE-WebView2-SDK.txt').is_file()
# lyrics fallbacks; working search/translate fallbacks
assert 'plainLyrics' in w and 'st_lyrics_plain' in w and '/api/search?q=' in w
assert 'music_deezer' in q3b and 'parse_bing' in q3b
assert 'JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE' in mb
# island display mode, saved and applied to drawing, geometry and the glass mask
assert 'static int gIslandMode;' in q1
assert 'wr_dw(k,L"IslandMode",gIslandMode)' in q3 and 'gIslandMode=rd_dw(k,L"IslandMode",0)&1' in q3
assert 'if(gIslandMode) return rr_path(x,y,w,h,r);' in q6
assert 'float g=gIslandMode?10.0f:0;' in q7 and 'static void island_set(int m)' in q7
# settings tab with three interface languages
assert 'T_SET, NT' in q1 and 'static void tab_set(void)' in q6 and 'case T_SET: tab_set(); break;' in q7
assert 'ID_SET_LANG0' in q7 and 'gUiLang=id-ID_SET_LANG0' in q7
assert '{L"Settings",L"Настройки",L"设置"}' in q1
# web desktop scene: HTML/CSS page in WebView2 on the desktop layer (native video, CSS 3D, effects)
ws = (src / 'webstage.inc').read_text(encoding='utf-8')
js = (src / 'stage' / 'stage.js').read_text(encoding='utf-8')
assert '#include "webstage.inc"' in w and '420 RCDATA "stage/stage.js"' in rc
assert 'ws_available' in ws and 'WM_WSFAIL' in (src / 'q8.c').read_text(encoding='utf-8')   # falls back to the GDI scene
assert '(gWallRaised&&!web)' in w                                    # WebView2 does not render inside layered windows
assert 'trustedTypes.createPolicy' in js and 'innerHTML' not in js.replace("e.innerHTML = TTP", "")
assert 'setPlaybackQualityRange' in js and 'loadVideoById' in js     # best available quality, no page reloads per track
assert 'perspective' in js and 'rotateY(-24deg)' in js and 'nbspin' in js and 'nbpop' in js
assert "data-act=\"card\"" in js and 'playalbum' in js and 'playtrack' in js and 'inCarNow' in js
assert 'ws_hit' in w and 'PostWebMessageAsJson' in ws
# 3.11-3.13: no ads in the clip view, hardware-decodable video, glass clock
ws = (src / 'webstage.inc').read_text(encoding='utf-8'); js = (src / 'stage' / 'stage.js').read_text(encoding='utf-8')
assert 'WS_ADBLOCK' in ws and 'doubleclick.net' in ws and 'adPlacements' in js and 'playerAds' in js
assert 'av01' in js and 'isTypeSupported' in js                       # AV1 off: VP9/H.264 decode on the GPU
assert 'CLK_DEF' in js and 'clockDown' in js and 'clockMove' in js and "send('A|clock|'" in js   # movable, stretchable clock
assert 'L"clock"' in ws and 'StageClockW' in w                         # its place is remembered
assert 'ghi' in js and 'gdk' in js and 'backdrop-filter' in js and 'pickQuality' in js   # iPhone-style glass clock
assert 'showMel' in js and 'class="mel"' in js                         # melody sign where there are no words
assert 'new MutationObserver((_, o)' in js                               # early style waits for the root element (it used to kill the scene)
# double-click plays the track in the YouTube Music app (no plain browser tab)
assert 'chrome_proxy.exe' in ws and 'cinhimbnkkaeohfgghhklpknlkffjgod' in ws and 'ytm_handoff' in ws
assert "'PAUSE'" in ps
assert 'spotify_track_id' in ws and 'musicbrainz.org' in ws and 'spotify:track:%ls' in ws   # Spotify: the exact track, in the app
assert 'MUSIC_VIDEO_TYPE_ATV' in ws and 'spotify_restore' in ws                          # YouTube Music: the song itself; apps stay in the background
assert 'class="menu"' in js and "'A|svc|'" in js and "'A|pick|'" in js and 'static void ws_svc(' in ws and 'class="svcs"' not in js   # services live in the "..." menu, not the dock
assert "data-act=\"panels\"" in js and 'data-act="lyrics"' not in js and "data-act=\"covers\"" in js   # one panels button; covers open with a click
sp = (src / 'spotify_api.inc').read_text(encoding='utf-8')
assert 'code_challenge_method=S256' in sp and '/v1/me/player/play' in sp and 'CryptProtectData' in sp and '127.0.0.1:8721/callback' in sp   # Spotify player API, PKCE, DPAPI
assert 'cropTick' in js and 'getImageData' in js                                       # widescreen bars in clips are zoomed away
assert '$sameArt' in ps and '$artTries' in ps                                           # the cover follows the track (players update it late)
assert '.nolist #nbs .left{opacity:0;pointer-events:none}' in js                         # a hidden list does not show tooltips
assert 'carOffT' in js and 'function hiddenPart' in js and "cs.pointerEvents" not in js   # hidden parts: no hover, no tooltip
assert 'put_IsVisible(gWs.ctl,FALSE)' in ws and 'gWs.showAt=now()+300' in ws                 # the video page is never shown while it loads
assert 'spotify_title_ok' in ws and 'WS_EX_LAYERED|WS_EX_TRANSPARENT' in ws                           # Spotify: verified track, no window in front
assert '#define NLANG 40' in q1 and '"uk"' not in q1 and 'ID_LANG_MORE' in q1                 # translator: 39 languages, no Ukrainian                                                                     # covers on hover, lyrics back when the pointer leaves
# Claude and ChatGPT: real icons next to the clock open the chat list in an owned WebView2 popup over the panel
ai = (src / 'ai.inc').read_text(encoding='utf-8'); q8 = (src / 'q8.c').read_text(encoding='utf-8')
assert 'T_WALL, T_SET, NT' in q1 and '#include "ai.inc"' in q6 and 'ai_header_icons(24+txt_w(b,32,1)+14,17);' in q6
assert 'if(gAiOpen) ai_bar(); else' in q7 and 'ai_toggle(id-ID_AI_IC0)' in q7
assert '430 RCDATA "icons/ai_claude.png"' in rc and '431 RCDATA "icons/ai_chatgpt.png"' in rc
assert (src / 'icons' / 'ai_claude.png').is_file() and (src / 'icons' / 'ai_chatgpt.png').is_file()
assert 'static void tabs_tip(void)' in q6                             # compact icon tab bar with labels on hover
assert 'https://claude.ai/recents' in ai and 'https://chatgpt.com/' in ai and r'NotchBar\\AI' in ai
assert '!ai_is((HWND)lp)' in q8 and 'ai_owns_fg()' in q8 and 'ai_destroy();' in q8   # clicking the chat keeps the panel open
assert 'TrySuspend' in ai                                              # hidden chats cost nothing
# RGB studio inside the panel instead of the Windows colour dialog
rg = (src / 'rgb.inc').read_text(encoding='utf-8')
assert 'static void tab_rgb(void)' in rg and 'hsv_rgb' in rg and 'RGB_PRESETS' in rg and 'if(gRgbOpen){ tab_rgb(); return; }' in q6
assert 'rgb_open();' in q7 and 'wall_pick_color();' not in q7 and 'gRgbDrag' in q8
# 16 interface languages
i18 = (src / 'i18n.inc').read_text(encoding='utf-8')
assert '#define NUI 15' in q1 and 'Українська' not in q1 and '"uk"' not in q1 and '#include "i18n.inc"' in q1 and 'static const WCHAR* tr_x(' in q1
assert '#define I18N_NL 12' in i18 and 'Қазақша' in q1 and 'tr_x(L##en)' in w and '%NUI' in q3
assert '    uk: {' not in js
for code in ('kk', 'be', 'uz', 'de', 'fr', 'es', 'it', 'pt', 'tr', 'pl', 'ja', 'ko'):
    assert ('    ' + code + ': { cont:') in js, code

print('Structural checks OK (source-level only, not a Windows runtime test)')
