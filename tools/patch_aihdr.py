from pathlib import Path
def edit(f, pairs):
    p = Path(f); s = p.read_text(encoding='utf-8')
    for a, b in pairs:
        assert a in s, (f, a[:100]); s = s.replace(a, b, 1)
    p.write_text(s, encoding='utf-8', newline='\n')

# ---- ai.inc: opened from the header icons, not a tab ----
p = Path('src/ai.inc'); s = p.read_text(encoding='utf-8')
s = s.replace('static const WCHAR* const AI_HOME[2]={L"https://claude.ai/",L"https://chatgpt.com/"};',
              'static const WCHAR* const AI_HOME[2]={L"https://claude.ai/recents",L"https://chatgpt.com/"}; /* the chat lists */')
s = s.replace('#define AI_TOP 164.0f   /* content y (logical) where the chat starts */', '#define AI_TOP 162.0f   /* content y (logical) where the chat starts */')
a = 'int want=gOpen&&gTab==T_AI&&!gHidden&&!gDragging&&spOpen.x>=0.985f&&spFade.x>=0.9f&&spW.x==EXW&&spH.x==EXH&&!gAi.failed;'
assert a in s
s = s.replace(a, 'int want=gOpen&&gAiOpen&&!gHidden&&!gDragging&&spOpen.x>=0.985f&&spW.x==EXW&&spH.x==EXH&&!gAi.failed;')
i = s.index('/* service marks drawn in the panel')
s = s[:i] + r'''/* the real service icons (from claude.ai and chatgpt.com), embedded as resources 430/431 */
static GpBitmap* ai_icon(int i){ static GpBitmap* b[2]; static int tried[2]; if(i<0||i>1) return NULL;
  if(!b[i]&&!tried[i]){ tried[i]=1; HRSRC r=FindResourceW(gInst,MAKEINTRESOURCEW(430+i),RT_RCDATA); if(r){ DWORD n=SizeofResource(gInst,r); const BYTE* d=LockResource(LoadResource(gInst,r));
      IStream* st=d?SHCreateMemStream(d,n):NULL; if(st){ GdipCreateBitmapFromStream(st,&b[i]); IStream_Release(st); } } }
  return b[i]; }
static void ai_tile(int i,float x,float y,float s,float r){ GpBitmap* b=ai_icon(i);
  if(i==1) fill_rr(x,y,s,s,r,0xFFFFFFFF);   /* ChatGPT's mark is black on white, like its app icon */
  if(b){ GraphicsState gs; save_g(&gs); GpPath* pp=rr_path(x,y,s,s,r); GdipSetClipPath(G,pp,CombineModeIntersect); GdipDeletePath(pp);
    GdipSetInterpolationMode(G,InterpolationModeHighQualityBicubic); float m=i==1?s*0.14f:0; GdipDrawImageRectI(G,(GpImage*)b,(INT)0,(INT)0,(INT)0,(INT)0);
    GdipDrawImageRect(G,(GpImage*)b,x+m,y+m,s-2*m,s-2*m); rest_g(gs); }
  else { fill_rr(x,y,s,s,r,i?0xFFFFFFFF:0xFFD97757); } }
/* header icons next to the clock */
static void ai_header_icons(float x,float y){
  for(int i=0;i<2;i++){ float s=26,ix=x+i*(s+7); int id=ID_AI_IC0+i; reg(id,ix-2,y-2,s+4,s+4); float t=hv(id); int on=gAiOpen&&gAiWhich==i;
    float g=s+3*t; float gx=ix-(g-s)/2, gy=y-(g-s)/2;
    if(on){ stroke_rr(gx-3,gy-3,g+6,g+6,10,acc_a(0xE0),2); }
    ai_tile(i,gx,gy,g,8); if(!on) stroke_rr(gx+0.5f,gy+0.5f,g-1,g-1,8,0x22FFFFFF,1); } }
static void ai_toggle(int i){ if(gAiOpen&&gAiWhich==i){ gAiOpen=0; kick(); return; } gAiOpen=1; ai_select(i); }
/* replaces the tab content while a chat is open */
static void ai_bar(void){
  static const WCHAR* NM[2]={L"Claude",L"ChatGPT"};
  ai_tile(gAiWhich,24,126,26,8);
  txt(NM[gAiWhich],58,124,200,30,15,1,C_TXT,0,1,1);
  button(ID_AI_NEW,384,124,112,30,WL("+ New chat","+ Новый чат","+ 新对话"),0);
  { float x=502; reg(ID_AI_RELOAD,x,124,30,30); float t=hv(ID_AI_RELOAD); fill_rr(x,124,30,30,15,lerpc(C_CARD,C_CARD2,t)); ARGB c=lerpc(C_TXT2,C_TXT,t); arc(x+15,139,6.5f,40,290,c,1.6f); line(x+20,133,x+22,137,c,1.6f); line(x+22,137,x+18,138,c,1.6f); }
  button(ID_AI_EXT,538,124,112,30,WL("Browser ↗","Браузер ↗","浏览器 ↗"),0);
  { float x=656; reg(ID_AI_CLOSE,x,124,40,30); float t=hv(ID_AI_CLOSE); fill_rr(x,124,40,30,15,lerpc(C_CARD,C_CARD2,t)); ic_x(x+20,139,9,lerpc(C_TXT2,C_TXT,t)); }
  float y=AI_TOP,h=EXH-AI_TOP-12; fill_rr(20,y,680,h,18,C_CARD); stroke_rr(20.5f,y+0.5f,679,h-1,18,0x14FFFFFF,1);
  if(gAi.failed){ txt(WL("Chats need Microsoft Edge WebView2 (part of Windows 11) and WebView2Loader.dll next to CapyOS.exe","Для чатов нужен Microsoft Edge WebView2 (есть в Windows 11) и WebView2Loader.dll рядом с CapyOS.exe","聊天需要 Microsoft Edge WebView2 以及 CapyOS.exe 旁的 WebView2Loader.dll"),60,y+90,600,60,13,0,C_TXT2,1,1,0); return; }
  ai_tile(gAiWhich,340,y+h/2-40,40,12);
  txt(gAi.ctl[gAiWhich]?NM[gAiWhich]:WL("Opening…","Открываю…","正在打开…"),60,y+h/2+8,600,24,14,1,C_TXT2,1,1,1);
}
'''
p.write_text(s, encoding='utf-8', newline='\n')
# fix the stray call left in ai_tile
s = p.read_text(encoding='utf-8'); s = s.replace(' GdipDrawImageRectI(G,(GpImage*)b,(INT)0,(INT)0,(INT)0,(INT)0); \n', '\n'); p.write_text(s, encoding='utf-8', newline='\n')

