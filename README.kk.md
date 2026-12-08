<p align="center">
  <img src="assets/readme/capy-heart.svg" width="56" height="56" alt="CapyOS капибара бейнесі" />
</p>

<h1 align="center">CapyOS</h1>

<p align="center"><img src="assets/readme/banner-kk.svg" width="100%" alt="Шағын арал. Үлкен мүмкіндік." /></p>

<p align="center">
  <strong>Windows-қа арналған шағын арал. Күнделікті пайдалы құралдар жинағы.</strong><br />
  Музыка · аударма · алмасу буфері · калькулятор · жазбалар · экран жазу · жанды тұсқағаздар
</p>

<p align="center">
  <a href="https://github.com/capyriver/CapyOS/releases/latest"><img src="https://img.shields.io/github/v/release/capyriver/CapyOS?label=соңғы%20шығарылым&color=d88745" alt="Соңғы шығарылым" /></a>
  <a href="https://github.com/capyriver/CapyOS/actions/workflows/linux.yml"><img src="https://img.shields.io/github/actions/workflow/status/capyriver/CapyOS/linux.yml?branch=feat/linux-native-client&label=Linux%20алдын%20ала%20нұсқасы" alt="Linux алдын ала жинағының күйі" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-cb7951" alt="MIT лицензиясы" /></a>
</p>

## ⬇️ Windows жүйесіне арналған CapyOS жүктеу

<p align="center">
  <a href="https://github.com/capyriver/CapyOS/releases/latest/download/CapyOS-5.0.0.0.exe"><strong>⬇️ WINDOWS ҮШІН EXE ЖҮКТЕУ</strong></a><br />
  Windows 10/11 · x64 · бір EXE файлы · орнату қажет емес
</p>

1. EXE файлын жоғарыдағы сілтемеден жүктеңіз.
2. Файлды ашыңыз.
3. **Ctrl + Alt + N** пернелерін басыңыз.

Барлық Ultra мүмкіндігі ашық. Аккаунт, кілт, төлем немесе жазылым қажет емес. Бастапқы код [MIT лицензиясымен](LICENSE) жарияланған.

> **Linux:** жеке нативті алдын ала нұсқасын [Linux жүйесіне арналған соңғы сәтті жинақтан](https://github.com/capyriver/CapyOS/actions/workflows/linux.yml) жүктеуге болады. `CapyOS-Linux-x86_64-preview` артефактісін жүктеп, ZIP файлын ашыңыз да, AppImage файлын іске қосыңыз. Linux нұсқасы әлі алдын ала нұсқа, онда Windows мүмкіндіктерінің барлығы жоқ. [Linux туралы мәлімет](linux/README.md).

## ✨ Мүмкіндіктер

- Windows жүйесіндегі үйлесімді музыка ойнатқыштарын басқару.
- 39 тілге аудару және мәтінді түзету.
- Алмасу буферінің тарихы, калькулятор, жазбалар және веб-іздеу.
- Ән мәтіндері синхрондалған жанды тұсқағаздар және экран жазу.

<p align="center"><img src="assets/readme/capyos-preview.gif" width="100%" alt="CapyOS аралы мен басқару панелінің анимациялық көрсетілімі" /></p>

<p align="center"><img src="site-src/ui-translate.png" width="49%" alt="CapyOS аудару панелі" /> <img src="site-src/ui-settings.png" width="49%" alt="CapyOS баптаулары" /></p>

## 🚀 Жылдам сілтемелер

- [Соңғы шығарылым](https://github.com/capyriver/CapyOS/releases/latest)
- [Мүмкіндіктер](#-мүмкіндіктер)
- [Скриншоттар мен анимация](#-мүмкіндіктер)
- [Жиі қойылатын сұрақтар](#жиі-қойылатын-сұрақтар)
- [Бастапқы кодтан құрастыру](#бастапқы-кодтан-құрастыру)
- [Linux алдын ала нұсқасы және құрастыру нұсқаулығы](linux/README.md)

## 🌍 Тіл

[English](README.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

## Жиі қойылатын сұрақтар

<details><summary>Барлығы тегін бе?</summary><p>Иә. Ашық нұсқада барлық Ultra мүмкіндігі бар. Аккаунт, төлем, жазылым не белсендіру кілті қажет емес.</p></details>
<details><summary>CapyOS деректерді әзірлеушілерге жібере ме?</summary><p>Қолданбада жоба аккаунты мен аналитика жоқ. Кейбір онлайн мүмкіндіктер сұрауларды пайдаланылатын немесе сіз баптаған қызметтерге тікелей жібереді. Мәліметтерді қолданба мен сол қызметтердің құжаттамасынан қараңыз.</p></details>
<details><summary>Windows неге SmartScreen ескертуін көрсетеді?</summary><p>EXE цифрлық қолтаңбаланбаған болуы мүмкін. Оны ресми <a href="https://github.com/capyriver/CapyOS/releases/latest">GitHub Releases</a> бетінен жүктеп, іске қоспас бұрын шығарылым туралы ақпаратты қараңыз.</p></details>

## Бастапқы кодтан құрастыру

Windows MSVC үшін Rust stable орнатып, PowerShell ішінде `./build.ps1` іске қосыңыз. EXE `dist/` қалтасына жазылады.

**Лицензия:** [MIT](LICENSE). Үшінші тарап компоненттерінің өз лицензиялары бар.
