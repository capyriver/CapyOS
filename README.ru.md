<p align="center"><img src="assets/readme/capy-heart.svg" width="64" height="64" alt="Капибара CapyOS" /></p>

<h1 align="center">CapyOS для Windows</h1>

<p align="center"><img src="assets/readme/banner-ru.svg" width="100%" alt="Небольшой остров. Большие возможности." /></p>

## ⬇️ [СКАЧАТЬ ОДИН EXE — 2,21 МБ](https://github.com/capyriver/CapyOS/releases/latest/download/CapyOS-5.0.0.0.exe)

**Windows 10/11 · 64-бит · установка не нужна · все функции Ultra открыты**

1. Скачай EXE по ссылке выше.
2. Запусти файл.
3. Нажми **Ctrl + Alt + N**.

Аккаунт, ключ, оплата и подписка не нужны. **Скачал и запустил.**

### 🐧 Нативная версия для Linux — превью

Отдельный нативный клиент для Linux в разработке. В превью есть калькулятор, локальные заметки, временная история буфера с включением вручную, перевод и управление MPRIS-плеерами. Функций Windows-версии пока не хватает; единый AppImage доступен как сборка-превью в [Linux CI](https://github.com/capyriver/CapyOS/actions/workflows/linux.yml). [Исходники и сборка для Linux](linux/README.md).

**Язык:** [English](README.md) · [简体中文](README.zh-CN.md) · [Қазақша](README.kk.md)

### 🦫 Что внутри

- Управление музыкой в совместимых плеерах Windows.
- Перевод и исправление текста на 39 языках.
- История буфера обмена, калькулятор, заметки и веб-поиск.
- Живые обои с синхронными словами песен и запись экрана.

<p align="center"><img src="assets/readme/capyos-preview.gif" width="100%" alt="CapyOS в работе: остров и панель управления" /></p>
<p align="center"><img src="site-src/ui-translate.png" width="49%" alt="Панель перевода CapyOS" /> <img src="site-src/ui-settings.png" width="49%" alt="Настройки CapyOS" /></p>

### <img src="assets/readme/capy-question.svg" width="24" height="24" alt="" /> FAQ

<details><summary>Все функции бесплатны?</summary><p>Да. Все функции Ultra включены в эту открытую версию.</p></details>
<details><summary>CapyOS отправляет данные разработчикам?</summary><p>В приложении нет аккаунта проекта и аналитики. Настройки, заметки и буфер обмена хранятся на компьютере. Онлайн-функции отправляют запрос напрямую выбранному или настроенному вами сервису.</p></details>
<details><summary>Почему Windows показывает предупреждение SmartScreen?</summary><p>EXE не подписан цифровым сертификатом. Скачивайте его из этого репозитория; при желании сверьте SHA-256 на странице релиза.</p></details>

<details><summary>Сборка из исходников</summary>

Установи стабильный Rust для Windows MSVC и запусти `./build.ps1` в PowerShell. EXE появится в папке `dist/`.

</details>

**Лицензия:** [MIT](LICENSE). Сторонние компоненты сохраняют собственные лицензии.
