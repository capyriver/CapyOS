/* ---------- render ---------- */
static int gBWp,gBHp;
static void present(void){
  POINT dst={(LONG)lroundf(spWX.x)+gBXp,(LONG)lroundf(spWY.x)+gBYp}; SIZE sz={gBWp,gBHp}; POINT src={gBXp,gBYp};
  BLENDFUNCTION bf={AC_SRC_OVER,0,255,AC_SRC_ALPHA}; HDC sdc=GetDC(NULL);
  UpdateLayeredWindow(gW,sdc,&dst,&sz,gMemDC,&src,0,&bf,ULW_ALPHA); ReleaseDC(NULL,sdc);
}
/* glass cache: the fully open panel (glass texture x shape coverage + edge line) is pre-composed by the glass worker,
   so a resting frame is a plain memcpy; a new snapshot cross-fades in over 280 ms instead of popping */
typedef struct { BYTE* cov; BYTE* sc; } GlassMask; /* 8-bit coverage of the open shape / of its 1 px edge, device pixels */
static GlassMask gMask[3];
static BYTE *gGcCache, *gGcOld; static int gGcD=-1; static DWORD gGcFadeT0;
static void open_geom(int d,float* x,float* y){ float g=gIslandMode?10.0f:0; if(d==0){ *x=(WW-EXW)/2.0f; *y=g; } else if(d==1){ *x=g; *y=(WH-EXH)/2.0f; } else { *x=(float)(WW-EXW)-g; *y=(WH-EXH)/2.0f; } }
/* built once per dock side with the exact same GDI+ calls the frame uses, then reused by every snapshot */
static GlassMask* glass_mask(int d){
  if(d<0||d>2) return 0; GlassMask* m=&gMask[d]; if(m->cov) return m;
  size_t n=(size_t)PW*PH; BYTE* cov=malloc(n); BYTE* sc=malloc(n); BYTE* tmp=calloc(n,4); GpBitmap* bm=0; GpGraphics* g=0;
  if(cov&&sc&&tmp&&GdipCreateBitmapFromScan0(PW,PH,PW*4,PixelFormat32bppPARGB,tmp,&bm)==Ok&&bm&&GdipGetImageGraphicsContext((GpImage*)bm,&g)==Ok&&g){
    GdipSetSmoothingMode(g,SmoothingModeAntiAlias); GdipSetPixelOffsetMode(g,PixelOffsetModeHalf); GdipScaleWorldTransform(g,S,S,MatrixOrderPrepend);
    float x,y; open_geom(d,&x,&y); GpPath* p=notch_path(d,x,y,EXW,EXH,30,11);
    GpGraphics* sv=G; float sa=gA; G=g; gA=1;
    fill_path(p,0xFFFFFFFF); GdipFlush(g,FlushIntentionSync); for(size_t i=0;i<n;i++) cov[i]=tmp[i*4+3];
    GdipGraphicsClear(g,0); stroke_rr(x+0.5f,y+0.5f,EXW-1,EXH-1,30,0xFFFFFFFF,1); GdipFlush(g,FlushIntentionSync); for(size_t i=0;i<n;i++) sc[i]=tmp[i*4+3];
    G=sv; gA=sa; GdipDeletePath(p);
    m->cov=cov; m->sc=sc; cov=sc=0;
  }
  if(g) GdipDeleteGraphics(g); if(bm) GdipDisposeImage((GpImage*)bm); free(tmp); free(cov); free(sc);
  return m->cov?m:0;
}
/* a + (b-a)*t/256 on premultiplied BGRA, two channels per multiply */
static void blend_px(DWORD* dst,const DWORD* a,const DWORD* b,int n,unsigned t){ unsigned it=256-t;
  for(int i=0;i<n;i++){ DWORD x=a[i], y=b[i];
    dst[i]=((((x&0x00FF00FFu)*it+(y&0x00FF00FFu)*t)>>8)&0x00FF00FFu)|((((x>>8)&0x00FF00FFu)*it+((y>>8)&0x00FF00FFu)*t)&0xFF00FF00u); } }
