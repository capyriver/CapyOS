from pathlib import Path
p=Path('wall.inc'); s=p.read_text(encoding='utf-8')
def rep(a,b):
    global s
    assert a in s,a[:100]; s=s.replace(a,b,1)

# ---------------- lyrics: more query variants, free-text search, plain lyrics as a fallback
a=s[s.index("  /* 1. lyrics */"):s.index("  /* 2. albums and top songs")]
rep(a,r'''  /* 1. lyrics (lrclib.net): synced if possible, plain text spread over the track otherwise */
  { WCHAR* ly=0; int plain=0; WCHAR t2[256]; st_wcpy(t2,256,ct[0]?ct:j->track); { WCHAR* d=wcsstr(t2,L" - "); if(d) *d=0; }
    const WCHAR* titles[2]={ct[0]?ct:j->track,t2}; WCHAR* plainTxt=0;
    for(int v=0;v<2&&!ly&&!st_stale(j);v++){ if(v==1&&!wcscmp(titles[0],titles[1])) break; const char* raw=0;
      st_get_wide(L"lrclib.net",L"/api/get?artist_name=%hs&track_name=%hs",ca,titles[v],&raw);
      if(raw){ const char* e=raw+strlen(raw); if(!strstr(raw,"\"instrumental\":true")){ ly=st_js(raw,e,"syncedLyrics"); if(!ly&&!plainTxt) plainTxt=st_js(raw,e,"plainLyrics"); } free((void*)raw); } }
    if(!ly&&!st_stale(j)){ WCHAR q[520]; _snwprintf(q,520,L"%ls %ls",ca,t2); q[519]=0; const char* raw=0; st_get_wide(L"lrclib.net",L"/api/search?q=%hs%hs",q,L"",&raw);
      if(raw){ const char *end=raw+strlen(raw),*oa,*oe,*pp=raw; while(!ly&&st_obj(&pp,end,&oa,&oe)){ ly=st_js(oa,oe,"syncedLyrics"); if(!ly&&!plainTxt) plainTxt=st_js(oa,oe,"plainLyrics"); } free((void*)raw); } }
    if(!ly&&plainTxt&&plainTxt[0]){ ly=plainTxt; plainTxt=0; plain=1; } free(plainTxt);
    st_log("lyrics %s stale=%d",ly?(plain?"plain":"synced"):"none",st_stale(j)); StRes* r=calloc(1,sizeof *r); if(r){ r->gen=j->gen; r->kind=1; r->lyrics=ly; r->n=plain; st_post(r); } else free(ly); }
''')
# plain lyrics: one line per text line, spread evenly between 8% and 92% of the track
rep("static void st_track_changed(void){\n","""static void st_lyrics_plain(const WCHAR* s){
  int n=0; for(const WCHAR* q=s;*q;q++) if(*q=='\\n') n++; n++; size_t cap=wcslen(s)*2+n*16+64; WCHAR* lrc=malloc(cap*sizeof(WCHAR)); if(!lrc){ st_lyrics_free(); return; }
  double dur=gMediaDurMs>0?gMediaDurMs:200000.0; int lines=0; for(const WCHAR* q=s;*q;){ const WCHAR* e=wcschr(q,'\\n'); size_t l=e?(size_t)(e-q):wcslen(q); int blank=1; for(size_t i=0;i<l;i++) if(q[i]>' ') blank=0; if(!blank) lines++; if(!e) break; q=e+1; }
  if(!lines){ free(lrc); st_lyrics_free(); return; } size_t o=0; int k=0;
  for(const WCHAR* q=s;*q;){ const WCHAR* e=wcschr(q,'\\n'); size_t l=e?(size_t)(e-q):wcslen(q); int blank=1; for(size_t i=0;i<l;i++) if(q[i]>' ') blank=0;
    if(!blank){ double ms=dur*(0.08+0.84*k/(double)lines); int mm=(int)(ms/60000); double ss=(ms-mm*60000)/1000.0; o+=_snwprintf(lrc+o,cap-o,L"[%02d:%05.2f] ",mm,ss); memcpy(lrc+o,q,l*sizeof(WCHAR)); o+=l; lrc[o++]='\\n'; k++; }
    if(!e) break; q=e+1; }
  lrc[o]=0; st_lyrics_parse(lrc); free(lrc);
}
static void st_track_changed(void){
""")
rep("  if(r->kind==1){ st_lyrics_parse(r->lyrics); gSt.lyricState=gSt.nLines?2:3; }","  if(r->kind==1){ if(r->n) st_lyrics_plain(r->lyrics); else st_lyrics_parse(r->lyrics); gSt.lyricState=gSt.nLines?2:3; }")
# no lyrics found -> show the album carousel instead of an empty middle
rep("  gSt.spCar.t=gSt.carousel?1.0f:0.0f;","  gSt.spCar.t=(gSt.carousel||gSt.lyricState==3)?1.0f:0.0f;")

