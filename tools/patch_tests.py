from pathlib import Path
p = Path('tests/structural_test.py'); s = p.read_text(encoding='utf-8')
add = r'''
# 3.11-3.13: no ads in the clip view, hardware-decodable video, glass clock
ws = (src / 'webstage.inc').read_text(encoding='utf-8'); js = (src / 'stage' / 'stage.js').read_text(encoding='utf-8')
assert 'WS_ADBLOCK' in ws and 'doubleclick.net' in ws and 'adPlacements' in js and 'playerAds' in js
assert 'av01' in js and 'isTypeSupported' in js                       # AV1 off: VP9/H.264 decode on the GPU
assert 'NBSix' in js and 'backdrop-filter' in js and 'pickQuality' in js
# double-click plays the track in the YouTube Music app (no plain browser tab)
assert 'chrome_proxy.exe' in ws and 'cinhimbnkkaeohfgghhklpknlkffjgod' in ws and 'ytm_handoff' in ws
assert "'PAUSE'" in ps
# AI tab: Claude and ChatGPT in an owned WebView2 popup over the panel
ai = (src / 'ai.inc').read_text(encoding='utf-8'); q8 = (src / 'q8.c').read_text(encoding='utf-8')
assert 'T_AI, T_SET, NT' in q1 and '#include "ai.inc"' in q6 and 'case T_AI: tab_ai(); break;' in q7
assert 'https://claude.ai/' in ai and 'https://chatgpt.com/' in ai and r'CapyOS\\AI' in ai
assert '!ai_is((HWND)lp)' in q8 and 'ai_owns_fg()' in q8 and 'ai_destroy();' in q8   # clicking the chat keeps the panel open
assert 'TrySuspend' in ai                                              # hidden chats cost nothing
# RGB studio inside the panel instead of the Windows colour dialog
rg = (src / 'rgb.inc').read_text(encoding='utf-8')
assert 'static void tab_rgb(void)' in rg and 'hsv_rgb' in rg and 'RGB_PRESETS' in rg and 'if(gRgbOpen){ tab_rgb(); return; }' in q6
assert 'rgb_open();' in q7 and 'wall_pick_color();' not in q7 and 'gRgbDrag' in q8
# 16 interface languages
i18 = (src / 'i18n.inc').read_text(encoding='utf-8')
assert '#define NUI 16' in q1 and '#include "i18n.inc"' in q1 and 'static const WCHAR* tr_x(' in q1
assert '#define I18N_NL 13' in i18 and 'Қазақша' in q1 and 'tr_x(L##en)' in w and '%NUI' in q3
for code in ('kk', 'uk', 'be', 'uz', 'de', 'fr', 'es', 'it', 'pt', 'tr', 'pl', 'ja', 'ko'):
    assert ('    ' + code + ': { cont:') in js, code
'''
i = s.rindex('\nprint('); s = s[:i] + add + s[i:]
s = s.replace('# CapyOS 3.10 structural checks', '# CapyOS 3.13 structural checks')
p.write_text(s, encoding='utf-8', newline='\n'); print('tests patched')
