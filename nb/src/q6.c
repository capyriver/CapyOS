/* ---------- geometry ---------- */
static int orient(void){ return gDragging?gDockPrev:gDock; }
static int live_music(void){ return gPlaying&&gTrack[0]; }
/* paused: player still open with a known track -> island stays compact, hover reveals controls */
static int paused_music(void){ return !gPlaying&&gTrack[0]&&(gSpot||gDemo||gMediaAvailable)&&!gRecOn; }
static void collapsed_dims(int d,float* w,float* h){
  float hv=spHover.x; int big=gRecOn||live_music();
  int mus=live_music()&&!gRecOn, pz=paused_music(); float ext=(mus||pz)?spHover.x:0;
  if(pz){ if(d==0){ *w=168+14*hv+270*ext; *h=36+4*hv+14*ext; } else { *w=38+4*hv+8*ext; *h=150+14*hv+210*ext; } }
  else if(d==0){ *w=(big?318:168)+14*hv+(mus?120*ext:0); *h=36+4*hv+(mus?14*ext:0); } else { *w=38+4*hv+(mus?8*ext:0); *h=(big?210:150)+14*hv+(mus?150*ext:0); }
  if(gToastOn&&!gOpen&&!gDragging){ if(d==0){ if(*w<420)*w=420; *h=50; } else { *w=330; *h=60; } }
}
static void shape_rect(int d,float w,float h,float* x,float* y){
  float off=gIslandMode?10.0f:8*spDrag.x; /* floating island keeps a gap from the edge */
  if(d==0){*x=(WW-w)/2;*y=off;} else if(d==1){*x=off;*y=(WH-h)/2;} else {*x=WW-w-off;*y=(WH-h)/2;}
}
static GpPath* notch_path(int d,float x,float y,float w,float h,float r,float e){
  if(gIslandMode) return rr_path(x,y,w,h,r);
  float L,D,a0; if(d==0){L=w;D=h;a0=x;} else {L=h;D=w;a0=y;}
  if(r>D/2)r=D/2; if(r>L/2)r=L/2; float a1=a0+L;
  GpPath* p; GdipCreatePath(FillModeAlternate,&p);
  GdipAddPathArc(p,a0-2*e,0,2*e,2*e,270,90);
  GdipAddPathLine(p,a0,e,a0,D-r);
  GdipAddPathArc(p,a0,D-2*r,2*r,2*r,180,-90);
  GdipAddPathLine(p,a0+r,D,a1-r,D);
  GdipAddPathArc(p,a1-2*r,D-2*r,2*r,2*r,90,-90);
  GdipAddPathLine(p,a1,D-r,a1,e);
  GdipAddPathArc(p,a1,0,2*e,2*e,180,90);
  GdipClosePathFigure(p);
  if(d){ GpMatrix* m; if(d==1) GdipCreateMatrix2(0,1,1,0,0,0,&m); else GdipCreateMatrix2(0,1,-1,0,WW,0,&m); GdipTransformPath(p,m); GdipDeleteMatrix(m); }
  return p;
}
static void dock_pos(int d,float along,int open,float* ox,float* oy){
  RECT m=gMon; float lim;
  if(d==0){ lim=open?PW/2.0f:170*S; float a=clampf(along,m.left+lim,m.right-lim); *ox=a-PW/2.0f; *oy=(float)m.top; }
  else { lim=open?PH/2.0f:150*S; float a=clampf(along,m.top+lim,m.bottom-lim); *oy=a-PH/2.0f; *ox=d==1?(float)m.left:(float)(m.right-PW); }
}
static void upd_win_target(void){ float x,y; dock_pos(gDock,gAlong,gOpen,&x,&y); spWX.t=x; spWY.t=y; }