# ---------------- clock: one solid colour, tall and heavy like the iPhone lock screen
rep("  if(!gSt.famClock&&GdipCreateFontFamilyFromName(L\"Impact\",0,&gSt.famClock)!=Ok) gSt.famClock=famUI;",
    "  { GpFontFamily* bc=0; if(GdipCreateFontFamilyFromName(L\"Bahnschrift SemiBold Condensed\",0,&bc)==Ok&&bc) gSt.famClock=bc; else if(GdipCreateFontFamilyFromName(L\"Bahnschrift Condensed\",0,&bc)==Ok&&bc) gSt.famClock=bc; }\n  if(!gSt.famClock&&GdipCreateFontFamilyFromName(L\"Impact\",0,&gSt.famClock)!=Ok) gSt.famClock=famUI;")
rep("      if(bb.Width>1&&bb.Height>1){ float sy=250/bb.Height, sx=sy; if(bb.Width*sx>236) sx=236/bb.Width;",
    "      if(bb.Width>1&&bb.Height>1){ float sy=250/bb.Height, sx=sy*0.62f; if(bb.Width*sx>250) sx=250/bb.Width;")
rep("""    ARGB dark=st_mix(gSt.accent,0xFF000000,0.42f); GpSolidFill* b=0; if(GdipCreateSolidFill(st_a(dark,0.60f*a),&b)==Ok){ GdipFillPath(G,(GpBrush*)b,gSt.clockPath); GdipDeleteBrush((GpBrush*)b); }
    GpPen* pen=0; if(GdipCreatePen1(st_acc(0.78f*a),1.7f,UnitWorld,&pen)==Ok){ GdipSetPenLineJoin(pen,LineJoinRound); GdipDrawPath(G,pen,gSt.clockPath); GdipDeletePen(pen); }""",
"""    { GraphicsState sh; GdipSaveGraphics(G,&sh); GdipTranslateWorldTransform(G,0,4,MatrixOrderPrepend); GpSolidFill* b=0; if(GdipCreateSolidFill(st_a(0xFF000000,0.28f*a),&b)==Ok){ GdipFillPath(G,(GpBrush*)b,gSt.clockPath); GdipDeleteBrush((GpBrush*)b); } GdipRestoreGraphics(G,sh); }
    { GpPointF p0={0,0},p1={0,250}; GpLineGradient* lg=0; ARGB c0=st_a(st_mix(0xFFFFFFFF,gSt.accent,0.22f),0.95f*a), c1=st_a(st_mix(0xFFFFFFFF,gSt.accent,0.48f),0.90f*a);
      if(GdipCreateLineBrush(&p0,&p1,c0,c1,WrapModeTileFlipXY,&lg)==Ok){ GdipFillPath(G,(GpBrush*)lg,gSt.clockPath); GdipDeleteBrush((GpBrush*)lg); } }""")
rep("  txt(date,cx-170,gSt.Y0+82,340,24,16,1,st_acc(0.86f*a),1,1,1);","  txt(date,cx-170,gSt.Y0+80,340,26,17,1,st_a(st_mix(0xFFFFFFFF,gSt.accent,0.30f),0.92f*a),1,1,1);")

# ---------------- icons: gear for settings, repeat-one badge, tooltip anchors
rep("static void st_icon(int id,int kind,float cx,float cy,float a,int active){\n  st_reg(id,cx-18,cy-18,36,36);",
    "static void st_icon(int id,int kind,float cx,float cy,float a,int active){\n  if(id>0&&id<64){ gStTipX[id]=cx; gStTipY[id]=cy; }\n  st_reg(id,cx-18,cy-18,36,36);")
rep("    case 11: /* collapse */ line(8,-8,2.5f,-2.5f,c,1.7f); line(2.5f,-7,2.5f,-2.5f,c,1.7f); line(2.5f,-2.5f,7,-2.5f,c,1.7f); line(-8,8,-2.5f,2.5f,c,1.7f); line(-2.5f,7,-2.5f,2.5f,c,1.7f); line(-2.5f,2.5f,-7,2.5f,c,1.7f); break;",
    "    case 11: /* settings gear */ ring(0,0,3,c,1.6f); for(int k=0;k<8;k++){ float an=k*0.785398f; line(cosf(an)*5.6f,sinf(an)*5.6f,cosf(an)*8.2f,sinf(an)*8.2f,c,2.2f); } ring(0,0,6,c,1.6f); break;")
rep("    case 4: /* repeat */ line(-7,-4,6,-4,c,1.7f);","    case 4: /* repeat */ if(gRepeat==1){ circle(7,-7,4.2f,c); } line(-7,-4,6,-4,c,1.7f);")