static int glass_cache_blit(int d){
  if(!gGcCache||gGcD!=d) return 0;
  GdipFlush(G,FlushIntentionSync);
  unsigned t=256; if(gGcOld){ float f=(now()-gGcFadeT0)/280.0f; if(f>=1){ free(gGcOld); gGcOld=0; } else { f=c01(f); f=f*f*(3-2*f); t=(unsigned)(f*256); gSysAnim=1; } }
  for(int yy=gBYp; yy<gBYp+gBHp; yy++){ size_t o=((size_t)yy*PW+gBXp)*4;
    if(gGcOld) blend_px((DWORD*)((BYTE*)gBits+o),(const DWORD*)(gGcOld+o),(const DWORD*)(gGcCache+o),gBWp,t);
    else memcpy((BYTE*)gBits+o,gGcCache+o,(size_t)gBWp*4); }
  return 1;
}
static void render(void){
  LARGE_INTEGER rq0; QueryPerformanceCounter(&rq0);
  { float dd=gUiLastQ?(float)((double)(rq0.QuadPart-gUiLastQ)/(double)gQpf.QuadPart):0; gUiLastQ=rq0.QuadPart; if(!(dd>0)||dd>0.05f) dd=1.0f/(float)(gFrameHz>0?gFrameHz:60); if(dd<0.001f) dd=0.001f; gUiDt=dd; }
  int d=orient(); float w=clampf(spW.x,24,WW-6), h=clampf(spH.x,24,WH-6), x,y; shape_rect(d,w,h,&x,&y);
  /* dirty bounds = shape + margin (ears, shadow, overshoot) */
  float m=16, bx=x-m, by=y-m, bx2=x+w+m, by2=y+h+m;
  if(bx<0)bx=0; if(by<0)by=0; if(bx2>WW)bx2=WW; if(by2>WH)by2=WH;
  int nbx=(int)floorf(bx*S), nby=(int)floorf(by*S), nbx2=(int)ceilf(bx2*S), nby2=(int)ceilf(by2*S);
  if(nbx2>PW)nbx2=PW; if(nby2>PH)nby2=PH;
  /* clear union of old and new bounds region */
  GdipResetClip(G); GdipResetWorldTransform(G);
  int ux=min(nbx,gBXp), uy=min(nby,gBYp), ux2=max(nbx2,gBXp+gBWp), uy2=max(nby2,gBYp+gBHp);
  GdipSetClipRectI(G,ux,uy,ux2-ux,uy2-uy,CombineModeReplace); GdipGraphicsClear(G,0);
  GdipSetClipRectI(G,nbx,nby,nbx2-nbx,nby2-nby,CombineModeReplace);
  gBXp=nbx; gBYp=nby; gBWp=nbx2-nbx; gBHp=nby2-nby;
  GdipScaleWorldTransform(G,S,S,MatrixOrderPrepend);
  gNH=0; gA=1; gOX=gOY=0;
  { ARGB tg=0xFF000000|wall_cover_color(); static float ar=-1,ag,ab; if(ar<0){ ar=(float)((tg>>16)&255); ag=(float)((tg>>8)&255); ab=(float)(tg&255); }
    float k=1-expf(-gUiDt*5), dr2=((tg>>16)&255)-ar, dg2=((tg>>8)&255)-ag, db2=(tg&255)-ab; ar+=dr2*k; ag+=dg2*k; ab+=db2*k; if(fabsf(dr2)+fabsf(dg2)+fabsf(db2)>3) gSysAnim=1;
    gAcc=0xFF000000|((ARGB)(int)ar<<16)|((ARGB)(int)ag<<8)|(ARGB)(int)ab; gAcc2=lerpc(gAcc,0xFF8A5CFF,0.45f); }
  float o=c01(spOpen.x), dr=c01(spDrag.x), r=gIslandMode?fminf(w,h)/2*(1-o)+30*o:16+14*o;
  GpPath* p;
  if(dr>0.02f){ for(int k=3;k>=1;k--){ GpPath* s=rr_path(x-k*3,y-k*3+4,w+k*6,h+k*6,r+k*3); fill_path(s,((ARGB)(0x16*dr))<<24); GdipDeletePath(s);} p=rr_path(x,y,w,h,r); }
  else { if(gIslandMode){ for(int k=3;k>=1;k--){ GpPath* s=rr_path(x-k*2.5f,y-k*2.5f+3,w+k*5,h+k*5,r+k*2.5f); fill_path(s,0x12000000); GdipDeletePath(s); } } p=notch_path(d,x,y,w,h,r,11); }
  int glassOn=gGlass&&gGlassBrush&&spOpen.x>0.02f;
  float ga=glassOn?c01(spOpen.x*1.6f)*c01((now()-gGlassT0)/160.0f):0;
  GdipSetTextRenderingHint(G,glassOn?TextRenderingHintAntiAliasGridFit:TextRenderingHintClearTypeGridFit);
  if(glassOn&&gOpen&&ga<0.99f) gSysAnim=1; /* keep frames coming until the glass has faded in */
  if(gGcOld&&now()-gGcFadeT0>=280){ free(gGcOld); gGcOld=0; }
  int atRest=o>=1.0f&&dr<=0.0f&&w==EXW&&h==EXH; /* springs fully settled: the pre-composed panel is valid */
  int gcached=glassOn&&ga>=0.99f&&atRest&&glass_cache_blit(d);
  if(!gcached&&(!glassOn||ga<0.99f)){ fill_path(p,C_BG);
    if(o>0.02f&&!glassOn){ /* open panel surface: soft vertical gradient and an accent glow from the top */
      GraphicsState sg; save_g(&sg); GdipSetClipPath(G,p,CombineModeIntersect); float sa=gA; gA=o;
      { GpPointF a={0,y},b={0,y+h}; GpLineGradient* lg=0; if(GdipCreateLineBrush(&a,&b,AC(0xFF16161D),AC(0xFF0A0A0D),WrapModeTileFlipXY,&lg)==Ok){ GdipFillRectangle(G,(GpBrush*)lg,x,y,w,h); GdipDeleteBrush((GpBrush*)lg); } }
      { GpPath* el=0; GdipCreatePath(FillModeAlternate,&el); GdipAddPathEllipse(el,x-w*0.15f,y-h*0.55f,w*0.75f,h*1.0f); GpPathGradient* pg=0;
        if(GdipCreatePathGradientFromPath(el,&pg)==Ok){ ARGB c=AC(acc_a(0x30)),z=0; INT one=1; GdipSetPathGradientCenterColor(pg,c); GdipSetPathGradientSurroundColorsWithCount(pg,&z,&one); GdipFillPath(G,(GpBrush*)pg,el); GdipDeleteBrush((GpBrush*)pg); } GdipDeletePath(el); }
      gA=sa; rest_g(sg); } }
  if(!gcached&&glassOn&&ga>0.01f){ /* pre-baked blur+tint+highlight texture, 1:1 device pixels -> a single fill */
    GdipSetInterpolationMode(G,InterpolationModeNearestNeighbor); /* texture maps 1:1 to device pixels: no resampling cost */
    GdipFillPath(G,(GpBrush*)gGlassBrush,p); GdipSetInterpolationMode(G,InterpolationModeBilinear);
    if(ga<0.99f) fill_path(p,((ARGB)(BYTE)((1-ga)*255+0.5f))<<24);
    stroke_rr(x+0.5f,y+0.5f,w-1,h-1,r,0x30FFFFFF,1); }
  wall_island_streaks(G,p);
  GraphicsState st0; save_g(&st0);
  if(o>0.995f&&dr<0.01f&&fabsf(w-EXW)<0.5f&&fabsf(h-EXH)<0.5f) GdipSetClipRect(G,x,y,w,h,CombineModeIntersect); /* cheap rect clip when fully open */
  else GdipSetClipPath(G,p,CombineModeIntersect);
  reg(gOpen?ID_BG:ID_PILL,x,y,w,h);
  float ca=1-c01(o*2.5f), ta=c01(spToast.x);
  if(ca>0.01f){
    if(ta<0.99f){ gA=ca*(1-ta); draw_collapsed(d,x,y,w,h); }
    if(ta>0.01f){ gA=ca*ta; draw_toast_content(x,y,w,h); }
  }
  if(o>0.3f){
    float al=c01((o-0.35f)/0.5f);
    float ox,oy; if(d==0){ox=x+(w-EXW)/2;oy=y;} else if(d==1){ox=x;oy=y+(h-EXH)/2;} else {ox=x+w-EXW;oy=y+(h-EXH)/2;}
    oy+=(1-al)*(d==0?-12:0); ox+=(1-al)*(d==1?-12:(d==2?12:0));
    GraphicsState st; save_g(&st); GdipTranslateWorldTransform(G,ox,oy,MatrixOrderPrepend); gOX=ox; gOY=oy; gA=al; ai_origin(ox,oy);
    gGlassActive=glassOn; draw_header(); draw_tabs();
    float f=c01(spFade.x); GraphicsState st2; save_g(&st2); GdipTranslateWorldTransform(G,0,(1-f)*10,MatrixOrderPrepend); gOY=oy+(1-f)*10; gA=al*f;
    if(gAiOpen) ai_bar(); else
    switch(gTab){ case T_TR: tab_tr(); break; case T_WIN: tab_win(); break; case T_CLIP: tab_clip(); break; case T_REC: tab_rec(); break; case T_CALC: tab_calc(); break; case T_NOTE: tab_note(); break; case T_SRCH: tab_search(); break; case T_SYS: tab_sys(); break; case T_WALL: tab_wall(); break; case T_SET: tab_set(); break; }
    rest_g(st2); gOY=oy; gA=al;
    tabs_tip();
    if(spToast.x>0.02f){ float t=c01(spToast.x); gA=al*t; float tw=360; float ty=EXH-48+(1-t)*14; fill_rr((EXW-tw)/2,ty,tw,34,17,C_CARD3); if(gToastText) txt(gToastText,(EXW-tw)/2+14,ty,tw-28,34,12.5f,1,C_TXT,1,1,1); }
    rest_g(st); gOX=gOY=0; gA=1; gGlassActive=0;
  }
  ai_sync();
  DWORD rt=now()-gRipT; if(gRipT&&rt<450){ float t=rt/450.0f; gA=1; circle(gRipX,gRipY,8+60*t,((ARGB)((1-t)*40))<<24|0xFFFFFF); }
  if(gShowFps){ static LONGLONG t0; static int fc; static float fps; LARGE_INTEGER q; QueryPerformanceCounter(&q); fc++; if(!t0) t0=q.QuadPart;
    if(q.QuadPart-t0>=gQpf.QuadPart/2){ fps=fc*(float)gQpf.QuadPart/(float)(q.QuadPart-t0); fc=0; t0=q.QuadPart; }
    WCHAR fb[64]; _snwprintf(fb,64,L"%.0f fps · %.1f ms · %d Hz",fps,gRenderMs,gFrameHz); gA=1; fill_rr(x+w/2-75,y+h-20,150,16,8,0xC0000000); txt(fb,x+w/2-75,y+h-20,150,16,10,1,0xFF30D158,1,1,1); }
  rest_g(st0);
  { GpPen* pen; GdipCreatePen1(((ARGB)(0x14+(int)(0x12*o))<<24)|0xFFFFFF,1,UnitPixel,&pen); GdipDrawPath(G,pen,p); GdipDeletePen(pen); }
  GdipDeletePath(p);
  GdipFlush(G,FlushIntentionSync);
  present();
  if(gDev){ static WCHAR dir[MAX_PATH]; static int init,n; static DWORD last; static CLSID png; /* test harness: --panel-dump "dir" */
    if(!init){ init=1; WCHAR* v=wcsstr(GetCommandLineW(),L"--panel-dump \""); if(v){ v+=14; WCHAR* e=wcschr(v,L'"'); if(e&&e-v<MAX_PATH-1){ memcpy(dir,v,(e-v)*sizeof(WCHAR)); dir[e-v]=0; } } if(!png_clsid(&png)) dir[0]=0; }
    if(dir[0]&&now()-last>=400&&n<600){ last=now(); WCHAR f[MAX_PATH+32]; _snwprintf(f,MAX_PATH+32,L"%ls\\p%04d.png",dir,n++); GdipSaveImageToFile((GpImage*)gBmp,f,&png,NULL); } }
  { LARGE_INTEGER q2; QueryPerformanceCounter(&q2); gRenderMs=gRenderMs*0.8f+0.2f*(float)((q2.QuadPart-rq0.QuadPart)*1000.0/gQpf.QuadPart); }
  if(gMX>=0) gHot=hit_at(gMX,gMY);
}
static void redraw(void){ if(!gAnimOn){ gSysAnim=0; render(); if(gSysAnim&&gOpen) kick(); } } /* a hover that starts an animation keeps it running */
/* ms==10: fast mode -> frames come from the message loop (high-res waitable timer, vsync-locked);
   timer 1 stays as a 16 ms backup for modal loops (menus, drag&drop). Other values: slow periodic redraw. */