/* ---------- collapsed / toast ---------- */
static void cover(float x,float y,float s,float r){
  if(gArt){ image_rr(gArt,x,y,s,s,r); return; }
  unsigned hsh=2166136261u; for(const WCHAR* p=gTrack;*p;p++){ hsh^=*p; hsh*=16777619u; }
  static const ARGB PAL[6][2]={{0xFFFF375F,0xFF7D2AE8},{0xFF0A84FF,0xFF5E5CE6},{0xFFFF9F0A,0xFFFF375F},{0xFF30D158,0xFF0A84FF},{0xFFBF5AF2,0xFFFF375F},{0xFF64D2FF,0xFF5E5CE6}};
  int k=gTrack[0]?(int)(hsh%6):-1;
  if(k<0){ fill_rr(x,y,s,s,r,C_CARD3); ic_note(x+s/2,y+s/2,s*0.5f,C_TXT2); return; }
  GpPath* pp=rr_path(x,y,s,s,r); GpPointF a={x,y},b2={x+s,y+s}; GpLineGradient* lg; GdipCreateLineBrush(&a,&b2,AC(PAL[k][0]),AC(PAL[k][1]),WrapModeTile,&lg); GdipFillPath(G,(GpBrush*)lg,pp); GdipDeleteBrush((GpBrush*)lg); GdipDeletePath(pp);
  ic_note(x+s/2,y+s/2,s*0.52f,0xEEFFFFFF);
}
static void rec_time_str(WCHAR* b){ DWORD s=rec_secs(); if(s>=3600) _snwprintf(b,16,L"%u:%02u:%02u",s/3600,(s/60)%60,s%60); else _snwprintf(b,16,L"%02u:%02u",s/60,s%60); }
static void draw_collapsed(int d,float x,float y,float w,float h){
  SYSTEMTIME st; GetLocalTime(&st); WCHAR b[64];
  float blink=(float)(0.55+0.45*sin(GetTickCount()/260.0));
  if(w>=h){
    if(w<120) return;
    float cy=y+h/2;
    if(gRecOn){
      circle(x+22,cy,5,gRecPaused?C_ORANGE:lerpc(0x60FF453A,C_RED,blink));
      rec_time_str(b); txt(b,x+34,y,90,h,13.5f,1,C_TXT,0,1,1);
      if(w>260){ txt(gRecPaused?UI(29):UI(3),x+110,y,90,h,12,0,C_TXT2,0,1,1);
        float bx=x+w-58; int h1=reg(ID_REC_PAUSE,bx-13,cy-13,26,26); circle(bx,cy,13,h1?C_CARD3:C_CARD2);
        if(gRecPaused) ic_play(bx+1,cy,9,C_TXT); else ic_pause(bx,cy,9,C_TXT);
        float sx=x+w-26; int h2=reg(ID_REC_STOP,sx-13,cy-13,26,26); circle(sx,cy,13,h2?0xFFFF6961:C_RED); ic_stop(sx,cy,8,C_TXT); }
    } else if(live_music()||paused_music()){
      float ex=c01(spHover.x); int pz=!live_music(); float cs=pz?20+10*ex:24+6*ex;
      { float a0=gA; if(pz) gA=a0*(0.82f+0.18f*ex); cover(x+10,y+(h-cs)/2,cs,5+3*ex); gA=a0; }
      if(pz&&!(ex>0.5f&&w>360)){
        float a0=gA; gA=a0*c01(1-ex*1.6f);
        _snwprintf(b,64,L"%02d:%02d",st.wHour,st.wMinute); txt(b,x,y,w,h,13.5f,1,C_TXT,1,1,1);
        fill_rr(x+w-25,cy-5.5f,3,11,1.5f,C_TXT2); fill_rr(x+w-19,cy-5.5f,3,11,1.5f,C_TXT2);
        gA=a0;
      } else if(ex>0.5f&&w>360){
        float bx=x+w-188; float a0=gA; gA=a0*c01((ex-0.5f)*2);
        int h0=reg(ID_M_PREV,bx-14,cy-14,28,28); if(h0) circle(bx,cy,14,C_CARD2); ic_skip(bx,cy,11,C_TXT,0);
        int h1=reg(ID_M_PLAY,bx+18,cy-15,30,30); circle(bx+33,cy,15,h1?0xFFE5E5EA:0xFFFFFFFF); if(gPlaying) ic_pause(bx+33,cy,10,0xFF000000); else ic_play(bx+34,cy,11,0xFF000000);
        int h2=reg(ID_M_NEXT,bx+52,cy-14,28,28); if(h2) circle(bx+66,cy,14,C_CARD2); ic_skip(bx+66,cy,11,C_TXT,1);
        int hm=reg(ID_VOL_MUTE,bx+86,cy-12,22,24); (void)hm; if(gMute) ic_speaker_mute(bx+96,cy,12,C_TXT2); else ic_speaker(bx+96,cy,12,C_TXT2);
        draw_slider(ID_VOL_ISL,bx+112,cy,52,gVol<0?0.5f:(gMute?0:gVol),0);
        txt(gTrack,x+18+cs,y,w-(18+cs)-196,h,12,1,C_TXT,0,1,1);
        gA=a0;
      } else {
        if(w>240) txt(gTrack,x+44,y,w-44-56,h,12,1,C_TXT2,0,1,1);
        eq_bars(x+w-28,cy,5,3,2.5f,15,lerpc(gAcc,0xFFFFFFFF,0.3f),0);
      }
    } else if(now()<gVolShowUntil){
      if(gMute) ic_speaker_mute(x+24,cy,13,C_TXT); else ic_speaker(x+24,cy,13,C_TXT);
      float v=gMute?0:(gVol<0?0:gVol); fill_rr(x+42,cy-2.5f,w-84,5,2.5f,0x40FFFFFF); fill_rr(x+42,cy-2.5f,(w-84)*v,5,2.5f,0xFFFFFFFF);
      _snwprintf(b,64,L"%d",(int)(v*100+0.5f)); txt(b,x+w-40,y,32,h,11.5f,1,C_TXT2,2,1,1);
    } else {
      _snwprintf(b,64,L"%02d:%02d",st.wHour,st.wMinute); txt(b,x,y,w,h,13.5f,1,C_TXT,1,1,1);
    }
  } else {
    if(h<110) return;
    float cx=x+w/2;
    if(gRecOn){
      circle(cx,y+20,5,gRecPaused?C_ORANGE:lerpc(0x60FF453A,C_RED,blink));
      DWORD s=rec_secs(); _snwprintf(b,64,L"%02u",s/60); txt(b,x,y+32,w,18,12.5f,1,C_TXT,1,1,1); _snwprintf(b,64,L"%02u",s%60); txt(b,x,y+49,w,18,12.5f,1,C_TXT,1,1,1);
      float by=y+h-60; int h1=reg(ID_REC_PAUSE,cx-13,by-13,26,26); circle(cx,by,13,h1?C_CARD3:C_CARD2); if(gRecPaused) ic_play(cx+1,by,9,C_TXT); else ic_pause(cx,by,9,C_TXT);
      float sy=y+h-28; int h2=reg(ID_REC_STOP,cx-13,sy-13,26,26); circle(cx,sy,13,h2?0xFFFF6961:C_RED); ic_stop(cx,sy,8,C_TXT);
    } else if(live_music()||paused_music()){
      float ex=c01(spHover.x); int pz=!live_music();
      { float a0=gA; if(pz) gA=a0*(0.82f+0.18f*ex); float cs=pz?20+8*ex:24+4*ex; cover(cx-cs/2,y+10,cs,5+3*ex); gA=a0; }
      if(pz&&!(ex>0.5f&&h>250)){
        float a0=gA; gA=a0*c01(1-ex*1.6f);
        _snwprintf(b,64,L"%02d",st.wHour); txt(b,x,y+h/2-12,w,18,13,1,C_TXT,1,1,1);
        _snwprintf(b,64,L"%02d",st.wMinute); txt(b,x,y+h/2+8,w,18,13,1,C_TXT2,1,1,1);
        fill_rr(cx-4.5f,y+h-24,3,11,1.5f,C_TXT2); fill_rr(cx+1.5f,y+h-24,3,11,1.5f,C_TXT2);
        gA=a0;
      } else if(ex>0.5f&&h>250){
        float a0=gA; gA=a0*c01((ex-0.5f)*2); float by=y+52;
        int h0=reg(ID_M_PREV,cx-14,by-14,28,28); if(h0) circle(cx,by,14,C_CARD2); ic_skip(cx,by,11,C_TXT,0);
        int h1=reg(ID_M_PLAY,cx-15,by+18,30,30); circle(cx,by+33,15,h1?0xFFE5E5EA:0xFFFFFFFF); if(gPlaying) ic_pause(cx,by+33,10,0xFF000000); else ic_play(cx+1,by+33,11,0xFF000000);
        int h2=reg(ID_M_NEXT,cx-14,by+52,28,28); if(h2) circle(cx,by+66,14,C_CARD2); ic_skip(cx,by+66,11,C_TXT,1);
        draw_slider(ID_VOL_ISL,cx,by+92,h-(by+92-y)-60,gVol<0?0.5f:(gMute?0:gVol),1);
        int hm=reg(ID_VOL_MUTE,cx-12,y+h-50,24,22); (void)hm; if(gMute) ic_speaker_mute(cx,y+h-39,12,C_TXT2); else ic_speaker(cx,y+h-39,12,C_TXT2);
        _snwprintf(b,64,L"%02d:%02d",st.wHour,st.wMinute); txt(b,x-4,y+h-26,w+8,16,11,1,C_TXT2,1,1,1);
        gA=a0;
      } else {
        eq_bars(cx,y+h/2+10,5,3,2.5f,16,lerpc(gAcc,0xFFFFFFFF,0.3f),1);
        _snwprintf(b,64,L"%02d",st.wHour); txt(b,x,y+h-46,w,16,12,1,C_TXT2,1,1,1); _snwprintf(b,64,L"%02d",st.wMinute); txt(b,x,y+h-30,w,16,12,1,C_TXT2,1,1,1);
      }
    } else {
      _snwprintf(b,64,L"%02d",st.wHour); txt(b,x,y+h/2-19,w,18,13,1,C_TXT,1,1,1);
      _snwprintf(b,64,L"%02d",st.wMinute); txt(b,x,y+h/2+1,w,18,13,1,C_TXT2,1,1,1);
    }
  }
}
static void face_glyph(float cx,float cy){
  float t=(float)(now()-gFaceT0)/1000.f; ARGB c=0xFFFFFFFF;
  if(t<0.9f){ float s=13*(1.0f+0.05f*sinf(t*13.f)), k=s*0.42f;
    line(cx-s,cy-s+k,cx-s,cy-s,c,2.2f); line(cx-s,cy-s,cx-s+k,cy-s,c,2.2f); line(cx+s-k,cy-s,cx+s,cy-s,c,2.2f); line(cx+s,cy-s,cx+s,cy-s+k,c,2.2f);
    line(cx-s,cy+s-k,cx-s,cy+s,c,2.2f); line(cx-s,cy+s,cx-s+k,cy+s,c,2.2f); line(cx+s-k,cy+s,cx+s,cy+s,c,2.2f); line(cx+s,cy+s-k,cx+s,cy+s,c,2.2f);
    line(cx-s*0.38f,cy-s*0.34f,cx-s*0.38f,cy-s*0.12f,c,2.2f); line(cx+s*0.38f,cy-s*0.34f,cx+s*0.38f,cy-s*0.12f,c,2.2f);
    line(cx+s*0.04f,cy-s*0.3f,cx+s*0.04f,cy+s*0.12f,c,2.0f); line(cx+s*0.04f,cy+s*0.12f,cx-s*0.1f,cy+s*0.12f,c,2.0f);
    { GpPen* p; GdipCreatePen1(AC(c),2.2f,UnitPixel,&p); GdipSetPenStartCap(p,LineCapRound); GdipSetPenEndCap(p,LineCapRound); GdipDrawArc(G,p,cx-s*0.42f,cy-s*0.15f,s*0.84f,s*0.55f,30,120); GdipDeletePen(p); }
    float sy=cy-s+fmodf(t*2.2f,1.f)*2*s; fill_rr(cx-s*0.85f,sy-1,s*1.7f,2,1,0x9930D158);
  } else { float u=c01((t-0.9f)/0.22f); u=1-(1-u)*(1-u); circle(cx,cy,15*(0.55f+0.45f*u),lerpc(0x0030D158,C_GREEN,u)); float sa=gA; gA*=u; ic_check(cx,cy,13,C_TXT); gA=sa; }
}
static void draw_toast_content(float x,float y,float w,float h){
  if(w<200||!gToastText) return;
  float cx=x+31,cy=y+h/2;
  if(gToastKind==1){ cover(cx-15,cy-15,30,8); }
  else if(gToastKind==3){ circle(cx,cy,15,C_RED); txt(L"!",cx-10,cy-11,20,22,15,1,C_TXT,1,1,1); }
  else if(gToastKind==4){ circle(cx,cy,15,C_CARD2); circle(cx,cy,6,gRecPaused?C_ORANGE:C_RED); }
  else if(gToastKind==5){ face_glyph(cx,cy); }
  else { circle(cx,cy,15,C_CARD2); ic_check(cx,cy,13,C_GREEN); }
  txt(gToastText,x+56,y,w-72,h,13,1,C_TXT,0,1,1);
}

