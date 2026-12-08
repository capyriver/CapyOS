from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')
edit('tests/structural_test.py', [
 ("assert 'CLK_H' in js and 'ghi' in js", "assert 'CLK_DEF' in js and 'clockDown' in js and 'clockMove' in js and \"send('A|clock|'\" in js   # movable, stretchable clock\n"
  "assert 'L\"clock\"' in ws and 'StageClockW' in w                         # its place is remembered\n"
  "assert 'ratio < 0.85' in js                                              # tall clock: hours above minutes\n"
  "assert 'ghi' in js"),
])
edit('ПРОЧТИ.txt', [
 ("• Часы как на экране блокировки iPhone: высокие вытянутые цифры со скруглёнными краями, «стеклянные» —\n  светлая кромка сверху-слева, мягкая тень снизу-справа, матовое стекло; список треков лежит поверх часов.",
  "• Часы как на экране блокировки iPhone: вытянутые цифры со скруглёнными краями из матового стекла —\n  светлая кромка сверху-слева, мягкая тень снизу-справа. Стоят посередине экрана.\n"
  "  Наведите на часы — появится рамка с ручками: тяните за середину, чтобы передвинуть; за левый/правый край —\n"
  "  в ширину; за верхний/нижний — в длину; за угол — в обе стороны. Если часы выше, чем шире, часы и минуты\n"
  "  встают друг над другом, как на iPhone. Двойной клик по часам — вернуть на место. Положение запоминается."),
])
edit('README-3.13.txt', [
 ("  Clock         canvas masks:", "  Clock         a flat element above the 3D world's back plane: drag to move, edge/corner handles to stretch, double-click to\n"
  "                reset; the rectangle is sent as A|clock|x,y,w,h and kept in StageClockX/Y/W/H. Masks are rebuilt for the new\n"
  "                proportions; ratio < 0.85 stacks hours over minutes.\n                canvas masks:"),
])
print('final4 ok')
