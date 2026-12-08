from pathlib import Path
def rep(f,a,b,cnt=1):
    p=Path(f); s=p.read_text(encoding='utf-8'); assert a in s,(f,a[:90]); s=s.replace(a,b,cnt); p.write_text(s,encoding='utf-8',newline='\n')
# ---------------- q1: palette, tabs, ids, globals
rep('q1.c','#define C_CARD  0xFF1C1C1E\n#define C_CARD2 0xFF2C2C2E\n#define C_CARD3 0xFF3A3A3C','#define C_CARD  0xFF17171C\n#define C_CARD2 0xFF24242B\n#define C_CARD3 0xFF32323B')
rep('q1.c','#define C_TXT2  0xFFD6D6DC\n#define C_TXT3  0xFFAEAEB6','#define C_TXT2  0xFFC9C9D3\n#define C_TXT3  0xFF8E8E9A')
rep('q1.c','T_SYS, T_WALL, NT };','T_SYS, T_WALL, T_SET, NT };')
rep('q1.c','ID_RGB_WIDTH, ID_RGB_POWER, ID_RGB_MUSIC };','ID_RGB_WIDTH, ID_RGB_POWER, ID_RGB_MUSIC,\n  ID_ST_CAR=690, ID_ST_LIST=691, ID_SET_LANG0=700 /* ..702 */, ID_SET_ISL0=705 /* ..706 */ };')
rep('q1.c','L"Система",L"Обои"};','L"Система",L"Обои",L"Настройки"};')
rep('q1.c','  {L"Wallpaper",L"Обои",L"壁纸"},\n};','  {L"Wallpaper",L"Обои",L"壁纸"},\n  {L"Settings",L"Настройки",L"设置"},\n};')
rep('q1.c','static int gDev; /*','static int gIslandMode; /* 0: as now (attached notch), 1: floating island always */\nstatic ARGB gAcc=0xFFE8324F, gAcc2=0xFF9B3CF0; /* interface accent, follows the album cover */\nstatic float gHv[720]; /* eased hover state per hit id */\nstatic int gDev; /*')
# ---------------- q2: widgets
rep('q2.c','static int reg(int id,float x,float y,float w,float h){ if(gNH<400 && gA>0.4f){ Hit hh={id,x+gOX,y+gOY,w,h}; gHits[gNH++]=hh; } return gHot==id; }',
'''static int reg(int id,float x,float y,float w,float h){ if(gNH<400 && gA>0.4f){ Hit hh={id,x+gOX,y+gOY,w,h}; gHits[gNH++]=hh; } int hot=gHot==id;
  if(id>0&&id<720){ float t=hot?1.f:0.f, v=gHv[id]; if(fabsf(t-v)>0.004f){ gHv[id]=v+(t-v)*(1-expf(-gUiDt*(hot?20.f:11.f))); gSysAnim=1; } else gHv[id]=t; }
  return hot; }
static float hv(int id){ return id>0&&id<720?gHv[id]:0; }
static ARGB acc_a(int a){ return (gAcc&0xFFFFFF)|((ARGB)(a&255)<<24); }
static ARGB acc_ink(void){ int r=(gAcc>>16)&255,g=(gAcc>>8)&255,b=gAcc&255; return (0.299f*r+0.587f*g+0.114f*b)>168?0xFF111114:0xFFFFFFFF; }''')
rep('q2.c','static void circle(float cx','''static void fill_grad_rr(float x,float y,float w,float h,float r,ARGB c1,ARGB c2){ if(w<=0||h<=0) return; GpPath* p=rr_path(x,y,w,h,r); GpPointF a={x,y},b={x+w,y+h}; GpLineGradient* lg=0;
  if(GdipCreateLineBrush(&a,&b,AC(c1),AC(c2),WrapModeTileFlipXY,&lg)==Ok){ GdipFillPath(G,(GpBrush*)lg,p); GdipDeleteBrush((GpBrush*)lg); } GdipDeletePath(p); }
static void circle(float cx''')
rep('q2.c','''  GpFont* f=0; GpFontFamily* fam=st==1?famSemi:(st==2?famSym:(st==3?famLight:famUI));
  if(gUiLang==2 && st!=2 && famCn) fam=famCn;
  int style=(st==1&&(fam==famUI||fam==famCn))?FontStyleBold:FontStyleRegular;''','''  GpFont* f=0; GpFontFamily* fam=st==1?famSemi:(st==2?famSym:(st==3?famLight:(st>=4?famCn:famUI)));
  if(gUiLang==2 && st!=2 && famCn) fam=famCn;
  int style=((st==1||st==4)&&(fam==famUI||fam==famCn))?FontStyleBold:FontStyleRegular; /* 4: CJK bold, 5: CJK regular */''')
