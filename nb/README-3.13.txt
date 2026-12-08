NotchBar 3.13 — Windows x64, unsigned

BUILD
  Toolchain: Zig as a C compiler (python -m pip install ziglang). From this folder:
    sh build.sh [path-to-python]          (OUT=path/to/NotchBar.exe overrides the output)
  build.sh concatenates src/q1.c..q8.c into src/main.c and compiles with zig cc -target x86_64-windows-gnu.
  Runtime files next to the exe: WebView2Loader.dll (x64, from the Microsoft.Web.WebView2 NuGet package,
  license in src/webview2) and media-session.ps1.
  Tests:  python tests/structural_test.py   and   cc -std=c11 -Isrc tests/<name>_test.c

CHANGES 3.12 -> 3.13
  Spotify API   src/spotify_api.inc: Spotify now only shows a track opened through a spotify: link, so double-click uses
                the Web API (PUT /v1/me/player/play, search by title/artist). Authorization Code + PKCE with the user's own
                Client ID (read from the clipboard on "Connect Spotify"), loopback redirect http://127.0.0.1:8721/callback
                served by a one-shot Winsock listener; the refresh token is stored with CryptProtectData. Fallback: the
                spotify: link, with the window made transparent/click-through while it takes the link.
  Cover         media-session.ps1 re-reads the thumbnail for ~5 s after a track change and never sends the previous
                track's picture for the new one (players update covers after the title).
  Clip          stage.js cropTick: a 64x36 frame copy finds the black bars inside widescreen videos; the video is scaled
                to hide them. More YouTube overlays hidden.
  Dock / menu   the dock keeps transport, panels (list + covers together), volume and "...". The "..." menu is drawn in
                the scene: player choice (A|pick|n) and services (A|svc|key) with their icons. Covers open on click.
  Double-click  by the playing service (svc_now): Spotify -> Deezer ISRC (up to 4 releases) -> MusicBrainz url-rels ->
                spotify:track:ID (plays in the app), else spotify:search:; the Spotify window is put back (minimized /
                behind) for ~6 s. YouTube Music -> its search API, rows scored by type (ATV > OMV), exact title run and
                artist. Apple / Amazon -> web search. Dock: A|svc|key picks the running session (PICK) or starts the app.
                Older notes: Otherwise the video id is looked up and, when the
                YouTube Music Chrome app is installed (app id cinhimbnkkaeohfgghhklpknlkffjgod, found per Chrome profile),
                the track is launched in it via chrome_proxy.exe --app-launch-url-for-shortcuts-menu-item. The app opens a
                new window, so the old window is closed once the new one shows the track (+10 s: closing it earlier stops
                the new one). With no app window open the app is started first (it ignores the URL on a cold start).
  Chats         src/ai.inc: the real Claude / ChatGPT icons (resources 430/431, from claude.ai and chatgpt.com) sit next to
                the clock; a click opens that service's chat list in an owned, non-layered WebView2 popup placed over the
                tab content area (and below the panel); the panel shows a slim bar (new chat, reload, browser, close). Own profile %LOCALAPPDATA%\NotchBar\AI, no scene flags. One controller per service,
                switched by visibility; pages suspended (ICoreWebView2_3::TrySuspend) a minute after hiding. Panel auto-close
                (WM_ACTIVATE, the slow timer) ignores the popup; the foreground hook keeps it above the panel. New-window
                requests: sign-in hosts navigate in place, other links open in the default browser.
  Video view    hidden (put_IsVisible FALSE) from NavigationStarting until 300 ms after the page's READY; black default
                background; the scene host window paints black. Nothing of the video site is ever on screen.
  Spotify       candidates from MusicBrainz (ISRC, then recording search) are verified by title via open.spotify.com/oembed;
                LockSetForegroundWindow while the URI is handed over, the window is re-minimized every 25 ms for 6 s.
  Tab bar       icons only; the selected tab opens into a labelled pill, hovered tabs show a label bubble.
  Clock         a flat element above the 3D world's back plane: drag to move, edge/corner handles to stretch, double-click to
                reset; the rectangle is sent as A|clock|x,y,w,h and kept in StageClockX/Y/W/H. Masks are rebuilt for the new
                proportions; ratio < 0.85 stacks hours over minutes.
                canvas masks: condensed Bahnschrift stretched vertically, corners rounded (blur + alpha threshold), lit and
                shaded edge masks over a frosted backdrop fill; the list sits above it in depth.
  Lyrics        a melody sign replaces the empty stage in intros, breaks and outros, and for tracks without lyrics.
  Music video   clip_web.inc ytm_omv: YouTube Music search API (WEB_REMIX); the first MUSIC_VIDEO_TYPE_OMV result is used,
                so only official videos play; then the Apple Music video preview; otherwise the cover.
                Fix: the early YouTube style insert ran before the document had a root element on some loads, threw, and
                stopped the whole scene script (no video). It now waits for the root element.
  RGB studio    src/rgb.inc replaces ChooseColorW: SV square, hue strip, R/G/B sliders, 16 presets, live apply to the edge light.
  Languages     15 UI languages (no Ukrainian). Translator: 39 target languages (LANGC/LANGN/LANGNN), a quick row + full grid.
                src/i18n.inc is generated by tools/i18n_gen.py (included): English text is the key,
                tr_x() binary-searches it for languages 3..15; WL/UI/ui_lookup fall back to it. Format markers are protected
                during machine translation; short ambiguous words are hand-checked (tools/i18n_fix.py). The scene gets its
                date from GetDateFormatEx (WebView2's ICU lacks e.g. Kazakh). Fonts: Yu Gothic UI (ja), Malgun Gothic (ko).
  Scene         no pointer tilt (the scene never moves on its own); YouTube ads pruned from player responses and ad hosts
                blocked (403); AV1 disabled so video decodes on the GPU; quality matched to the screen; compositor-only
                animations; 20 Hz lyric/progress timer.

CHANGES 3.11 -> 3.12
  Web scene     src/webstage.inc + src/stage/stage.js (embedded as resource 420): the desktop scene is an HTML/CSS page
                in WebView2, hosted in a plain (non-layered) child of the desktop layer — WebView2 does not render inside
                layered windows. The music video is the YouTube player itself (watch page, UI hidden by CSS, player API:
                loadVideoById, best quality via setPlaybackQualityRange, seek/pause in step with the track), so video is
                GPU-decoded at full quality and the screen's refresh rate; YouTube's own maximum is 60 fps. youtube.com
                enforces Trusted Types, so the page builds its DOM through its own policy. CSS 3D (perspective, right side
                turned left, pointer tilt), running border lights (@property conic gradients), word "pop" animation,
                audio-reactive edge glow, particles. Covers appear while the pointer is over the right side, lyrics
                otherwise; wheel scrolls covers; double-click plays a track/album (YouTube Music watch URL; Spotify search).
                The host forwards the desktop pointer (polled) and clicks/wheel (low-level hook, only inside rectangles the
                page publishes), and posts state/lyrics/albums/songs/audio level as JSON. Falls back to the GDI scene when
                WebView2 is unavailable (WM_WSFAIL).
  Media apps    the YouTube Music web app is recognised by its app id (…_crx_cinhimbnkk…).
  Panel         tab bar with line icons; cheaper header artwork.

CHANGES 3.10 -> 3.11
  Music video   src/clip_web.inc: the clip is found on YouTube (search page, first video result) and played
                muted in an invisible WebView2 view (alpha-0, click-through host window; Chromium occlusion and
                media-key/session integration disabled). The page script draws the <video> into a canvas and posts
                JPEG frames; a worker thread decodes them into the scene background. The clip is seeked to the
                track position and paused with it. Replaces yt-dlp/deno, which YouTube blocks as a bot on many
                networks. Default background is now the music video.
  Player        media-session.ps1 reads Windows media sessions AND executes commands from stdin
                (PLAY/NEXT/PREV/SHUF/REP/SEEK/PICK/AUTO) via GlobalSystemMediaTransportControlsSession, so every
                control works with any player (Spotify, YouTube Music tab or installed web app, ...). It reports
                shuffle/repeat state and the list of media apps; NotchBar's own WebView2 is filtered out.
                Stdin is read with Stream.ReadAsync (TextReader.ReadLineAsync blocks in PowerShell 5.1).
  "..." menu    choose which app to control (automatic or a specific session) and which service opens clicked
                tracks; the service follows the playing app automatically; Spotify opens via spotify: URIs.
  Scene         every control does something real and shows a tooltip on hover; seekable progress bar with
                times; repeat-one badge; gear for settings; refresh reloads picks; lyrics toggle shows what is
                visible; no lyrics -> album carousel. Lyrics: more query variants, lrclib free-text search,
                unsynced lyrics spread over the track. Clock: solid, tall Bahnschrift Condensed (iPhone-like).
  Panel         web search falls back to Bing when DuckDuckGo returns its anti-bot page; music search falls back
                to Deezer (iTunes answers 403 on some networks) and opens results in the player; translation tries
                translate.googleapis.com, translate.google.com, clients5.google.com and explains error 429;
                header shows track progress.

TEST HARNESS (only with --dev; uses HKCU\Software\NotchBarDev and %LOCALAPPDATA%\NotchBarDev)
  --dev --demo --stage-window [--stage-size WxH] [--stage-clip | --stage-video "file"] [--stage-carousel]
        [--stage-pos SECONDS] [--stage-dump "dir"] [--stage-dump-ms N]
  --dev --demo --tab N --panel-dump "dir" [--rgb]     --dev --stage-nocover     log: %TEMP%\nb_stage.log
  --stage-dblclick X,Y [--stage-noexec] [--stage-ytm] [--stage-noclose]   simulated double-click on the scene

KNOWN LIMITS
  The music video is the first YouTube result for "artist title official video": usually right, sometimes a
  lyric video or a fan upload. Music videos often have intros, so "in sync" means same position as the track.
  Ads: ad data is removed from player responses and ad hosts are blocked; if YouTube changes its format an ad may
  slip through, then it is skipped and the cover is shown.
  YouTube Music app: both tracks play together for about 10 s while the app switches windows.
  Chats: Google may refuse its own sign-in inside embedded browsers; e-mail sign-in always works.
  New languages are machine translations.
  Google Translate refuses requests from some networks (HTTP 429, e.g. shared VPN exits); NotchBar shows why.
  Multi-monitor: the scene covers the primary monitor.