/* ---------- panel ---------- */
static const WCHAR* WDAY[7]={L"Воскресенье",L"Понедельник",L"Вторник",L"Среда",L"Четверг",L"Пятница",L"Суббота"};
static const WCHAR* MON[12]={L"января",L"февраля",L"марта",L"апреля",L"мая",L"июня",L"июля",L"августа",L"сентября",L"октября",L"ноября",L"декабря"};
static void draw_header(void){
  SYSTEMTIME st; GetLocalTime(&st); WCHAR b[96];
  _snwprintf(b,96,L"%02d:%02d",st.wHour,st.wMinute); txt(b,24,10,160,40,32,1,C_TXT,0,1,1);
  ai_header_icons(24+txt_w(b,32,1)+14,17);
  _snwprintf(b,96,L"%ls, %d %ls",ui_lookup(WDAY[st.wDayOfWeek]),st.wDay,ui_lookup(MON[st.wMonth-1])); txt(b,25,47,170,18,12,0,C_TXT2,0,1,1);
  float mx=196,my=10,mw=500,mh=58;
  fill_rr(mx,my,mw,mh,18,C_CARD);
  if(gArt){ GraphicsState as; save_g(&as); GpPath* pp=rr_path(mx,my,mw,mh,18); GdipSetClipPath(G,pp,CombineModeIntersect); GdipDeletePath(pp);
    { GpImageAttributes* ia=0; ColorMatrix cm={{{1,0,0,0,0},{0,1,0,0,0},{0,0,1,0,0},{0,0,0,0.30f*gA,0},{0,0,0,0,1}}}; GdipCreateImageAttributes(&ia); if(ia) GdipSetImageAttributesColorMatrix(ia,ColorAdjustTypeDefault,TRUE,&cm,NULL,ColorMatrixFlagsDefault);
      GdipSetInterpolationMode(G,InterpolationModeBilinear); GdipDrawImageRectRect(G,(GpImage*)gArt,mx+mw*0.35f,my-mw*0.3f,mw*0.65f,mw*0.65f,0,0,300,300,UnitPixel,ia,NULL,NULL); if(ia) GdipDisposeImageAttributes(ia); }
    rest_g(as);
    fill_grad_rr(mx,my,mw,mh,18,0xF2141419,0x8C141419); }
  stroke_rr(mx+0.5f,my+0.5f,mw-1,mh-1,18,0x14FFFFFF,1);
  cover(mx+7,my+7,44,11);
  const WCHAR* t1=gTrack[0]?gTrack:UI(49);
  const WCHAR* t2=gArtist[0]?gArtist:(gSpot?L"Spotify":UI(50));
  txt(t1,mx+63,my+10,300,20,14,1,C_TXT,0,1,1);
  txt(t2,mx+63,my+30,300,18,12,0,C_TXT2,0,1,1);
  if(gSpot&&gTrack[0]&&!gPlaying) txt(UI(51),mx+63,my+30,300,18,12,0,C_TXT2,2,1,1);
  if(gMediaDurMs>0&&gMediaPosMs>=0){ double pos=gMediaPosMs+(gPlaying?(double)(now()-gMediaPosTick):0); float f=c01((float)(pos/gMediaDurMs)); if(gPlaying) gSysAnim=gSysAnim||0;
    fill_rr(mx+63,my+50,290,2.5f,1.25f,0x2EFFFFFF); fill_grad_rr(mx+63,my+50,290*f,2.5f,1.25f,gAcc,gAcc2); }
  float cy=my+mh/2;
  reg(ID_M_PREV,mx+374,cy-17,34,34); if(hv(ID_M_PREV)>0.01f) circle(mx+391,cy,17,(C_CARD3&0xFFFFFF)|((ARGB)(hv(ID_M_PREV)*255)<<24)); ic_skip(mx+391,cy,14,C_TXT,0);
  reg(ID_M_PLAY,mx+414,cy-19,38,38); { float t=hv(ID_M_PLAY); circle(mx+433,cy,19+t,lerpc(gAcc,0xFFFFFFFF,0.12f*t)); }
  if(gPlaying) ic_pause(mx+433,cy,13,acc_ink()); else ic_play(mx+435,cy,14,acc_ink());
  reg(ID_M_NEXT,mx+458,cy-17,34,34); if(hv(ID_M_NEXT)>0.01f) circle(mx+475,cy,17,(C_CARD3&0xFFFFFF)|((ARGB)(hv(ID_M_NEXT)*255)<<24)); ic_skip(mx+475,cy,14,C_TXT,1);
}
/* line icons for the tab bar, drawn live so they stay crisp at any DPI */
static void tab_glyph(int i,float cx,float cy,ARGB c){
  switch(i){
    case T_TR: ring(cx,cy,6.5f,c,1.5f); line(cx-6.5f,cy,cx+6.5f,cy,c,1.2f); { GpPen* p=0; GdipCreatePen1(AC(c),1.2f,UnitPixel,&p); if(p){ GdipDrawEllipse(G,p,cx-3,cy-6.5f,6,13); GdipDeletePen(p); } } break;
    case T_WIN: stroke_rr(cx-7,cy-6,6,5.5f,1.5f,c,1.4f); stroke_rr(cx+1,cy-6,6,5.5f,1.5f,c,1.4f); stroke_rr(cx-7,cy+0.5f,6,5.5f,1.5f,c,1.4f); stroke_rr(cx+1,cy+0.5f,6,5.5f,1.5f,c,1.4f); break;
    case T_CLIP: stroke_rr(cx-5.5f,cy-5.5f,11,13,2.5f,c,1.5f); fill_rr(cx-3,cy-7.5f,6,3.5f,1.5f,c); line(cx-2.5f,cy+0.5f,cx+2.5f,cy+0.5f,c,1.3f); line(cx-2.5f,cy+3.5f,cx+1.5f,cy+3.5f,c,1.3f); break;
    case T_REC: ring(cx,cy,6.5f,c,1.5f); circle(cx,cy,3.2f,0xFFFF453A); break;
    case T_CALC: stroke_rr(cx-5.5f,cy-7,11,14,2.5f,c,1.5f); fill_rr(cx-3.5f,cy-5,7,3,1,c); for(int k=0;k<2;k++) for(int m=0;m<2;m++) circle(cx-2+m*4,cy+1.2f+k*3.2f,0.9f,c); break;
    case T_NOTE: stroke_rr(cx-5.5f,cy-7,11,14,2.5f,c,1.5f); line(cx-2.5f,cy-3,cx+2.5f,cy-3,c,1.3f); line(cx-2.5f,cy,cx+2.5f,cy,c,1.3f); line(cx-2.5f,cy+3,cx+1,cy+3,c,1.3f); break;
    case T_SRCH: ic_search(cx,cy,15,c); break;
    case T_SYS: ring(cx,cy,2.6f,c,1.4f); for(int k=0;k<8;k++){ float an=k*0.785398f; line(cx+cosf(an)*4.8f,cy+sinf(an)*4.8f,cx+cosf(an)*7,cy+sinf(an)*7,c,2); } ring(cx,cy,5.2f,c,1.4f); break;
    case T_WALL: stroke_rr(cx-7,cy-5.5f,14,11,2.5f,c,1.5f); { GpPointF m[3]={{cx-5,cy+4},{cx-1,cy-1},{cx+3,cy+4}}; poly(m,3,c); } circle(cx+3.5f,cy-2,1.4f,c); break;
    case T_SET: line(cx-6.5f,cy-3.5f,cx+6.5f,cy-3.5f,c,1.4f); line(cx-6.5f,cy+3.5f,cx+6.5f,cy+3.5f,c,1.4f); circle(cx+2.5f,cy-3.5f,2.3f,c); circle(cx-2.5f,cy+3.5f,2.3f,c); break;
  }
}
static int gTabTip=-1; static float gTabTipX;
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
  float a=c01(hv(ID_TAB0+gTabTip)*2-1); float sa=gA; gA*=a; fill_rr(x,122,w,24,12,C_CARD3); stroke_rr(x+0.5f,122.5f,w-1,23,12,0x22FFFFFF,1); txt(l,x,122,w,24,11.5f,1,C_TXT,1,1,1); gA=sa; }