a=Path('q2.c').read_text(encoding='utf-8')
i=a.index('static int button(int id'); j=a.index('/* ===== rich text editor')
a=a[:i]+r'''static int button(int id,float x,float y,float w,float h,const WCHAR* label,int primary){
  int hot=reg(id,x,y,w,h); float t=hv(id);
  if(primary){ fill_grad_rr(x,y,w,h,h/2,lerpc(gAcc,0xFFFFFFFF,0.12f*t),lerpc(gAcc2,0xFFFFFFFF,0.12f*t)); fill_rr(x+1,y+1,w-2,h*0.48f,h/2,0x16FFFFFF); }
  else { fill_rr(x,y,w,h,h/2,lerpc(C_CARD2,C_CARD3,t)); stroke_rr(x+0.5f,y+0.5f,w-1,h-1,h/2,lerpc(0x12FFFFFF,0x2AFFFFFF,t),1); }
  txt(label,x,y,w,h,13,1,primary?acc_ink():C_TXT,1,1,1);
  return hot;
}
static void chip(int id,float x,float y,float w,float h,const WCHAR* label,int sel){
  reg(id,x,y,w,h); float t=hv(id);
  if(sel){ fill_grad_rr(x,y,w,h,h/2,acc_a(0x52),(gAcc2&0xFFFFFF)|0x52000000); stroke_rr(x+0.5f,y+0.5f,w-1,h-1,h/2,acc_a(0xB4),1); }
  else if(t>0.01f) fill_rr(x,y,w,h,h/2,(C_CARD3&0xFFFFFF)|((ARGB)(t*255)<<24));
  txt(label,x,y,w,h,12,1,sel?C_TXT:lerpc(C_TXT2,C_TXT,t),1,1,1);
}
static void toggle(int id,float x,float y,float w,float h,const WCHAR* label,float t){
  reg(id,x,y,w,h); float hvv=hv(id);
  fill_rr(x,y,w,h,12,lerpc(C_CARD,C_CARD2,hvv));
  txt(label,x+14,y,w-70,h,12.5f,0,C_TXT,0,1,1);
  float sx=x+w-50,sy=y+(h-22)/2;
  fill_rr(sx,sy,38,22,11,lerpc(glass_map(0xFF39393D),gAcc,c01(t)));
  circle(sx+11+16*t,sy+12,9,0x40000000); circle(sx+11+16*t,sy+11,9,0xFFFFFFFF);
}
static void draw_slider(int id,float x,float y,float w,float v,int vert){ v=c01(v); int hot; float t;
  if(!vert){ hot=reg(id,x-6,y-12,w+12,24); t=hv(id); fill_rr(x,y-2.5f,w,5,2.5f,0x33FFFFFF); fill_grad_rr(x,y-2.5f,w*v,5,2.5f,gAcc,gAcc2); circle(x+w*v,y,(hot||gVolDrag==id)?8:6.5f+t,0xFFFFFFFF); }
  else { hot=reg(id,x-12,y-6,24,w+12); t=hv(id); fill_rr(x-2.5f,y,5,w,2.5f,0x33FFFFFF); fill_grad_rr(x-2.5f,y+w*(1-v),5,w*v,2.5f,gAcc2,gAcc); circle(x,y+w*(1-v),(hot||gVolDrag==id)?7.5f:6+t,0xFFFFFFFF); }
}
'''+a[j:]
Path('q2.c').write_text(a,encoding='utf-8',newline='\n')
rep('q2.c','if(foc) stroke_rr(x+0.5f,y+0.5f,w-1,h-1,16,0x33FFFFFF,1);','if(foc) stroke_rr(x+0.5f,y+0.5f,w-1,h-1,16,acc_a(0xA0),1.2f);')
# ---------------- q3: settings
rep('q3.c','wr_dw(k,L"FaceId",optFaceId);','wr_dw(k,L"FaceId",optFaceId); wr_dw(k,L"IslandMode",gIslandMode);')
rep('q3.c','optFaceId=rd_dw(k,L"FaceId",0)&1;','optFaceId=rd_dw(k,L"FaceId",0)&1; gIslandMode=rd_dw(k,L"IslandMode",0)&1;')
# ---------------- q6: geometry, header, tabs, wallpaper tab, settings tab
rep('q6.c','  float off=8*spDrag.x;\n','  float off=gIslandMode?10.0f:8*spDrag.x; /* floating island keeps a gap from the edge */\n')
rep('q6.c','  float L,D,a0; if(d==0){L=w;D=h;a0=x;} else {L=h;D=w;a0=y;}','  if(gIslandMode) return rr_path(x,y,w,h,r);\n  float L,D,a0; if(d==0){L=w;D=h;a0=x;} else {L=h;D=w;a0=y;}')
rep('q6.c','eq_bars(x+w-28,cy,5,3,2.5f,15,0xFFE5E5EA,0);','eq_bars(x+w-28,cy,5,3,2.5f,15,lerpc(gAcc,0xFFFFFFFF,0.3f),0);')
rep('q6.c','eq_bars(cx,y+h/2+10,5,3,2.5f,16,0xFFE5E5EA,1);','eq_bars(cx,y+h/2+10,5,3,2.5f,16,lerpc(gAcc,0xFFFFFFFF,0.3f),1);')
rep('q6.c','''  /* Interface language: independent of the translation target. */
  fill_rr(116,12,76,25,12,0xFF2C2C2E);
  { static const WCHAR* labels[3]={L"EN",L"RU",L"ZH"};
    for(int i=0;i<3;i++) chip(ID_UILANG0+i,117+i*25,13,24,23,labels[i],gUiLang==i); }
''','')
rep('q6.c','''  fill_rr(mx,my,mw,mh,18,C_CARD);
  cover(mx+7,my+7,44,11);''','''  fill_rr(mx,my,mw,mh,18,C_CARD);
  if(gArt){ GraphicsState as; save_g(&as); GpPath* pp=rr_path(mx,my,mw,mh,18); GdipSetClipPath(G,pp,CombineModeIntersect); GdipDeletePath(pp); float sa=gA; gA*=0.30f; image_rr(gArt,mx+mw*0.35f,my-mw*0.3f,mw*0.65f,mw*0.65f,0); gA=sa; rest_g(as);
    fill_grad_rr(mx,my,mw,mh,18,0xF2141419,0x8C141419); }
  stroke_rr(mx+0.5f,my+0.5f,mw-1,mh-1,18,0x14FFFFFF,1);
  cover(mx+7,my+7,44,11);''')
