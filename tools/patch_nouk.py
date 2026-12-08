from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')
edit('src/q1.c', [
 ('#define NUI 16', '#define NUI 15'),
 ('L"Қазақша",L"Українська",L"Беларуская"', 'L"Қазақша",L"Беларуская"'),
 ('L"Kazakh",L"Ukrainian",L"Belarusian"', 'L"Kazakh",L"Belarusian"'),
 ('L"kk",L"uk",L"be"', 'L"kk",L"be"'),
 ('L"kk-KZ",L"uk-UA",L"be-BY"', 'L"kk-KZ",L"be-BY"'),
])
edit('src/q2.c', [('else if(gUiLang==14&&famJa) fam=famJa; else if(gUiLang==15&&famKo) fam=famKo;', 'else if(gUiLang==13&&famJa) fam=famJa; else if(gUiLang==14&&famKo) fam=famKo;')])
edit('src/q6.c', [('int fs=i==2?4:i==14?6:i==15?7:1;', 'int fs=i==2?4:i==13?6:i==14?7:1;')])
edit('../tools/i18n_gen.py', [("LANGS = ['kk', 'uk', 'be', 'uz', 'de', 'fr', 'es', 'it', 'pt', 'tr', 'pl', 'ja', 'ko']  # ui index 3..15",
                              "LANGS = ['kk', 'be', 'uz', 'de', 'fr', 'es', 'it', 'pt', 'tr', 'pl', 'ja', 'ko']  # ui index 3..14")])
edit('src/stage/stage.js', [("kk: 'kk-KZ', uk: 'uk-UA', be: 'be-BY'", "kk: 'kk-KZ', be: 'be-BY'")])
edit('tests/structural_test.py', [
 ("assert '#define NUI 16' in q1", "assert '#define NUI 15' in q1 and 'Українська' not in q1 and '\"uk\"' not in q1"),
 ("assert '#define I18N_NL 13' in i18", "assert '#define I18N_NL 12' in i18"),
 ("for code in ('kk', 'uk', 'be',", "assert '    uk: {' not in js\nfor code in ('kk', 'be',"),
])
print('no uk ok')
