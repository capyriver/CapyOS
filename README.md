<p align="center">
  <img src="assets/readme/capy-heart.svg" width="56" height="56" alt="CapyOS capybara mascot" />
</p>

<h1 align="center">CapyOS</h1>

<p align="center"><img src="assets/readme/banner-en.svg" width="100%" alt="A little island. Big possibilities." /></p>

<p align="center">
  <strong>A small island for Windows. A surprisingly useful toolbox.</strong><br />
  Music · translation · clipboard · calculator · notes · recording · live wallpapers
</p>

<p align="center">
  <a href="https://github.com/capyriver/CapyOS/releases/latest"><img src="https://img.shields.io/github/v/release/capyriver/CapyOS?label=latest%20release&color=d88745" alt="Latest release" /></a>
  <a href="https://github.com/capyriver/CapyOS/actions/workflows/linux.yml"><img src="https://img.shields.io/github/actions/workflow/status/capyriver/CapyOS/linux.yml?branch=feat/linux-native-client&label=Linux%20preview" alt="Linux preview build status" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-cb7951" alt="MIT license" /></a>
</p>

## ⬇️ Get CapyOS for Windows

<p align="center">
  <a href="https://github.com/capyriver/CapyOS/releases/latest/download/CapyOS-5.0.0.0.exe"><strong>⬇️ DOWNLOAD EXE FOR WINDOWS</strong></a><br />
  Windows 10/11 · x64 · single EXE · no installer
</p>

1. Download the EXE from the link above.
2. Open it.
3. Press **Ctrl + Alt + N**.

No account, key, payment, or subscription required. The full Ultra feature set is included. The source is available under the [MIT license](LICENSE).

> **Linux:** a separate native preview is available from the [latest successful Linux build](https://github.com/capyriver/CapyOS/actions/workflows/linux.yml). Download the `CapyOS-Linux-x86_64-preview` artifact, extract the ZIP, then run the AppImage. The Linux client is still a preview and does not include every Windows feature. [Linux details](linux/README.md).

## ✨ What’s inside

- Music controls for compatible Windows players.
- Translation and text correction in 39 languages.
- Clipboard history, calculator, notes, and web search.
- Live wallpapers with synced lyrics, plus screen recording.

<p align="center"><img src="assets/readme/capyos-preview.gif" width="100%" alt="CapyOS island and control panel in action" /></p>

<p align="center"><img src="site-src/ui-translate.png" width="49%" alt="CapyOS translation panel" /> <img src="site-src/ui-settings.png" width="49%" alt="CapyOS settings panel" /></p>

## 🚀 Quick links

- [Latest release](https://github.com/capyriver/CapyOS/releases/latest)
- [Features](#whats-inside)
- [Screenshots and animation](#whats-inside)
- [FAQ](#faq)
- [Build from source](#build-from-source)
- [Linux preview and build notes](linux/README.md)

## 🌍 Read this in your language

[Русский](README.ru.md) · [简体中文](README.zh-CN.md) · [Қазақша](README.kk.md)

## FAQ

<details><summary>Is everything free?</summary><p>Yes. The full Ultra feature set is included in the public build. No account, payment, subscription, or activation key is needed.</p></details>
<details><summary>Does CapyOS send data to the project?</summary><p>There is no project account or analytics. Some online features send requests directly to the service they use or that you configure. See the app and service documentation for details.</p></details>
<details><summary>Why does Windows show a SmartScreen warning?</summary><p>The EXE may not be code-signed. Download it from the official <a href="https://github.com/capyriver/CapyOS/releases/latest">GitHub Releases</a> page and review the release details before opening it.</p></details>

## Build from source

Install stable Rust for Windows MSVC, then run `./build.ps1` in PowerShell. The EXE appears in `dist/`.

**License:** [MIT](LICENSE). Third-party components retain their own licenses.