static void shimmer(float x,float y,float w){
  float t=(float)fmod(GetTickCount()/1000.0,1.0);
  for(int i=0;i<4;i++){ float lw=w*(i==3?0.55f:0.94f); float ly=y+i*24; fill_rr(x,ly,lw,11,5.5f,C_CARD2);
    GraphicsState st; save_g(&st); clip_rect(x,ly,lw,11); float sx=x-140+(w+280)*t;
    GpPointF a={sx,0},b2={sx+140,0}; GpLineGradient* lg; GdipCreateLineBrush(&a,&b2,AC(0x00FFFFFF),AC(0x00FFFFFF),WrapModeTile,&lg);
    ARGB cols[3]={AC(0x00FFFFFF),AC(0x22FFFFFF),AC(0x00FFFFFF)}; REAL pos[3]={0,0.5f,1}; GdipSetLinePresetBlend(lg,cols,pos,3);
    GdipFillRectangle(G,(GpBrush*)lg,sx,ly,140,11); GdipDeleteBrush((GpBrush*)lg); rest_g(st); }
}
static void tab_tr(void){
  /* quick row: the usual languages (+ the chosen one), the rest under "More" */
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
  if(gTrLang[0]&&gTrOut){ WCHAR b[48]; const char* tl=gLang?LANGC[gLang]:(cyr_ratio_pct(edTr.b?edTr.b:L"")>50?"en":"ru"); _snwprintf(b,48,L"%ls → %hs",gTrLang,tl); CharUpperW(b); txt(b,600,124,96,26,11.5f,1,C_TXT2,2,1,1); }
  int sug=gSpFix&&gSpN>0;
  ed_draw(&edTr,ID_TR_IN,24,158,330,214,UI(52),15);
  if(sug){
    float sy=158+214-44; int hot=reg(ID_TR_FIX,32,sy,314,36);
    fill_rr(32,sy,314,36,12,hot?C_CARD3:C_CARD2);
    circle(50,sy+18,9,C_GREEN); ic_check(50,sy+18,9,0xFF000000);
    WCHAR pv[200]; int k=0; for(const WCHAR* s=gSpFix;*s&&k<190;s++) pv[k++]=(*s=='\n')?' ':*s; pv[k]=0;
    WCHAR lb[48]; _snwprintf(lb,48,gSpN==1?UI(53):UI(54),gSpN);
    txt(lb,66,sy+2,272,17,11,1,C_GREEN,0,1,1);
    txt(pv,66,sy+17,272,17,11.5f,0,C_TXT,0,1,1);
  } else if(gSpLoading&&edTr.n){ spinner(338,360,5,C_TXT3); }
  else if(gSpChecked&&edTr.n){ circle(42,360,3,C_GREEN); txt(UI(55),50,352,120,16,11.5f,0,C_TXT3,0,1,1); }
  fill_rr(366,158,330,214,16,C_CARD);
  if(gTrLoading) shimmer(382,174,298);
  else if(gTrOut&&*gTrOut){ GraphicsState st; save_g(&st); clip_rect(380,168,302,196); txt(gTrOut,382,171,298,192,15,0,C_TXT,0,0,0); rest_g(st); }
  else txt(UI(0),382,171,298,192,15,0,C_TXT3,0,0,0);
  button(ID_TR_PASTE,24,382,100,34,UI(56),0);
  button(ID_TR_CLEAR,130,382,100,34,UI(57),0);
  button(ID_TR_SWAP,236,382,50,34,L"",0); line(250,394,272,394,C_TXT,1.6f); line(267,390,272,394,C_TXT,1.6f); line(267,398,272,394,C_TXT,1.6f); line(272,404,250,404,C_TXT,1.6f); line(255,400,250,404,C_TXT,1.6f); line(255,408,250,404,C_TXT,1.6f);
  txt(UI(58),296,382,264,34,11.5f,0,C_TXT3,0,1,0);
  button(ID_TR_COPY,566,382,130,34,UI(59),1);
}
static void tab_win(void){
  if(!gNWin){ txt(UI(60),24,124,672,296,14,0,C_TXT3,1,1,0); return; }
  int rows=(gNWin+3)/4;
  for(int i=0;i<gNWin;i++){
    int r=i/4-gScrollWin, c=i%4; if(r<0||r>3) continue;
    float x=24+c*170,y=124+r*76,w=162,h=68;
    int hot=reg(ID_WIN0+i,x,y,w,h)|(gHot==ID_WINX0+i);
    fill_rr(x,y,w,h,16,hot?C_CARD2:C_CARD);
    if(gWins[i].icon){ GdipSetInterpolationMode(G,InterpolationModeHighQualityBicubic); GdipDrawImageRect(G,(GpImage*)gWins[i].icon,x+12,y+19,30,30); }
    else { fill_rr(x+12,y+19,30,30,9,C_CARD3); WCHAR l[2]={gWins[i].title[0],0}; txt(l,x+12,y+19,30,30,14,1,C_TXT,1,1,1); }
    txt(gWins[i].title,x+50,y+8,w-50-(hot?28:12),h-16,12,0,C_TXT,0,1,0);
    if(hot){ int hx=reg(ID_WINX0+i,x+w-26,y+6,20,20); circle(x+w-16,y+16,10,hx?C_RED:C_CARD3); ic_x(x+w-16,y+16,6,C_TXT); }
  }
  if(rows>4){ float th=296.0f*4/rows; float ty=124+(296-th)*gScrollWin/(float)(rows-4); fill_rr(700,ty,3,th,1.5f,0x40FFFFFF); }
}
static const WCHAR* ru_plural(int n,const WCHAR* one,const WCHAR* few,const WCHAR* many){ int m=n%100, k=n%10; if(m>=11&&m<=14) return many; if(k==1) return one; if(k>=2&&k<=4) return few; return many; }
static void tab_clip(void){
  WCHAR b[128]; int ns=clip_nsel();
  if(ns){ /* selection mode: header turns into the action bar */
    int ni=0,nt=0; for(int k=0;k<gNClip;k++) if(gClip[k].sel){ if(gClip[k].img) ni++; else nt++; }
    _snwprintf(b,128,UI(61),ns); txt(b,26,124,200,28,15,1,C_TXT,0,1,1);
    if(ni&&nt) _snwprintf(b,128,UI(62),ni,nt,ru_plural(nt,UI(63),UI(64),UI(65)));
    else if(ni) _snwprintf(b,128,ni>1?UI(66):UI(67),ni);
    else _snwprintf(b,128,UI(68),nt,ru_plural(nt,UI(63),UI(64),UI(65)));
    txt(b,150,124,292,28,11.5f,0,C_TXT3,2,1,1);
    if(ns<gNClip) button(ID_CLIP_ALL,450,124,60,28,UI(69),0);
    button(ID_CLIP_DEL,516,124,86,28,UI(70),0);
    button(ID_CLIP_NONE,608,124,88,28,UI(71),0);
  } else {
    _snwprintf(b,128,UI(72),gNClip); txt(b,26,124,400,28,15,1,C_TXT,0,1,1);
    if(gNClip) button(ID_CLIP_CLEAR,606,124,90,28,UI(57),0);
  }
  if(!gNClip){ txt(UI(73),24,160,672,240,13.5f,0,C_TXT3,1,1,0); return; }
  if(!ns) txt(UI(74),200,124,400,28,11.5f,0,C_TXT3,2,1,1);
  for(int i=gScrollClip;i<gNClip&&i<gScrollClip+6;i++){
    float y=160+(i-gScrollClip)*44; ClipItem* it=&gClip[i];
    int hot=reg(ID_CLIP0+i,24,y,672,38)|(gHot==ID_CLIPX0+i)|(gHot==ID_CLIPS0+i);
    int hc=reg(ID_CLIPS0+i,24,y,42,38); /* pick circle: registered after the row so it wins the hit test */
    fill_rr(24,y,672,38,12,hot?C_CARD2:C_CARD);
    if(it->sel){ fill_rr(24,y,672,38,12,0x2E0A84FF); stroke_rr(24.5f,y+0.5f,671,37,12,0x8C0A84FF,1); }
    { float cx=45, cy=y+19;
      if(it->sel){ circle(cx,cy,10,C_BLUE); WCHAR nb[8]; _snwprintf(nb,8,L"%d",it->sel); txt(nb,cx-12,cy-10,24,20,it->sel>9?10:11,1,C_TXT,1,1,1); }
      else { if(hc) circle(cx,cy,10,0x24FFFFFF); ring(cx,cy,9,hc?0xD9FFFFFF:(hot||ns?0x8CFFFFFF:0x4DFFFFFF),1.5f); } }
    float tx=66;
    if(it->img){ if(it->thumb){ UINT tw=0,th=0; GdipGetImageWidth((GpImage*)it->thumb,&tw); GdipGetImageHeight((GpImage*)it->thumb,&th); float hh2=30, ww2=th?hh2*tw/th:hh2; if(ww2>60) ww2=60; image_rr(it->thumb,tx,y+4,ww2,hh2,6); txt(it->t,tx+ww2+12,y,400,38,13,0,C_TXT,0,1,1); } else txt(it->t,tx,y,400,38,13,0,C_TXT,0,1,1); }
    else { WCHAR pv[161]; int k=0; for(const WCHAR* s=it->t;*s&&k<160;s++){ WCHAR c=*s; if(c=='\r') continue; if(c=='\n'||c=='\t') c=' '; pv[k++]=c; } pv[k]=0;
      txt(pv,tx,y,(hot?542.0f:572.0f)-tx,38,13,0,C_TXT,0,1,1); }
    DWORD m=(now()-it->tick)/60000;
    if(m==0) _snwprintf(b,128,UI(75)); else if(m<60) _snwprintf(b,128,UI(76),m); else _snwprintf(b,128,UI(77),m/60);
    txt(b,24+672-(hot?146:116),y,100,38,11.5f,0,C_TXT3,2,1,1);
    if(hot){ int hx=reg(ID_CLIPX0+i,24+672-32,y+8,22,22); circle(24+672-21,y+19,10,hx?C_RED:C_CARD3); ic_x(24+672-21,y+19,6,C_TXT); }
  }
}
static int rq_mb(int i){ return (int)((RQ[i].br+192000)*60.0/8/1000000+0.5); }
static void tab_rec(void){
  WCHAR b[96];
  fill_rr(24,124,330,296,18,C_CARD);
  float cx=189,cy=218; int hot=reg(ID_REC_MAIN,cx-50,cy-50,100,100);
  ring(cx,cy,46,gRecOn?0x66FFFFFF:0xFFFFFFFF,3.5f);
  if(gRecOn) fill_rr(cx-15,cy-15,30,30,7,C_RED); else circle(cx,cy,hot?39:37,hot?0xFFFF6961:C_RED);
  if(gRecOn){ rec_time_str(b); txt(b,24,276,330,40,30,1,C_TXT,1,1,1);
    float bl=(float)(0.55+0.45*sin(GetTickCount()/260.0));
    if(gRecPaused) txt(UI(29),24,314,330,20,12.5f,1,C_ORANGE,1,1,1);
    else { circle(152,324,4,lerpc(0x60FF453A,C_RED,bl)); txt(UI(78),162,314,120,20,12.5f,1,C_TXT2,0,1,1); }
    button(ID_REC_PAUSE,104,350,170,36,gRecPaused?UI(79):UI(29),0); }
  else { txt(UI(80),24,280,330,24,15,1,C_TXT,1,1,1);
    _snwprintf(b,96,UI(81),ui_lookup(RQ[gRecQ].name),rq_mb(gRecQ)); txt(b,24,306,330,20,12,0,C_TXT2,1,1,1);
    button(ID_REC_FOLDER,104,350,170,36,UI(82),0); }
  txt(UI(83),24,392,330,20,11.5f,0,C_TXT3,1,1,1);
  txt(UI(84),368,124,200,22,13,1,C_TXT2,0,1,1);
  for(int i=0;i<4;i++){ float y=148+i*44; int sel=gRecQ==i; int h=reg(ID_REC_Q0+i,366,y,330,40);
    fill_rr(366,y,330,40,13,sel?C_CARD2:(h?0xFF242426:C_CARD));
    if(sel){ circle(386,y+20,8,0xFFFFFFFF); circle(386,y+20,3.5f,0xFF000000); } else ring(386,y+20,7.5f,0xFF636366,1.5f);
    txt(ui_lookup(RQ[i].name),404,y+3,200,18,13,1,C_TXT,0,1,1); txt(ui_lookup(RQ[i].sub),404,y+20,200,16,11.5f,0,C_TXT2,0,1,1);
    _snwprintf(b,96,UI(85),rq_mb(i)); txt(b,560,y,124,40,11.5f,0,i>=2?C_ORANGE:C_TXT2,2,1,1); }
  toggle(ID_REC_AUD,366,326,161,34,UI(86),spTog[3].x);
  toggle(ID_REC_CUR,535,326,161,34,UI(87),spTog[4].x);
  toggle(ID_REC_HIDE,366,365,330,34,UI(88),spTog[5].x);
  if(gRecLast[0]){ WCHAR* f=wcsrchr(gRecLast,L'\\'); _snwprintf(b,96,UI(89),f?f+1:gRecLast); }
  else _snwprintf(b,96,UI(90));
  txt(b,366,402,330,18,11.5f,0,C_TXT3,0,1,1);
}
static const WCHAR* CK[19]={L"AC",L"±",L"%",L"÷",L"7",L"8",L"9",L"×",L"4",L"5",L"6",L"−",L"1",L"2",L"3",L"+",L"0",L",",L"="};
static const WCHAR CKV[19]={'C',0xB1,'%',0xF7,'7','8','9',0xD7,'4','5','6',0x2212,'1','2','3','+','0',',','='};
static void tab_calc(void){
  fill_rr(24,124,364,296,18,C_CARD);
  for(int i=0;i<gNCalcHist&&i<5;i++){ int idx=gNCalcHist-1-i; float y=134+i*24; int h=reg(ID_CALCH0+idx,36,y,300,22);
    txt(gCalcHist[idx],36,y,340,22,12.5f,0,h?C_TXT:C_TXT3,2,1,1); }
  int hb=reg(ID_CALCH0+9,340,262,40,30); txt(L"⌫",340,262,40,30,16,2,hb?C_TXT:C_TXT2,1,1,1);
  double v; int ok=gCalcN?calc_eval(gCalc,&v):0; WCHAR pr[64]=L"";
  int hasop=0; for(int i=1;i<gCalcN;i++) if(c_isop(gCalc[i])||gCalc[i]=='%') hasop=1;
  if(ok==1&&hasop&&!gCalcJust){ WCHAR r[60]; calc_fmt(v,r,60); _snwprintf(pr,64,L"= %ls",r); } else if(ok==-1) wcscpy(pr,UI(91));
  txt(pr,36,262,300,30,17,0,ok==-1?C_RED:C_TXT2,2,1,1);
  const WCHAR* big=gCalcN?gCalc:L"0"; float fs=46; while(fs>20&&txt_w(big,fs,3)>336) fs-=4;
  txt(big,36,296,340,110,fs,3,C_TXT,2,1,1);
  for(int i=0;i<19;i++){
    int r=i/4,c=i%4; float x,w=68,y=124+r*59,h=52;
    if(i<16){ x=400+c*76; } else if(i==16){ x=400; w=144; } else { x=400+(i-15)*76; }
    int hot=reg(ID_CALC0+i,x,y,w,h);
    ARGB bg=i<3?0xFFA5A5A5:(((i+1)%4==0||i==18)?C_ORANGE:0xFF333333); if(i==15) bg=C_ORANGE;
    ARGB fg=i<3?0xFF000000:C_TXT;
    fill_rr(x,y,w,h,h/2,hot?lerpc(bg,0xFFFFFFFF,0.18f):bg);
    txt(CK[i],x,y,w,h,(i<3)?18:22,i<3?1:0,fg,1,1,1);
  }
}
static void tab_note(void){ ed_draw(&edNote,ID_NOTE,24,124,672,296,UI(92),15);
  if(edNote.n){ int a,b; ed_sel(&edNote,&a,&b); WCHAR s[64]; if(b>a) _snwprintf(s,64,UI(93),b-a); else _snwprintf(s,64,UI(94),edNote.n); txt(s,24,398,662,20,11.5f,0,C_TXT3,2,1,1); } }
