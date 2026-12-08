from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')
edit('tests/structural_test.py', [
 ("# AI tab: Claude and ChatGPT in an owned WebView2 popup over the panel",
  "# Claude and ChatGPT: real icons next to the clock open the chat list in an owned WebView2 popup over the panel"),
 ("assert 'T_AI, T_SET, NT' in q1 and '#include \"ai.inc\"' in q6 and 'case T_AI: tab_ai(); break;' in q7",
  "assert 'T_WALL, T_SET, NT' in q1 and '#include \"ai.inc\"' in q6 and 'ai_header_icons(24+txt_w(b,32,1)+14,17);' in q6\n"
  "assert 'if(gAiOpen) ai_bar(); else' in q7 and 'ai_toggle(id-ID_AI_IC0)' in q7\n"
  "assert '430 RCDATA \"icons/ai_claude.png\"' in rc and '431 RCDATA \"icons/ai_chatgpt.png\"' in rc\n"
  "assert (src / 'icons' / 'ai_claude.png').is_file() and (src / 'icons' / 'ai_chatgpt.png').is_file()\n"
  "assert 'static void tabs_tip(void)' in q6                             # compact icon tab bar with labels on hover"),
 ("assert 'https://claude.ai/' in ai", "assert 'https://claude.ai/recents' in ai"),
])
edit('ПРОЧТИ.txt', [
 ("""• Вкладка «ИИ»: Claude и ChatGPT прямо в шторке. Переключение между ними, «Новый чат», обновить, открыть в браузере.
  Вход нужен один раз — CapyOS его запоминает. Список чатов, история и новые сообщения — внутри окна,
  как на сайте. Окно чата появляется поверх шторки и чуть ниже неё, чтобы было где читать.
  Пока вкладка закрыта больше минуты, страницы «засыпают» и не тратят ресурсы.""",
  """• Claude и ChatGPT — настоящие значки рядом с часами. Нажали — открылся список ваших чатов прямо в шторке
  (поверх вкладок и чуть ниже шторки, чтобы было где читать); там же можно открыть любой чат и писать.
  Сверху: «Новый чат», обновить, открыть в браузере, закрыть (×). Повторное нажатие на значок — закрыть.
  Вход нужен один раз — CapyOS его запоминает. Через минуту после закрытия страницы «засыпают».
• Меню вкладок сжато: только значки, у выбранной вкладки — подпись, у остальных — подсказка при наведении."""),
 ("• claude.ai и chatgpt.com — только когда открыта вкладка «ИИ».", "• claude.ai и chatgpt.com — только после нажатия на их значок."),
])
edit('README-3.13.txt', [
 ("  AI tab        src/ai.inc: Claude and ChatGPT in an owned, non-layered WebView2 popup placed over the tab's content area\n                (and below the panel).",
  "  Chats         src/ai.inc: the real Claude / ChatGPT icons (resources 430/431, from claude.ai and chatgpt.com) sit next to\n                the clock; a click opens that service's chat list in an owned, non-layered WebView2 popup placed over the\n                tab content area (and below the panel); the panel shows a slim bar (new chat, reload, browser, close)."),
 ("  RGB studio", "  Tab bar       icons only; the selected tab opens into a labelled pill, hovered tabs show a label bubble.\n  RGB studio"),
 ("  AI tab: Google may refuse", "  Chats: Google may refuse"),
])
print('docs ok')
