<p align="center"><img src="assets/readme/capy-heart.svg" width="64" height="64" alt="CapyOS 水豚形象" /></p>

<h1 align="center">适用于 Windows 的 CapyOS</h1>

<p align="center"><img src="assets/readme/banner-zh-CN.svg" width="100%" alt="小小灵动岛，大大升级。" /></p>

## ⬇️ [下载单个 EXE — 2.21 MB](https://github.com/capyriver/CapyOS/releases/latest/download/CapyOS-5.0.0.0.exe)

**Windows 10/11 · 64 位 · 无需安装 · 全部 Ultra 功能已解锁**

1. 点击上方链接下载 EXE。
2. 打开文件。
3. 按 **Ctrl + Alt + N**。

无需账户、密钥、付款或订阅。**下载后直接运行。**

### 🐧 Linux 原生预览版

独立的 Linux 原生客户端正在开发中。预览版包含计算器、本地笔记、需手动开启且仅暂存于内存的剪贴板历史、文本翻译及 MPRIS 媒体控制，尚未具备 Windows 版的全部功能。单文件 AppImage 预览包可在 [Linux CI](https://github.com/capyriver/CapyOS/actions/workflows/linux.yml) 下载。[Linux 源码与构建说明](linux/README.md)。

**语言：** [English](README.md) · [Русский](README.ru.md) · [Қазақша](README.kk.md)

### 🦫 功能

- 控制兼容的 Windows 音乐播放器。
- 支持 39 种语言的翻译和文本纠错。
- 剪贴板历史、计算器、便笺和网页搜索。
- 同步歌词动态壁纸和屏幕录制。

<p align="center"><img src="assets/readme/capyos-preview.gif" width="100%" alt="CapyOS 灵动岛和控制面板动态演示" /></p>
<p align="center"><img src="site-src/ui-translate.png" width="49%" alt="CapyOS 翻译面板" /> <img src="site-src/ui-settings.png" width="49%" alt="CapyOS 设置面板" /></p>

### <img src="assets/readme/capy-question.svg" width="24" height="24" alt="" /> 常见问题

<details><summary>所有功能都免费吗？</summary><p>是的。此开源版本包含全部 Ultra 功能。</p></details>
<details><summary>CapyOS 会把数据发送给开发者吗？</summary><p>应用没有项目账户或分析系统。设置、便笺和剪贴板历史保存在本机。在线功能会将请求直接发送到你选择或配置的服务。</p></details>
<details><summary>为什么 Windows 显示 SmartScreen 警告？</summary><p>此 EXE 没有代码签名。请从本仓库下载；如需验证，可对照发布页上的 SHA-256。</p></details>

<details><summary>从源代码构建</summary>

安装 Windows MSVC 目标的稳定版 Rust，在 PowerShell 中运行 `./build.ps1`。EXE 会生成在 `dist/` 文件夹。

</details>

**许可证：** [MIT](LICENSE)。第三方组件沿用各自的许可证。
