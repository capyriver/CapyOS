/* ---------- search tab (in-app results) ---------- */
static void tab_search(void){
  /* search field */
  int foc=gFocus==&edSrch; int hot=reg(ID_SRCH_IN,24,124,428,40);
  fill_rr(24,124,428,40,20,C_CARD); if(foc) stroke_rr(24.5f,124.5f,427,39,20,0x40FFFFFF,1); else if(hot) stroke_rr(24.5f,124.5f,427,39,20,0x1CFFFFFF,1);
  ic_search(46,144,16,C_TXT2);
  { float ix=64, iw=367; GraphicsState st; save_g(&st); clip_rect(ix,124,iw+8,40);
    if(!edSrch.n) txt(gSearchMusic?WL("Track or artist", "Трек или исполнитель", "歌曲或歌手"):UI(124),ix,124,iw,40,14,0,C_TXT3,0,1,1);
    else { int a,b; ed_sel(&edSrch,&a,&b); float tw=ed_measure(&edSrch,0,edSrch.n,14); float off=tw>iw-6?tw-(iw-6):0;
      if(b>a){ float x1=ix-off+ed_measure(&edSrch,0,a,14), x2=ix-off+ed_measure(&edSrch,0,b,14); fill_rr(x1,132,x2-x1,24,3,0x553A74C6); }
      txt(edSrch.b,ix-off,124,tw+40,40,14,0,C_TXT,0,1,1);
      if(foc&&gBlink){ float cx=ix-off+ed_measure(&edSrch,0,ed_caret(&edSrch),14); fill_rr(cx,134,1.7f,20,0.8f,0xFFFFFFFF); } }
    if(!edSrch.n&&foc&&gBlink) fill_rr(ix,134,1.7f,20,0.8f,0xFFFFFFFF);
    rest_g(st);
    gLayEd=&edSrch; gLayNL=1; gLayStart[0]=0; gLayIx=ix-(edSrch.n?((ed_measure(&edSrch,0,edSrch.n,14)>iw-6)?ed_measure(&edSrch,0,edSrch.n,14)-(iw-6):0):0); gLayIy=132; gLayIw=iw; gLayFs=14; gLayLineH=24; gLayScroll=0; gLayOX=gOX; gLayOY=gOY; }
  button(ID_SRCH_GO,460,124,80,40,UI(125),1);
  chip(ID_SRCH_MODE_WEB,546,124,66,40,WL("Web","Веб","网页"),!gSearchMusic);
  chip(ID_SRCH_MODE_MUSIC,615,124,81,40,WL("Music","Музыка","音乐"),gSearchMusic);
  float y0=174;
  if(gSrchLoading){ shimmer(32,y0+10,640); txt(UI(126),24,y0+100,672,30,12,0,C_TXT3,1,1,1); return; }
  if(gNRes){
    WCHAR hb[300]; _snwprintf(hb,300,gSearchMusic?WL("Tracks: %ls","Треки: %ls","曲目：%ls"):UI(127),gResQuery); txt(hb,26,y0,450,22,12,1,C_TXT2,0,1,1);
    if(!gSearchMusic) button(ID_SRCH_WEB,520,y0-2,100,24,UI(128),0); button(ID_SRCH_BACK,626,y0-2,70,24,UI(129),0);
    for(int ii=0;ii<4&&gScrollRes+ii<gNRes;ii++){ int i=gScrollRes+ii; float y=y0+28+ii*56; int h=reg(ID_SRES0+i,24,y,672,52);
      fill_rr(24,y,672,52,12,h?C_CARD2:C_CARD);
      txt(gRes[i].title,38,y+5,gSearchMusic?500:640,20,13,1,0xFF8AB4F8,0,1,1);
      if(gSearchMusic){ txt(gRes[i].snip,38,y+25,500,22,11.5f,0,C_TXT2,0,1,1); button(ID_MUSIC_YT0+i,566,y+8,119,34,L"YouTube Music",0); continue; }
      WCHAR host[120]=L""; if(gRes[i].url){ const WCHAR* u=gRes[i].url; const WCHAR* p=wcsstr(u,L"://"); p=p?p+3:u; int k=0; while(*p&&*p!='/'&&k<118) host[k++]=*p++; host[k]=0; }
      WCHAR ln[400]; _snwprintf(ln,400,L"%ls — %ls",host,gRes[i].snip?gRes[i].snip:L""); for(WCHAR* q=ln;*q;q++) if(*q=='\n') *q=' ';
      txt(ln,38,y+25,640,22,11.5f,0,C_TXT2,0,1,1); }
    if(gSearchMusic){ WCHAR hint[160]; _snwprintf(hint,160,WL("Click a track to open it in %ls · the button searches YouTube Music","Клик — открыть трек в %ls · кнопка — поиск в YouTube Music","点击曲目在 %ls 中打开 · 按钮搜索 YouTube Music"),platform_name(gPlatform)); hint[159]=0; txt(hint,24,426,672,14,10,0,C_TXT3,1,1,1); }
    if(gNRes>4){ float th=224.0f*4/gNRes; float ty=y0+28+(224-th)*gScrollRes/(float)(gNRes-4); fill_rr(700,ty,3,th,1.5f,0x40FFFFFF); }
    return;
  }
  if(gSearchMusic){
    const WCHAR* msg=gMusicState==2?WL("Search failed. Check network or try again.","Ошибка поиска. Проверьте сеть и повторите.","搜索失败。请检查网络并重试。"):
      gMusicState==1?WL("No tracks found. Try another query.","Треки не найдены. Измените запрос.","未找到歌曲，请更换关键词。"):
      WL("Find any track. Click a result to open it in your player (the service follows what is playing).","Найдите любой трек. Клик по результату откроет его в вашем плеере (сервис подстраивается под то, что играет).","查找任意曲目，点击结果即可在播放器中打开。");
    txt(msg,36,y0+24,648,100,13,0,C_TXT3,1,1,0); return;
  }
  if(gNSug){
    for(int i=0;i<gNSug&&i<6;i++){ float y=y0+i*40; int h=reg(ID_SSUG0+i,24,y,672,36);
      fill_rr(24,y,672,36,12,h?C_CARD2:C_CARD); ic_search(44,y+18,12,C_TXT3); txt(gSug[i],60,y,620,36,13,0,C_TXT,0,1,1); }
    return;
  }
  txt(UI(130),24,y0+30,672,60,12.5f,0,C_TXT3,1,1,0);
}