static void set_anim(int ms){ if(gAnimMs==ms) return; if(ms==10&&!gHiRes){ timeBeginPeriod(1); gHiRes=1; } if(ms!=10&&gHiRes){ timeEndPeriod(1); gHiRes=0; } gAnimMs=ms; gFast=(ms==10);
  if(ms) SetTimer(gW,1,ms==10?16:ms,0); else KillTimer(gW,1); }
static void kick(void){ if(!gAnimOn){ QueryPerformanceCounter(&gLastQ); gAnimOn=1; gFrameNext=gLastQ.QuadPart; } set_anim(10); }
static void frame_hz_update(void){
  int hz=0; HMONITOR mon=MonitorFromRect(&gMon,MONITOR_DEFAULTTOPRIMARY); MONITORINFOEXW mi; ZeroMemory(&mi,sizeof mi); mi.cbSize=sizeof mi;
  if(GetMonitorInfoW(mon,(MONITORINFO*)&mi)){ DEVMODEW dm; ZeroMemory(&dm,sizeof dm); dm.dmSize=sizeof dm; if(EnumDisplaySettingsW(mi.szDevice,ENUM_CURRENT_SETTINGS,&dm)) hz=(int)dm.dmDisplayFrequency; }
  if(hz<=1) hz=60;
  int t=hz<60?60:hz; if(t>240) t=240;
  gFrameHz=t; gFramePer=gQpf.QuadPart/t; gVsync=(t==hz);
}
/* next frame time: phase-locked right after the compositor's vblank when the display runs at our rate */
static LONGLONG frame_next(LONGLONG t){
  LONGLONG per=gFramePer;
  if(gVsync){ DWM_TIMING_INFO ti; ZeroMemory(&ti,sizeof ti); ti.cbSize=sizeof ti;
    if(DwmGetCompositionTimingInfo(NULL,&ti)==S_OK&&ti.qpcRefreshPeriod>0&&ti.qpcVBlank>0){
      LONGLONG rp=(LONGLONG)ti.qpcRefreshPeriod;
      if(rp>per*9/10&&rp<per*11/10){ LONGLONG nt=(LONGLONG)ti.qpcVBlank+gQpf.QuadPart/2000; if(nt<=t+per/2){ LONGLONG k=(t+per/2-nt)/rp+1; nt+=k*rp; } return nt; } } }
  return t+per;
}

static void tick(void){
  LARGE_INTEGER q; QueryPerformanceCounter(&q); float dt=(float)(q.QuadPart-gLastQ.QuadPart)/gQpf.QuadPart; gLastQ=q; if(dt>0.05f)dt=0.05f; if(dt<0.001f)dt=0.001f;
  DWORD n=now(); if(gToastOn&&n>gToastUntil) gToastOn=0;
  float tw,th; if(gOpen){tw=EXW;th=EXH;} else collapsed_dims(orient(),&tw,&th);
  spW.t=tw; spH.t=th; spOpen.t=gOpen?1.0f:0.0f; spHover.t=(gInside&&!gOpen&&!gDragging)?1.0f:0.0f; spToast.t=gToastOn?1.0f:0.0f; spDrag.t=gDragging?1.0f:0.0f; spTabX.t=(float)gTab; spFade.t=1;
  spTog[0].t=(float)optAuto; spTog[1].t=(float)optHideFS; spTog[2].t=(float)optClipToast; spTog[3].t=(float)optRecAudio; spTog[4].t=(float)optRecCursor; spTog[5].t=(float)optHideCap; spTog[6].t=(float)optFaceId;
  int mv=0;
  mv|=sp_step(&spOpen,dt,200,20,0.002f);
  mv|=sp_step(&spW,dt,250,24,0.3f); mv|=sp_step(&spH,dt,250,24,0.3f);
  mv|=sp_step(&spHover,dt,320,28,0.003f); mv|=sp_step(&spToast,dt,260,28,0.003f); mv|=sp_step(&spDrag,dt,300,30,0.003f);
  mv|=sp_step(&spTabX,dt,360,30,0.002f); mv|=sp_step(&spFade,dt,220,28,0.003f);
  for(int i=0;i<7;i++) mv|=sp_step(&spTog[i],dt,420,34,0.003f);
  if(!gDragging){ mv|=sp_step(&spWX,dt,170,23,0.4f); mv|=sp_step(&spWY,dt,170,23,0.4f); }
  gSysAnim=0; render();
  int fast=mv||(gSysAnim&&gOpen)||gTrLoading||gSrchLoading||(gRipT&&n-gRipT<450)||gDragging||gVolDrag;
  int slow=!gHidden&&(n<gVolShowUntil+300||gPlaying||(gRecOn&&!gOpen)||gToastOn||(gOpen&&gTab==T_REC&&gRecOn)||(gSpLoading&&gOpen));
  if(fast) set_anim(10);
  else if(gToastOn&&gToastKind==5) set_anim(16);
  else if(slow) set_anim((gToastOn&&gToastKind==1)||gPlaying?66:250);
  else { set_anim(0); gAnimOn=0; }
}

/* ---------- state ---------- */
static void set_focus_for_tab(void){ gFocus=gTab==T_TR?&edTr:(gTab==T_NOTE?&edNote:(gTab==T_SRCH?&edSrch:0)); }
static void set_tab(int t){ if(t<0||t>=NT) return; if(t!=gTab) gRgbOpen=0; gAiOpen=0; if(t!=gTab){ gTab=t; spFade.x=0; spFade.v=0; } if(t==T_WIN) refresh_wins(); set_focus_for_tab(); kick(); }
/* frosted glass, all heavy work off the UI thread.
   worker: capture what is behind the panel (our window excluded from capture) -> box-downscale x8 -> blur -> saturation
   -> hash (unchanged background = nothing to do) -> bake tint + highlight into a device-size texture -> pre-compose the resting panel.
   UI thread: only swaps pointers; a changed background cross-fades in. Live refresh runs only when the windows behind
   changed (or every few seconds while idle), without CAPTUREBLT (no cursor flicker). */
