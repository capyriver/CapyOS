# NotchBar → Rust: migration plan

The C version (nb/, 3.13) stays the working release until the Rust build reaches feature parity.
Rust does not make the code itself faster than C; the gains come from what Rust makes practical here:

* **Media sessions without PowerShell** — the `windows` crate calls WinRT (GlobalSystemMediaTransportControls)
  directly: no `powershell.exe` helper process, no base64 pipes, covers read straight from the session.
* **Direct2D/DirectWrite panel** instead of GDI+ — GPU drawing for the island and the panel.
* **Threads and async without manual locking mistakes** (search, lyrics, covers, translation in parallel).

## Stages

1. **Skeleton** (this step)
   * single instance, tray icon + menu, settings in `HKCU\Software\NotchBar` (same values as 3.13, so settings carry over)
   * native media sessions: title / artist / album / cover / position / shuffle / repeat, commands
     (play, next, prev, seek, shuffle, repeat, pick session)
   * desktop scene: WebView2 host on the desktop layer reusing `stage.js` and the same JSON messages
2. **Island + panel** with Direct2D in a layered window: collapsed island, open animation, tabs, header with clock,
   chat icons, media card.
3. **Features**, one by one, each checked against 3.13: translator (39 languages), windows, clipboard, recorder
   (Media Foundation), calculator, notes, search, system, wallpaper tab + RGB studio, settings (15 UI languages,
   island mode), Claude/ChatGPT popup, Spotify Web API, YouTube Music double-click, lyrics/albums/clip search.
4. **Parity check + package**: same tests as 3.13 (structural + behaviour), load measurement, zip.

## Layout

```
nb-rs/
  Cargo.toml
  build.rs            embeds icons, fonts, stage.js (shared with nb/src/stage)
  src/main.rs         startup, single instance, message loop
  src/settings.rs     registry settings (compatible with 3.13)
  src/tray.rs         tray icon + menu
  src/media.rs        WinRT media sessions (replaces media-session.ps1)
  src/stage/          desktop scene host (WebView2), messages, mouse hook
  src/panel/          island + panel (Direct2D) — stage 2
```
