"""Port the 3.13 string tables (gUiStrings in q1.c, i18n.inc) to nb-port/src/strings.rs unchanged."""
import re
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / 'nb' / 'src'
LIT = re.compile(r'L"((?:[^"\\]|\\.)*)"')

def lits(s):
    return [m.group(1) for m in LIT.finditer(s)]

q1 = (SRC / 'q1.c').read_text(encoding='utf-8')
a = q1.index('gUiStrings[][3]={'); b = q1.index('};', a)
ui = lits(q1[a:b])
assert len(ui) % 3 == 0
i18n = (SRC / 'i18n.inc').read_text(encoding='utf-8')
n = int(re.search(r'#define I18N_N (\d+)', i18n).group(1))
nl = int(re.search(r'#define I18N_NL (\d+)', i18n).group(1))
e0 = i18n.index('I18N_EN['); e1 = i18n.index('};', e0)
en = lits(i18n[e0:e1]); assert len(en) == n
t0 = i18n.index('I18N_TR['); t1 = i18n.rindex('};')
tr = lits(i18n[t0:t1]); assert len(tr) == n * nl, (len(tr), n * nl)

def q(s): return '"' + s + '"'
out = ['//! Ported from 3.13 (q1.c gUiStrings, i18n.inc) by tools/port_strings.py. Do not edit.', '',
       '#[rustfmt::skip]', 'pub static UI_STRINGS: [[&str; 3]; %d] = [' % (len(ui) // 3)]
for i in range(0, len(ui), 3):
    out.append('    [%s, %s, %s],' % (q(ui[i]), q(ui[i + 1]), q(ui[i + 2])))
out += ['];', '', 'pub const I18N_N: usize = %d;' % n, 'pub const I18N_NL: usize = %d;' % nl,
        '#[rustfmt::skip]', 'pub static I18N_EN: [&str; I18N_N] = [']
out += ['    %s,' % q(s) for s in en]
out += ['];', '#[rustfmt::skip]', 'pub static I18N_TR: [[&str; I18N_N]; I18N_NL] = [']
for k in range(nl):
    out.append('    [')
    out += ['        %s,' % q(s) for s in tr[k * n:(k + 1) * n]]
    out.append('    ],')
out += ['];', '']
(ROOT / 'nb-port' / 'src' / 'strings.rs').write_text('\n'.join(out), encoding='utf-8', newline='\n')
print('ui', len(ui) // 3, 'i18n', n, nl)