edit('src/res.rc', [('420 RCDATA "stage/stage.js"', '420 RCDATA "stage/stage.js"\n430 RCDATA "icons/ai_claude.png"\n431 RCDATA "icons/ai_chatgpt.png"')])
edit('src/q1.c', [
 ("enum { T_TR, T_WIN, T_CLIP, T_REC, T_CALC, T_NOTE, T_SRCH, T_SYS, T_WALL, T_AI, T_SET, NT };", "enum { T_TR, T_WIN, T_CLIP, T_REC, T_CALC, T_NOTE, T_SRCH, T_SYS, T_WALL, T_SET, NT };"),
 ('L"Обои",L"ИИ",L"Настройки"};', 'L"Обои",L"Настройки"};'),
 ("ID_AI0=740 /* ..741 */, ID_AI_NEW=742, ID_AI_RELOAD=743, ID_AI_EXT=744,", "ID_AI_IC0=740 /* ..741: header icons */, ID_AI_NEW=742, ID_AI_RELOAD=743, ID_AI_EXT=744, ID_AI_CLOSE=745,"),
 ("static int gAiWhich; /* AI tab: 0 Claude, 1 ChatGPT */", "static int gAiWhich, gAiOpen; /* chat opened from the header icons: 0 Claude, 1 ChatGPT */"),
])
q6 = Path('src/q6.c'); s = q6.read_text(encoding='utf-8')
s = s.replace("    case T_AI: { GpPointF st[8]={{cx,cy-7},{cx+1.8f,cy-1.8f},{cx+7,cy},{cx+1.8f,cy+1.8f},{cx,cy+7},{cx-1.8f,cy+1.8f},{cx-7,cy},{cx-1.8f,cy-1.8f}}; poly(st,8,c); circle(cx+6,cy-6,1.6f,c); } break;\n", "")
# header: icons right after the time
a = '  _snwprintf(b,96,L"%02d:%02d",st.wHour,st.wMinute); txt(b,24,10,160,40,32,1,C_TXT,0,1,1);\n'
assert a in s
s = s.replace(a, a + '  ai_header_icons(24+txt_w(b,32,1)+14,17);\n', 1)
# compact tab bar: icons only, the selected tab opens into a labelled pill; hovered ones show a label bubble
i = s.index('static void draw_tabs(void){'); j = s.index('\nstatic void shimmer(')
s = s[:i] + r'''static int gTabTip=-1; static float gTabTipX;
static void draw_tabs(void){
  fill_rr(20,76,680,44,22,C_CARD); stroke_rr(20.5f,76.5f,679,43,22,0x10FFFFFF,1);
  float wd[NT], tot=0, sel[NT]; const WCHAR* lb[NT];
  for(int i=0;i<NT;i++){ sel[i]=gAiOpen?0:c01(1-fabsf(spTabX.x-i)); lb[i]=ui_lookup(TABS[i]); float lw=txt_w(lb[i],12,1); if(lw>110) lw=110; wd[i]=48+(lw+12)*sel[i]; tot+=wd[i]+4; }
  float x=20+(680-tot+4)/2; gTabTip=-1;
  for(int i=0;i<NT;i++){ float w=wd[i]; reg(ID_TAB0+i,x,80,w,36); float t=hv(ID_TAB0+i), s=sel[i];
    if(s>0.02f){ ARGB a1=acc_a((BYTE)(0x5C*s)), a2=(gAcc2&0xFFFFFF)|((ARGB)(0x5C*s)<<24); fill_grad_rr(x,80,w,36,18,a1,a2); stroke_rr(x+0.5f,80.5f,w-1,35,18,acc_a((BYTE)(0x9C*s)),1); }
    else if(t>0.01f) fill_rr(x,80,w,36,18,(C_CARD2&0xFFFFFF)|((ARGB)(t*200)<<24));
    ARGB col=lerpc(lerpc(C_TXT3,C_TXT2,t),C_TXT,s);
    tab_glyph(i,x+24,98-1.5f*t*(1-s),col);
    if(s>0.05f){ float sa=gA; gA*=c01((s-0.3f)/0.7f); txt(lb[i],x+42,80,w-48,36,12,1,C_TXT,0,1,1); gA=sa; }
    if(t>0.5f&&s<0.5f){ gTabTip=i; gTabTipX=x+w/2; }
    x+=w+4; }
}
/* label bubble for the hovered tab (drawn above the tab content) */
static void tabs_tip(void){ if(gTabTip<0) return; const WCHAR* l=ui_lookup(TABS[gTabTip]); float w=txt_w(l,11.5f,1)+20, x=gTabTipX-w/2; if(x<24) x=24; if(x+w>696) x=696-w;
  float a=c01(hv(ID_TAB0+gTabTip)*2-1); float sa=gA; gA*=a; fill_rr(x,122,w,24,12,C_CARD3); stroke_rr(x+0.5f,122.5f,w-1,23,12,0x22FFFFFF,1); txt(l,x,122,w,24,11.5f,1,C_TXT,1,1,1); gA=sa; }''' + s[j:]