typedef struct { int id, live, bakeonly, level, tint, dock, d, dw, dh, pw, ph, skip; float s; RECT src; BYTE* px; unsigned hash, prev; GlassMask* mask; BYTE* tex; BYTE* cache; } GlassJob;
static unsigned gGlassHash, gBehindSig; static int gGlassBusy, gGlassCapId; static DWORD gGlassBusyT, gGlassLastCap;
static BYTE* gGlassSmall; static int gGlassSmallW, gGlassSmallH; static BYTE* gGlassTexPx;
static void glass_blur(BYTE* px,int dw,int dh,int level){
  BYTE* tmp=malloc((size_t)dw*dh*4); if(!tmp) return;
  int np=(level==1?2:(level==2?3:4)); for(int pass=0;pass<np;pass++){
    for(int y=0;y<dh;y++) for(int x=0;x<dw;x++){ int s0=0,s1=0,s2=0,c=0; for(int k=-2;k<=2;k++){ int xx=x+k; if(xx<0)xx=0; if(xx>=dw)xx=dw-1; BYTE* q=px+(y*dw+xx)*4; s0+=q[0]; s1+=q[1]; s2+=q[2]; c++; } BYTE* d=tmp+(y*dw+x)*4; d[0]=s0/c; d[1]=s1/c; d[2]=s2/c; d[3]=255; }
    for(int y=0;y<dh;y++) for(int x=0;x<dw;x++){ int s0=0,s1=0,s2=0,c=0; for(int k=-2;k<=2;k++){ int yy=y+k; if(yy<0)yy=0; if(yy>=dh)yy=dh-1; BYTE* q=tmp+(yy*dw+x)*4; s0+=q[0]; s1+=q[1]; s2+=q[2]; c++; } BYTE* d=px+(y*dw+x)*4; d[0]=s0/c; d[1]=s1/c; d[2]=s2/c; d[3]=255; }
  }
  free(tmp);
}
/* bilinear upscale of the blurred snapshot to the device-size canvas (slightly zoomed like before: -4..+4 px margin),
   then tint + 6% white + top highlight band; all of it is one affine step per row */