rep('q6.c','int h0=reg(ID_M_PREV,mx+374,cy-17,34,34); if(h0) circle(mx+391,cy,17,C_CARD2);','reg(ID_M_PREV,mx+374,cy-17,34,34); if(hv(ID_M_PREV)>0.01f) circle(mx+391,cy,17,(C_CARD3&0xFFFFFF)|((ARGB)(hv(ID_M_PREV)*255)<<24));')
rep('q6.c','''  int h1=reg(ID_M_PLAY,mx+414,cy-19,38,38); circle(mx+433,cy,19,h1?0xFFE5E5EA:0xFFFFFFFF);
  if(gPlaying) ic_pause(mx+433,cy,13,0xFF000000); else ic_play(mx+435,cy,14,0xFF000000);''','''  reg(ID_M_PLAY,mx+414,cy-19,38,38); { float t=hv(ID_M_PLAY); circle(mx+433,cy,19+t,lerpc(gAcc,0xFFFFFFFF,0.12f*t)); }
  if(gPlaying) ic_pause(mx+433,cy,13,acc_ink()); else ic_play(mx+435,cy,14,acc_ink());''')
rep('q6.c','int h2=reg(ID_M_NEXT,mx+458,cy-17,34,34); if(h2) circle(mx+475,cy,17,C_CARD2);','reg(ID_M_NEXT,mx+458,cy-17,34,34); if(hv(ID_M_NEXT)>0.01f) circle(mx+475,cy,17,(C_CARD3&0xFFFFFF)|((ARGB)(hv(ID_M_NEXT)*255)<<24));')
a=Path('q6.c').read_text(encoding='utf-8')
i=a.index('static void draw_tabs(void){'); j=a.index('static void shimmer(')
a=a[:i]+r'''static void draw_tabs(void){
  fill_rr(20,78,680,36,18,C_CARD); stroke_rr(20.5f,78.5f,679,35,18,0x10FFFFFF,1);
  float tw=672.0f/NT, tw2=tw-4;
  float ix=24+spTabX.x*tw; fill_grad_rr(ix,82,tw2,28,14,acc_a(0x5C),(gAcc2&0xFFFFFF)|0x5C000000); stroke_rr(ix+0.5f,82.5f,tw2-1,27,14,acc_a(0x9C),1);
  for(int i=0;i<NT;i++){ float x=24+i*tw; reg(ID_TAB0+i,x,82,tw2,28); float t=hv(ID_TAB0+i);
    float sel=c01(1-fabsf(spTabX.x-i)); const WCHAR* lb=ui_lookup(TABS[i]); float fs=11.5f; while(fs>9.0f&&txt_w(lb,fs,1)>tw2-6) fs-=0.5f;
    if(t>0.01f&&sel<0.5f) fill_rr(x,82,tw2,28,14,(C_CARD2&0xFFFFFF)|((ARGB)(t*200)<<24));
    txt(lb,x,82,tw2,28,fs,1,lerpc(lerpc(C_TXT3,C_TXT2,t),C_TXT,sel),1,1,1); }
}
'''+a[j:]
i=a.index('/* The desktop skin is deliberately opt-in'); j=a.index('static void tab_sys(void){')
a=a[:i]+r'''/* The desktop scene is opt-in and leaves the real Windows wallpaper intact. */
static void tab_wall(void){
  static float tcar,tlist; { float k=1-expf(-gUiDt*16), gc=gSt.carousel?1.f:0.f, gl=gSt.hideList?1.f:0.f; tcar+=(gc-tcar)*k; tlist+=(gl-tlist)*k; if(fabsf(gc-tcar)>0.003f||fabsf(gl-tlist)>0.003f) gSysAnim=1; else { tcar=gc; tlist=gl; } }
  /* left: scene + background */
  fill_rr(24,124,336,302,20,C_CARD); stroke_rr(24.5f,124.5f,335,301,20,0x0EFFFFFF,1);
  txt(WL("Live desktop","Живые обои","动态桌面"),42,138,300,26,17,1,C_TXT,0,1,1);
  circle(47,176,4,gWall.enabled?C_GREEN:C_TXT3);
  txt(gWall.enabled?WL("Running · look at your desktop","Работает · посмотрите на рабочий стол","运行中 · 请查看桌面"):WL("Off","Выключено","已关闭"),57,166,290,20,12,0,gWall.enabled?C_TXT2:C_TXT3,0,1,1);
  txt(WL("BACKGROUND","ФОН","背景"),42,194,300,18,10.5f,1,C_TXT3,0,1,1);
  fill_rr(40,214,304,36,18,C_CARD2);
  chip(ID_WALL_ALBUM,43,217,98,30,WL("Cover","Обложка","封面"),gWall.mode==0);
  chip(ID_WALL_VIDEO,143,217,98,30,WL("Video file","Видеофайл","视频文件"),gWall.mode==1);
  chip(ID_WALL_AUTO,243,217,98,30,WL("Find clip","Найти клип","搜索视频"),gWall.mode==2);
  button(ID_WALL_FILE,40,260,304,34,WL("Choose video…","Выбрать видео…","选择视频…"),0);
  const WCHAR* status=gWall.mode==2?(gAutoState==1?WL("Searching / downloading the clip…","Ищу и скачиваю клип…","正在搜索并下载…"):gAutoState==2?WL("Clip downloaded · playing","Клип скачан · играет","视频已下载 · 播放中"):gAutoState==3?(gAutoWhy==1?WL("YouTube bot check blocked the clip","YouTube заблокировал проверкой","YouTube 机器人检查拦截"):gAutoWhy==2?WL("Network error / timeout","Сеть: ошибка или таймаут","网络错误或超时"):gAutoWhy==3?WL("Clip or format unavailable","Клип или формат недоступен","视频或格式不可用"):WL("Could not download the clip","Не удалось скачать клип","无法下载视频")):gAutoState==5?WL("deno.exe missing next to CapyOS","Нет deno.exe рядом с программой","程序旁缺少 deno.exe"):gAutoState==4?WL("yt-dlp.exe missing next to CapyOS","Нет yt-dlp.exe рядом с программой","程序旁缺少 yt-dlp.exe"):WL("Waiting for the current track","Жду текущий трек","等待当前曲目")):gWall.mode==1?(gWall.path[0]?PathFindFileNameW(gWall.path):WL("No file chosen","Файл не выбран","未选择文件")):WL("Blurred album cover, follows the music","Размытая обложка, меняется с музыкой","模糊专辑封面，随音乐变化");
  txt(status,42,300,300,18,11.5f,0,C_TXT2,0,1,1);
  txt(WL("Your Windows wallpaper is not changed. “Find clip” sends the track title online; the clip is muted and not synchronized.","Обои Windows не меняются. «Найти клип» отправляет название трека в сеть; клип без звука и не синхронизирован.","不会更改 Windows 壁纸。“搜索视频”会发送曲名；视频静音且不同步。"),42,322,300,44,10.5f,0,C_TXT3,0,0,0);
  button(ID_WALL_ON,40,374,304,40,gWall.enabled?WL("Turn off","Выключить","关闭"):WL("Enable on desktop","Включить на рабочем столе","在桌面启用"),!gWall.enabled);
  /* right: glow + scene options */
  fill_rr(372,124,324,302,20,C_CARD); stroke_rr(372.5f,124.5f,323,301,20,0x0EFFFFFF,1);
  txt(WL("Glow & scene","Подсветка и сцена","灯光与场景"),390,138,290,26,17,1,C_TXT,0,1,1);
  txt(WL("EDGE LIGHT","ПОДСВЕТКА КРАЁВ","边缘灯光"),390,170,290,18,10.5f,1,C_TXT3,0,1,1);
  fill_rr(388,190,292,36,18,C_CARD2);
  chip(ID_RGB_MUSIC,391,193,71,30,WL("Music","Музыка","音乐"),gEdgeMode==3);
  chip(ID_RGB_AUTO,463,193,71,30,L"RGB",gEdgeMode==1);
  chip(ID_RGB_FIXED,535,193,71,30,WL("Color","Цвет","颜色"),gEdgeMode==2);
  chip(ID_RGB_OFF,607,193,70,30,WL("Off","Выкл","关闭"),gEdgeMode==0);
  { WCHAR gw[48],bw[48]; static const WCHAR* SML[3]={L"S",L"M",L"L"}; _snwprintf(gw,48,L"%ls %ls",WL("Glow","Свечение","光晕"),SML[gEdgeWidth%3]); _snwprintf(bw,48,L"%ls %ls",WL("Bright","Яркость","亮度"),SML[gEdgePower%3]);
    button(ID_RGB_PICK,388,234,92,32,WL("Color…","Цвет…","颜色…"),0); button(ID_RGB_WIDTH,486,234,96,32,gw,0); button(ID_RGB_POWER,588,234,92,32,bw,0);
    if(gEdgeMode==2) circle(398,250,4,0xFF000000|gEdgeColor); }
  toggle(ID_ST_CAR,388,280,292,40,WL("Album carousel instead of lyrics","Карусель альбомов вместо текста","专辑轮播替代歌词"),tcar);
  toggle(ID_ST_LIST,388,326,292,40,WL("Hide “Continue Playing”","Скрыть «Продолжить слушать»","隐藏“继续播放”"),tlist);
  txt(WL("On the desktop: hover the player, scroll albums with the wheel, click a track to open it.","На рабочем столе: наведите на плеер, листайте альбомы колесом, клик по треку открывает его.","在桌面上：悬停播放器，滚轮翻专辑，点击曲目即可打开。"),390,374,290,44,10.5f,0,C_TXT3,0,0,0);
}
static void tab_set(void){
  txt(WL("INTERFACE LANGUAGE","ЯЗЫК ИНТЕРФЕЙСА","界面语言"),26,124,400,18,10.5f,1,C_TXT3,0,1,1);
  static const WCHAR* nm[3]={L"English",L"Русский",L"中文"}; static const WCHAR* sb[3]={L"Interface in English",L"Интерфейс на русском",L"简体中文界面"};
  for(int i=0;i<3;i++){ float x=24+i*226.7f,y=146,w=218.7f,h=62; reg(ID_SET_LANG0+i,x,y,w,h); float t=hv(ID_SET_LANG0+i); int sel=gUiLang==i;
    fill_rr(x,y,w,h,16,sel?lerpc(C_CARD,gAcc,0.16f):lerpc(C_CARD,C_CARD2,t));
    if(sel) stroke_rr(x+0.75f,y+0.75f,w-1.5f,h-1.5f,16,acc_a(0xD0),1.5f); else stroke_rr(x+0.5f,y+0.5f,w-1,h-1,16,lerpc(0x10FFFFFF,0x24FFFFFF,t),1);
    txt(nm[i],x+18,y+9,w-60,24,16,i==2?4:1,C_TXT,0,1,1); txt(sb[i],x+18,y+33,w-60,18,11.5f,i==2?5:0,C_TXT2,0,1,1);
    float cx=x+w-26,cy=y+h/2; if(sel){ circle(cx,cy,10,gAcc); ic_check(cx,cy,9,acc_ink()); } else ring(cx,cy,9,lerpc(0x40FFFFFF,0x80FFFFFF,t),1.5f); }
  txt(WL("ISLAND DISPLAY","ВИД ОСТРОВКА","灵动岛样式"),26,222,400,18,10.5f,1,C_TXT3,0,1,1);
  for(int i=0;i<2;i++){ float x=24+i*340,y=244,w=332,h=160; reg(ID_SET_ISL0+i,x,y,w,h); float t=hv(ID_SET_ISL0+i); int sel=gIslandMode==i;
    fill_rr(x,y,w,h,18,sel?lerpc(C_CARD,gAcc,0.12f):lerpc(C_CARD,C_CARD2,t));
    if(sel) stroke_rr(x+0.75f,y+0.75f,w-1.5f,h-1.5f,18,acc_a(0xD0),1.5f); else stroke_rr(x+0.5f,y+0.5f,w-1,h-1,18,lerpc(0x10FFFFFF,0x24FFFFFF,t),1);
    float px=x+14,py=y+14,pw=w-28,ph=80; fill_grad_rr(px,py,pw,ph,12,lerpc(0xFF1B1B26,gAcc,0.30f),0xFF0E0E13); stroke_rr(px+0.5f,py+0.5f,pw-1,ph-1,12,0x18FFFFFF,1);
    int live=sel||t>0.01f; float e=live?0.5f+0.5f*sinf(now()*0.0028f+i*1.3f):0.15f; if(live) gSysAnim=1;
    float pwid=64+70*e, phh=16+18*e, rr2=phh/2<9?phh/2:9+(phh-16)*0.3f;
    GraphicsState gs; save_g(&gs); clip_rect(px,py,pw,ph);
    if(i==0){ ARGB bgc=lerpc(0xFF1B1B26,gAcc,0.24f); fill_rr(px+pw/2-pwid/2,py-12,pwid,phh+12,9,0xFF000000); fill_rr(px+pw/2-pwid/2-6,py,pwid+12,6,0,0xFF000000);
      circle(px+pw/2-pwid/2-6,py+6,6,bgc); circle(px+pw/2+pwid/2+6,py+6,6,bgc); }
    else { fill_rr(px+pw/2-pwid/2,py+8,pwid,phh,rr2,0xFF000000); stroke_rr(px+pw/2-pwid/2+0.5f,py+8.5f,pwid-1,phh-1,rr2,0x22FFFFFF,1); }
    rest_g(gs);
    txt(i?WL("Island always","Островок всегда","始终灵动岛"):WL("As now","Как сейчас","保持现状"),x+18,y+102,w-64,22,15,1,C_TXT,0,1,1);
    txt(i?WL("Floating capsule with a gap from the edge — collapsed and open","Плавающая капсула с отступом от края — и свёрнутая, и раскрытая","与屏幕边缘保持间距的悬浮胶囊，收起和展开时均如此"):WL("Attached to the screen edge and unfolds from it","Прилегает к краю экрана и раскрывается из него","贴合屏幕边缘并从中展开"),x+18,y+124,w-64,32,11.5f,0,C_TXT2,0,0,0);
    float cx=x+w-28,cy=y+114; if(sel){ circle(cx,cy,10,gAcc); ic_check(cx,cy,9,acc_ink()); } else ring(cx,cy,9,lerpc(0x40FFFFFF,0x80FFFFFF,t),1.5f); }
  txt(L"CapyOS 3.10 · Ctrl+Alt+N",24,412,672,20,11,0,C_TXT3,1,1,1);
}
'''+a[j:]
Path('q6.c').write_text(a,encoding='utf-8',newline='\n')
# ---------------- q7: geometry, accent, background, tab switch, clicks, dump
rep('q7.c','static void open_geom(int d,float* x,float* y){ if(d==0){ *x=(WW-EXW)/2.0f; *y=0; } else if(d==1){ *x=0; *y=(WH-EXH)/2.0f; } else { *x=(float)(WW-EXW); *y=(WH-EXH)/2.0f; } }',
 'static void open_geom(int d,float* x,float* y){ float g=gIslandMode?10.0f:0; if(d==0){ *x=(WW-EXW)/2.0f; *y=g; } else if(d==1){ *x=g; *y=(WH-EXH)/2.0f; } else { *x=(float)(WW-EXW)-g; *y=(WH-EXH)/2.0f; } }')
