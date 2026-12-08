import re, sys, json
from pathlib import Path
src = Path(sys.argv[1])
st = (src / 'strings.rs').read_text(encoding='utf-8')
i = st.index('I18N_EN'); j = st.index('];', i)
en_tab = set(re.findall(r'"((?:[^"\\]|\\.)*)"', st[i:j]))
ui_tab = set(re.findall(r'\["((?:[^"\\]|\\.)*)",', st[st.index('UI_STRINGS'):st.index('];', st.index('UI_STRINGS'))]))
missing = {}
for f in sorted(src.glob('*.rs')):
    if f.name == 'strings.rs': continue
    t = f.read_text(encoding='utf-8')
    for m in re.finditer(r'\bWL\(\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"', t):
        en = m.group(1)
        if en not in en_tab: missing.setdefault(en, (m.group(2), f.name))
print(len(missing), 'WL strings without a 15-language translation;', len(en_tab), 'in the table')
ui_missing = [u for u in ui_tab if u not in en_tab]
print(len(ui_missing), 'UI table strings without translation')
json.dump({'wl': {k: v[0] for k, v in missing.items()}, 'ui': ui_missing}, open(sys.argv[2], 'w', encoding='utf-8'), ensure_ascii=False, indent=0)
