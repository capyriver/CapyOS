<p align="center"><img src="assets/readme/capy-heart.svg" width="64" height="64" alt="CapyOS капибара бейнесі" /></p>

<h1 align="center">Windows жүйесіне арналған CapyOS</h1>

<p align="center"><img src="assets/readme/banner-kk.svg" width="100%" alt="Шағын арал. Үлкен мүмкіндік." /></p>

## ⬇️ [БІР EXE ЖҮКТЕУ — 2,21 МБ](https://github.com/capyriver/CapyOS/releases/latest/download/CapyOS-5.0.0.0.exe)

**Windows 10/11 · 64-бит · орнату қажет емес · барлық Ultra мүмкіндігі ашық**

1. Жоғарыдағы сілтемеден EXE жүктеңіз.
2. Файлды іске қосыңыз.
3. **Ctrl + Alt + N** пернелерін басыңыз.

Аккаунт, кілт, төлем не жазылым қажет емес. **Жүктеп алып, іске қосыңыз.**

### 🐧 Linux жүйесіне арналған нативті алдын ала нұсқа

Linux-ке арналған бөлек нативті қолданба әзірленіп жатыр. Алдын ала нұсқада калькулятор, жергілікті жазбалар, қолмен қосылатын әрі жадта ғана сақталатын алмасу буферінің тарихы, аударма және MPRIS медиа басқаруы бар. Windows нұсқасының барлық мүмкіндігі әлі жоқ; бір файлды AppImage алдын ала жинағын [Linux CI](https://github.com/capyriver/CapyOS/actions/workflows/linux.yml) бетінен жүктеуге болады. [Linux бастапқы коды мен құрастыру нұсқаулығы](linux/README.md).

**Тіл:** [English](README.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

### 🦫 Мүмкіндіктер

- Windows жүйесіндегі үйлесімді музыка ойнатқыштарын басқару.
- 39 тілге аудару және мәтінді түзету.
- Алмасу буферінің тарихы, калькулятор, жазбалар және веб-іздеу.
- Ән сөздері синхрондалған жанды тұсқағаздар мен экран жазу.

<p align="center"><img src="assets/readme/capyos-preview.gif" width="100%" alt="CapyOS аралы мен басқару панелінің анимациялық көрсетілімі" /></p>
<p align="center"><img src="site-src/ui-translate.png" width="49%" alt="CapyOS аудару панелі" /> <img src="site-src/ui-settings.png" width="49%" alt="CapyOS баптаулары" /></p>

### <img src="assets/readme/capy-question.svg" width="24" height="24" alt="" /> Жиі қойылатын сұрақтар

<details><summary>Барлық мүмкіндіктер тегін бе?</summary><p>Иә. Ашық шығарылымда барлық Ultra мүмкіндіктері бар.</p></details>
<details><summary>CapyOS деректерді әзірлеушілерге жібере ме?</summary><p>Қолданбада жоба аккаунты мен аналитика жоқ. Баптаулар, жазбалар және алмасу буферінің тарихы компьютерде сақталады. Онлайн функциялар сұрауды сіз таңдаған не баптаған қызметке тікелей жібереді.</p></details>
<details><summary>Windows неге SmartScreen ескертуін көрсетеді?</summary><p>EXE цифрлық қолтаңбаланбаған. Файлды осы репозиторийден жүктеп, қажет болса SHA-256 мәнін тексеріңіз.</p></details>

<details><summary>Бастапқы кодтан құрастыру</summary>

Windows MSVC үшін Rust stable орнатып, PowerShell ішінде `./build.ps1` іске қосыңыз. EXE `dist/` қалтасына жазылады.

</details>

**Лицензия:** [MIT](LICENSE). Үшінші тарап компоненттерінің өз лицензиялары бар.