rep('q7.c','  float o=c01(spOpen.x), r=16+14*o, dr=c01(spDrag.x);','''  { ARGB tg=0xFF000000|wall_cover_color(); static float ar=-1,ag,ab; if(ar<0){ ar=(float)((tg>>16)&255); ag=(float)((tg>>8)&255); ab=(float)(tg&255); }
    float k=1-expf(-gUiDt*5), dr2=((tg>>16)&255)-ar, dg2=((tg>>8)&255)-ag, db2=(tg&255)-ab; ar+=dr2*k; ag+=dg2*k; ab+=db2*k; if(fabsf(dr2)+fabsf(dg2)+fabsf(db2)>3) gSysAnim=1;
    gAcc=0xFF000000|((ARGB)(int)ar<<16)|((ARGB)(int)ag<<8)|(ARGB)(int)ab; gAcc2=lerpc(gAcc,0xFF8A5CFF,0.45f); }
  float o=c01(spOpen.x), dr=c01(spDrag.x), r=gIslandMode?fminf(w,h)/2*(1-o)+30*o:16+14*o;''')
rep('q7.c','  else p=notch_path(d,x,y,w,h,r,11);','''  else { if(gIslandMode){ for(int k=3;k>=1;k--){ GpPath* s=rr_path(x-k*2.5f,y-k*2.5f+3,w+k*5,h+k*5,r+k*2.5f); fill_path(s,0x12000000); GdipDeletePath(s); } } p=notch_path(d,x,y,w,h,r,11); }''')
rep('q7.c','  if(!gcached&&(!glassOn||ga<0.99f)) fill_path(p,C_BG);','''  if(!gcached&&(!glassOn||ga<0.99f)){ fill_path(p,C_BG);
    if(o>0.02f&&!glassOn){ /* open panel surface: soft vertical gradient and an accent glow from the top */
      GraphicsState sg; save_g(&sg); GdipSetClipPath(G,p,CombineModeIntersect); float sa=gA; gA=o;
      { GpPointF a={0,y},b={0,y+h}; GpLineGradient* lg=0; if(GdipCreateLineBrush(&a,&b,AC(0xFF16161D),AC(0xFF0A0A0D),WrapModeTileFlipXY,&lg)==Ok){ GdipFillRectangle(G,(GpBrush*)lg,x,y,w,h); GdipDeleteBrush((GpBrush*)lg); } }
      { GpPath* el=0; GdipCreatePath(FillModeAlternate,&el); GdipAddPathEllipse(el,x-w*0.15f,y-h*0.55f,w*0.75f,h*1.0f); GpPathGradient* pg=0;
        if(GdipCreatePathGradientFromPath(el,&pg)==Ok){ ARGB c=AC(acc_a(0x30)),z=0; INT one=1; GdipSetPathGradientCenterColor(pg,c); GdipSetPathGradientSurroundColorsWithCount(pg,&z,&one); GdipFillPath(G,(GpBrush*)pg,el); GdipDeleteBrush((GpBrush*)pg); } GdipDeletePath(el); }
      gA=sa; rest_g(sg); } }''')
