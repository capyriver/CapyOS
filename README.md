<p align="center"><img src="assets/readme/capy-heart.svg" width="54" height="54" alt="Capybara mascot" /> <img src="assets/readme/capy-rocket.svg" width="38" height="38" alt="Capybara rocket" /></p>

<h1 align="center">CapyOS for Windows</h1>

<p align="center">A little Dynamic Island for your desktop.<br />Music, translation, clipboard, calculator, notes, recording and live wallpapers.</p>

## [⬇️ DOWNLOAD EXE / СКАЧАТЬ EXE — 2.21 MB](https://github.com/capyriver/CapyOS/releases/latest/download/CapyOS-5.0.0.0.exe)

**Windows 10/11 · x64 · no installer · all Ultra features unlocked.** Все функции Ultra включены.

1. Download the EXE above.
2. Open it.
3. Press **Ctrl + Alt + N**.

**Download → run → Ctrl+Alt+N.** Скачай → запусти → нажми **Ctrl + Alt + N**. Без аккаунта, ключа и оплаты.

### 🐧 Linux native preview

A separate native Linux client is in development. Its source preview includes a calculator, local notes, opt-in temporary clipboard history, translation, and MPRIS media controls. It is **not yet feature-complete**; the single-file AppImage is a preview build from [Linux CI](https://github.com/capyriver/CapyOS/actions/workflows/linux.yml). [Linux source and build notes](linux/README.md).

<p><img src="assets/readme/capy-globe.svg" width="22" height="22" alt="" /> <strong>Language:</strong> <a href="README.ru.md">Русский</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.kk.md">Қазақша</a></p>

### <img src="assets/readme/capy-rocket.svg" width="24" height="24" alt="" /> What you get

- Music controls for compatible Windows players.
- Translation and text correction in 39 languages.
- Clipboard history, calculator, notes and web search.
- Live wallpapers with synced lyrics, plus screen recording.

<p align="center"><img src="assets/readme/capyos-preview.gif" width="100%" alt="CapyOS island and control panel in action" /></p>

<p align="center"><img src="site-src/ui-translate.png" width="49%" alt="CapyOS translate panel" /> <img src="site-src/ui-settings.png" width="49%" alt="CapyOS settings panel" /></p>

### <img src="assets/readme/capy-question.svg" width="24" height="24" alt="" /> FAQ

<details><summary>Is everything free?</summary><p>Yes. The full Ultra feature set is included in this open-source version.</p></details>
<details><summary>Does CapyOS send data to the project?</summary><p>No project account or analytics. Settings, notes and clipboard history stay on your PC. Online features send their request directly to the service you choose or configure.</p></details>
<details><summary>Why does Windows show a SmartScreen warning?</summary><p>This EXE is not code-signed. Download it from this repository and verify the SHA-256 on the release page if you want to check the file.</p></details>

<details><summary>Building from source</summary>

Install stable Rust for Windows MSVC, then run `./build.ps1` in PowerShell. The EXE appears in `dist/`.

</details>

**License:** [MIT](LICENSE). Third-party components retain their own licenses.
