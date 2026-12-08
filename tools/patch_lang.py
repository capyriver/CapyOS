from pathlib import Path
def edit(f,pairs):
    p=Path(f); s=p.read_text(encoding='utf-8')
    for a,b in pairs:
        assert a in s,(f,a[:100]); s=s.replace(a,b,1)
    p.write_text(s,encoding='utf-8',newline='\n')

edit('src/q1.c',[
 ("static int gUiLang; /* 0 English, 1 Russian, 2 Simplified Chinese */",
  "static int gUiLang; /* 0 English, 1 Russian, 2 Simplified Chinese, 3.. see UI_CODE */\n"
  "#define NUI 16\n"
  "static const WCHAR* const UI_LANG_NAME[NUI]={L\"English\",L\"Русский\",L\"中文\",L\"Қазақша\",L\"Українська\",L\"Беларуская\",L\"Oʻzbekcha\",L\"Deutsch\",L\"Français\",L\"Español\",L\"Italiano\",L\"Português\",L\"Türkçe\",L\"Polski\",L\"日本語\",L\"한국어\"};\n"
  "static const WCHAR* const UI_LANG_EN[NUI]={L\"English\",L\"Russian\",L\"Chinese\",L\"Kazakh\",L\"Ukrainian\",L\"Belarusian\",L\"Uzbek\",L\"German\",L\"French\",L\"Spanish\",L\"Italian\",L\"Portuguese\",L\"Turkish\",L\"Polish\",L\"Japanese\",L\"Korean\"};\n"
  "static const WCHAR* const UI_CODE[NUI]={L\"en\",L\"ru\",L\"zh\",L\"kk\",L\"uk\",L\"be\",L\"uz\",L\"de\",L\"fr\",L\"es\",L\"it\",L\"pt\",L\"tr\",L\"pl\",L\"ja\",L\"ko\"};\n"
  "static const WCHAR* const UI_LOCALE[NUI]={L\"en-US\",L\"ru-RU\",L\"zh-CN\",L\"kk-KZ\",L\"uk-UA\",L\"be-BY\",L\"uz-Latn-UZ\",L\"de-DE\",L\"fr-FR\",L\"es-ES\",L\"it-IT\",L\"pt-BR\",L\"tr-TR\",L\"pl-PL\",L\"ja-JP\",L\"ko-KR\"};\n"
  "#include \"i18n.inc\"\n"
  "/* languages after the first three: look the English text up in the generated table */\n"
  "static const WCHAR* tr_x(const WCHAR* en){ if(gUiLang<3||gUiLang>=NUI||!en) return en; int lo=0,hi=I18N_N-1; while(lo<=hi){ int m=(lo+hi)/2, c=wcscmp(en,I18N_EN[m]); if(!c) return I18N_TR[gUiLang-3][m]; if(c<0) hi=m-1; else lo=m+1; } return en; }"),
 ("#define UI(n) (gUiStrings[(n)][gUiLang])","#define UI(n) (gUiLang<3?gUiStrings[(n)][gUiLang]:tr_x(gUiStrings[(n)][0]))"),
 ("static const WCHAR* ui_lookup(const WCHAR* s){ if(!s||gUiLang==1) return s; for(unsigned i=0;i<sizeof(gUiStrings)/sizeof(gUiStrings[0]);i++) if(!wcscmp(s,gUiStrings[i][1])) return gUiStrings[i][gUiLang]; return s; }",
  "static const WCHAR* ui_lookup(const WCHAR* s){ if(!s||gUiLang==1) return s; for(unsigned i=0;i<sizeof(gUiStrings)/sizeof(gUiStrings[0]);i++) if(!wcscmp(s,gUiStrings[i][1])) return gUiLang<3?gUiStrings[i][gUiLang]:tr_x(gUiStrings[i][0]); return s; }"),
 ("static GpFontFamily *famUI,*famSemi,*famLight,*famSym,*famCn;","static GpFontFamily *famUI,*famSemi,*famLight,*famSym,*famCn,*famJa,*famKo;"),
])
edit('src/wall.inc',[
 ("#define WL(en,ru,zh) (gUiLang==1?L##ru:(gUiLang==2?L##zh:L##en))","#define WL(en,ru,zh) (gUiLang==1?L##ru:(gUiLang==2?L##zh:(gUiLang==0?L##en:tr_x(L##en))))"),
 ('GetDateFormatEx(gUiLang==1?L"ru-RU":gUiLang==2?L"zh-CN":L"en-US",0,&st,gUiLang==1?L"ddd, d MMM":gUiLang==2?L"M月d日 ddd":L"ddd MMM d",date,64,NULL);',
  'GetDateFormatEx(UI_LOCALE[gUiLang%NUI],0,&st,gUiLang==2?L"M月d日 ddd":gUiLang==0?L"ddd MMM d":L"ddd, d MMM",date,64,NULL);'),
])
edit('src/webstage.inc',[('jb_q(&j,gUiLang==1?L"ru":gUiLang==2?L"zh":L"en");','jb_q(&j,UI_CODE[gUiLang%NUI]);')])
edit('src/q2.c',[
 ("  GpFont* f=0; GpFontFamily* fam=st==1?famSemi:(st==2?famSym:(st==3?famLight:(st>=4?famCn:famUI)));\n  if(gUiLang==2 && st!=2 && famCn) fam=famCn;\n  int style=((st==1||st==4)&&(fam==famUI||fam==famCn))?FontStyleBold:FontStyleRegular; /* 4: CJK bold, 5: CJK regular */",
  "  GpFont* f=0; GpFontFamily* fam=st==1?famSemi:(st==2?famSym:(st==3?famLight:(st>=6?(st==6?famJa:famKo):(st>=4?famCn:famUI))));\n"
  "  if(st<4&&st!=2){ if(gUiLang==2&&famCn) fam=famCn; else if(gUiLang==14&&famJa) fam=famJa; else if(gUiLang==15&&famKo) fam=famKo; }\n"
  "  int style=((st==1||st==4||st==6||st==7)&&(fam==famUI||fam==famCn||fam==famJa||fam==famKo))?FontStyleBold:FontStyleRegular; /* 4/5: Chinese, 6: Japanese, 7: Korean */"),
])
edit('src/q8.c',[
 ('  if(GdipCreateFontFamilyFromName(L"Microsoft YaHei UI",0,&famCn)!=Ok) famCn=famUI;',
  '  if(GdipCreateFontFamilyFromName(L"Microsoft YaHei UI",0,&famCn)!=Ok) famCn=famUI;\n'
  '  if(GdipCreateFontFamilyFromName(L"Yu Gothic UI",0,&famJa)!=Ok&&GdipCreateFontFamilyFromName(L"Meiryo UI",0,&famJa)!=Ok) famJa=famCn;\n'
  '  if(GdipCreateFontFamilyFromName(L"Malgun Gothic",0,&famKo)!=Ok) famKo=famUI;'),
])
q3=Path('src/q3.c'); s=q3.read_text(encoding='utf-8'); a='gUiLang=rd_dw(k,L"UILanguage",0)%3;'; assert a in s; q3.write_text(s.replace(a,'gUiLang=rd_dw(k,L"UILanguage",0)%NUI;'),encoding='utf-8',newline='\n')
edit('src/q7.c',[("if(id>=ID_SET_LANG0&&id<ID_SET_LANG0+3){","if(id>=ID_SET_LANG0&&id<ID_SET_LANG0+NUI){")])
# settings tab: 4x4 language grid + compact island cards
q6=Path('src/q6.c'); s=q6.read_text(encoding='utf-8')
i=s.index('static void tab_set(void){'); j=s.index('\nstatic void tab_sys(void){')
s=s[:i]+r'''static void tab_set(void){
  txt(WL("INTERFACE LANGUAGE","ЯЗЫК ИНТЕРФЕЙСА","界面语言"),26,124,400,18,10.5f,1,C_TXT3,0,1,1);
  txt(L"CapyOS 3.13 · Ctrl+Alt+N",420,124,274,18,10.5f,0,C_TXT3,2,1,1);
  for(int i=0;i<NUI;i++){ float x=24+(i%4)*169,y=146+(i/4)*42,w=163,h=36; reg(ID_SET_LANG0+i,x,y,w,h); float t=hv(ID_SET_LANG0+i); int sel=gUiLang==i;
    fill_rr(x,y,w,h,12,sel?lerpc(C_CARD,gAcc,0.18f):lerpc(C_CARD,C_CARD2,t));
    if(sel) stroke_rr(x+0.75f,y+0.75f,w-1.5f,h-1.5f,12,acc_a(0xD0),1.5f); else stroke_rr(x+0.5f,y+0.5f,w-1,h-1,12,lerpc(0x10FFFFFF,0x24FFFFFF,t),1);
    int fs=i==2?4:i==14?6:i==15?7:1;
    txt(UI_LANG_NAME[i],x+12,y+1,w-40,20,13,fs,C_TXT,0,1,1); txt(UI_LANG_EN[i],x+12,y+18,w-40,15,10,0,C_TXT3,0,1,1);
    float cx=x+w-18,cy=y+h/2; if(sel){ circle(cx,cy,8,gAcc); ic_check(cx,cy,7,acc_ink()); } else ring(cx,cy,7,lerpc(0x30FFFFFF,0x70FFFFFF,t),1.3f); }
  txt(WL("ISLAND DISPLAY","ВИД ОСТРОВКА","灵动岛样式"),26,316,400,18,10.5f,1,C_TXT3,0,1,1);
  for(int i=0;i<2;i++){ float x=24+i*340,y=336,w=332,h=90; reg(ID_SET_ISL0+i,x,y,w,h); float t=hv(ID_SET_ISL0+i); int sel=gIslandMode==i;
    fill_rr(x,y,w,h,18,sel?lerpc(C_CARD,gAcc,0.12f):lerpc(C_CARD,C_CARD2,t));
    if(sel) stroke_rr(x+0.75f,y+0.75f,w-1.5f,h-1.5f,18,acc_a(0xD0),1.5f); else stroke_rr(x+0.5f,y+0.5f,w-1,h-1,18,lerpc(0x10FFFFFF,0x24FFFFFF,t),1);
    float px=x+12,py=y+12,pw=118,ph=66; fill_grad_rr(px,py,pw,ph,12,lerpc(0xFF1B1B26,gAcc,0.30f),0xFF0E0E13); stroke_rr(px+0.5f,py+0.5f,pw-1,ph-1,12,0x18FFFFFF,1);
    int live=sel||t>0.01f; float e=live?0.5f+0.5f*sinf(now()*0.0028f+i*1.3f):0.15f; if(live) gSysAnim=1;
    float pwid=40+44*e, phh=12+14*e, rr2=phh/2<8?phh/2:8+(phh-14)*0.3f;
    GraphicsState gs; save_g(&gs); clip_rect(px,py,pw,ph);
    if(i==0){ fill_rr(px+pw/2-pwid/2,py-10,pwid,phh+10,8,0xFF000000); }
    else { fill_rr(px+pw/2-pwid/2,py+7,pwid,phh,rr2,0xFF000000); stroke_rr(px+pw/2-pwid/2+0.5f,py+7.5f,pwid-1,phh-1,rr2,0x22FFFFFF,1); }
    rest_g(gs);
    txt(i?WL("Island always","Островок всегда","始终灵动岛"):WL("As now","Как сейчас","保持现状"),x+142,y+12,w-180,22,14,1,C_TXT,0,1,1);
    txt(i?WL("Floating capsule with a gap from the edge — collapsed and open","Плавающая капсула с отступом от края — и свёрнутая, и раскрытая","与屏幕边缘保持间距的悬浮胶囊，收起和展开时均如此"):WL("Attached to the screen edge and unfolds from it","Прилегает к краю экрана и раскрывается из него","贴合屏幕边缘并从中展开"),x+142,y+36,w-154,44,11,0,C_TXT2,0,0,0);
    float cx=x+w-22,cy=y+23; if(sel){ circle(cx,cy,9,gAcc); ic_check(cx,cy,8,acc_ink()); } else ring(cx,cy,8,lerpc(0x40FFFFFF,0x80FFFFFF,t),1.5f); }
}'''+s[j:]
q6.write_text(s,encoding='utf-8',newline='\n')
# stage: date locale for every language
js=Path('src/stage/stage.js'); t=js.read_text(encoding='utf-8')
a="const loc = lang === 'ru' ? 'ru-RU' : lang === 'zh' ? 'zh-CN' : 'en-US';"
assert a in t
t=t.replace(a,"const loc = ({ en: 'en-US', ru: 'ru-RU', zh: 'zh-CN', kk: 'kk-KZ', uk: 'uk-UA', be: 'be-BY', uz: 'uz-Latn-UZ', de: 'de-DE', fr: 'fr-FR', es: 'es-ES', it: 'it-IT', pt: 'pt-BR', tr: 'tr-TR', pl: 'pl-PL', ja: 'ja-JP', ko: 'ko-KR' })[lang] || 'en-US';")
a="#nbx,#nbx *{box-sizing:border-box;margin:0;padding:0;font-family:'Segoe UI Variable Display','Segoe UI',sans-serif;"
assert a in t
t=t.replace(a,"#nbx,#nbx *{box-sizing:border-box;margin:0;padding:0;font-family:'Segoe UI Variable Display','Segoe UI','Yu Gothic UI','Malgun Gothic','Microsoft YaHei UI',sans-serif;")
js.write_text(t,encoding='utf-8',newline='\n')
print('lang patched')