rep('q7.c','  { GpPen* pen; GdipCreatePen1(0x14FFFFFF,1,UnitPixel,&pen); GdipDrawPath(G,pen,p); GdipDeletePen(pen); }','  { GpPen* pen; GdipCreatePen1(((ARGB)(0x14+(int)(0x12*o))<<24)|0xFFFFFF,1,UnitPixel,&pen); GdipDrawPath(G,pen,p); GdipDeletePen(pen); }')
rep('q7.c','case T_WALL: tab_wall(); break; }','case T_WALL: tab_wall(); break; case T_SET: tab_set(); break; }')
rep('q7.c','  present();\n','''  present();
  if(gDev){ static WCHAR dir[MAX_PATH]; static int init,n; static DWORD last; static CLSID png; /* test harness: --panel-dump "dir" */
    if(!init){ init=1; WCHAR* v=wcsstr(GetCommandLineW(),L"--panel-dump \\""); if(v){ v+=14; WCHAR* e=wcschr(v,L'"'); if(e&&e-v<MAX_PATH-1){ memcpy(dir,v,(e-v)*sizeof(WCHAR)); dir[e-v]=0; } } if(!png_clsid(&png)) dir[0]=0; }
    if(dir[0]&&now()-last>=400&&n<600){ last=now(); WCHAR f[MAX_PATH+32]; _snwprintf(f,MAX_PATH+32,L"%ls\\\\p%04d.png",dir,n++); GdipSaveImageToFile((GpImage*)gBmp,f,&png,NULL); } }
''')
rep('q7.c','static void vol_from_mouse(','static void island_set(int m){ if(m==gIslandMode) return; gIslandMode=m; save_settings(); for(int i=0;i<3;i++){ free(gMask[i].cov); free(gMask[i].sc); gMask[i].cov=gMask[i].sc=0; } glass_drop_shown(); if(gGlass&&gOpen) glass_capture(); upd_win_target(); kick(); }\nstatic void vol_from_mouse(')
rep('q7.c','  if(id>=ID_UILANG0&&id<ID_UILANG0+3){','''  if(id==ID_ST_CAR){ gSt.carousel=!gSt.carousel; wall_save(); kick(); return; }
  if(id==ID_ST_LIST){ gSt.hideList=!gSt.hideList; wall_save(); kick(); return; }
  if(id>=ID_SET_LANG0&&id<ID_SET_LANG0+3){ gUiLang=id-ID_SET_LANG0; save_settings(); kick(); return; }
  if(id>=ID_SET_ISL0&&id<ID_SET_ISL0+2){ island_set(id-ID_SET_ISL0); return; }
  if(id>=ID_UILANG0&&id<ID_UILANG0+3){''')
print('patched')