/* ---------- System tab: own vector glyphs on gradient squircles (drawn live -> crisp at any DPI, no bitmaps) ---------- */
static GpPen* gpen(ARGB c,float w){ GpPen* p=0; GdipCreatePen1(AC(c),w,UnitWorld,&p); GdipSetPenStartCap(p,LineCapRound); GdipSetPenEndCap(p,LineCapRound); GdipSetPenLineJoin(p,LineJoinRound); return p; }
static void g_stroke(GpPath* p,ARGB c,float w){ GpPen* pen=gpen(c,w); if(pen){ GdipDrawPath(G,pen,p); GdipDeletePen(pen); } }
static ARGB amul(ARGB c,float k){ return ((ARGB)(BYTE)(((c>>24)&255)*k+0.5f)<<24)|(c&0xFFFFFF); }
static void g_add(GpPath* p,GpPath* q){ GdipAddPathPath(p,q,FALSE); GdipDeletePath(q); }
static float g_deg(float y,float x){ return atan2f(y,x)*57.2957795f; }
static float g_sweep_via(float a0,float a1,float av){ /* GDI+ sweep from a0 to a1 that passes through av */
  float s=fmodf(a1-a0+720.0f,360.0f), v=fmodf(av-a0+720.0f,360.0f); return v<=s?s:s-360.0f; }