static void glass_bake_px(const BYTE* src,int dw,int dh,BYTE* out,int pw,int ph,float s,int level,int tint,int dock){
  static const BYTE TA[4]={255,0x40,0x5C,0x7A}; static const ARGB TT[4]={0x000000,0x0A1430,0x2A1808,0x1C1C1E};
  float ta=TA[level&3]/255.0f, wa=16/255.0f; ARGB tc=TT[tint&3]; float tcc[3]={(float)(tc&255),(float)((tc>>8)&255),(float)((tc>>16)&255)};
  int* xi=malloc(sizeof(int)*pw); int* xf=malloc(sizeof(int)*pw); int* row=malloc(sizeof(int)*dw*3);
  if(!xi||!xf||!row){ free(xi); free(xf); free(row); memset(out,0,(size_t)pw*ph*4); return; }
  float kx=dw/(pw+8*s), ky=dh/(ph+8*s);
  for(int X=0;X<pw;X++){ float u=(X+0.5f+4*s)*kx-0.5f; if(u<0) u=0; int i0=(int)u; float f=u-i0; if(i0>=dw-1){ i0=dw-1; f=0; } xi[X]=i0; xf[X]=(int)(f*256+0.5f); }
  float py=(dock==0?0:(WH-EXH)/2.0f)*s, band=120*s;
  for(int Y=0;Y<ph;Y++){
    float v=(Y+0.5f+4*s)*ky-0.5f; if(v<0) v=0; int j0=(int)v; float fy=v-j0; if(j0>=dh-1){ j0=dh-1; fy=0; } int j1=j0+1<dh?j0+1:j0, wy=(int)(fy*256+0.5f);
    const BYTE* r0=src+(size_t)j0*dw*4; const BYTE* r1=src+(size_t)j1*dw*4;
    for(int x=0;x<dw;x++) for(int c=0;c<3;c++) row[x*3+c]=r0[x*4+c]*(256-wy)+r1[x*4+c]*wy;
    float yc=Y+0.5f, sa=(yc>=py&&yc<py+band)?(0x1C/255.0f)*(1-(yc-py)/band):0;
    int M=(int)((1-ta)*(1-wa)*(1-sa)*65536+0.5f), A[3];
    for(int c=0;c<3;c++) A[c]=(int)((((tcc[c]*ta)*(1-wa)+255*wa)*(1-sa)+255*sa)*65536+0.5f);
    BYTE* o=out+(size_t)Y*pw*4;
    for(int X=0;X<pw;X++){ int i0=xi[X], i1=i0+1<dw?i0+1:i0, fx=xf[X]; const int* a=row+i0*3; const int* b=row+i1*3;
      for(int c=0;c<3;c++){ int cv=(a[c]*(256-fx)+b[c]*fx+32768)>>16; int ov=(cv*M+A[c]+32768)>>16; o[X*4+c]=(BYTE)(ov>255?255:ov); }
      o[X*4+3]=255; } }
  free(xi); free(xf); free(row);
}
/* resting panel = texture x shape coverage, then the 0x30 white edge line on top (premultiplied) */
static void glass_compose(const BYTE* tex,const GlassMask* m,BYTE* out,size_t n){
  for(size_t i=0;i<n;i++){ unsigned c=m->cov[i], s=m->sc[i]; BYTE* o=out+i*4;
    if(!(c|s)){ o[0]=o[1]=o[2]=o[3]=0; continue; }
    const BYTE* t=tex+i*4; unsigned as=(s*0x30+127)/255, ia=255-as;
    for(int k=0;k<3;k++){ unsigned b=(t[k]*c+127)/255; o[k]=(BYTE)(as+(b*ia+127)/255); }
    o[3]=(BYTE)(as+(c*ia+127)/255); }
}
static DWORD WINAPI glass_thread(void* p){
  GlassJob* j=p;
  if(!j->bakeonly){
    DwmFlush();
    int sw=j->src.right-j->src.left, sh=j->src.bottom-j->src.top, dw=j->dw, dh=j->dh;
    HDC sdc=GetDC(0); HDC m1=CreateCompatibleDC(sdc);
    BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=sw; bi.bmiHeader.biHeight=-sh; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
    void* bits=0; HBITMAP hb=CreateDIBSection(m1,&bi,DIB_RGB_COLORS,&bits,0,0);
    if(hb&&bits){ HGDIOBJ o1=SelectObject(m1,hb); BitBlt(m1,0,0,sw,sh,sdc,j->src.left,j->src.top,SRCCOPY); GdiFlush(); SelectObject(m1,o1); }
    PostMessageW(gW,WM_GLASSCAP,(WPARAM)j->id,0); /* pixels are in: the panel may appear in screen captures again right away */
    BYTE* px=(hb&&bits)?malloc((size_t)dw*dh*4):0;
    if(px){ BYTE* sp=bits;
      for(int y=0;y<dh;y++){ int y0=y*sh/dh, y1=(y+1)*sh/dh; if(y1<=y0) y1=y0+1;
        for(int x=0;x<dw;x++){ int x0=x*sw/dw, x1=(x+1)*sw/dw; if(x1<=x0) x1=x0+1; unsigned s0=0,s1=0,s2=0,c=0;
          for(int yy=y0;yy<y1;yy+=2){ const BYTE* r=sp+((size_t)yy*sw+x0)*4; for(int xx=x0;xx<x1;xx+=2,r+=8){ s0+=r[0]; s1+=r[1]; s2+=r[2]; c++; } }
          BYTE* d=px+((size_t)y*dw+x)*4; d[0]=(BYTE)(s0/c); d[1]=(BYTE)(s1/c); d[2]=(BYTE)(s2/c); d[3]=255; } }
      glass_blur(px,dw,dh,j->level);
      for(int i=0;i<dw*dh;i++){ BYTE* q=px+i*4; float l=0.114f*q[0]+0.587f*q[1]+0.299f*q[2]; for(int c=0;c<3;c++){ float v=l+(q[c]-l)*1.8f; q[c]=(BYTE)(v<0?0:(v>255?255:v)); } q[3]=255; }
      { unsigned hh=2166136261u; for(int i=0;i<dw*dh*4;i+=4){ hh=(hh^(px[i]>>2))*16777619u; hh=(hh^(px[i+1]>>2))*16777619u; hh=(hh^(px[i+2]>>2))*16777619u; } j->hash=hh; }
      j->px=px; }
    if(hb) DeleteObject(hb); DeleteDC(m1); ReleaseDC(0,sdc);
    if(j->px&&j->live==1&&j->hash==j->prev) j->skip=1; /* background did not change: keep what is on screen */
  }
  if(j->px&&!j->skip){ size_t n=(size_t)j->pw*j->ph; j->tex=malloc(n*4);
    if(j->tex){ glass_bake_px(j->px,j->dw,j->dh,j->tex,j->pw,j->ph,j->s,j->level,j->tint,j->dock);
      if(j->mask){ j->cache=malloc(n*4); if(j->cache) glass_compose(j->tex,j->mask,j->cache,n); } } }
  if(!PostMessageW(gW,WM_GLASSDONE,0,(LPARAM)j)){ free(j->px); free(j->tex); free(j->cache); free(j); }
  return 0;
}
/* texture for the animated (non-resting) frames: a GDI+ texture brush over the worker's pixels */
static void glass_set_tex(BYTE* px){
  if(gGlassBrush){ GdipDeleteBrush((GpBrush*)gGlassBrush); gGlassBrush=0; }
  if(gGlassTex){ GdipDisposeImage((GpImage*)gGlassTex); gGlassTex=0; }
  free(gGlassTexPx); gGlassTexPx=0; if(!px) return; gGlassTexPx=px;
  if(GdipCreateBitmapFromScan0(PW,PH,PW*4,PixelFormat32bppPARGB,px,&gGlassTex)==Ok&&gGlassTex){
    if(GdipCreateTexture((GpImage*)gGlassTex,WrapModeClamp,&gGlassBrush)==Ok&&gGlassBrush) GdipScaleTextureTransform(gGlassBrush,1.0f/S,1.0f/S,MatrixOrderPrepend); else gGlassBrush=0; }
}
static void glass_drop_shown(void){ glass_set_tex(0); free(gGcCache); gGcCache=0; free(gGcOld); gGcOld=0; gGcD=-1; }
static void glass_free_all(void){ glass_drop_shown(); free(gGlassSmall); gGlassSmall=0; gGlassHash=0; gGlassJobId++; gGlassBusy=0; }
static int glass_resting(void){ return gOpen&&spOpen.x>=1.0f&&spDrag.x<=0.0f&&spW.x==EXW&&spH.x==EXH; }
static void glass_done(GlassJob* j){
  if(j->id==gGlassCapId&&!optHideCap) SetWindowDisplayAffinity(gW,0);
  if(j->id==gGlassJobId){ gGlassBusy=0;
    if(gGlass&&j->tex&&!j->skip){
      if(!j->bakeonly&&j->px){ free(gGlassSmall); gGlassSmall=j->px; gGlassSmallW=j->dw; gGlassSmallH=j->dh; gGlassHash=j->hash; j->px=0; }
      int shown=j->live&&j->cache&&gGcCache&&gGcD==j->d&&glass_resting()&&now()-gGlassT0>=160;
      glass_set_tex(j->tex); j->tex=0;
      if(shown){ free(gGcOld); gGcOld=gGcCache; gGcFadeT0=now(); } else { free(gGcCache); free(gGcOld); gGcOld=0; }
      gGcCache=j->cache; gGcD=j->cache?j->d:-1; j->cache=0;
      if(!j->live) gGlassT0=now();
      kick(); }
  }
  free(j->px); free(j->tex); free(j->cache); free(j);
}
static void glass_run(GlassJob* j){
  gGlassBusy=1; gGlassBusyT=now();
  HANDLE h=CreateThread(0,0,glass_thread,j,0,0); if(h){ CloseHandle(h); return; }
  if(j->id==gGlassCapId&&!optHideCap) SetWindowDisplayAffinity(gW,0); gGlassBusy=0; free(j->px); free(j);
}
/* cheap signature of the windows behind the open panel: z-order, position, title (InternalGetWindowText sends no messages) */
typedef struct { RECT r; unsigned h; int n; } BehindCtx;
static BOOL CALLBACK behind_cb(HWND w,LPARAM lp){
  BehindCtx* c=(BehindCtx*)lp; if(w==gW||!IsWindowVisible(w)||IsIconic(w)) return TRUE;
  DWORD cl=0; if(DwmGetWindowAttribute(w,14 /* DWMWA_CLOAKED */,&cl,sizeof cl)==S_OK&&cl) return TRUE;
  RECT wr,ir; if(!GetWindowRect(w,&wr)||!IntersectRect(&ir,&wr,&c->r)) return TRUE;
  unsigned h=c->h; h=(h^(unsigned)(UINT_PTR)w)*16777619u; h=(h^(unsigned)wr.left)*16777619u; h=(h^(unsigned)wr.top)*16777619u; h=(h^(unsigned)wr.right)*16777619u; h=(h^(unsigned)wr.bottom)*16777619u;
  WCHAR t[96]; int n=InternalGetWindowText(w,t,96); for(int i=0;i<n;i++) h=(h^t[i])*16777619u;
  c->h=h; if(++c->n>=24) return FALSE;
  if(EqualRect(&ir,&c->r)&&!(GetWindowLongW(w,GWL_EXSTYLE)&(WS_EX_LAYERED|WS_EX_TRANSPARENT))) return FALSE; /* covers everything below */
  return TRUE;
}
static unsigned behind_sig(void){
  float wx,wy; dock_pos(gDock,gAlong,1,&wx,&wy); BehindCtx c; c.r.left=(LONG)wx; c.r.top=(LONG)wy; c.r.right=c.r.left+PW; c.r.bottom=c.r.top+PH; c.h=2166136261u; c.n=0;
  EnumWindows(behind_cb,(LPARAM)&c); return c.h;
}
static void glass_capture_x(int live); /* live: 0 = panel opening, 1 = background refresh, 2 = forced (glass level changed) */
static void glass_capture(void){ glass_capture_x(0); }
static void glass_capture_x(int live){
  if(!gGlass||!gW) return;
  float wx,wy; dock_pos(gDock,gAlong,1,&wx,&wy);
  GlassJob* j=calloc(1,sizeof *j); if(!j) return;
  j->id=++gGlassJobId; j->live=live; j->level=gGlass; j->tint=gGlassTint; j->dock=gDock; j->d=gDock; j->pw=PW; j->ph=PH; j->s=S; j->prev=gGlassHash;
  j->src.left=(LONG)wx; j->src.top=(LONG)wy; j->src.right=j->src.left+PW; j->src.bottom=j->src.top+PH;
  j->dw=PW/8; j->dh=PH/8; if(j->dw<8||j->dh<8){ free(j); return; }
  j->mask=glass_mask(j->d);
  if(!live) glass_drop_shown(); /* never show a stale snapshot on open */
  gBehindSig=behind_sig(); gGlassLastCap=now();
  gGlassCapId=j->id; if(!optHideCap) SetWindowDisplayAffinity(gW,0x11);
  glass_run(j);
}
static void glass_rebake(void){ /* tint changed: re-bake the last snapshot, no new capture */
  if(!gGlass) return; if(!gGlassSmall){ glass_capture_x(gOpen?2:0); return; }
  GlassJob* j=calloc(1,sizeof *j); if(!j) return; size_t n=(size_t)gGlassSmallW*gGlassSmallH*4; j->px=malloc(n); if(!j->px){ free(j); return; } memcpy(j->px,gGlassSmall,n);
  j->id=++gGlassJobId; j->live=2; j->bakeonly=1; j->level=gGlass; j->tint=gGlassTint; j->dock=gDock; j->d=gDock; j->pw=PW; j->ph=PH; j->s=S; j->dw=gGlassSmallW; j->dh=gGlassSmallH; j->mask=glass_mask(j->d);
  glass_run(j);
}
static void island_set(int m){ if(m==gIslandMode) return; gIslandMode=m; save_settings(); for(int i=0;i<3;i++){ free(gMask[i].cov); free(gMask[i].sc); gMask[i].cov=gMask[i].sc=0; } glass_drop_shown(); if(gGlass&&gOpen) glass_capture(); upd_win_target(); kick(); }
static void vol_from_mouse(int id,float mx,float my){ Hit* h=hit_find(id); if(!h) return; float v; if(h->h>h->w) v=1-(my-(h->y+6))/(h->h-12); else v=(mx-(h->x+6))/(h->w-12); vol_set(c01(v)); }
static void set_open(int o){
  if(o==gOpen) return; gOpen=o; gAway=0;
  if(o){ if(gHidden){ ShowWindow(gW,SW_SHOWNOACTIVATE); gHidden=0; } glass_capture(); SetTimer(gW,20,700,0); if(gTab==T_WIN) refresh_wins(); set_focus_for_tab(); gBlink=1; SetTimer(gW,3,530,0); KillTimer(gW,9); }
  else { gAiOpen=0; notes_save(); KillTimer(gW,20); KillTimer(gW,3); gFocus=0; SetTimer(gW,9,3000,0); }
  upd_win_target(); kick();
}
static void apply_capture_hide(void){ if(gW) SetWindowDisplayAffinity(gW,optHideCap?0x11:0); }
static void srch_submit(void){ if(!edSrch.n) return; WCHAR q[256]; int n=edSrch.n<255?edSrch.n:255; memcpy(q,edSrch.b,n*2); q[n]=0; KillTimer(gW,12); srch_clear_sug(); start_results(q); }
static void on_click(int id){
  if(id==ID_PILL){ set_open(1); return; }
  if(id==ID_WALL_ON){
    if(gWall.enabled){ gWall.restore=0; wall_save(); wall_disable(); }
    else if(!wall_enable()) wall_report_error();
    else { gWall.restore=1; wall_save(); if(!optAuto){ autostart_set(1); optAuto=autostart_get(); if(!optAuto) toast(WL("Could not enable Windows startup","Не удалось включить автозапуск","无法启用开机启动"),3); } }
    kick(); return;
  }
  if(id==ID_WALL_ALBUM){ wall_cancel_search(); wall_stop_decoder(); if(gAutoPath[0]){DeleteFileW(gAutoPath);gAutoPath[0]=0;} gWall.mode=0; wall_save(); kick(); return; }
  if(id==ID_WALL_VIDEO){ wall_cancel_search(); if(!gWall.path[0]) wall_choose(); else { gWall.mode=1; wall_save(); if(gWall.enabled) wall_start_decoder(); } kick(); return; }
  if(id==ID_WALL_FILE){ wall_choose(); kick(); return; }
  if(id==ID_WALL_AUTO){ wall_cancel_search(); wall_stop_decoder(); if(gAutoPath[0]){DeleteFileW(gAutoPath);gAutoPath[0]=0;} gWall.mode=2; wall_save(); wall_search_tick(); kick(); return; }
  if(id==ID_RGB_AUTO||id==ID_RGB_FIXED||id==ID_RGB_OFF||id==ID_RGB_MUSIC){ gEdgeMode=id==ID_RGB_AUTO?1:id==ID_RGB_FIXED?2:id==ID_RGB_MUSIC?3:0; wall_save(); kick(); return; }
  if(id==ID_RGB_PICK){ rgb_open(); return; }
  if(id==ID_RGB_DONE){ gRgbOpen=0; wall_save(); kick(); return; }
  if(id>=ID_RGB_PRE0&&id<ID_RGB_PRE0+16){ DWORD c=RGB_PRESETS[id-ID_RGB_PRE0]; rgb_hsv(c); rgb_apply(c); wall_save(); return; }
  if(id==ID_RGB_WIDTH){ gEdgeWidth=(gEdgeWidth+1)%3; wall_save(); kick(); return; }
  if(id==ID_RGB_POWER){ gEdgePower=(gEdgePower+1)%3; wall_save(); kick(); return; }

  if(id==ID_ST_CAR){ gSt.carousel=!gSt.carousel; wall_save(); kick(); return; }
  if(id==ID_ST_LIST){ gSt.hideList=!gSt.hideList; wall_save(); kick(); return; }
  if(id>=ID_SET_LANG0&&id<ID_SET_LANG0+NUI){ gUiLang=id-ID_SET_LANG0; save_settings(); kick(); return; }
  if(id>=ID_SET_ISL0&&id<ID_SET_ISL0+2){ island_set(id-ID_SET_ISL0); return; }
  if(id==ID_AI_IC0||id==ID_AI_IC0+1){ ai_toggle(id-ID_AI_IC0); return; }
  if(id==ID_AI_CLOSE){ gAiOpen=0; kick(); return; }
  if(id==ID_AI_NEW){ ai_new_chat(); return; } if(id==ID_AI_RELOAD){ ai_reload(); return; } if(id==ID_AI_EXT){ ai_external(); return; }
  if(id>=ID_UILANG0&&id<ID_UILANG0+3){ gUiLang=id-ID_UILANG0; save_settings(); kick(); return; }
  if(id>=ID_TAB0&&id<ID_TAB0+NT){ set_tab(id-ID_TAB0); return; }
  if(id>=ID_M_PREV&&id<=ID_M_NEXT){ music_cmd(id-ID_M_PREV); return; }
  if(id==ID_TR_IN){ gFocus=&edTr; }
  else if(id==ID_NOTE){ gFocus=&edNote; }
  else if(id==ID_SRCH_MODE_WEB||id==ID_SRCH_MODE_MUSIC){
    int mode=id==ID_SRCH_MODE_MUSIC; if(mode!=gSearchMusic){ gSearchMusic=mode; ++gResId; ++gSugId; KillTimer(gW,12); gSrchLoading=0; gMusicState=0; srch_clear_res(); srch_clear_sug(); gResQuery[0]=0; gScrollRes=0; gFocus=&edSrch; } }
  else if(id==ID_SRCH_IN){ gFocus=&edSrch; }
  else if(id==ID_SRCH_GO){ srch_submit(); }
  else if(id==ID_SRCH_WEB){ if(gResQuery[0]) srch_open_browser(gResQuery); else if(edSrch.n) srch_open_browser(edSrch.b); }
  else if(id==ID_SRCH_BACK){ ++gResId; gSrchLoading=0; gMusicState=0; srch_clear_res(); gResQuery[0]=0; gFocus=&edSrch; }
  else if(id>=ID_MUSIC_YT0&&id<ID_MUSIC_YT0+8){ int i=id-ID_MUSIC_YT0; if(gSearchMusic&&i<gNRes) music_open_youtube(gRes[i].title,gRes[i].snip); }
  else if(id>=ID_SSUG0&&id<ID_SSUG0+8){ int i=id-ID_SSUG0; if(i<gNSug){ ed_set(&edSrch,gSug[i]); srch_submit(); } }
  else if(id>=ID_SRES0&&id<ID_SRES0+8&&gSearchMusic){ int i=id-ID_SRES0; if(i<gNRes) st_open_search(gRes[i].title,gRes[i].snip); }
  else if(id>=ID_SRES0&&id<ID_SRES0+8){ int i=id-ID_SRES0; if(i<gNRes&&gRes[i].url){ WCHAR* u=gRes[i].url; if((gSearchMusic?music_safe_url(u):(!wcsncmp(u,L"https://",8)||!wcsncmp(u,L"http://",7))) && (INT_PTR)ShellExecuteW(0,L"open",u,0,0,SW_SHOW)<=32) toast(WL("Could not open browser","Не удалось открыть браузер","无法打开浏览器"),3); } }
  else if(id==ID_REC_HIDE){ optHideCap=!optHideCap; save_settings(); apply_capture_hide(); toast(optHideCap?UI(131):UI(132),0); }
  else if(id>=ID_GLASS0&&id<ID_GLASS0+4){ int was=gGlass; gGlass=id-ID_GLASS0; save_settings(); if(gGlass==was){} else if(!gGlass) glass_free_all(); else if(was&&gGlassSmall) glass_capture_x(2); else glass_capture(); }
  else if(id==ID_GLASST){ gGlassTint=(gGlassTint+1)%4; save_settings(); glass_rebake(); }
  else if(id==ID_VOL_MUTE){ vol_mute_toggle(); }
  else if(id==ID_TR_PASTE){ WCHAR* c=clip_get(); if(c){ ed_set(&edTr,c); free(c); start_translate(); } gFocus=&edTr; }
  else if(id==ID_TR_CLEAR){ ed_set(&edTr,L""); free(gTrOut); gTrOut=0; gTrLang[0]=0; gTrId++; gSpId++; gTrLoading=0; gSpLoading=0; free(gSpFix); gSpFix=0; gSpChecked=0; gFocus=&edTr; }
  else if(id==ID_TR_SWAP){ if(gTrOut&&*gTrOut){ WCHAR* o=wd(gTrOut); int nl=0; for(int i=1;i<NLANG;i++){ char lc[8]; _snprintf(lc,8,"%ls",gTrLang); lc[7]=0; if(!_stricmp(lc,LANGC[i])) nl=i; } ed_set(&edTr,o); free(o); gLang=nl; start_translate(); } }
  else if(id==ID_TR_COPY){ if(gTrOut&&*gTrOut){ clip_set(gTrOut); toast(UI(133),0); } }
  else if(id==ID_TR_FIX){ if(gSpFix){ WCHAR* f=wd(gSpFix); ed_set(&edTr,f); free(f); toast(UI(134),0); start_translate(); gSpChecked=1; } }
  else if(id==ID_LANG_MORE){ gLangGrid=!gLangGrid; kick(); }
  else if(id>=ID_LANG0&&id<ID_LANG0+NLANG){ gLang=id-ID_LANG0; gLangGrid=0; save_settings(); start_translate(); }
  else if(id>=ID_WIN0&&id<ID_WIN0+64){ int i=id-ID_WIN0; if(i<gNWin){ HWND h=gWins[i].h; set_open(0); if(IsIconic(h)) ShowWindow(h,SW_RESTORE); SetForegroundWindow(h); } }
  else if(id>=ID_WINX0&&id<ID_WINX0+64){ int i=id-ID_WINX0; if(i<gNWin){ PostMessageW(gWins[i].h,WM_CLOSE,0,0); SetTimer(gW,8,400,0); } }
  else if(id>=ID_CLIPS0&&id<ID_CLIPS0+30){ int i=id-ID_CLIPS0; if(i<gNClip){ if((GetKeyState(VK_SHIFT)&0x8000)&&!gClip[i].sel) clip_sel_range(i); else clip_sel_toggle(i); } }
  else if(id>=ID_CLIP0&&id<ID_CLIP0+30){ int i=id-ID_CLIP0; if(i<gNClip){ int sh=(GetKeyState(VK_SHIFT)&0x8000)!=0, ct=(GetKeyState(VK_CONTROL)&0x8000)!=0;
      if(sh&&!gClip[i].sel) clip_sel_range(i); else if(sh||ct||clip_nsel()) clip_sel_toggle(i); /* picking mode: a click picks / unpicks */
      else { gIgnoreUntil=now()+700; if(gClip[i].img) set_clip_image(&gClip[i]); else { WCHAR* t=wd(gClip[i].t); clip_set(t); free(t); } toast(gClip[i].img?UI(135):UI(136),0); } } }
  else if(id==ID_CLIP_ALL){ clip_sel_all(); }
  else if(id==ID_CLIP_NONE){ clip_sel_none(); }
  else if(id==ID_CLIP_DEL){ int n=clip_nsel(); clip_del_sel(); if(n){ WCHAR t[48]; _snwprintf(t,48,UI(137),n); toast(t,0); } }
  else if(id>=ID_CLIPX0&&id<ID_CLIPX0+30){ clip_hist_del(id-ID_CLIPX0); if(gScrollClip>0&&gScrollClip>gNClip-6) gScrollClip--; }
  else if(id==ID_CLIP_CLEAR){ while(gNClip) clip_hist_del(0); gScrollClip=0; }
  else if(id==ID_REC_MAIN){ if(gRecOn) rec_stop(); else if(!gRecBusy){ set_open(0); SetTimer(gW,10,450,0); } }
  else if(id==ID_REC_PAUSE) rec_pause();
  else if(id==ID_REC_STOP) rec_stop();
  else if(id==ID_REC_FOLDER){ rec_dir(); ShellExecuteW(0,L"open",gRecDir,0,0,SW_SHOW); set_open(0); }
  else if(id>=ID_REC_Q0&&id<ID_REC_Q0+4){ if(!gRecOn){ gRecQ=id-ID_REC_Q0; save_settings(); } }
  else if(id==ID_REC_AUD){ if(!gRecOn){ optRecAudio=!optRecAudio; save_settings(); } }
  else if(id==ID_REC_CUR){ optRecCursor=!optRecCursor; save_settings(); }
  else if(id>=ID_CALC0&&id<ID_CALC0+19){ calc_press(CKV[id-ID_CALC0]); }
  else if(id==ID_CALCH0+9){ calc_press(8); }
  else if(id>=ID_CALCH0&&id<ID_CALCH0+6){ WCHAR* e=wcsstr(gCalcHist[id-ID_CALCH0],L" = "); if(e){ int j=0; for(WCHAR* p=e+3;*p&&j<120;p++) if(*p!=0xA0) gCalc[j++]=*p; gCalc[j]=0; gCalcN=j; gCalcJust=1; } }
  else if(id>=ID_SYS0&&id<ID_SYS0+9){ int i=id-ID_SYS0; if(i==0||i==2||i==3){ gPendingSys=i; set_open(0); SetTimer(gW,5,i==2?700:400,0); } else { if(i!=8) set_open(0); sys_action(i); } }
  else if(id==ID_VOLD) vol_nudge(-0.06f); else if(id==ID_VOLM) vol_mute_toggle(); else if(id==ID_VOLU) vol_nudge(0.06f);
  else if(id==ID_TOG0){ optAuto=!optAuto; autostart_set(optAuto); }
  else if(id==ID_TOG0+1){ optHideFS=!optHideFS; save_settings(); }
  else if(id==ID_TOG0+2){ optClipToast=!optClipToast; save_settings(); }
  else if(id==ID_FACE){ optFaceId=!optFaceId; save_settings(); if(optFaceId) face_anim(); }
  else if(id==ID_HELLO){ set_open(0); ShellExecuteW(0,L"open",L"ms-settings:signinoptions",0,0,SW_SHOWNORMAL); }
  kick();
}
static void srch_submit(void);
static void ed_changed(void){ if(gFocus) gFocus->multi=0; if(gFocus==&edSrch){ ++gResId; ++gSugId; gSrchLoading=0; gMusicState=0; srch_clear_res(); srch_clear_sug(); gResQuery[0]=0; } if(gFocus==&edTr){ SetTimer(gW,4,600,0); free(gSpFix); gSpFix=0; gSpChecked=0; } if(gFocus==&edNote) gNotesDirty=1; if(gFocus==&edSrch&&!gSearchMusic){ SetTimer(gW,12,220,0); } gBlink=1; }
/* caret navigation (arrows/home/end/delete) */
static int ed_key(Ed* e,WPARAM vk){
  if(!e) return 0; int sh=(GetKeyState(VK_SHIFT)&0x8000)!=0, ct=(GetKeyState(VK_CONTROL)&0x8000)!=0; int a,b; ed_sel(e,&a,&b);
  if(e->all){ e->all=0; e->anc=0; e->cur=e->n; }
  int c=e->cur; int moved=1;
  if(vk==VK_LEFT){ if(!sh&&b>a) c=a; else if(c>0){ c--; if(ct){ while(c>0&&e->b[c-1]==' ') c--; while(c>0&&e->b[c-1]!=' '&&e->b[c-1]!='\n') c--; } } }
  else if(vk==VK_RIGHT){ if(!sh&&b>a) c=b; else if(c<e->n){ c++; if(ct){ while(c<e->n&&e->b[c]!=' '&&e->b[c]!='\n') c++; while(c<e->n&&e->b[c]==' ') c++; } } }
  else if(vk==VK_HOME){ if(ct) c=0; else { int l=ed_line_of(c); if(gLayEd==e) c=gLayStart[l]; else { while(c>0&&e->b[c-1]!='\n') c--; } } }
  else if(vk==VK_END){ if(ct) c=e->n; else { if(gLayEd==e){ int l=ed_line_of(c); int le=(l+1<gLayNL)?gLayStart[l+1]:e->n; if(le>gLayStart[l]&&le<=e->n&&le>0&&(e->b[le-1]=='\n'||(l+1<gLayNL&&e->b[le-1]==' '))) le--; c=le; } else { while(c<e->n&&e->b[c]!='\n') c++; } } }
  else if(vk==VK_UP||vk==VK_DOWN){ if(gLayEd==e){ int l=ed_line_of(c); int nl2=l+(vk==VK_UP?-1:1); if(nl2<0) c=0; else if(nl2>=gLayNL) c=e->n; else { float cx=gLayIx+ed_measure(e,gLayStart[l],c,gLayFs); float cy=gLayIy-gLayScroll+nl2*gLayLineH+gLayLineH/2; c=ed_hit(cx,cy); } } }
  else if(vk==VK_DELETE){ if(!ed_del_sel(e)){ if(c<e->n) ed_del_range(e,c,c+1); } ed_changed(); redraw(); return 1; }
  else moved=0;
  if(!moved) return 0;
  e->cur=c; if(!sh) e->anc=c; e->multi=0; gBlink=1; redraw(); return 1;
}
static void on_char(WCHAR c){
  if(gOpen&&gTab==T_CALC){
    if(c==3){ double v; if(gCalcN&&calc_eval(gCalc,&v)==1){ WCHAR r[64]; calc_fmt(v,r,64); clip_set(r); toast(UI(138),0);} return; }
    if(c==0x16){ WCHAR* s=clip_get(); if(s){ for(WCHAR* p=s;*p;p++) if((*p>='0'&&*p<='9')||*p==','||*p=='.'||c_isop(*p)||*p=='('||*p==')'||*p=='%') calc_press(*p); free(s);} redraw(); return; }
    if(c==13||c=='=') calc_press('='); else if(c==8) calc_press(8);
    else if((c>='0'&&c<='9')||c=='+'||c=='-'||c=='*'||c=='/'||c=='.'||c==','||c=='%'||c=='('||c==')') calc_press(c);
    else if(c=='c'||c=='C'||c==0x441||c==0x421) calc_press('C');
    redraw(); return;
  }
  Ed* e=gFocus; if(!e) return;
  if(c==1){ e->all=0; e->anc=0; e->cur=e->n; }
  else if(c==3){ int a,b; ed_sel(e,&a,&b); if(e->n){ ed_copy_sel(e); toast(b>a?UI(139):UI(140),0);} }
  else if(c==0x18){ int a,b; ed_sel(e,&a,&b); if(b>a){ ed_copy_sel(e); ed_del_sel(e); ed_changed(); toast(UI(141),0); } else if(e->n){ clip_set(e->b); ed_set(e,L""); ed_changed(); } }
  else if(c==0x16){ WCHAR* s=clip_get(); if(s){ ed_ins(e,s,wl(s)); free(s); ed_changed(); if(e==&edTr){ KillTimer(gW,4); start_translate(); } } }
  else if(c==8){ if(!ed_del_sel(e)){ if(e->cur>0){ ed_del_range(e,e->cur-1,e->cur); } } ed_changed(); }
  else if(c==0x7F){ if(!ed_del_sel(e)){ int k=e->cur; while(k>0&&e->b[k-1]==' ') k--; while(k>0&&e->b[k-1]!=' '&&e->b[k-1]!='\n') k--; ed_del_range(e,k,e->cur); } ed_changed(); }
  else if(c==13){ if(e==&edSrch){ srch_submit(); } else if(e==&edTr&&!(GetKeyState(VK_SHIFT)&0x8000)){ KillTimer(gW,4); start_translate(); } else { WCHAR nl='\n'; ed_ins(e,&nl,1); ed_changed(); } }
  else if(c==27){ }
  else if(c>=32||c=='\t'){ if(e==&edSrch&&c=='\t') return; ed_ins(e,&c,1); ed_changed(); }
  redraw();
}
static int is_fullscreen_fg(void){
  HWND f=GetForegroundWindow(); if(!f||f==gW) return 0; WCHAR c[64]; GetClassNameW(f,c,64);
  if(!wcscmp(c,L"Progman")||!wcscmp(c,L"WorkerW")||!wcscmp(c,L"Shell_TrayWnd")) return 0;
  RECT r; GetWindowRect(f,&r); MONITORINFO mi={sizeof mi}; GetMonitorInfoW(MonitorFromWindow(f,MONITOR_DEFAULTTONEAREST),&mi);
  return r.left<=mi.rcMonitor.left&&r.top<=mi.rcMonitor.top&&r.right>=mi.rcMonitor.right&&r.bottom>=mi.rcMonitor.bottom;
}
