from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')
langs = [("", "Авто", "Auto"), ("ru", "RU", "Русский"), ("en", "EN", "English"), ("kk", "KK", "Қазақша"), ("de", "DE", "Deutsch"), ("fr", "FR", "Français"),
 ("es", "ES", "Español"), ("it", "IT", "Italiano"), ("pt", "PT", "Português"), ("tr", "TR", "Türkçe"), ("pl", "PL", "Polski"), ("zh-CN", "ZH", "中文"),
 ("ja", "JA", "日本語"), ("ko", "KO", "한국어"), ("ar", "AR", "العربية"), ("hi", "HI", "Hindi"), ("uz", "UZ", "Oʻzbekcha"), ("be", "BE", "Беларуская"),
 ("az", "AZ", "Azərbaycan"), ("hy", "HY", "Հայերեն"), ("ka", "KA", "ქართული"), ("ky", "KY", "Кыргызча"), ("tg", "TG", "Тоҷикӣ"), ("tk", "TK", "Türkmen"),
 ("mn", "MN", "Монгол"), ("fa", "FA", "فارسی"), ("iw", "HE", "עברית"), ("nl", "NL", "Nederlands"), ("sv", "SV", "Svenska"), ("fi", "FI", "Suomi"),
 ("cs", "CS", "Čeština"), ("ro", "RO", "Română"), ("hu", "HU", "Magyar"), ("el", "EL", "Ελληνικά"), ("bg", "BG", "Български"), ("sr", "SR", "Српски"),
 ("id", "ID", "Indonesia"), ("vi", "VI", "Tiếng Việt"), ("th", "TH", "Thai"), ("no", "NO", "Norsk")]
assert len(langs) == 40
c = ','.join('"%s"' % l[0] for l in langs); n = ','.join('L"%s"' % l[1] for l in langs); nn = ','.join('L"%s"' % l[2] for l in langs)
edit('src/q1.c', [
 ('static const char* LANGC[]={"","ru","en","de","fr","es","it","tr","uk","zh-CN","ja","ko"};', 'static const char* LANGC[]={%s};' % c),
 ('static const WCHAR* LANGN[]={L"Авто",L"RU",L"EN",L"DE",L"FR",L"ES",L"IT",L"TR",L"UK",L"ZH",L"JA",L"KO"};', 'static const WCHAR* LANGN[]={%s};\nstatic const WCHAR* LANGNN[]={%s}; /* native names for the full list */' % (n, nn)),
 ('#define NLANG 12', '#define NLANG 40 /* ids ID_LANG0..ID_LANG0+39 */\n#define ID_LANG_MORE 58\nstatic int gLangGrid; /* translator: the full language list is open */'),
])
q6 = Path('src/q6.c'); s = q6.read_text(encoding='utf-8')
a = '  for(int i=0;i<NLANG;i++) chip(ID_LANG0+i,24+i*48,124,44,26,ui_lookup(LANGN[i]),gLang==i);\n'
assert a in s
s = s.replace(a, r'''  /* quick row: the usual languages (+ the chosen one), the rest under "More" */
  { static const int FAV[8]={0,1,2,3,4,5,6,11}; float x=24; int inFav=0;
    for(int k=0;k<8;k++){ int i=FAV[k]; float w=i==0?54:44; chip(ID_LANG0+i,x,124,w,26,ui_lookup(LANGN[i]),gLang==i&&!gLangGrid); x+=w+4; if(i==gLang) inFav=1; }
    if(!inFav){ chip(ID_LANG0+gLang,x,124,44,26,LANGN[gLang],!gLangGrid); x+=48; }
    chip(ID_LANG_MORE,x,124,96,26,gLangGrid?WL("Close","Закрыть","关闭"):WL("More…","Ещё…","更多…"),gLangGrid); }
  if(gLangGrid){ /* the full list over the translator */
    fill_rr(24,158,672,268,18,C_CARD); stroke_rr(24.5f,158.5f,671,267,18,0x14FFFFFF,1);
    for(int i=1;i<NLANG;i++){ int k=i-1; float x=34+(k%6)*110.5f, y=168+(k/6)*36.5f, w=104, h=32; int id=ID_LANG0+i; reg(id,x,y,w,h); float t=hv(id); int sel=gLang==i;
      fill_rr(x,y,w,h,10,sel?lerpc(C_CARD2,gAcc,0.35f):lerpc(C_CARD,C_CARD2,t)); if(sel) stroke_rr(x+0.5f,y+0.5f,w-1,h-1,10,acc_a(0xC0),1);
      txt(LANGN[i],x+8,y,26,h,10.5f,1,sel?C_TXT:C_TXT3,0,1,1);
      int st=!wcscmp(LANGN[i],L"ZH")?5:!wcscmp(LANGN[i],L"JA")?6:!wcscmp(LANGN[i],L"KO")?7:0; txt(LANGNN[i],x+34,y,w-38,h,11.5f,st,C_TXT,0,1,1); }
    return; }
''', 1)
q6.write_text(s, encoding='utf-8', newline='\n')
edit('src/q7.c', [
 ("  else if(id>=ID_LANG0&&id<ID_LANG0+NLANG){ gLang=id-ID_LANG0; save_settings(); start_translate(); }",
  "  else if(id==ID_LANG_MORE){ gLangGrid=!gLangGrid; kick(); }\n  else if(id>=ID_LANG0&&id<ID_LANG0+NLANG){ gLang=id-ID_LANG0; gLangGrid=0; save_settings(); start_translate(); }"),
])
print('translator langs ok')