# ---------------- player: real shuffle/repeat state, seekable progress, toggles show what is visible, tooltips
rep("  st_icon(1,0,bx+34,cy,a,gSt.shuffle); st_icon(2,1,bx+86,cy,a,0); st_icon(3,2,bx+138,cy,a,0); st_icon(4,3,bx+190,cy,a,0); st_icon(5,4,bx+242,cy,a,gSt.repeat);",
    "  st_icon(1,0,bx+34,cy,a,gShuffle==1); st_icon(2,1,bx+86,cy,a,0); st_icon(3,2,bx+138,cy,a,0); st_icon(4,3,bx+190,cy,a,0); st_icon(5,4,bx+242,cy,a,gRepeat>0);")
rep("  { float lx=bx+340, lw=356, ly=cy+23; fill_rr(lx,ly,lw,2.6f,1.3f,st_a(0x40FFFFFF,a)); float f=gMediaDurMs>0?c01((float)st_ms()/gMediaDurMs):0; if(f>0) fill_rr(lx,ly,lw*f,2.6f,1.3f,st_a(0xF0FFFFFF,a)); }",
    "  { float lx=bx+340, lw=356, ly=cy+23; if(gMediaDurMs>0) st_reg(16,lx-4,ly-9,lw+8,20); float hh=st_hv(16), th=2.6f+2.4f*hh; fill_rr(lx,ly+1.3f-th/2,lw,th,th/2,st_a(0x40FFFFFF,a)); float f=gMediaDurMs>0?c01((float)st_ms()/gMediaDurMs):0;\n    if(f>0) fill_rr(lx,ly+1.3f-th/2,lw*f,th,th/2,st_a(0xF0FFFFFF,a)); if(hh>0.05f&&gMediaDurMs>0) circle(lx+lw*f,ly+1.3f,5*hh,st_a(0xFFFFFFFF,a));\n    if(gMediaDurMs>0){ WCHAR tb[32]; int ms=st_ms(); _snwprintf(tb,32,L\"%d:%02d\",ms/60000,(ms/1000)%60); txt(tb,lx-56,ly-8,50,18,11,0,st_a(0x99FFFFFF,a*hh),2,1,1); _snwprintf(tb,32,L\"%d:%02d\",gMediaDurMs/60000,(gMediaDurMs/1000)%60); txt(tb,lx+lw+6,ly-8,50,18,11,0,st_a(0x99FFFFFF,a*hh),0,1,1); } }")
rep("  st_icon(6,5,bx+722,cy,a,0); st_icon(7,6,bx+760,cy,a,gSt.carousel); st_icon(8,7,bx+796,cy,a,gSt.hideList); st_icon(9,8,bx+826,cy,a,0);",
    "  st_icon(6,5,bx+722,cy,a,0); st_icon(7,6,bx+760,cy,a,!(gSt.carousel||gSt.lyricState==3)); st_icon(8,7,bx+796,cy,a,!gSt.hideList); st_icon(9,8,bx+826,cy,a,gMute);")
