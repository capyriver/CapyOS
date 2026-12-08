<p align="center">
  <img src="assets/readme/capy-heart.svg" width="56" height="56" alt="CapyOS 水豚形象" />
</p>

<h1 align="center">CapyOS</h1>

<p align="center"><img src="assets/readme/banner-zh-CN.svg" width="100%" alt="小小灵动岛，大大升级。" /></p>

<p align="center">
  <strong>Windows 上的小小灵动岛，实用又好用的工具箱。</strong><br />
  音乐 · 翻译 · 剪贴板 · 计算器 · 便笺 · 录屏 · 动态壁纸
</p>

<p align="center">
  <a href="https://github.com/capyriver/CapyOS/releases/latest"><img src="https://img.shields.io/github/v/release/capyriver/CapyOS?label=最新版本&color=d88745" alt="最新版本" /></a>
  <a href="https://github.com/capyriver/CapyOS/actions/workflows/linux.yml"><img src="https://img.shields.io/github/actions/workflow/status/capyriver/CapyOS/linux.yml?branch=feat/linux-native-client&label=Linux%20预览" alt="Linux 预览构建状态" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-cb7951" alt="MIT 许可证" /></a>
</p>

## ⬇️ 下载 Windows 版 CapyOS

<p align="center">
  <a href="https://github.com/capyriver/CapyOS/releases/latest/download/CapyOS-5.0.0.0.exe"><strong>⬇️ 下载 Windows EXE</strong></a><br />
  Windows 10/11 · x64 · 单个 EXE · 无需安装
</p>

1. 点击上方链接下载 EXE。
2. 打开文件。
3. 按 **Ctrl + Alt + N**。

完整 Ultra 功能已开放。无需账户、密钥、付款或订阅。源代码采用 [MIT 许可证](LICENSE)。

> **Linux：** 独立原生预览版可从[最新成功的 Linux 构建](https://github.com/capyriver/CapyOS/actions/workflows/linux.yml)获取。下载 `CapyOS-Linux-x86_64-preview` 构建产物并解压 ZIP，然后运行 AppImage。Linux 版仍处于预览阶段，尚未包含 Windows 版的全部功能。[Linux 说明](linux/README.md)。

## ✨ 功能

- 控制兼容的 Windows 音乐播放器。
- 支持 39 种语言的翻译和文本纠错。
- 剪贴板历史、计算器、便笺和网页搜索。
- 带同步歌词的动态壁纸和屏幕录制。

<p align="center"><img src="assets/readme/capyos-preview.gif" width="100%" alt="CapyOS 灵动岛和控制面板动态演示" /></p>

<p align="center"><img src="site-src/ui-translate.png" width="49%" alt="CapyOS 翻译面板" /> <img src="site-src/ui-settings.png" width="49%" alt="CapyOS 设置面板" /></p>

## 🚀 快速链接

- [最新版本](https://github.com/capyriver/CapyOS/releases/latest)
- [功能介绍](#-功能)
- [截图和动画](#-功能)
- [常见问题](#常见问题)
- [从源码构建](#从源码构建)
- [Linux 预览版和构建说明](linux/README.md)

## 🌍 语言

[English](README.md) · [Русский](README.ru.md) · [Қазақша](README.kk.md)

## 常见问题

<details><summary>所有功能都免费吗？</summary><p>是的，公开版本包含全部 Ultra 功能。无需账户、付款、订阅或激活密钥。</p></details>
<details><summary>CapyOS 会把数据发送给开发者吗？</summary><p>应用没有项目账户或分析系统。部分在线功能会直接向其使用或由你配置的服务发送请求。详情请查看应用和相关服务的文档。</p></details>
<details><summary>为什么 Windows 显示 SmartScreen 警告？</summary><p>EXE 可能没有代码签名。请从官方 <a href="https://github.com/capyriver/CapyOS/releases/latest">GitHub Releases</a> 页面下载，并在运行前查看版本信息。</p></details>

## 从源码构建

安装适用于 Windows MSVC 的稳定版 Rust，在 PowerShell 中运行 `./build.ps1`。EXE 会生成在 `dist/` 文件夹。

**许可证：** [MIT](LICENSE)。第三方组件沿用各自的许可证。
