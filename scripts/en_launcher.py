import sys
from pathlib import Path
p = Path(sys.argv[1]); s = p.read_text(encoding='utf-8')
R = [
 ('"адрес сайта"', '"bad site address"'),
 ('"сеть"', '"network unavailable"'),
 ('"нет связи с сайтом"', '"cannot reach the site"'),
 ('"сайт ответил {}"', '"server replied {}"'),
 ('"загрузка прервалась"', '"download interrupted"'),
 ('"Не удалось определить сайт, с которого скачан установщик. Скачайте его заново со страницы NotchBar."', '"Could not tell which site this installer came from. Please download it again from nbar.vercel.app."'),
 ('"Проверяю обновления…"', '"Checking for updates…"'),
 ('"Нет связи с сайтом NotchBar ({}). Проверьте интернет и запустите установщик ещё раз."', '"Cannot reach the NotchBar site ({}). Check your internet connection and run the installer again."'),
 ('"Файл на сайте не прошёл проверку подписи, поэтому он не будет установлен. Сообщите об этом владельцу сайта."', '"The release on the site failed the signature check, so it will not be installed. Please report this to the NotchBar developer."'),
 ('"Описание версии на сайте повреждено."', '"The release description on the site is damaged."'),
 ('"Загружаю NotchBar {}…"', '"Downloading NotchBar {}…"'),
 ('"Загружаю NotchBar {}… {} из {} МБ"', '"Downloading NotchBar {}… {} of {} MB"'),
 ('"Не удалось скачать NotchBar ({})."', '"Could not download NotchBar ({})."'),
 ('"Скачанный файл не совпадает с подписанным описанием. Он не будет установлен — попробуйте позже."', '"The downloaded file does not match the signed release, so it will not be installed. Please try again later."'),
 ('"Устанавливаю…"', '"Installing…"'),
 ('"Не удалось создать папку: {}"', '"Could not create the folder: {}"'),
 ('"Не удалось записать файл: {}"', '"Could not write the file: {}"'),
 ('"NotchBar сейчас запущен и не закрывается. Закройте его (трей → Выход) и запустите установщик снова."', '"NotchBar is running and did not close. Quit it (tray icon → Exit) and run the installer again."'),
 ('"Не удалось заменить старую версию NotchBar."', '"Could not replace the old version of NotchBar."'),
 ('"Запускаю NotchBar…"', '"Starting NotchBar…"'),
 ('"NotchBar установлен, но не запустился."', '"NotchBar is installed but did not start."'),
 ('"Удалить NotchBar с этого компьютера?\\n\\nНастройки и заметки останутся — при повторной установке они вернутся."', '"Remove NotchBar from this computer?\\n\\nYour settings and notes are kept and will come back if you reinstall."'),
 ('"NotchBar удалён."', '"NotchBar has been removed."'),
 ('"NotchBar — установка"', '"NotchBar Setup"'),
 ('"Подготовка…"', '"Preparing…"'),
]
for a, b in R:
    n = s.count(a)
    if n == 0: print('MISSING', a[:50])
    s = s.replace(a, b)
p.write_text(s, encoding='utf-8')
import re
left = [l for l in s.splitlines() if re.search('[А-Яа-яЁё]', l) and not l.strip().startswith('//')]
print('left:', left)
