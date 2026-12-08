<p align="center">
  <img src="assets/readme/capy-heart.svg" width="56" height="56" alt="Капибара CapyOS" />
</p>

<h1 align="center">CapyOS</h1>

<p align="center"><img src="assets/readme/banner-ru.svg" width="100%" alt="Небольшой остров. Большие возможности." /></p>

<p align="center">
  <strong>Небольшой остров для Windows. Удивительно полезный набор инструментов.</strong><br />
  Музыка · перевод · буфер обмена · калькулятор · заметки · запись экрана · живые обои
</p>

<p align="center">
  <a href="https://github.com/capyriver/CapyOS/releases/latest"><img src="https://img.shields.io/github/v/release/capyriver/CapyOS?label=последний%20релиз&color=d88745" alt="Последний релиз" /></a>
  <a href="https://github.com/capyriver/CapyOS/actions/workflows/linux.yml"><img src="https://img.shields.io/github/actions/workflow/status/capyriver/CapyOS/linux.yml?branch=feat/linux-native-client&label=превью%20Linux" alt="Сборка Linux preview" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-cb7951" alt="Лицензия MIT" /></a>
</p>

## ⬇️ Скачать CapyOS для Windows

<p align="center">
  <a href="https://github.com/capyriver/CapyOS/releases/latest/download/CapyOS-5.0.0.0.exe"><strong>⬇️ СКАЧАТЬ EXE ДЛЯ WINDOWS</strong></a><br />
  Windows 10/11 · x64 · один EXE · без установки
</p>

1. Скачай EXE по ссылке выше.
2. Запусти его.
3. Нажми **Ctrl + Alt + N**.

Все функции Ultra включены. Аккаунт, ключ, оплата и подписка не нужны. Исходный код опубликован под лицензией [MIT](LICENSE).

> **Linux:** отдельная нативная preview-сборка доступна в [последней успешной сборке Linux](https://github.com/capyriver/CapyOS/actions/workflows/linux.yml). Скачай артефакт `CapyOS-Linux-x86_64-preview`, распакуй ZIP и запусти AppImage. Это пока preview: в Linux-версии доступны не все функции Windows. [Подробности о Linux](linux/README.md).

## ✨ Что внутри

- Управление музыкой в совместимых плеерах Windows.
- Перевод и исправление текста на 39 языках.
- История буфера обмена, калькулятор, заметки и веб-поиск.
- Живые обои с синхронными словами песен и запись экрана.

<p align="center"><img src="assets/readme/capyos-preview.gif" width="100%" alt="CapyOS в работе: остров и панель управления" /></p>

<p align="center"><img src="site-src/ui-translate.png" width="49%" alt="Панель перевода CapyOS" /> <img src="site-src/ui-settings.png" width="49%" alt="Настройки CapyOS" /></p>

## 🚀 Быстрые ссылки

- [Последний релиз](https://github.com/capyriver/CapyOS/releases/latest)
- [Возможности](#-что-внутри)
- [Скриншоты и анимация](#-что-внутри)
- [Частые вопросы](#частые-вопросы)
- [Сборка из исходников](#сборка-из-исходников)
- [Превью и сборка для Linux](linux/README.md)

## 🌍 Язык

[English](README.md) · [简体中文](README.zh-CN.md) · [Қазақша](README.kk.md)

## Частые вопросы

<details><summary>Всё бесплатно?</summary><p>Да. В открытой сборке доступны все функции Ultra. Аккаунт, оплата, подписка и ключ активации не нужны.</p></details>
<details><summary>CapyOS отправляет данные разработчикам?</summary><p>В приложении нет аккаунта проекта и аналитики. Некоторые онлайн-функции напрямую отправляют запросы используемым или настроенным вами сервисам. Подробности смотри в документации приложения и этих сервисов.</p></details>
<details><summary>Почему Windows показывает предупреждение SmartScreen?</summary><p>У EXE может не быть цифровой подписи. Скачивай его со страницы <a href="https://github.com/capyriver/CapyOS/releases/latest">GitHub Releases</a> и перед запуском проверь сведения о релизе.</p></details>

## Сборка из исходников

Установи стабильный Rust для Windows MSVC и запусти `./build.ps1` в PowerShell. EXE появится в папке `dist/`.

**Лицензия:** [MIT](LICENSE). Сторонние компоненты сохраняют собственные лицензии.
