# Hand-checked words: short UI words that machine translation gets wrong out of context.
L = ['kk','uk','be','uz','de','fr','es','it','pt','tr','pl','ja','ko']
ROWS = {
 'Single': 'Сингл|Сингл|Сінгл|Singl|Single|Single|Sencillo|Singolo|Single|Single|Singiel|シングル|싱글',
 'Cover': 'Мұқаба|Обкладинка|Вокладка|Muqova|Cover|Pochette|Portada|Copertina|Capa|Kapak|Okładka|ジャケット|커버',
 'Seek': 'Айналдыру|Перемотати|Перамотка|Oʻtkazish|Spulen|Avancer|Avanzar|Scorri|Avançar|İlerlet|Przewiń|シーク|탐색',
 'Clear': 'Тазалау|Очистити|Ачысціць|Tozalash|Leeren|Effacer|Borrar|Cancella|Limpar|Temizle|Wyczyść|クリア|지우기',
 'Resume': 'Жалғастыру|Продовжити|Працягнуць|Davom ettirish|Fortsetzen|Reprendre|Reanudar|Riprendi|Retomar|Devam et|Wznów|再開|재개',
 'Record': 'Жазу|Запис|Запіс|Yozish|Aufnahme|Enregistrer|Grabar|Registra|Gravar|Kayıt|Nagrywanie|録画|녹화',
 'Light': 'Жеңіл|Легке|Лёгкае|Yengil|Leicht|Léger|Ligero|Leggero|Leve|Hafif|Lekkie|弱|약하게',
 'Sharp': 'Анық|Чітко|Выразна|Aniq|Scharf|Net|Nítido|Nitido|Nítido|Net|Ostro|高精細|선명',
 'Glass': 'Шыны|Скло|Шкло|Shisha|Glas|Verre|Vidrio|Vetro|Vidro|Cam|Szkło|ガラス|유리',
 'Play': 'Ойнату|Грати|Іграць|Ijro etish|Abspielen|Lire|Reproducir|Riproduci|Reproduzir|Oynat|Odtwórz|再生|재생',
 'Done': 'Дайын|Готово|Гатова|Tayyor|Fertig|Terminé|Listo|Fine|Concluído|Tamam|Gotowe|完了|완료',
 'Bright': 'Жарықтық|Яскравість|Яркасць|Yorqinlik|Helligkeit|Luminosité|Brillo|Luminosità|Brilho|Parlaklık|Jasność|明るさ|밝기',
 'Glow': 'Жарқырау|Світіння|Свячэнне|Nur|Glühen|Halo|Brillo|Bagliore|Brilho|Parıltı|Blask|グロー|글로우',
 'Web': 'Веб|Веб|Вэб|Veb|Web|Web|Web|Web|Web|Web|Internet|ウェブ|웹',
 'Off': 'Өшірулі|Вимкнено|Выкл|Oʻchiq|Aus|Désactivé|Apagado|Spento|Desligado|Kapalı|Wył.|オフ|끄기',
 'Tracks: %ls': 'Тректер: %ls|Треки: %ls|Трэкі: %ls|Treklar: %ls|Titel: %ls|Pistes : %ls|Pistas: %ls|Tracce: %ls|Faixas: %ls|Parçalar: %ls|Utwory: %ls|トラック: %ls|트랙: %ls',
 'Clip alerts': 'Буфер хабарламалары|Сповіщення буфера|Апавяшчэнні буфера|Bufer bildirishnomalari|Zwischenablage-Hinweise|Alertes presse-papiers|Avisos del portapapeles|Avvisi appunti|Alertas da área de transferência|Pano bildirimleri|Powiadomienia schowka|クリップボード通知|클립보드 알림',
 'Recording': 'Жазу|Запис|Запіс|Yozilmoqda|Aufnahme|Enregistrement|Grabando|Registrazione|Gravando|Kaydediliyor|Nagrywanie|録画中|녹화 중',
 'Pause': 'Кідірту|Пауза|Паўза|Pauza|Pause|Pause|Pausa|Pausa|Pausar|Duraklat|Pauza|一時停止|일시정지',
 'Lock': 'Құлыптау|Блокування|Блакіроўка|Qulflash|Sperren|Verrouiller|Bloquear|Blocca|Bloquear|Kilitle|Zablokuj|ロック|잠금',
 'Cut': 'Қию|Вирізати|Выразаць|Kesish|Ausschneiden|Couper|Cortar|Taglia|Recortar|Kes|Wytnij|切り取り|잘라내기',
 'Windows': 'Терезелер|Вікна|Вокны|Oynalar|Fenster|Fenêtres|Ventanas|Finestre|Janelas|Pencereler|Okna|ウィンドウ|창',
 'Notes': 'Жазбалар|Нотатки|Нататкі|Qaydlar|Notizen|Notes|Notas|Note|Notas|Notlar|Notatki|メモ|메모',
 'now': 'қазір|зараз|зараз|hozir|jetzt|maintenant|ahora|ora|agora|şimdi|teraz|今|지금',
}
KK = {'EDGE LIGHT':'ШЕТКІ ЖАРЫҚ','BACKGROUND':'ФОН','Wallpaper':'Тұсқағаз','Wallpaper settings':'Тұсқағаз баптаулары','Settings':'Баптаулар',
 'Light load':'Жеңіл жүктеме','Smooth and sharp':'Тегіс әрі анық','Native resolution':'Экранның өз ажыратымдылығы','Start with Windows':'Windows-пен бірге іске қосу',
 'Recycle Bin':'Қоқыс жәшігі','Sleep display':'Экранды ұйықтату','Display off':'Экранды өшіру','Show everything':'Барлығын көрсету','Open browser':'Браузерді ашу',
 'Search the web here':'Интернеттен осы жерде іздеу','Enable on desktop':'Жұмыс үстелінде қосу','Choose video…':'Бейне таңдау…','Select all\tCtrl+A':'Барлығын таңдау\tCtrl+A',
 'Songs like ':'Ұқсас әндер: ','Live desktop':'Тірі жұмыс үстелі','Island always':'Әрдайым арал','ISLAND DISPLAY':'АРАЛ КӨРІНІСІ','Player and service':'Ойнатқыш және қызмет','CONTROL PLAYER':'ОЙНАТҚЫШТЫ БАСҚАРУ','Controlling':'Басқарылуда'}
def apply(cache):
    for k, row in ROWS.items():
        for l, v in zip(L, row.split('|')): cache[l][k] = v
    for k, v in KK.items(): cache['kk'][k] = v