/* crescent = disc A minus disc B, built as one closed two-arc outline */
static void g_crescent(GpPath* p,float ax,float ay,float R,float bx,float by,float r){
  float dx=bx-ax, dy=by-ay, d=sqrtf(dx*dx+dy*dy); if(d<1e-3f) return;
  float ex=dx/d, ey=dy/d, xa=(d*d+R*R-r*r)/(2*d), hh=R*R-xa*xa; if(hh<=0) return; float h=sqrtf(hh);
  float mx=ax+ex*xa, my=ay+ey*xa, p1x=mx-ey*h, p1y=my+ex*h, p2x=mx+ey*h, p2y=my-ex*h;
  float t1=g_deg(p1y-ay,p1x-ax), t2=g_deg(p2y-ay,p2x-ax), fa=g_deg(-ey,-ex);
  float u2=g_deg(p2y-by,p2x-bx), u1=g_deg(p1y-by,p1x-bx);
  GdipStartPathFigure(p);
  GdipAddPathArc(p,ax-R,ay-R,2*R,2*R,t1,g_sweep_via(t1,t2,fa));
  GdipAddPathArc(p,bx-r,by-r,2*r,2*r,u2,g_sweep_via(u2,u1,fa));
  GdipClosePathFigure(p);
}
static void g_sparkle(GpPath* p,float cx,float cy,float s){ /* four-point star with concave sides */
  float k=s*0.17f; GpPointF q[13]={{cx,cy-s},{cx+k,cy-k},{cx+k,cy-k},{cx+s,cy},{cx+k,cy+k},{cx+k,cy+k},{cx,cy+s},{cx-k,cy+k},{cx-k,cy+k},{cx-s,cy},{cx-k,cy-k},{cx-k,cy-k},{cx,cy-s}};
  GdipStartPathFigure(p); GdipAddPathBeziers(p,q,13); GdipClosePathFigure(p);
}
static void g_keyhole(GpPath* p,float cx,float cy,float R,float hw,float bot){ /* round head + slot as one outline (a hole in alternate fill) */
  float ph=acosf(hw/R)*57.2957795f;
  GdipStartPathFigure(p);
  GdipAddPathArc(p,cx-R,cy-R,2*R,2*R,180-ph,180+2*ph);
  GdipAddPathLine(p,cx+hw,cy+sqrtf(R*R-hw*hw),cx+hw,bot-hw);
  GdipAddPathArc(p,cx-hw,bot-2*hw,2*hw,2*hw,0,180);
  GdipClosePathFigure(p);
}
/* glyphs are designed on a 24-unit grid around (cx,cy); u = size of one unit in px */
static void sys_glyph(int i,float cx,float cy,float u,ARGB c){
  GpPath* p=0;
  switch(i){
  case 0: { /* screenshot: viewfinder corners + lens */
    float a=7.0f*u, l=3.5f*u, rc=2.3f*u, x0=cx-a, y0=cy-a, x1=cx+a, y1=cy+a; GdipCreatePath(FillModeWinding,&p);
    GdipStartPathFigure(p); GdipAddPathLine(p,x0,y0+l,x0,y0+rc); GdipAddPathArc(p,x0,y0,2*rc,2*rc,180,90); GdipAddPathLine(p,x0+rc,y0,x0+l,y0);
    GdipStartPathFigure(p); GdipAddPathLine(p,x1-l,y0,x1-rc,y0); GdipAddPathArc(p,x1-2*rc,y0,2*rc,2*rc,270,90); GdipAddPathLine(p,x1,y0+rc,x1,y0+l);
    GdipStartPathFigure(p); GdipAddPathLine(p,x1,y1-l,x1,y1-rc); GdipAddPathArc(p,x1-2*rc,y1-2*rc,2*rc,2*rc,0,90); GdipAddPathLine(p,x1-rc,y1,x1-l,y1);
    GdipStartPathFigure(p); GdipAddPathLine(p,x0+l,y1,x0+rc,y1); GdipAddPathArc(p,x0,y1-2*rc,2*rc,2*rc,90,90); GdipAddPathLine(p,x0,y1-rc,x0,y1-l);
    g_stroke(p,c,1.8f*u); GdipDeletePath(p);
    GdipCreatePath(FillModeWinding,&p); GdipAddPathEllipse(p,cx-2.7f*u,cy-2.7f*u,5.4f*u,5.4f*u); fill_path(p,c); break; }
  case 1: { /* lock: shackle + body with a keyhole cut out */
    float sr=3.8f*u, sy=cy-3.0f*u; GdipCreatePath(FillModeWinding,&p);
    GdipAddPathLine(p,cx-sr,cy-0.6f*u,cx-sr,sy); GdipAddPathArc(p,cx-sr,sy-sr,2*sr,2*sr,180,180); GdipAddPathLine(p,cx+sr,sy,cx+sr,cy-0.6f*u);
    g_stroke(p,c,2.0f*u); GdipDeletePath(p);
    GdipCreatePath(FillModeAlternate,&p); g_add(p,rr_path(cx-6.4f*u,cy-1.4f*u,12.8f*u,9.4f*u,2.5f*u));
    g_keyhole(p,cx,cy+2.4f*u,1.55f*u,0.62f*u,cy+5.5f*u); fill_path(p,c); break; }
  case 2: { /* display off: monitor + power symbol */
    GdipCreatePath(FillModeWinding,&p); g_add(p,rr_path(cx-7.6f*u,cy-6.8f*u,15.2f*u,10.9f*u,2.3f*u));
    GdipStartPathFigure(p); GdipAddPathLine(p,cx,cy+4.1f*u,cx,cy+6.9f*u);
    GdipStartPathFigure(p); GdipAddPathLine(p,cx-3.7f*u,cy+6.9f*u,cx+3.7f*u,cy+6.9f*u);
    g_stroke(p,c,1.7f*u); GdipDeletePath(p);
    { float pr=2.5f*u, py=cy-1.2f*u; GdipCreatePath(FillModeWinding,&p); GdipAddPathArc(p,cx-pr,py-pr,2*pr,2*pr,-50,280);
      GdipStartPathFigure(p); GdipAddPathLine(p,cx,py-pr-0.6f*u,cx,py-0.5f*u); g_stroke(p,c,1.5f*u); } break; }
  case 3: { /* minimise all: window + arrow down to the taskbar */
    GdipCreatePath(FillModeWinding,&p); g_add(p,rr_path(cx-7.2f*u,cy-7.4f*u,14.4f*u,10.4f*u,2.3f*u));
    GdipStartPathFigure(p); GdipAddPathLine(p,cx,cy-4.6f*u,cx,cy+0.2f*u);
    GdipStartPathFigure(p); GdipAddPathLine(p,cx-2.7f*u,cy-2.4f*u,cx,cy+0.3f*u); GdipAddPathLine(p,cx,cy+0.3f*u,cx+2.7f*u,cy-2.4f*u);
    g_stroke(p,c,1.7f*u); GdipDeletePath(p);
    GdipCreatePath(FillModeWinding,&p); g_add(p,rr_path(cx-7.2f*u,cy+5.0f*u,14.4f*u,2.5f*u,1.25f*u)); fill_path(p,c); break; }
  case 4: { /* task manager: activity pulse */
    GpPointF q[7]={{cx-7.7f*u,cy+0.6f*u},{cx-4.3f*u,cy+0.6f*u},{cx-2.0f*u,cy-5.8f*u},{cx+1.3f*u,cy+6.1f*u},{cx+3.6f*u,cy-1.7f*u},{cx+5.1f*u,cy+0.6f*u},{cx+7.7f*u,cy+0.6f*u}};
    GdipCreatePath(FillModeWinding,&p); GdipAddPathLine2(p,q,7); g_stroke(p,c,1.9f*u); break; }
  case 5: { /* explorer: folder, back flap dimmed */
    GdipCreatePath(FillModeWinding,&p); g_add(p,rr_path(cx-7.6f*u,cy-6.8f*u,6.8f*u,4.0f*u,1.5f*u)); g_add(p,rr_path(cx-7.6f*u,cy-5.2f*u,15.2f*u,11.8f*u,2.3f*u));
    fill_path(p,amul(c,0.58f)); GdipDeletePath(p);
    GdipCreatePath(FillModeWinding,&p); g_add(p,rr_path(cx-7.6f*u,cy-2.5f*u,15.2f*u,9.1f*u,2.3f*u)); fill_path(p,c); break; }
  case 6: { /* settings: gear, 8 teeth, centre hole */
    GpPointF q[48]; int n=0; float ro=7.6f*u, ri=5.7f*u, to=0.19f, ti=0.26f;
    for(int k=0;k<8;k++){ float a=k*0.7853982f-0.3926991f, b1=a+0.7853982f-ti;
      q[n].X=cx+ri*cosf(a-ti); q[n].Y=cy+ri*sinf(a-ti); n++; q[n].X=cx+ro*cosf(a-to); q[n].Y=cy+ro*sinf(a-to); n++;
      q[n].X=cx+ro*cosf(a+to); q[n].Y=cy+ro*sinf(a+to); n++; q[n].X=cx+ri*cosf(a+ti); q[n].Y=cy+ri*sinf(a+ti); n++;
      { float m1=(a+ti)*0.67f+b1*0.33f, m2=(a+ti)*0.33f+b1*0.67f; q[n].X=cx+ri*cosf(m1); q[n].Y=cy+ri*sinf(m1); n++; q[n].X=cx+ri*cosf(m2); q[n].Y=cy+ri*sinf(m2); n++; } }
    GdipCreatePath(FillModeAlternate,&p); GdipAddPathPolygon(p,q,n); GdipAddPathEllipse(p,cx-2.8f*u,cy-2.8f*u,5.6f*u,5.6f*u); fill_path(p,c); break; }
  case 7: { /* night light: crescent moon + two sparkles */
    GdipCreatePath(FillModeWinding,&p); g_crescent(p,cx-1.6f*u,cy+1.3f*u,6.5f*u,cx+1.9f*u,cy-1.8f*u,6.0f*u);
    g_sparkle(p,cx+4.6f*u,cy-5.3f*u,2.6f*u); g_sparkle(p,cx+6.9f*u,cy+0.5f*u,1.5f*u); fill_path(p,c); break; }
  case 8: { /* recycle bin: lid + handle + tapered body with three slots */
    GpPointF hq[4]={{cx-2.9f*u,cy-4.6f*u},{cx-2.4f*u,cy-7.1f*u},{cx+2.4f*u,cy-7.1f*u},{cx+2.9f*u,cy-4.6f*u}};
    GdipCreatePath(FillModeWinding,&p); GdipAddPathLine(p,cx-7.4f*u,cy-4.5f*u,cx+7.4f*u,cy-4.5f*u); GdipStartPathFigure(p); GdipAddPathLine2(p,hq,4);
    g_stroke(p,c,1.7f*u); GdipDeletePath(p);
    { float t=cy-2.6f*u, bt=cy+7.6f*u, xt=6.0f*u, xb=4.8f*u, rb=2.3f*u; GdipCreatePath(FillModeAlternate,&p); GdipStartPathFigure(p);
      GdipAddPathLine(p,cx-xt,t,cx+xt,t); GdipAddPathLine(p,cx+xt,t,cx+xb,bt-rb);
      GdipAddPathBezier(p,cx+xb,bt-rb,cx+xb,bt-0.45f*rb,cx+xb-0.45f*rb,bt,cx+xb-rb,bt);
      GdipAddPathLine(p,cx+xb-rb,bt,cx-xb+rb,bt);
      GdipAddPathBezier(p,cx-xb+rb,bt,cx-xb+0.45f*rb,bt,cx-xb,bt-0.45f*rb,cx-xb,bt-rb);
      GdipClosePathFigure(p);
      for(int k=-1;k<=1;k++) g_add(p,rr_path(cx+k*2.75f*u-0.65f*u,cy-0.3f*u,1.3f*u,5.7f*u,0.65f*u));
      fill_path(p,c); } break; }
  }
  if(p) GdipDeletePath(p);
}
/* squircle (superellipse, n~4.8) like modern app icons */
static GpPath* squircle_path(float x,float y,float s){
  GpPointF q[64]; float a=s*0.5f, cx=x+a, cy=y+a;
  for(int k=0;k<64;k++){ float t=k*(6.2831853f/64), c=cosf(t), sn=sinf(t);
    q[k].X=cx+a*copysignf(powf(fabsf(c),0.42f),c); q[k].Y=cy+a*copysignf(powf(fabsf(sn),0.42f),sn); }
  GpPath* p=0; GdipCreatePath(FillModeWinding,&p); GdipAddPathPolygon(p,q,64); return p;
}
static const ARGB SYS_C0[9]={0xFF56A8FF,0xFF8785F6,0xFFC384F7,0xFF52D5EA,0xFF55DE7B,0xFFFFCD4D,0xFFA9A9B2,0xFFFFA64D,0xFFFF7369};
static const ARGB SYS_C1[9]={0xFF0F6FE8,0xFF5452D8,0xFF9245DA,0xFF139FC1,0xFF1FAB48,0xFFF29A10,0xFF6D6D76,0xFFF26A14,0xFFDD3328};
static void sys_badge(int i,float x,float y,float s,float hv){
  float cx=x+s/2, cy=y+s/2; GraphicsState st; save_g(&st);
  if(hv>0.001f){ float k=1+0.06f*hv; GdipTranslateWorldTransform(G,cx,cy,MatrixOrderPrepend); GdipScaleWorldTransform(G,k,k,MatrixOrderPrepend); GdipTranslateWorldTransform(G,-cx,-cy,MatrixOrderPrepend); }
  GpPath* sq=squircle_path(x,y,s);
  { GpPointF a={0,y}, b={0,y+s}; GpLineGradient* lg=0; GdipCreateLineBrush(&a,&b,AC(SYS_C0[i]),AC(SYS_C1[i]),WrapModeTileFlipXY,&lg); if(lg){ GdipFillPath(G,(GpBrush*)lg,sq); GdipDeleteBrush((GpBrush*)lg); } }
  { GpPointF a={0,y}, b={0,y+s}; GpLineGradient* lg=0; GdipCreateLineBrush(&a,&b,AC(0x30FFFFFF),0x00FFFFFF,WrapModeTileFlipXY,&lg);
    if(lg){ ARGB bc[3]={AC(0x30FFFFFF),0x00FFFFFF,0x00FFFFFF}; REAL bp[3]={0,0.55f,1}; GdipSetLinePresetBlend(lg,bc,bp,3); GdipFillPath(G,(GpBrush*)lg,sq); GdipDeleteBrush((GpBrush*)lg); } }
  { GpPen* pen=0; GdipCreatePen1(AC(0x26FFFFFF),1,UnitPixel,&pen); if(pen){ GdipDrawPath(G,pen,sq); GdipDeletePen(pen); } }
  GdipDeletePath(sq);
  { float u=s/24.0f; if(hv>0.001f){ GpPath* hp=squircle_path(x,y,s); fill_path(hp,amul(0x1AFFFFFF,hv)); GdipDeletePath(hp); }
    sys_glyph(i,cx,cy+0.6f*u,u,0x2E000000); sys_glyph(i,cx,cy,u,0xFFFFFFFF); }
  rest_g(st);
}
#include "wall.inc"
#include "ai.inc"
#include "rgb.inc"
/* The desktop scene is opt-in and leaves the real Windows wallpaper intact. */
static void tab_wall(void){
  if(gRgbOpen){ tab_rgb(); return; }
  static float tcar,tlist; { float k=1-expf(-gUiDt*16), gc=gSt.carousel?1.f:0.f, gl=gSt.hideList?1.f:0.f; tcar+=(gc-tcar)*k; tlist+=(gl-tlist)*k; if(fabsf(gc-tcar)>0.003f||fabsf(gl-tlist)>0.003f) gSysAnim=1; else { tcar=gc; tlist=gl; } }
  /* left: scene + background */
  fill_rr(24,124,336,302,20,C_CARD); stroke_rr(24.5f,124.5f,335,301,20,0x0EFFFFFF,1);
  txt(WL("Live desktop","Живые обои","动态桌面"),42,138,300,26,17,1,C_TXT,0,1,1);
  circle(47,176,4,gWall.enabled?C_GREEN:C_TXT3);
  txt(gWall.enabled?WL("Running · look at your desktop","Работает · посмотрите на рабочий стол","运行中 · 请查看桌面"):WL("Off","Выключено","已关闭"),57,166,290,20,12,0,gWall.enabled?C_TXT2:C_TXT3,0,1,1);
  txt(WL("BACKGROUND","ФОН","背景"),42,194,300,18,10.5f,1,C_TXT3,0,1,1);
  fill_rr(40,214,304,36,18,C_CARD2);
  chip(ID_WALL_AUTO,43,217,98,30,WL("Music video","Клип","MV"),gWall.mode==2);
  chip(ID_WALL_ALBUM,143,217,98,30,WL("Cover","Обложка","封面"),gWall.mode==0);
  chip(ID_WALL_VIDEO,243,217,98,30,WL("Video file","Свой файл","视频文件"),gWall.mode==1);
  button(ID_WALL_FILE,40,260,304,34,WL("Choose video…","Выбрать видео…","选择视频…"),0);
  const WCHAR* status=gWall.mode==2?(gAutoState==1?WL("Looking for the official music video…","Ищу официальный клип…","正在查找官方 MV…"):gAutoState==2?WL("Music video playing · in sync with the track","Клип играет · синхронно с треком","MV 播放中 · 与歌曲同步"):gAutoState==3?WL("No official video for this track · showing the cover","У трека нет официального клипа · показываю обложку","该曲目没有官方 MV · 显示封面"):gAutoState==4?WL("WebView2 is missing (Edge WebView2 + WebView2Loader.dll)","Нет WebView2 (Edge WebView2 и WebView2Loader.dll)","缺少 WebView2"):WL("Waiting for a track to play","Жду, когда заиграет трек","等待播放曲目")):gWall.mode==1?(gWall.path[0]?PathFindFileNameW(gWall.path):WL("No file chosen","Файл не выбран","未选择文件")):WL("Blurred album cover, follows the music","Размытая обложка, меняется с музыкой","模糊专辑封面，随音乐变化");
  txt(status,42,300,300,18,11.5f,0,C_TXT2,0,1,1);
  txt(WL("The track’s official video plays muted behind the scene. Your Windows wallpaper is not changed.","Официальный клип трека играет без звука за сценой. Обои Windows не меняются.","歌曲官方 MV 静音播放于场景之后。不会更改 Windows 壁纸。"),42,322,300,44,10.5f,0,C_TXT3,0,0,0);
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
  toggle(ID_ST_CAR,388,280,292,40,WL("Always show album covers","Всегда показывать обложки","始终显示专辑封面"),tcar);
  toggle(ID_ST_LIST,388,326,292,40,WL("Hide “Continue Playing”","Скрыть «Продолжить слушать»","隐藏“继续播放”"),tlist);
  txt(WL("On the desktop: point at the right side to see albums (wheel scrolls), double-click a track or album to play it.","На рабочем столе: наведите на правую часть — появятся обложки (колесо листает), двойной клик по треку или альбому — включить.","在桌面上：指向右侧显示专辑（滚轮翻页），双击曲目或专辑即可播放。"),390,374,290,44,10.5f,0,C_TXT3,0,0,0);
}
static void tab_set(void){
  txt(WL("INTERFACE LANGUAGE","ЯЗЫК ИНТЕРФЕЙСА","界面语言"),26,124,400,18,10.5f,1,C_TXT3,0,1,1);
  txt(L"NotchBar 3.13 · Ctrl+Alt+N",420,124,274,18,10.5f,0,C_TXT3,2,1,1);
  for(int i=0;i<NUI;i++){ float x=24+(i%4)*169,y=146+(i/4)*42,w=163,h=36; reg(ID_SET_LANG0+i,x,y,w,h); float t=hv(ID_SET_LANG0+i); int sel=gUiLang==i;
    fill_rr(x,y,w,h,12,sel?lerpc(C_CARD,gAcc,0.18f):lerpc(C_CARD,C_CARD2,t));
    if(sel) stroke_rr(x+0.75f,y+0.75f,w-1.5f,h-1.5f,12,acc_a(0xD0),1.5f); else stroke_rr(x+0.5f,y+0.5f,w-1,h-1,12,lerpc(0x10FFFFFF,0x24FFFFFF,t),1);
    int fs=i==2?4:i==13?6:i==14?7:1;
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
}
static void tab_sys(void){
  static const WCHAR* T[9]={L"Скриншот",L"Блокировка",L"Выключить экран",L"Свернуть всё",L"Диспетчер задач",L"Проводник",L"Параметры",L"Ночной свет",L"Корзина"};
  static const WCHAR* SB[9]={L"Win+Shift+S",L"Win+L",L"Монитор в сон",L"Рабочий стол",L"Процессы",L"Файлы",L"Windows",L"Настройки экрана",L"Очистить"};
  static float hv[9]; float sa0=gA, fe=c01(spFade.x), ka=1-expf(-gUiDt*22);
  for(int i=0;i<9;i++){ float x=24+(i%3)*227,y=124+(i/3)*62,w=218,h=54; int hot=reg(ID_SYS0+i,x,y,w,h);
    { float tg=hot?1.f:0.f; hv[i]+=(tg-hv[i])*ka; if(fabsf(tg-hv[i])>0.004f) gSysAnim=1; else hv[i]=tg; }
    { float st=c01((fe-(i%3+i/3)*0.09f)/0.64f); st=1-(1-st)*(1-st)*(1-st); if(st<1) gSysAnim=1; gA=sa0*st; y+=(1-st)*14; }
    /* hover blends between the two card colours as they appear on screen (glass maps them to translucent whites) */
    fill_rr(x,y,w,h,16,lerpc(glass_map(C_CARD),glass_map(C_CARD2),hv[i]));
    sys_badge(i,x+12,y+10,34,hv[i]);
    txt(ui_lookup(T[i]),x+58,y+8,w-64,20,13,1,C_TXT,0,1,1); txt(ui_lookup(SB[i]),x+58,y+27,w-64,18,12,0,C_TXT2,0,1,1); }
  gA=sa0;
  /* volume slider */
  fill_rr(24,310,330,40,14,C_CARD);
  { int hm=reg(ID_VOL_MUTE,30,314,32,32); if(hm) circle(46,330,14,C_CARD2); if(gMute) ic_speaker_mute(46,330,14,C_TXT); else ic_speaker(46,330,14,C_TXT2);
    float v=gVol<0?0.5f:(gMute?0:gVol); draw_slider(ID_VOL_SYS,72,330,224,v,0); WCHAR pb[16]; _snwprintf(pb,16,L"%d%%",(int)(v*100+0.5f)); txt(pb,300,310,46,40,12,1,C_TXT2,2,1,1); }
  /* glass picker */
  fill_rr(366,310,330,40,14,C_CARD); txt(UI(109),378,310,60,40,12.5f,1,C_TXT,0,1,1);
  { static const WCHAR* GN[4]={L"Нет",L"Лёгкое",L"Среднее",L"Сильное"}; for(int i=0;i<4;i++) chip(ID_GLASS0+i,434+i*65,316,63,28,ui_lookup(GN[i]),gGlass==i); }
  toggle(ID_TOG0,24,358,150,40,UI(114),spTog[0].x);
  toggle(ID_TOG0+1,178,358,186,40,UI(115),spTog[1].x);
  toggle(ID_TOG0+2,368,358,166,40,UI(116),spTog[2].x);
  { static const WCHAR* TN[4]={L"Тон: чёрный",L"Тон: синий",L"Тон: тёплый",L"Тон: графит"}; static const ARGB TC[4]={0xFF000000,0xFF2A3A66,0xFF6A4424,0xFF4A4A4E};
    int ht=reg(ID_GLASST,538,358,158,40); fill_rr(538,358,158,40,12,ht?C_CARD2:C_CARD); circle(560,378,9,TC[gGlassTint]); ring(560,378,9,0x55FFFFFF,1); txt(ui_lookup(TN[gGlassTint]),577,358,115,40,12.5f,1,C_TXT,0,1,1); }
  if(gHasCam>0){ toggle(ID_FACE,24,403,330,32,UI(121),spTog[6].x);
    int hh=reg(ID_HELLO,366,403,330,32); fill_rr(366,403,330,32,12,hh?C_CARD2:C_CARD); txt(UI(122),380,403,302,32,12.5f,0,C_TXT,0,1,1); }
  else txt(UI(123),24,402,672,18,12,0,C_TXT3,1,1,1);
}