q6.write_text(s, encoding='utf-8', newline='\n')
edit('src/q7.c', [
 ("case T_WALL: tab_wall(); break; case T_AI: tab_ai(); break; case T_SET: tab_set(); break; }", "case T_WALL: tab_wall(); break; case T_SET: tab_set(); break; }"),
 ("  if(id==ID_AI0||id==ID_AI0+1){ ai_select(id-ID_AI0); return; }", "  if(id==ID_AI_IC0||id==ID_AI_IC0+1){ ai_toggle(id-ID_AI_IC0); return; }\n  if(id==ID_AI_CLOSE){ gAiOpen=0; kick(); return; }"),
 ("static void set_tab(int t){ if(t<0||t>=NT) return; if(t!=gTab) gRgbOpen=0;", "static void set_tab(int t){ if(t<0||t>=NT) return; if(t!=gTab) gRgbOpen=0; gAiOpen=0;"),
])
q7 = Path('src/q7.c'); s = q7.read_text(encoding='utf-8')
a = "    switch(gTab){ case T_TR: tab_tr(); break;"
assert a in s
s = s.replace(a, "    if(gAiOpen) ai_bar(); else\n" + a, 1)
# tooltip after the tab content
a = "    rest_g(st2); gOY=oy; gA=al;\n"
assert a in s
s = s.replace(a, a + "    tabs_tip();\n", 1)
q7.write_text(s, encoding='utf-8', newline='\n')
print('header AI patched')