rep("""  st_icon(10,9,bx+bw-150,sy,a,0); st_icon(11,10,bx+bw-96,sy,a,gSt.zen); st_icon(12,11,bx+bw-42,sy,a,0);
}""","""  st_icon(10,9,bx+bw-150,sy,a,0); st_icon(11,10,bx+bw-96,sy,a,gSt.zen); st_icon(12,11,bx+bw-42,sy,a,0);
}
/* label above the hovered control, so every button explains itself */
static void st_draw_tip(void){
  int id=gSt.hot; if(id<=0||id>=64) return; float h=st_hv(id); if(h<0.15f) return; const WCHAR* t=NULL; float x=gStTipX[id], y=gStTipY[id]-34;
  switch(id){
    case 1: t=gShuffle==1?WL("Shuffle: on","Перемешивание: вкл","随机播放：开"):WL("Shuffle","Перемешать","随机播放"); break;
    case 2: t=WL("Previous","Назад","上一首"); break;
    case 3: t=gPlaying?WL("Pause","Пауза","暂停"):WL("Play","Играть","播放"); break;
    case 4: t=WL("Next","Вперёд","下一首"); break;
    case 5: t=gRepeat==1?WL("Repeat: track","Повтор: трек","循环：单曲"):gRepeat==2?WL("Repeat: all","Повтор: все","循环：全部"):WL("Repeat","Повтор","循环"); break;
    case 6: t=WL("Player and service","Плеер и сервис","播放器与服务"); break;
    case 7: t=(gSt.carousel||gSt.lyricState==3)?(gSt.lyricState==3?WL("No lyrics for this track","Текст не найден","未找到歌词"):WL("Show lyrics","Показать текст","显示歌词")):WL("Show albums","Показать альбомы","显示专辑"); break;
    case 8: t=gSt.hideList?WL("Show track list","Показать список","显示列表"):WL("Hide track list","Скрыть список","隐藏列表"); break;
    case 9: t=WL("Mute · wheel: volume","Звук · колесо — громкость","静音 · 滚轮调音量"); break;
    case 10: t=WL("Search music","Поиск музыки","搜索音乐"); break;
    case 11: t=gSt.zen?WL("Show everything","Показать всё","显示全部"):WL("Clock only","Только часы","仅时钟"); break;
    case 12: t=WL("Wallpaper settings","Настройки обоев","壁纸设置"); break;
    case 13: t=WL("Refresh picks","Обновить подборку","刷新推荐"); break;
    case 16: t=WL("Seek","Перемотать","跳转"); break;
  }
  if(!t) return; float tw=txt_w(t,12.5f,1)+22; fill_rr(x-tw/2,y-13,tw,26,13,st_a(0xE6141418,h)); stroke_rr(x-tw/2+0.5f,y-12.5f,tw-1,25,12.5f,st_a(0x30FFFFFF,h),1); txt(t,x-tw/2,y-13,tw,26,12.5f,1,st_a(0xFFFFFFFF,h),1,1,1);
}""")
rep("  { int hot=st_reg(13,x+252,y+346,26,26);","  { gStTipX[13]=x+265; gStTipY[13]=y+359; int hot=st_reg(13,x+252,y+346,26,26);")
rep("typedef struct { const WCHAR* title; const WCHAR* sub; GpBitmap* art; } StRow;","static float gStTipX[64],gStTipY[64]; /* tooltip anchors */\ntypedef struct { const WCHAR* title; const WCHAR* sub; GpBitmap* art; } StRow;")
# ---------------- clicks
rep("    case 1: gSt.shuffle=!gSt.shuffle; break;","    case 1: media_send(\"SHUF\"); if(gShuffle>=0) gShuffle=!gShuffle; break;")
rep("    case 5: gSt.repeat=!gSt.repeat; break;","    case 5: media_send(\"REP\"); if(gRepeat>=0) gRepeat=(gRepeat+1)%3; break;")
rep("    case 7: gSt.carousel=!gSt.carousel; wall_save(); break;","    case 7: if(gSt.lyricState==3&&!gSt.carousel) break; gSt.carousel=!gSt.carousel; wall_save(); break;")
rep("    case 13: if(gSt.nSongs>1){ StCard t=gSt.songs[0]; memmove(&gSt.songs[0],&gSt.songs[1],sizeof(StCard)*(size_t)(gSt.nSongs-1)); gSt.songs[gSt.nSongs-1]=t; } break;",
    """    case 13: st_track_changed(); break;
    case 16: if(gMediaDurMs>0){ POINT pt; GetCursorPos(&pt); float x=(pt.x-gSt.sx)/gSt.k, lx=gSt.X0+268+340; float f=c01((x-lx)/356.f); int ms=(int)(f*gMediaDurMs); char c[48]; _snprintf(c,48,"SEEK %d",ms); media_send(c); gMediaPosMs=ms; gMediaPosTick=now(); gSt.fallbackMs=ms; } break;""")
# ---------------- tracks open in the app: Spotify desktop via its URI scheme
rep("""  _snwprintf(url,1400,gPlatform==PLATFORM_YTMUSIC?L"https://music.youtube.com/search?q=%hs":gPlatform==PLATFORM_SOUNDCLOUD?L"https://soundcloud.com/search?q=%hs":L"https://open.spotify.com/search/%hs",e); url[1399]=0; free(e); platform_open(url);""",
"""  if(gPlatform==PLATFORM_SPOTIFY){ _snwprintf(url,1400,L"spotify:search:%hs",e); url[1399]=0; if((INT_PTR)ShellExecuteW(NULL,L"open",url,NULL,NULL,SW_SHOWNORMAL)>32){ free(e); return; } }
  _snwprintf(url,1400,gPlatform==PLATFORM_YTMUSIC?L"https://music.youtube.com/search?q=%hs":gPlatform==PLATFORM_SOUNDCLOUD?L"https://soundcloud.com/search?q=%hs":L"https://open.spotify.com/search/%hs",e); url[1399]=0; free(e); platform_open(url);""")
# tooltip drawn last, over everything
rep("  if(zen>0.5f){ st_icon(11,10,bx+846-96,gSt.Y0+812-118*car,(zen-0.5f)*0.9f,1); }","  if(zen>0.5f){ st_icon(11,10,bx+846-96,gSt.Y0+812-118*car,(zen-0.5f)*0.9f,1); }\n  st_draw_tip();")
p.write_text(s,encoding='utf-8',newline='\n')
print('scene patched')
