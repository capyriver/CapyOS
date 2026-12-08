/* NotchBar Stage: the live desktop scene (clip background, edge glow, tall clock,
   "Continue Playing" list, word-by-word lyrics, album cover flow, player bar).
   It is an opt-in child of the shell's wallpaper host and never changes the user's
   real Windows wallpaper. Everything is drawn into one frame buffer per tick. */
#include <commdlg.h>
#ifndef WL
#define WL(en,ru,zh) (gUiLang==1?L##ru:(gUiLang==2?L##zh:(gUiLang==0?L##en:tr_x(L##en))))
#endif
#define WM_WALLERROR (WM_APP+45)
#define WM_WALLFOUND (WM_APP+46)
#define WM_WALLDATA  (WM_APP+47)
#define WM_WALLCLICK (WM_APP+48)
#define WM_WSFAIL  (WM_APP+49)
#define WM_WSIN    (WM_APP+50)

static void set_tab(int t); static void set_open(int o);

typedef struct { HWND window; HANDLE thread; volatile LONG stop; CRITICAL_SECTION cs; int initialized,enabled,mode,restore;
  int outW,outH; BYTE* frame; BYTE* vig; WCHAR path[MAX_PATH]; } Wall;
static Wall gWall;
static int gEdgeMode=3,gEdgeWidth=1,gEdgePower=1; static DWORD gEdgeColor=0xE8324F;
static float gWallPeak;
static WCHAR gAutoPath[MAX_PATH],gAutoKey[520]; static volatile LONG gAutoGeneration; static int gAutoState,gAutoWhy;
/* playback timeline reported by the media-session helper (ms); -1 = unknown */
/* playback timeline: declared in q1.c */

static int ws_is_on(void); static void ws_lyrics(void); static void ws_albums(void); static void ws_songs(void); static void ws_video(void); static int ws_hit(POINT pt,int wheel);
static void wall_cancel_search(void); static void wall_search_tick(void); static void clip_found(LONG gen,const WCHAR* vid); static void clip_found_url(LONG gen,const WCHAR* url); static void clip_sync(void); static void clip_destroy(void);
static DWORD wall_cover_color(void){
  static GpBitmap* old; static int id=-1; static DWORD color=0xE8324F;
  if(!gArt){ old=0; id=-1; color=0xE8324F; return color; }
  if(old!=gArt||id!=gArtId){ UINT w=0,h=0; GdipGetImageWidth((GpImage*)gArt,&w);GdipGetImageHeight((GpImage*)gArt,&h); double rr=0,gg=0,bb=0,weight=0;
    if(w&&h){for(int yy=1;yy<15;yy++)for(int xx=1;xx<15;xx++){ARGB c; if(GdipBitmapGetPixel(gArt,(UINT)((UINT64)xx*(w-1)/15),(UINT)((UINT64)yy*(h-1)/15),&c)!=Ok)continue; int r=(c>>16)&255,g=(c>>8)&255,b=c&255; int hi=max(r,max(g,b)),lo=min(r,min(g,b)); if(hi<60||lo>215)continue; double t=(double)(hi-lo); t=t*t+4;rr+=r*t;gg+=g*t;bb+=b*t;weight+=t;} }
    if(weight>0){ float r=(float)(rr/weight),g=(float)(gg/weight),b=(float)(bb/weight); float hi=fmaxf(r,fmaxf(g,b)),lo=fminf(r,fminf(g,b));
      if(hi-lo<24){ color=0xE8324F; } else { /* push saturation and brightness so the accent reads on a dark scene */
        float m=(r+g+b)/3; r=m+(r-m)*1.5f; g=m+(g-m)*1.5f; b=m+(b-m)*1.5f; r=clampf(r,0,255); g=clampf(g,0,255); b=clampf(b,0,255); hi=fmaxf(r,fmaxf(g,b)); if(hi>0){ float k=236.f/hi; r*=k; g*=k; b*=k; }
        color=((DWORD)(int)r<<16)|((DWORD)(int)g<<8)|(DWORD)(int)b; } }
    else color=0xE8324F;
    old=gArt;id=gArtId;
  } return color;
}
static DWORD wall_rgb(void){
  if(gEdgeMode==2) return gEdgeColor&0xffffff;
  if(gEdgeMode!=1) return wall_cover_color();
  float h=(float)(GetTickCount64()%14000)/14000.f*6.f; int i=(int)h; float f=h-i, q=1-f; int r=0,g=0,b=0;
  switch(i%6){case 0:r=255;g=(int)(f*255);break;case 1:r=(int)(q*255);g=255;break;case 2:g=255;b=(int)(f*255);break;case 3:g=(int)(q*255);b=255;break;case 4:r=(int)(f*255);b=255;break;default:r=255;b=(int)(q*255);}
  return ((DWORD)r<<16)|((DWORD)g<<8)|(DWORD)b;
}
static void wall_pick_color(void){ static COLORREF custom[16]; COLORREF c=RGB((gEdgeColor>>16)&255,(gEdgeColor>>8)&255,gEdgeColor&255); CHOOSECOLORW cc={0}; cc.lStructSize=sizeof(cc); cc.hwndOwner=gW; cc.rgbResult=c; cc.lpCustColors=custom; cc.Flags=CC_RGBINIT|CC_FULLOPEN; if(ChooseColorW(&cc)){gEdgeColor=((DWORD)GetRValue(cc.rgbResult)<<16)|((DWORD)GetGValue(cc.rgbResult)<<8)|GetBValue(cc.rgbResult);gEdgeMode=2;} }

static void wall_init(void){ if(!gWall.initialized){ InitializeCriticalSection(&gWall.cs); gWall.initialized=1; } }
static HWND gWallShell,gWallWorker; static int gWallRaised;
static DWORD gWallError; static const WCHAR *gWallStage=L"unknown";
static BOOL CALLBACK wall_find_worker(HWND top,LPARAM lp){
  HWND v=FindWindowExW(top,NULL,L"SHELLDLL_DefView",NULL);
  if(v){ HWND behind=FindWindowExW(NULL,top,L"WorkerW",NULL); if(behind){ *(HWND*)lp=behind; gWallShell=v; return FALSE; } } return TRUE;
}
static HWND wall_host(void){
  HWND prog=FindWindowW(L"Progman",NULL),host=NULL; DWORD_PTR result=0;
  gWallShell=NULL; gWallWorker=NULL; gWallRaised=0;
  if(!prog){ gWallStage=L"FindWindow Progman"; gWallError=GetLastError(); return NULL; }
  gWallRaised=(GetWindowLongPtrW(prog,GWL_EXSTYLE)&0x00200000L)!=0;
  SendMessageTimeoutW(prog,0x052C,0xD,1,SMTO_ABORTIFHUNG,1000,&result);
  for(int i=0;i<8;i++){
    if(gWallRaised){ gWallShell=FindWindowExW(prog,NULL,L"SHELLDLL_DefView",NULL); gWallWorker=FindWindowExW(prog,NULL,L"WorkerW",NULL); if(gWallShell&&gWallWorker) return prog; }
    else { host=NULL; EnumWindows(wall_find_worker,(LPARAM)&host); if(host) return host; }
    if(i==1) SendMessageTimeoutW(prog,0x052C,0,0,SMTO_ABORTIFHUNG,1000,&result);
    Sleep(120);
  }
  gWallStage=gWallRaised?L"Find raised ShellView/WorkerW":L"Find classic WorkerW"; gWallError=GetLastError(); return NULL;
}
static void wall_report_error(void){
  WCHAR msg[512];
  _snwprintf(msg,511,WL("Could not attach the desktop layer.\nStage: %ls\nWindows error: %lu\nDesktop type: %ls","Не удалось подключить слой рабочего стола.\nЭтап: %ls\nОшибка Windows: %lu\nТип рабочего стола: %ls","无法连接桌面图层。\n阶段: %ls\nWindows 错误: %lu\n桌面类型: %ls"),gWallStage,(unsigned long)gWallError,gWallRaised?L"raised":L"classic");
  msg[511]=0; MessageBoxW(gW,msg,L"NotchBar — Wallpaper",MB_OK|MB_ICONERROR);
}

/* --dev only: timings and data-flow notes in %TEMP%\nb_stage.log */
static void st_log(const char* fmt,...){ if(!gDev) return; static FILE* f; if(!f){ WCHAR p[MAX_PATH+20]; GetTempPathW(MAX_PATH,p); wcscat(p,L"nb_stage.log"); f=_wfopen(p,L"w"); if(!f) return; } va_list a; va_start(a,fmt); fprintf(f,"%lu ",(unsigned long)GetTickCount()); vfprintf(f,fmt,a); va_end(a); fputc('\n',f); fflush(f); }
static double st_qms(LARGE_INTEGER a,LARGE_INTEGER b){ return (double)(b.QuadPart-a.QuadPart)*1000.0/(double)gQpf.QuadPart; }
static volatile LONG gStDecUs, gStDecN;
/* ---------- stage state ---------- */
typedef struct { WCHAR title[160], sub[96], url[320]; GpBitmap* art; GpBitmap* face; BYTE* facePx; int faceOk; BYTE* warp; int wx,wy,ww,wh,wcap; float wkey[6]; } StCard;
typedef struct { int ms, w0, nw; } StLine;
typedef struct { int id; float x,y,w,h; } StHit;
#define ST_FW 456
#define ST_FH 564
#define ST_MAXCARD 12
#define ST_MAXSONG 10
typedef struct {
  int preview, carousel, zen, hideList, shuffle, repeat;
  int W,H,sx,sy; float k,Wu,Hu,X0,Y0;
  HDC dc; HBITMAP dib; HGDIOBJ old; BYTE* bits; GpBitmap* bmp; GpGraphics* g;
  BYTE* still; GpBitmap* stillSrc; int stillArtId, stillMode, stillValid;
  GpFontCollection* fc; GpFontFamily *famClock,*famLyric,*famLyricAlt; GpFont *fLyric,*fLyricAlt; GpPath* clockPath; int clockMin, clockLang;
  LARGE_INTEGER lastQ; float dt; DWORD lastFrame, coverChk; int covered;
  float accR,accG,accB; ARGB accent;
  Spring spCar, spPos, spZen, spList; float hv[64], press[64]; int hot, downId;
  WCHAR key[520]; volatile LONG gen; int fallbackMs; DWORD trackTick;
  WCHAR* wordPool; WCHAR** words; int nWords; StLine* lines; int nLines; int lyricState; /* 0 none,1 loading,2 ready,3 missing */
  int chunkLine,chunkA,chunkB, prevLine,prevA,prevB; DWORD prevT;
  StCard cards[ST_MAXCARD]; int nCards, cardIdx[8];
  StCard songs[ST_MAXSONG]; int nSongs;
  StHit hits[64]; int nh; StHit pub[64]; int npub; CRITICAL_SECTION hcs; int hcsOk;
  HANDLE hookThread; DWORD hookTid; HHOOK hook;
} Stage;
static Stage gSt;

static int gClk[4]; /* desktop clock x,y,w,h in scene units (1920x1080); w==0: default place */
static void wall_save(void){ HKEY k=open_key(); if(!k) return; for(int i=0;i<4;i++){ static const WCHAR* const N[4]={L"StageClockX",L"StageClockY",L"StageClockW",L"StageClockH"}; wr_dw(k,N[i],(DWORD)gClk[i]); } wr_dw(k,L"WallRestore",gWall.restore); wr_dw(k,L"WallMode",gWall.mode); wr_dw(k,L"EdgeMode",gEdgeMode); wr_dw(k,L"EdgeWidth",gEdgeWidth); wr_dw(k,L"EdgePower",gEdgePower); wr_dw(k,L"EdgeColor",gEdgeColor); wr_dw(k,L"StageVer",2); wr_dw(k,L"StageCarousel",gSt.carousel); wr_dw(k,L"StageHideList",gSt.hideList); RegSetValueExW(k,L"WallVideo",0,REG_SZ,(BYTE*)gWall.path,(DWORD)((wcslen(gWall.path)+1)*sizeof(WCHAR))); RegCloseKey(k); }
static void wall_load(void){ HKEY k=open_key(); if(!k) return; gWall.restore=rd_dw(k,L"WallRestore",0)?1:0; gWall.mode=rd_dw(k,L"WallMode",2)%3; /* default: the track's music video */
  if(rd_dw(k,L"StageVer",0)>=2){ gEdgeMode=rd_dw(k,L"EdgeMode",3)%4; gEdgeWidth=rd_dw(k,L"EdgeWidth",1)%3; gEdgePower=rd_dw(k,L"EdgePower",1)%3; gEdgeColor=rd_dw(k,L"EdgeColor",0xE8324F)&0xFFFFFF; }
  { static const WCHAR* const N[4]={L"StageClockX",L"StageClockY",L"StageClockW",L"StageClockH"}; for(int i=0;i<4;i++) gClk[i]=(int)rd_dw(k,N[i],0); if(gClk[2]<80||gClk[3]<60) gClk[2]=gClk[3]=0; }
  gSt.carousel=rd_dw(k,L"StageCarousel",0)?1:0; gSt.hideList=rd_dw(k,L"StageHideList",0)?1:0;
  DWORD n=sizeof(gWall.path),type=0; if(RegQueryValueExW(k,L"WallVideo",NULL,&type,(BYTE*)gWall.path,&n)!=ERROR_SUCCESS||type!=REG_SZ) gWall.path[0]=0; gWall.path[MAX_PATH-1]=0; RegCloseKey(k);
  if(!gWall.path[0]&&gWall.mode==1) gWall.mode=0;}

/* Default output peak only: drives the glow locally; no audio is stored. */
static const GUID WALL_IID_METER={0xC02216F6,0x8C67,0x4B5B,{0x9D,0x00,0xD0,0x08,0xE7,0x3E,0x00,0x64}};
typedef struct WallMeter WallMeter;
typedef struct { HRESULT (STDMETHODCALLTYPE *QueryInterface)(WallMeter*,REFIID,void**); ULONG (STDMETHODCALLTYPE *AddRef)(WallMeter*); ULONG (STDMETHODCALLTYPE *Release)(WallMeter*); HRESULT (STDMETHODCALLTYPE *GetPeakValue)(WallMeter*,float*); } WallMeterVtbl;
struct WallMeter { const WallMeterVtbl* lpVtbl; };
static WallMeter* gWallMeter; static DWORD gWallMeterAt;
static float wall_peak(void){
  DWORD t=now(); if((!gWallMeter&&(!gWallMeterAt||t-gWallMeterAt>5000))||(gWallMeter&&t-gWallMeterAt>15000)){
    if(gWallMeter){ gWallMeter->lpVtbl->Release(gWallMeter); gWallMeter=NULL; }
    IMMDeviceEnumerator* en=NULL; IMMDevice* dev=NULL;
    if(SUCCEEDED(CoCreateInstance(&BV_CLSID_MMDE,NULL,CLSCTX_ALL,&BV_IID_IMMDE,(void**)&en))){ if(SUCCEEDED(IMMDeviceEnumerator_GetDefaultAudioEndpoint(en,eRender,eConsole,&dev))){ IMMDevice_Activate(dev,&WALL_IID_METER,CLSCTX_ALL,NULL,(void**)&gWallMeter); IMMDevice_Release(dev); } IMMDeviceEnumerator_Release(en); }
    gWallMeterAt=t;
  }
  float p=0; if(gWallMeter&&FAILED(gWallMeter->lpVtbl->GetPeakValue(gWallMeter,&p))) { gWallMeter->lpVtbl->Release(gWallMeter); gWallMeter=NULL; }
  p=clampf(p,0,1); gWallPeak+=(p-gWallPeak)*(p>gWallPeak?0.55f:0.16f); return gWallPeak;
}
/* running light along the island outline while music plays */
static void wall_island_streaks(GpGraphics* gg,GpPath* path){
  if(!gEdgeMode||gWallPeak<0.008f) return; GpPath* flat=NULL; if(GdipClonePath(path,&flat)!=Ok)return;
  if(GdipFlattenPath(flat,NULL,0.8f)!=Ok){GdipDeletePath(flat);return;} INT n=0;GdipGetPointCount(flat,&n); if(n<2||n>4096){GdipDeletePath(flat);return;}
  GpPointF *pts=malloc((size_t)n*sizeof(*pts)); BYTE *types=malloc((size_t)n); if(!pts||!types){free(pts);free(types);GdipDeletePath(flat);return;}
  GdipGetPathPoints(flat,pts,n);GdipGetPathTypes(flat,types,n);GdipDeletePath(flat);
  float total=0;int start=0;for(int i=1;i<n;i++){if((types[i]&7)==0){start=i;continue;}total+=hypotf(pts[i].X-pts[i-1].X,pts[i].Y-pts[i-1].Y);if(types[i]&0x80)total+=hypotf(pts[i].X-pts[start].X,pts[i].Y-pts[start].Y);}
  if(total<1){free(pts);free(types);return;} float phase=fmodf((float)(GetTickCount64()%6000)/6000.f*total,total),offset=0;int alpha=(int)(90+gWallPeak*165);if(alpha>255)alpha=255;GpPen* pen=NULL;
  if(GdipCreatePen1(((ARGB)alpha<<24)|wall_rgb(),1.5f+gWallPeak*2.0f,UnitPixel,&pen)==Ok){GdipSetPenStartCap(pen,LineCapRound);GdipSetPenEndCap(pen,LineCapRound);start=0;
    for(int i=1;i<n;i++){if((types[i]&7)==0){start=i;continue;}int count=(types[i]&0x80)?2:1; for(int j=0;j<count;j++){GpPointF a=j?pts[i]:pts[i-1],b=j?pts[start]:pts[i];float len=hypotf(b.X-a.X,b.Y-a.Y);if(len>.001f){for(int k=0;k<3;k++){float s=fmodf(phase+k*total/3.0f,total);for(int wr=-1;wr<=1;wr++){float lo=fmaxf(offset,s+wr*total),hi=fminf(offset+len,s+wr*total+total*.055f);if(hi>lo){float x=(lo-offset)/len,y=(hi-offset)/len;GdipDrawLine(gg,pen,a.X+(b.X-a.X)*x,a.Y+(b.Y-a.Y)*x,a.X+(b.X-a.X)*y,a.Y+(b.Y-a.Y)*y);}}}offset+=len;}}}GdipDeletePen(pen);}
  free(pts);free(types);
}

/* ---------- pixels: cover-fit bilinear scale with the dim + vignette multiplier baked in ---------- */
static void wall_build_vig(int W,int H){
  free(gWall.vig); gWall.vig=malloc((size_t)W*H); if(!gWall.vig) return;
  for(int y=0;y<H;y++){ float ny=((y+0.5f)/H)*2-1; BYTE* row=gWall.vig+(size_t)y*W;
    for(int x=0;x<W;x++){ float nx=((x+0.5f)/W)*2-1; float r=sqrtf(nx*nx*0.72f+ny*ny*0.92f); float t=c01((r-0.30f)/0.86f); t=t*t*(3-2*t);
      float bottom=c01((ny-0.35f)/0.65f); float m=0.60f*(1-0.80f*t)*(1-0.30f*bottom*bottom); row[x]=(BYTE)(m*255+0.5f); } }
}
/* separable bilinear: each source row is interpolated horizontally once and reused by every output row
   that samples it (the clip is usually upscaled 1.5-3x), then a 2-tap vertical blend and the vignette multiply */
static void wall_hrow(const BYTE* r,const int* xi,int W,unsigned short* o){
  for(int x=0;x<W;x++){ int wx=xi[2*x+1], iwx=256-wx; const BYTE *a=r+xi[2*x]*4, *c=r+xi[2*W+x]*4; o[3*x]=(unsigned short)(a[0]*iwx+c[0]*wx); o[3*x+1]=(unsigned short)(a[1]*iwx+c[1]*wx); o[3*x+2]=(unsigned short)(a[2]*iwx+c[2]*wx); }
}
static void wall_scale_cover(const BYTE* src,int sw,int sh,int pitch,int flip,BYTE* dst,int W,int H,const BYTE* vig,int gain){
  float sc=fmaxf((float)W/sw,(float)H/sh), inv=1/sc, ox=(sw-W*inv)*0.5f, oy=(sh-H*inv)*0.5f;
  int* xi=malloc(sizeof(int)*3*(size_t)W); unsigned short* rb=malloc(sizeof(unsigned short)*6*(size_t)W); if(!xi||!rb){ free(xi); free(rb); return; }
  for(int x=0;x<W;x++){ float fx=(x+0.5f)*inv+ox-0.5f; if(fx<0)fx=0; if(fx>sw-1)fx=(float)(sw-1); int i=(int)fx; xi[2*x]=i; xi[2*x+1]=(int)((fx-i)*256); xi[2*W+x]=i+1<sw?i+1:i; }
  unsigned short* buf[2]={rb,rb+3*(size_t)W}; int have[2]={-1,-1};
  for(int y=0;y<H;y++){
    float fy=(y+0.5f)*inv+oy-0.5f; if(fy<0)fy=0; if(fy>sh-1)fy=(float)(sh-1); int y0=(int)fy, wy=(int)((fy-y0)*256), y1=y0+1<sh?y0+1:y0;
    unsigned short *A=0,*B=0;
    for(int k=0;k<2;k++){ if(have[k]==y0) A=buf[k]; if(have[k]==y1) B=buf[k]; }
    if(!A){ int k=(B==buf[0])?1:0; wall_hrow(src+(size_t)(flip?sh-1-y0:y0)*pitch,xi,W,buf[k]); have[k]=y0; A=buf[k]; if(y1==y0) B=A; }
    if(!B){ int k=(A==buf[0])?1:0; wall_hrow(src+(size_t)(flip?sh-1-y1:y1)*pitch,xi,W,buf[k]); have[k]=y1; B=buf[k]; }
    DWORD* o=(DWORD*)(dst+(size_t)y*W*4); const BYTE* vg=vig+(size_t)y*W; unsigned iwy=256-wy;
    for(int x=0;x<W;x++){ unsigned m=(vg[x]*(unsigned)gain)>>8; const unsigned short *a=A+3*x,*b=B+3*x;
      unsigned Bc=(a[0]*iwy+b[0]*wy)>>16, Gc=(a[1]*iwy+b[1]*wy)>>16, R=(a[2]*iwy+b[2]*wy)>>16;
      o[x]=0xFF000000u|(((R*m)>>8)<<16)|(((Gc*m)>>8)<<8)|((Bc*m)>>8); } }
  free(xi); free(rb);
}
/* ---------- silent video decoder (Media Foundation), scaled straight to the scene size ---------- */
static const GUID WALL_MF_VIDEOPROC={0xfb394f3d,0xccf1,0x42ee,{0xbb,0xb3,0xf9,0xb8,0x45,0xd5,0x68,0x1d}};
static void wall_stop_decoder(void){
  InterlockedExchange(&gWall.stop,1);
  if(gWall.thread){ WaitForSingleObject(gWall.thread,INFINITE); CloseHandle(gWall.thread); gWall.thread=NULL; }
  if(gWall.initialized){ EnterCriticalSection(&gWall.cs); free(gWall.frame); gWall.frame=NULL; LeaveCriticalSection(&gWall.cs); }
}
static DWORD WINAPI wall_decode(LPVOID ignored){
  IMFSourceReader *reader=NULL; IMFMediaType *want=NULL,*actual=NULL; IMFAttributes* at=NULL; HRESULT hr; int started=0; BYTE* back=NULL;
  int W=gWall.outW,H=gWall.outH;
  CoInitializeEx(NULL,COINIT_MULTITHREADED); hr=MFStartup(MF_VERSION,MFSTARTUP_FULL); if(FAILED(hr)) goto fail; started=1;
  if(SUCCEEDED(MFCreateAttributes(&at,2))){ IMFAttributes_SetUINT32(at,&WALL_MF_VIDEOPROC,TRUE); IMFAttributes_SetUINT32(at,&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS,TRUE); }
  hr=MFCreateSourceReaderFromURL(gWall.path,at,&reader); if(at) IMFAttributes_Release(at); if(FAILED(hr)) goto fail;
  IMFSourceReader_SetStreamSelection(reader,MF_SOURCE_READER_ALL_STREAMS,FALSE);
  IMFSourceReader_SetStreamSelection(reader,MF_SOURCE_READER_FIRST_VIDEO_STREAM,TRUE);
  hr=MFCreateMediaType(&want); if(FAILED(hr)) goto fail;
  IMFMediaType_SetGUID(want,&MF_MT_MAJOR_TYPE,&MFMediaType_Video); IMFMediaType_SetGUID(want,&MF_MT_SUBTYPE,&MFVideoFormat_RGB32);
  hr=IMFSourceReader_SetCurrentMediaType(reader,MF_SOURCE_READER_FIRST_VIDEO_STREAM,NULL,want); if(FAILED(hr)) goto fail;
  hr=IMFSourceReader_GetCurrentMediaType(reader,MF_SOURCE_READER_FIRST_VIDEO_STREAM,&actual); if(FAILED(hr)) goto fail;
  UINT64 wh=0; hr=IMFMediaType_GetUINT64(actual,&MF_MT_FRAME_SIZE,&wh); if(FAILED(hr)) goto fail;
  int w=(int)(wh>>32),h=(int)(wh&0xffffffffu); if(w<=0||h<=0||w>4096||h>2304){ hr=E_FAIL; goto fail; }
  UINT32 rawStride=0; LONG stride=(LONG)(w*4);
  if(SUCCEEDED(IMFMediaType_GetUINT32(actual,&MF_MT_DEFAULT_STRIDE,&rawStride))) stride=(LONG)rawStride;
  if(stride==0||labs(stride)<w*4||labs(stride)>w*4+65536){ hr=E_FAIL; goto fail; }
  size_t pitch=(size_t)labs(stride); int badFrames=0; LONGLONG first=-1; ULONGLONG origin=0;
  back=malloc((size_t)W*H*4); if(!back){ hr=E_OUTOFMEMORY; goto fail; }
  while(!InterlockedCompareExchange(&gWall.stop,0,0)){
    if(gSt.covered){ Sleep(120); first=-1; continue; } /* desktop hidden by a maximized window: stop decoding */
    DWORD flags=0; LONGLONG ts=0; IMFSample* sample=NULL;
    { static double acc; static int cnt; LARGE_INTEGER r0,r1; QueryPerformanceCounter(&r0);
    hr=IMFSourceReader_ReadSample(reader,MF_SOURCE_READER_FIRST_VIDEO_STREAM,0,NULL,&flags,&ts,&sample);
    QueryPerformanceCounter(&r1); acc+=st_qms(r0,r1); if(++cnt>=60){ st_log("ReadSample avg %.2f ms",acc/cnt); acc=0; cnt=0; } }
    if(FAILED(hr)) break;
    if(flags&MF_SOURCE_READERF_ERROR){ hr=E_FAIL; if(sample) IMFSample_Release(sample); break; }
    if(flags&MF_SOURCE_READERF_ENDOFSTREAM){ PROPVARIANT pos; PropVariantInit(&pos); pos.vt=VT_I8; pos.hVal.QuadPart=0; hr=IMFSourceReader_SetCurrentPosition(reader,&GUID_NULL,&pos); if(FAILED(hr)) break; first=-1; if(sample) IMFSample_Release(sample); continue; }
    if(!sample){ Sleep(5); continue; }
    if(first<0){ first=ts; origin=GetTickCount64(); }
    LONGLONG target=(ts-first)/10000, late=(LONGLONG)(GetTickCount64()-origin)-target;
    if(late>120){ IMFSample_Release(sample); if(late>1500){ first=-1; } continue; } /* behind: drop the frame instead of drifting */
    while(!InterlockedCompareExchange(&gWall.stop,0,0)){ LONGLONG wait=target-(LONGLONG)(GetTickCount64()-origin); if(wait<=0) break; Sleep((DWORD)(wait>20?20:wait)); }
    IMFMediaBuffer* buf=NULL; BYTE* src=NULL; DWORD len=0;
    if(SUCCEEDED(IMFSample_ConvertToContiguousBuffer(sample,&buf))){
      if(SUCCEEDED(IMFMediaBuffer_Lock(buf,&src,NULL,&len))){
        if(len>=pitch*(size_t)(h-1)+(size_t)w*4&&gWall.vig&&!gSt.covered){ LARGE_INTEGER q0,q1; QueryPerformanceCounter(&q0); wall_scale_cover(src,w,h,(int)pitch,stride<0,back,W,H,gWall.vig,256); QueryPerformanceCounter(&q1); InterlockedExchangeAdd(&gStDecUs,(LONG)(st_qms(q0,q1)*1000)); InterlockedIncrement(&gStDecN);
          EnterCriticalSection(&gWall.cs); BYTE* t=gWall.frame; gWall.frame=back; back=t; LeaveCriticalSection(&gWall.cs);
          if(!back) back=malloc((size_t)W*H*4); badFrames=0; if(!back){ IMFMediaBuffer_Unlock(buf); IMFMediaBuffer_Release(buf); IMFSample_Release(sample); hr=E_OUTOFMEMORY; break; } }
        else if(len<pitch*(size_t)(h-1)+(size_t)w*4) badFrames++;
        IMFMediaBuffer_Unlock(buf); } IMFMediaBuffer_Release(buf); }
    IMFSample_Release(sample); if(badFrames>=5){ hr=E_FAIL; break; }
  }
  if(FAILED(hr)&&!gWall.stop) goto fail;
  goto done;
fail: if(!gWall.stop&&gW) PostMessageW(gW,WM_WALLERROR,0,0);
done: free(back); if(actual) IMFMediaType_Release(actual); if(want) IMFMediaType_Release(want); if(reader) IMFSourceReader_Release(reader); if(started) MFShutdown(); CoUninitialize(); return 0;
}
static void wall_start_decoder(void){
  wall_stop_decoder();
  if(gWall.enabled&&gWall.mode==1&&gWall.path[0]){ InterlockedExchange(&gWall.stop,0); gWall.thread=CreateThread(NULL,0,wall_decode,NULL,0,NULL); if(!gWall.thread) PostMessageW(gW,WM_WALLERROR,0,0); }
}

/* ---------- optional clip search (yt-dlp), unchanged behaviour: explicit opt-in only ---------- */
/* the music video is found and played by clip_web.inc */

/* ---------- tracks observed this run (shown first in the list) ---------- */
typedef struct {WCHAR track[256],artist[256];GpBitmap* art;} WallHistory;
static WallHistory gWallHistory[6]; static int gWallHistoryN,gWallHistoryRev,gWallResolvedArtId=-1; static WCHAR gWallHistoryKey[520];
static void wall_history_cover(void);
static void wall_history_tick(void){
  if(!gTrack[0])return; WCHAR key[520];_snwprintf(key,519,L"%ls\x1F%ls",gArtist,gTrack);key[519]=0;if(!wcscmp(key,gWallHistoryKey))return;
  wcsncpy(gWallHistoryKey,key,519);gWallHistoryKey[519]=0;if(gWallHistoryN==6&&gWallHistory[5].art)GdipDisposeImage((GpImage*)gWallHistory[5].art);
  int n=gWallHistoryN<6?gWallHistoryN:5;memmove(&gWallHistory[1],&gWallHistory[0],(size_t)n*sizeof(WallHistory));memset(&gWallHistory[0],0,sizeof(WallHistory));
  wcsncpy(gWallHistory[0].track,gTrack,255);wcsncpy(gWallHistory[0].artist,gArtist,255);if(gWallHistoryN<6)gWallHistoryN++;gWallHistoryRev++;if(gArt&&gWallResolvedArtId==gArtId)wall_history_cover();
}
static void wall_history_cover(void){
  gWallResolvedArtId=gArtId; if(!gWallHistoryN||!gArt||wcscmp(gWallHistory[0].track,gTrack)||wcscmp(gWallHistory[0].artist,gArtist))return;
  GpImage* copy=NULL;if(GdipCloneImage((GpImage*)gArt,&copy)==Ok&&copy){if(gWallHistory[0].art)GdipDisposeImage((GpImage*)gWallHistory[0].art);gWallHistory[0].art=(GpBitmap*)copy;gWallHistoryRev++;}
}
static void wall_history_free(void){for(int i=0;i<gWallHistoryN;i++)if(gWallHistory[i].art)GdipDisposeImage((GpImage*)gWallHistory[i].art);gWallHistoryN=0;}
static int wall_current_history(void){ return gWallHistoryN && gTrack[0] && !wcscmp(gWallHistory[0].track,gTrack) && !wcscmp(gWallHistory[0].artist,gArtist); }
static void wall_round(GpGraphics* g,float x,float y,float w,float h,float r,ARGB color,ARGB edge){
  GpPath* p=rr_path(x,y,w,h,r); GpSolidFill* b=NULL; GpPen* pen=NULL;
  if(GdipCreateSolidFill(color,&b)==Ok){GdipFillPath(g,(GpBrush*)b,p);GdipDeleteBrush((GpBrush*)b);}
  if(edge&&GdipCreatePen1(edge,1,UnitPixel,&pen)==Ok){GdipDrawPath(g,pen,p);GdipDeletePen(pen);}GdipDeletePath(p);
}
#include "platform_player.inc"

/* ---------- online metadata: synced lyrics (lrclib), albums and songs of the artist (iTunes) ---------- */
static void st_u8_put(char** o,unsigned cp){ char* p=*o; if(cp<0x80)*p++=(char)cp; else if(cp<0x800){*p++=(char)(0xC0|(cp>>6));*p++=(char)(0x80|(cp&63));} else if(cp<0x10000){*p++=(char)(0xE0|(cp>>12));*p++=(char)(0x80|((cp>>6)&63));*p++=(char)(0x80|(cp&63));} else {*p++=(char)(0xF0|(cp>>18));*p++=(char)(0x80|((cp>>12)&63));*p++=(char)(0x80|((cp>>6)&63));*p++=(char)(0x80|(cp&63));} *o=p; }
static int st_hex4(const char* p){ int v=0; for(int i=0;i<4;i++){ char c=p[i]; int d=c>='0'&&c<='9'?c-'0':c>='a'&&c<='f'?c-'a'+10:c>='A'&&c<='F'?c-'A'+10:-1; if(d<0) return -1; v=v*16+d; } return v; }
/* value of "key":"..." inside [a,end) as a wide string (malloc), or NULL */
static WCHAR* st_js(const char* a,const char* end,const char* key){
  size_t kl=strlen(key);
  for(const char* p=a;p+kl+3<end;p++){ if(*p!='"'||strncmp(p+1,key,kl)||p[kl+1]!='"') continue;
    const char* q=p+kl+2; while(q<end&&(*q==' '||*q==':')) q++; if(q>=end||*q!='"') continue; q++;
    char* u=malloc((size_t)(end-q)+4); if(!u) return NULL; char* o=u;
    while(q<end&&*q!='"'){ if(*q=='\\'&&q+1<end){ char e=q[1]; q+=2;
        if(e=='n')*o++='\n'; else if(e=='t')*o++=' '; else if(e=='r'){} else if(e=='u'&&q+4<=end){ int c=st_hex4(q); q+=4; if(c>=0xD800&&c<0xDC00&&q+6<=end&&q[0]=='\\'&&q[1]=='u'){ int d=st_hex4(q+2); if(d>=0xDC00&&d<0xE000){ c=0x10000+((c-0xD800)<<10)+(d-0xDC00); q+=6; } } if(c>0) st_u8_put(&o,(unsigned)c); }
        else *o++=e; }
      else *o++=*q++; }
    *o=0; WCHAR* w=from_u8(u); free(u); return w; }
  return NULL;
}
static void st_wcpy(WCHAR* d,int cap,const WCHAR* s){ if(!s){ d[0]=0; return; } wcsncpy(d,s,cap-1); d[cap-1]=0; }
typedef struct { LONG gen; int kind; /* 1 lyrics, 2 cards, 3 card art, 4 songs, 5 song art */ WCHAR* lyrics; int idx,n; GpBitmap* art; StCard* list; } StRes;
typedef struct { LONG gen; WCHAR artist[256], track[256]; } StJob;
static void st_post(StRes* r){ if(!gW||!PostMessageW(gW,WM_WALLDATA,0,(LPARAM)r)){ if(r->art) GdipDisposeImage((GpImage*)r->art); free(r->lyrics); free(r->list); free(r); } }
static int st_stale(StJob* j){ return j->gen!=InterlockedCompareExchange(&gSt.gen,0,0); }
static WCHAR* st_get_wide(const WCHAR* host,const WCHAR* fmt,const WCHAR* a,const WCHAR* b,const char** rawOut){
  char* ua=to_u8(a); char* ea=url_encode(ua); free(ua); char* ub=b?to_u8(b):0; char* eb=ub?url_encode(ub):0; free(ub);
  size_t cap=wcslen(fmt)+strlen(ea)+(eb?strlen(eb):0)+16; WCHAR* path=malloc(cap*sizeof(WCHAR)); _snwprintf(path,cap,fmt,ea,eb?eb:""); path[cap-1]=0; free(ea); free(eb);
  char* r=http(host,path,0,0); st_log("http %ls%.60ls -> %d bytes",host,path,r?(int)strlen(r):-1); free(path); if(rawOut){ *rawOut=r; return NULL; } free(r); return NULL;
}
/* next {...} object inside a JSON array; *p advances past it. Strings are skipped correctly. */
static int st_obj(const char** p,const char* end,const char** oa,const char** oe){
  const char* q=*p; while(q<end&&*q!='{'&&*q!=']') q++; if(q>=end||*q==']') return 0;
  int depth=0,str=0; const char* a=q;
  for(;q<end;q++){ char c=*q; if(str){ if(c==92) q++; else if(c=='"') str=0; continue; } if(c=='"') str=1; else if(c=='{') depth++; else if(c=='}'){ if(--depth==0){ *oa=a; *oe=q+1; *p=q+1; return 1; } } }
  return 0;
}
static GpBitmap* art_from_url_w(const WCHAR* url){ if(!url||!url[0]) return NULL; char* u=to_u8(url); GpBitmap* b=art_from_url(u); free(u); return b; }
static GpBitmap* st_art(const WCHAR* url100,const char* size){
  if(!url100||!url100[0]) return NULL; char* u=to_u8(url100); char* s=strstr(u,"100x100bb"); char big[1100];
  if(s&&strlen(u)<1000){ *s=0; snprintf(big,sizeof big,"%s%s%s",u,size,s+9); } else snprintf(big,sizeof big,"%s",u);
  free(u); return art_from_url(big);
}
static DWORD WINAPI st_job_thread(void* p){
  StJob* j=p; WCHAR ct[256]; nb_lookup_title(j->track,j->artist,ct,256); WCHAR ca[256]; { int k=0; for(const WCHAR* q=j->artist;*q&&k<255;q++){ if(*q==','||(q[0]==' '&&q[1]=='&')) break; ca[k++]=*q; } while(k&&ca[k-1]==' ')k--; ca[k]=0; }
  /* 1. lyrics (lrclib.net): synced if possible, plain text spread over the track otherwise */
  { WCHAR* ly=0; int plain=0; WCHAR t2[256]; st_wcpy(t2,256,ct[0]?ct:j->track); { WCHAR* d=wcsstr(t2,L" - "); if(d) *d=0; }
    const WCHAR* titles[2]={ct[0]?ct:j->track,t2}; WCHAR* plainTxt=0;
    for(int v=0;v<2&&!ly&&!st_stale(j);v++){ if(v==1&&!wcscmp(titles[0],titles[1])) break; const char* raw=0;
      st_get_wide(L"lrclib.net",L"/api/get?artist_name=%hs&track_name=%hs",ca,titles[v],&raw);
      if(raw){ const char* e=raw+strlen(raw); if(!strstr(raw,"\"instrumental\":true")){ ly=st_js(raw,e,"syncedLyrics"); if(!ly&&!plainTxt) plainTxt=st_js(raw,e,"plainLyrics"); } free((void*)raw); } }
    if(!ly&&!st_stale(j)){ WCHAR q[520]; _snwprintf(q,520,L"%ls %ls",ca,t2); q[519]=0; const char* raw=0; st_get_wide(L"lrclib.net",L"/api/search?q=%hs%hs",q,L"",&raw);
      if(raw){ const char *end=raw+strlen(raw),*oa,*oe,*pp=raw; while(!ly&&st_obj(&pp,end,&oa,&oe)){ ly=st_js(oa,oe,"syncedLyrics"); if(!ly&&!plainTxt) plainTxt=st_js(oa,oe,"plainLyrics"); } free((void*)raw); } }
    if(!ly&&plainTxt&&plainTxt[0]){ ly=plainTxt; plainTxt=0; plain=1; } free(plainTxt);
    st_log("lyrics %s stale=%d",ly?(plain?"plain":"synced"):"none",st_stale(j)); StRes* r=calloc(1,sizeof *r); if(r){ r->gen=j->gen; r->kind=1; r->lyrics=ly; r->n=plain; st_post(r); } else free(ly); }
  /* 2. albums and top songs of the artist (Deezer public API, no key) */
  StCard* cards=calloc(ST_MAXCARD,sizeof(StCard)); int nc=0; WCHAR (*arts)[420]=calloc(ST_MAXCARD,sizeof *arts); int years[ST_MAXCARD];
  StCard* songs=calloc(ST_MAXSONG,sizeof(StCard)); int ns=0; WCHAR (*sarts)[420]=calloc(ST_MAXSONG,sizeof *sarts);
  long long aid=0;
  if(ca[0]&&!st_stale(j)){ const char* raw=0; st_get_wide(L"api.deezer.com",L"/search/artist?q=%hs&limit=3%hs",ca,L"",&raw);
    if(raw){ const char *end=raw+strlen(raw),*oa,*oe,*p=strstr(raw,"\"data\""); if(p) p=strchr(p,'[');
      while(p&&st_obj(&p,end,&oa,&oe)){ WCHAR* nm=st_js(oa,oe,"name"); const char* idp=strstr(oa,"\"id\":"); int ok=nm&&idp&&idp<oe&&!_wcsicmp(nm,ca); if(ok||!aid){ if(idp&&idp<oe) aid=_atoi64(idp+5); } free(nm); if(ok) break; }
      free((void*)raw); } }
  if(aid&&cards&&arts&&!st_stale(j)){ WCHAR path[96]; _snwprintf(path,96,L"/artist/%lld/albums?limit=60",aid); char* raw=http(L"api.deezer.com",path,0,0); st_log("deezer albums %d bytes",raw?(int)strlen(raw):-1);
    if(raw){ const char* end=raw+strlen(raw);
      for(int pass=0;pass<2&&nc<4;pass++){ const char *oa,*oe,*p=strstr(raw,"\"data\""); if(p) p=strchr(p,'['); if(pass) nc=0;
        while(p&&nc<ST_MAXCARD&&st_obj(&p,end,&oa,&oe)){
          WCHAR *nm=st_js(oa,oe,"title"),*dt=st_js(oa,oe,"release_date"),*au=st_js(oa,oe,"cover_big"),*rt=st_js(oa,oe,"record_type");
          int ok=nm&&au&&(pass||!rt||!wcscmp(rt,L"album"));
          if(ok){ for(int i=0;i<nc;i++) if(!_wcsicmp(cards[i].title,nm)) ok=0; }
          if(ok){ int y=dt?_wtoi(dt):0; int at=nc; while(at>0&&years[at-1]>y){ cards[at]=cards[at-1]; years[at]=years[at-1]; memcpy(arts[at],arts[at-1],sizeof arts[0]); at--; }
            memset(&cards[at],0,sizeof(StCard)); st_wcpy(cards[at].title,160,nm); st_wcpy(cards[at].url,320,au);
            const WCHAR* kind=rt&&!wcscmp(rt,L"single")?WL("Single","Сингл","单曲"):rt&&!wcscmp(rt,L"ep")?L"EP":WL("Album","Альбом","专辑");
            if(y) _snwprintf(cards[at].sub,96,L"%d · %ls",y,kind); else st_wcpy(cards[at].sub,96,kind); st_wcpy(arts[at],420,au); years[at]=y; nc++; }
          free(nm);free(dt);free(au);free(rt); } }
      free(raw); } }
  st_log("albums n=%d stale=%d",nc,st_stale(j));
  if(cards&&!st_stale(j)){ StRes* r=calloc(1,sizeof *r); if(r){ r->gen=j->gen; r->kind=2; r->list=cards; r->n=nc; cards=0; st_post(r); } }
  free(cards);
  if(aid&&songs&&sarts&&!st_stale(j)){ WCHAR path[96]; _snwprintf(path,96,L"/artist/%lld/top?limit=25",aid); char* raw=http(L"api.deezer.com",path,0,0);
    if(raw){ const char *end=raw+strlen(raw),*oa,*oe,*p=strstr(raw,"\"data\""); if(p) p=strchr(p,'[');
      while(p&&ns<ST_MAXSONG&&st_obj(&p,end,&oa,&oe)){ WCHAR *nm=st_js(oa,oe,"title"),*au=st_js(oa,oe,"cover_medium"); const char* ar=strstr(oa,"\"artist\""); WCHAR* an=ar&&ar<oe?st_js(ar,oe,"name"):0;
        int ok=nm&&au&&_wcsicmp(nm,j->track)&&_wcsicmp(nm,ct); for(int i=0;i<ns&&ok;i++) if(!_wcsicmp(songs[i].title,nm)) ok=0;
        if(ok){ st_wcpy(songs[ns].title,160,nm); st_wcpy(songs[ns].sub,96,an?an:ca); st_wcpy(sarts[ns],420,au); st_wcpy(songs[ns].url,320,au); ns++; }
        free(nm);free(au);free(an); }
      free(raw); } }
  st_log("songs n=%d stale=%d",ns,st_stale(j));
  if(songs&&!st_stale(j)){ StRes* r=calloc(1,sizeof *r); if(r){ r->gen=j->gen; r->kind=4; r->list=songs; r->n=ns; songs=0; st_post(r); } }
  free(songs);
  /* 3. artwork, nearest to the centre first */
  if(ws_is_on()){ free(arts); free(sarts); free(j); return 0; }
  if(sarts) for(int i=0;i<ns&&!st_stale(j);i++){ GpBitmap* b=art_from_url_w(sarts[i]); if(b){ StRes* r=calloc(1,sizeof *r); if(r){ r->gen=j->gen; r->kind=5; r->idx=i; r->art=b; st_post(r); } else GdipDisposeImage((GpImage*)b); } }
  if(arts){ int mid=nc/2; for(int s=0;s<nc&&!st_stale(j);s++){ int i=mid+((s&1)?(s+1)/2:-(s/2)); if(i<0||i>=nc) continue; GpBitmap* b=art_from_url_w(arts[i]); if(b){ StRes* r=calloc(1,sizeof *r); if(r){ r->gen=j->gen; r->kind=3; r->idx=i; r->art=b; st_post(r); } else GdipDisposeImage((GpImage*)b); } } }
  free(arts); free(sarts); free(j); return 0;
}
static void st_cards_free(StCard* c,int n){ for(int i=0;i<n;i++){ if(c[i].art) GdipDisposeImage((GpImage*)c[i].art); if(c[i].face) GdipDisposeImage((GpImage*)c[i].face); free(c[i].facePx); free(c[i].warp); } memset(c,0,sizeof(StCard)*(size_t)n); }
static void st_lyrics_free(void){ free(gSt.wordPool); free(gSt.words); free(gSt.lines); gSt.wordPool=0; gSt.words=0; gSt.lines=0; gSt.nWords=gSt.nLines=0; gSt.chunkLine=gSt.prevLine=-1; }
/* LRC: "[mm:ss.xx] words" per line */
static void st_lyrics_parse(const WCHAR* s){
  st_lyrics_free(); if(!s) return; size_t len=wcslen(s); gSt.wordPool=malloc((len+2)*sizeof(WCHAR)); gSt.words=malloc(sizeof(WCHAR*)*(len/2+2)); gSt.lines=malloc(sizeof(StLine)*(len/8+2)); if(!gSt.wordPool||!gSt.words||!gSt.lines){ st_lyrics_free(); return; }
  memcpy(gSt.wordPool,s,(len+1)*sizeof(WCHAR)); WCHAR* p=gSt.wordPool;
  while(*p){ WCHAR* eol=p; while(*eol&&*eol!='\n') eol++; int last=!*eol; *eol=0;
    if(*p=='['){ int mm=0; double ss=0; WCHAR* q=p+1; mm=_wtoi(q); while(*q&&*q!=':'&&*q!=']') q++; if(*q==':'){ ss=_wtof(q+1); while(*q&&*q!=']') q++; if(*q==']'){ q++;
          StLine L; L.ms=(int)(mm*60000+ss*1000); L.w0=gSt.nWords; L.nw=0;
          while(*q){ while(*q==' ') q++; if(!*q) break; WCHAR* w=q; while(*q&&*q!=' ') q++; if(*q) *q++=0; gSt.words[gSt.nWords++]=w; L.nw++; }
          if(L.nw) gSt.lines[gSt.nLines++]=L; } } }
    if(last) break; p=eol+1; }
}
static void st_thumbs_reset(void);
static void st_lyrics_plain(const WCHAR* s){
  int n=0; for(const WCHAR* q=s;*q;q++) if(*q=='\n') n++; n++; size_t cap=wcslen(s)*2+n*16+64; WCHAR* lrc=malloc(cap*sizeof(WCHAR)); if(!lrc){ st_lyrics_free(); return; }
  double dur=gMediaDurMs>0?gMediaDurMs:200000.0; int lines=0; for(const WCHAR* q=s;*q;){ const WCHAR* e=wcschr(q,'\n'); size_t l=e?(size_t)(e-q):wcslen(q); int blank=1; for(size_t i=0;i<l;i++) if(q[i]>' ') blank=0; if(!blank) lines++; if(!e) break; q=e+1; }
  if(!lines){ free(lrc); st_lyrics_free(); return; } size_t o=0; int k=0;
  for(const WCHAR* q=s;*q;){ const WCHAR* e=wcschr(q,'\n'); size_t l=e?(size_t)(e-q):wcslen(q); int blank=1; for(size_t i=0;i<l;i++) if(q[i]>' ') blank=0;
    if(!blank){ double ms=dur*(0.08+0.84*k/(double)lines); int mm=(int)(ms/60000); double ss=(ms-mm*60000)/1000.0; o+=_snwprintf(lrc+o,cap-o,L"[%02d:%05.2f] ",mm,ss); memcpy(lrc+o,q,l*sizeof(WCHAR)); o+=l; lrc[o++]='\n'; k++; }
    if(!e) break; q=e+1; }
  lrc[o]=0; st_lyrics_parse(lrc); free(lrc);
}
static void st_track_changed(void){
  st_thumbs_reset();
  InterlockedIncrement(&gSt.gen); st_lyrics_free(); gSt.lyricState=gTrack[0]?1:0; gSt.fallbackMs=0; { WCHAR* v=wcsstr(GetCommandLineW(),L"--stage-pos "); if(v) gSt.fallbackMs=_wtoi(v+12)*1000; } gSt.trackTick=now();
  st_cards_free(gSt.cards,gSt.nCards); gSt.nCards=0; st_cards_free(gSt.songs,gSt.nSongs); gSt.nSongs=0; sp_set(&gSt.spPos,0);
  if(!gTrack[0]){ if(gWall.mode==2) wall_cancel_search(); return; }
  wall_search_tick();
  StJob* j=calloc(1,sizeof *j); if(!j) return; j->gen=gSt.gen; st_wcpy(j->artist,256,gArtist); st_wcpy(j->track,256,gTrack);
  HANDLE h=CreateThread(0,0,st_job_thread,j,0,0); if(h) CloseHandle(h); else free(j);
}
static void wall_data(StRes* r){
  st_thumbs_reset();
  st_log("data kind=%d n=%d idx=%d gen=%ld/%ld",r->kind,r->n,r->idx,(long)r->gen,(long)gSt.gen);
  if(r->kind==6){ if(r->n==1&&r->list&&(!r->lyrics||!r->lyrics[0])) clip_found_url(r->gen,(WCHAR*)r->list); else clip_found(r->gen,r->lyrics); free(r->lyrics); free(r->list); free(r); return; }
  if(r->gen!=gSt.gen||!gWall.enabled){ if(r->art) GdipDisposeImage((GpImage*)r->art); if(r->list) st_cards_free(r->list,r->n); free(r->list); free(r->lyrics); free(r); return; }
  if(r->kind==1){ if(r->n) st_lyrics_plain(r->lyrics); else st_lyrics_parse(r->lyrics); gSt.lyricState=gSt.nLines?2:3; if(ws_is_on()) ws_lyrics(); }
  else if(r->kind==2){ st_cards_free(gSt.cards,gSt.nCards); gSt.nCards=r->n>ST_MAXCARD?ST_MAXCARD:r->n; memcpy(gSt.cards,r->list,sizeof(StCard)*(size_t)gSt.nCards);
    int c=gSt.nCards/2; if(gAlbum[0]) for(int i=0;i<gSt.nCards;i++) if(!_wcsicmp(gSt.cards[i].title,gAlbum)) c=i; sp_set(&gSt.spPos,(float)c); if(ws_is_on()) ws_albums(); }
  else if(r->kind==4){ st_cards_free(gSt.songs,gSt.nSongs); gSt.nSongs=r->n>ST_MAXSONG?ST_MAXSONG:r->n; memcpy(gSt.songs,r->list,sizeof(StCard)*(size_t)gSt.nSongs); if(ws_is_on()) ws_songs(); }
  else if(r->kind==3&&r->idx<gSt.nCards){ if(gSt.cards[r->idx].art) GdipDisposeImage((GpImage*)gSt.cards[r->idx].art); gSt.cards[r->idx].art=r->art; r->art=0; gSt.cards[r->idx].faceOk=0; }
  else if(r->kind==5&&r->idx<gSt.nSongs){ if(gSt.songs[r->idx].art) GdipDisposeImage((GpImage*)gSt.songs[r->idx].art); gSt.songs[r->idx].art=r->art; r->art=0; }
  if(r->art) GdipDisposeImage((GpImage*)r->art); free(r->list); free(r->lyrics); free(r);
}

/* ---------- scene helpers ---------- */
static ARGB st_a(ARGB c,float a){ a=c01(a)*((c>>24)&255); return (c&0xFFFFFF)|((ARGB)(BYTE)(a+0.5f)<<24); }
static ARGB st_acc(float a){ return st_a(gSt.accent,a); }
static ARGB st_mix(ARGB a,ARGB b,float t){ return lerpc(a,b,c01(t)); }
static int st_reg(int id,float x,float y,float w,float h){ if(gSt.nh<64){ StHit hh={id,x,y,w,h}; gSt.hits[gSt.nh++]=hh; } return gSt.hot==id; }
static float st_hv(int id){ return id>0&&id<64?gSt.hv[id]:0; }
static int st_ms(void){
  if(gMediaDurMs>0&&gMediaPosMs>=0){ double p=gMediaPosMs+(gPlaying?(double)(now()-gMediaPosTick):0); if(p>gMediaDurMs) p=gMediaDurMs; return (int)p; }
  return gSt.fallbackMs;
}
#include "clip_web.inc"
static void st_fonts(void){
  if(gSt.fc) return; GdipNewPrivateFontCollection(&gSt.fc);
  for(int id=410;id<=411&&gSt.fc;id++){ HRSRC res=FindResourceW(gInst,MAKEINTRESOURCEW(id),RT_RCDATA); if(!res) continue; HGLOBAL d=LoadResource(gInst,res); DWORD sz=SizeofResource(gInst,res); void* p=d?LockResource(d):0; if(p&&sz) GdipPrivateAddMemoryFont(gSt.fc,p,(INT)sz); }
  GpFontFamily* fam[4]={0}; INT found=0; if(gSt.fc) GdipGetFontCollectionFamilyList(gSt.fc,4,fam,&found);
  for(int i=0;i<found;i++){ WCHAR nm[LF_FACESIZE]=L""; GdipGetFamilyName(fam[i],nm,0); if(wcsstr(nm,L"Six")) gSt.famClock=fam[i]; else gSt.famLyric=fam[i]; }
  { GpFontFamily* bc=0; if(GdipCreateFontFamilyFromName(L"Bahnschrift SemiBold Condensed",0,&bc)==Ok&&bc) gSt.famClock=bc; else if(GdipCreateFontFamilyFromName(L"Bahnschrift Condensed",0,&bc)==Ok&&bc) gSt.famClock=bc; }
  if(!gSt.famClock&&GdipCreateFontFamilyFromName(L"Impact",0,&gSt.famClock)!=Ok) gSt.famClock=famUI;
  if(GdipCreateFontFamilyFromName(L"Cooper Black",0,&gSt.famLyricAlt)!=Ok&&GdipCreateFontFamilyFromName(L"Georgia",0,&gSt.famLyricAlt)!=Ok) gSt.famLyricAlt=famUI;
  if(!gSt.famLyric) gSt.famLyric=gSt.famLyricAlt;
  GdipCreateFont(gSt.famLyric,66,FontStyleRegular,UnitPixel,&gSt.fLyric); GdipCreateFont(gSt.famLyricAlt,62,FontStyleBold,UnitPixel,&gSt.fLyricAlt);
  if(!gSt.fLyric) gSt.fLyric=gSt.fLyricAlt;
}
/* background still: blurred cover (or the user's wallpaper, read-only) scaled to the scene */
static void st_still(void){
  int W=gSt.W,H=gSt.H; if(!gSt.still) gSt.still=malloc((size_t)W*H*4); if(!gSt.still||!gWall.vig) return;
  GpBitmap* src=gArt; int blur=1,sw=160,sh=90; GpBitmap* wp=0;
  if(!src){ WCHAR path[MAX_PATH]=L""; if(SystemParametersInfoW(SPI_GETDESKWALLPAPER,MAX_PATH,path,0)&&path[0]) GdipCreateBitmapFromFile(path,&wp); if(wp){ src=wp; blur=0; sw=640; sh=360; } }
  BYTE* px=calloc((size_t)sw*sh,4);
  if(px){ GpBitmap* tmp=0; GpGraphics* g=0;
    if(src&&GdipCreateBitmapFromScan0(sw,sh,sw*4,PixelFormat32bppPARGB,px,&tmp)==Ok&&GdipGetImageGraphicsContext((GpImage*)tmp,&g)==Ok){
      UINT iw=0,ih=0; GdipGetImageWidth((GpImage*)src,&iw); GdipGetImageHeight((GpImage*)src,&ih);
      if(iw&&ih){ float asp=(float)W/H, bw=(float)sw, bh=(float)sw/asp; if(bh>sh){ bh=(float)sh; bw=sh*asp; } float sc=fmaxf(bw/iw,bh/ih)*(blur?1.25f:1.0f), dw=iw*sc, dh=ih*sc;
        GdipSetInterpolationMode(g,InterpolationModeHighQualityBilinear); GdipDrawImageRectRect(g,(GpImage*)src,(sw-dw)/2,(sh-dh)/2,dw,dh,0,0,(REAL)iw,(REAL)ih,UnitPixel,NULL,NULL,NULL); GdipFlush(g,FlushIntentionSync); } }
    else for(int i=0;i<sw*sh;i++){ px[i*4]=30; px[i*4+1]=22; px[i*4+2]=26; px[i*4+3]=255; }
    if(g) GdipDeleteGraphics(g); if(tmp) GdipDisposeImage((GpImage*)tmp);
    if(blur&&src){ BYTE* t=malloc((size_t)sw*sh*4); if(t){ for(int pass=0;pass<3;pass++){
          for(int y=0;y<sh;y++) for(int x=0;x<sw;x++){ int s0=0,s1=0,s2=0; for(int k=-4;k<=4;k++){ int xx=x+k; if(xx<0)xx=0; if(xx>=sw)xx=sw-1; const BYTE* q=px+((size_t)y*sw+xx)*4; s0+=q[0]; s1+=q[1]; s2+=q[2]; } BYTE* d=t+((size_t)y*sw+x)*4; d[0]=(BYTE)(s0/9); d[1]=(BYTE)(s1/9); d[2]=(BYTE)(s2/9); }
          for(int y=0;y<sh;y++) for(int x=0;x<sw;x++){ int s0=0,s1=0,s2=0; for(int k=-4;k<=4;k++){ int yy=y+k; if(yy<0)yy=0; if(yy>=sh)yy=sh-1; const BYTE* q=t+((size_t)yy*sw+x)*4; s0+=q[0]; s1+=q[1]; s2+=q[2]; } BYTE* d=px+((size_t)y*sw+x)*4; d[0]=(BYTE)(s0/9); d[1]=(BYTE)(s1/9); d[2]=(BYTE)(s2/9); } }
        free(t); } }
    wall_scale_cover(px,sw,sh,sw*4,0,gSt.still,W,H,gWall.vig,blur?250:200); free(px); }
  if(wp) GdipDisposeImage((GpImage*)wp);
  gSt.stillSrc=gArt; gSt.stillArtId=gArtId; gSt.stillValid=1;
}
/* additive glow along the screen edges, pulsing with the output level */
static void st_glow(void){
  if(!gEdgeMode) return; int W=gSt.W,H=gSt.H; float p=gWallPeak; DWORD rgb=((DWORD)(int)gSt.accR<<16)|((DWORD)(int)gSt.accG<<8)|(DWORD)(int)gSt.accB; if(gEdgeMode==1) rgb=wall_rgb();
  int cr=(rgb>>16)&255,cg=(rgb>>8)&255,cb=rgb&255; float kpx=gSt.k;
  float sig=(10+11*gEdgeWidth+26*p)*kpx, base=0.42f+0.20f*gEdgePower+0.75f*p;
  int band=(int)(sig*4.2f); if(band>H/3) band=H/3; if(band<4) band=4;
  for(int e=0;e<2;e++){ /* top, bottom */
    for(int d=0;d<band;d++){ float I=base*(expf(-d/sig)*0.62f+(d<(int)(2.5f*kpx+1)?0.75f:0)); if(e) I*=1.18f; if(I<0.004f) break;
      int ar=(int)(cr*I),ag=(int)(cg*I),ab=(int)(cb*I); BYTE* row=gSt.bits+(size_t)(e?H-1-d:d)*W*4;
      for(int x=0;x<W;x++){ BYTE* q=row+x*4; int v=q[0]+ab; q[0]=(BYTE)(v>255?255:v); v=q[1]+ag; q[1]=(BYTE)(v>255?255:v); v=q[2]+ar; q[2]=(BYTE)(v>255?255:v); } } }
  float sg2=sig*0.55f; int band2=(int)(sg2*4); if(band2>W/6) band2=W/6;
  for(int e=0;e<2;e++) for(int d=0;d<band2;d++){ float I=base*0.55f*(expf(-d/sg2)*0.6f+(d<(int)(2*kpx+1)?0.6f:0)); if(I<0.004f) break; int ar=(int)(cr*I),ag=(int)(cg*I),ab=(int)(cb*I); int x=e?W-1-d:d;
      for(int y=0;y<H;y++){ BYTE* q=gSt.bits+((size_t)y*W+x)*4; int v=q[0]+ab; q[0]=(BYTE)(v>255?255:v); v=q[1]+ag; q[1]=(BYTE)(v>255?255:v); v=q[2]+ar; q[2]=(BYTE)(v>255?255:v); } }
}
/* perspective card: source (premultiplied BGRA) mapped onto a trapezoid with vertical left/right edges,
   rendered into the card's own premultiplied buffer (bbox origin wx,wy) */
static void st_warp(StCard* c,const BYTE* src,int sw,int sh,float xl,float xr,float yc,float hl,float hr,float alpha,float bright){
  c->ww=0; if(xr-xl<2||alpha<0.004f) return; int W=gSt.W,H=gSt.H;
  int x0=(int)floorf(xl), x1=(int)ceilf(xr); float hm=fmaxf(hl,hr); int y0=(int)floorf(yc-hm), y1=(int)ceilf(yc+hm);
  if(x0<0)x0=0; if(x1>W)x1=W; if(y0<0)y0=0; if(y1>H)y1=H; int bw=x1-x0, bh=y1-y0; if(bw<=0||bh<=0) return;
  size_t need=(size_t)bw*bh*4; if((size_t)c->wcap<need){ free(c->warp); c->warp=malloc(need); c->wcap=c->warp?(int)need:0; if(!c->warp) return; }
  memset(c->warp,0,need); c->wx=x0; c->wy=y0; c->ww=bw; c->wh=bh;
  int am=(int)(alpha*256), bm=(int)(alpha*bright*256);
  for(int x=x0;x<x1;x++){ float t=(x+0.5f-xl)/(xr-xl); if(t<0)t=0; if(t>1)t=1; float hw=hl+(hr-hl)*t; float u=(t*hr)/hw; float cvx=fminf(fminf(x+1-xl,xr-x),1.0f); if(cvx<=0) continue;
    float ya=yc-hw, yb=yc+hw; int ya0=(int)floorf(ya), yb1=(int)ceilf(yb); if(ya0<y0)ya0=y0; if(yb1>y1)yb1=y1;
    float fu=u*sw-0.5f; if(fu<0)fu=0; if(fu>sw-1)fu=(float)(sw-1); int ui=(int)fu, uw=(int)((fu-ui)*256), ui1=ui+1<sw?ui+1:ui; float dv=(float)sh/(yb-ya);
    for(int y=ya0;y<yb1;y++){ float cv=fminf(fminf(y+1-ya,yb-y),1.0f)*cvx; if(cv<=0) continue;
      float fv=(y+0.5f-ya)*dv-0.5f; if(fv<0)fv=0; if(fv>sh-1)fv=(float)(sh-1); int vi=(int)fv, vw=(int)((fv-vi)*256), vi1=vi+1<sh?vi+1:vi;
      const BYTE *a=src+((size_t)vi*sw+ui)*4,*b=src+((size_t)vi*sw+ui1)*4,*cc=src+((size_t)vi1*sw+ui)*4,*d=src+((size_t)vi1*sw+ui1)*4; int iu=256-uw, iv=256-vw;
      int sb=((a[0]*iu+b[0]*uw)*iv+(cc[0]*iu+d[0]*uw)*vw)>>16, sg=((a[1]*iu+b[1]*uw)*iv+(cc[1]*iu+d[1]*uw)*vw)>>16, sr=((a[2]*iu+b[2]*uw)*iv+(cc[2]*iu+d[2]*uw)*vw)>>16, sa=((a[3]*iu+b[3]*uw)*iv+(cc[3]*iu+d[3]*uw)*vw)>>16;
      int cvi=(int)(cv*256); int ka=(sa*am>>8)*cvi>>8, kc=bm*cvi>>8; BYTE* q=c->warp+((size_t)(y-y0)*bw+(x-x0))*4;
      int v=sb*kc>>8; q[0]=(BYTE)(v>255?255:v); v=sg*kc>>8; q[1]=(BYTE)(v>255?255:v); v=sr*kc>>8; q[2]=(BYTE)(v>255?255:v); q[3]=(BYTE)(ka>255?255:ka); } }
}
static void st_blend(const StCard* c){
  if(!c->ww||!c->warp) return; int W=gSt.W;
  for(int y=0;y<c->wh;y++){ const DWORD* s=(const DWORD*)(c->warp+(size_t)y*c->ww*4); DWORD* d=(DWORD*)(gSt.bits+((size_t)(c->wy+y)*W+c->wx)*4);
    for(int x=0;x<c->ww;x++){ DWORD sv=s[x]; unsigned a=sv>>24; if(!a&&!(sv&0xFFFFFF)) continue; unsigned ia=255-a; DWORD dv=d[x];
      unsigned rb=((dv&0x00FF00FFu)*ia>>8)&0x00FF00FFu, g=((dv&0x0000FF00u)*ia>>8)&0x0000FF00u; unsigned o0=(rb&0xFF)+(sv&0xFF), o1=((g>>8)&0xFF)+((sv>>8)&0xFF), o2=((rb>>16)&0xFF)+((sv>>16)&0xFF);
      d[x]=0xFF000000u|((o2>255?255:o2)<<16)|((o1>255?255:o1)<<8)|(o0>255?255:o0); } }
}
static void st_note_ph(float x,float y,float s,float r,float a){ fill_rr(x,y,s,s,r,st_a(0xFF34303A,a)); ic_note(x+s/2,y+s/2,s*0.46f,st_a(0xCCFFFFFF,a)); }
/* small pre-scaled copies for the list rows: drawing a 300 px cover with bicubic every frame is the slowest part */
typedef struct { GpBitmap* src; GpBitmap* th; int artId; } StThumb;
static StThumb gStTh[24]; static int gStThN;
static void st_thumbs_reset(void){ for(int i=0;i<gStThN;i++) if(gStTh[i].th) GdipDisposeImage((GpImage*)gStTh[i].th); gStThN=0; }
static GpBitmap* st_thumb(GpBitmap* b){
  for(int i=0;i<gStThN;i++) if(gStTh[i].src==b&&gStTh[i].artId==gArtId) return gStTh[i].th;
  int px=(int)(64*gSt.k*1.5f+0.5f); if(px<48)px=48; if(px>160)px=160; GpBitmap* t=0; GpGraphics* g=0;
  if(GdipCreateBitmapFromScan0(px,px,0,PixelFormat32bppPARGB,NULL,&t)!=Ok) return b;
  if(GdipGetImageGraphicsContext((GpImage*)t,&g)==Ok){ GdipSetInterpolationMode(g,InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g,PixelOffsetModeHalf); GdipDrawImageRectI(g,(GpImage*)b,0,0,px,px); GdipDeleteGraphics(g); }
  if(gStThN==24) st_thumbs_reset(); gStTh[gStThN].src=b; gStTh[gStThN].th=t; gStTh[gStThN].artId=gArtId; gStThN++; return t;
}
static void st_img(GpBitmap* b,float x,float y,float s,float r,float a){
  if(!b){ st_note_ph(x,y,s,r,a); return; }
  GpBitmap* t=s<120?st_thumb(b):b; GraphicsState st; GdipSaveGraphics(G,&st); GpPath* p=rr_path(x,y,s,s,r); GdipSetClipPath(G,p,CombineModeIntersect); GdipDeletePath(p);
  GdipSetInterpolationMode(G,InterpolationModeBilinear); UINT iw=0,ih=0; GdipGetImageWidth((GpImage*)t,&iw); GdipGetImageHeight((GpImage*)t,&ih);
  GpImageAttributes* ia=0; if(a<0.99f){ ColorMatrix cm={{{1,0,0,0,0},{0,1,0,0,0},{0,0,1,0,0},{0,0,0,a,0},{0,0,0,0,1}}}; GdipCreateImageAttributes(&ia); GdipSetImageAttributesColorMatrix(ia,ColorAdjustTypeDefault,TRUE,&cm,NULL,ColorMatrixFlagsDefault); }
  GdipDrawImageRectRect(G,(GpImage*)t,x,y,s,s,0,0,(REAL)iw,(REAL)ih,UnitPixel,ia,NULL,NULL); if(ia) GdipDisposeImageAttributes(ia); GdipRestoreGraphics(G,st);
}
/* card face (cover + title + year), rendered once at 2x and reused by the warp */
static void st_face(StCard* c){
  if(!c->facePx) c->facePx=calloc((size_t)ST_FW*ST_FH,4); if(!c->facePx) return; memset(c->facePx,0,(size_t)ST_FW*ST_FH*4);
  if(!c->face) GdipCreateBitmapFromScan0(ST_FW,ST_FH,ST_FW*4,PixelFormat32bppPARGB,c->facePx,&c->face); if(!c->face) return;
  GpGraphics* g=0; if(GdipGetImageGraphicsContext((GpImage*)c->face,&g)!=Ok) return;
  GdipSetSmoothingMode(g,SmoothingModeAntiAlias); GdipSetTextRenderingHint(g,TextRenderingHintAntiAlias); GdipSetPixelOffsetMode(g,PixelOffsetModeHalf); GdipScaleWorldTransform(g,2,2,MatrixOrderPrepend);
  GpGraphics* sv=G; float sa=gA; int sgl=gGlassActive; G=g; gA=1; gGlassActive=0;
  fill_rr(1,1,226,280,22,0xD2242428); { GpPath* p=rr_path(1,1,226,280,22); GpPointF a={0,0},b={0,282}; GpLineGradient* lg=0; if(GdipCreateLineBrush(&a,&b,0x30FFFFFF,0x06FFFFFF,WrapModeTileFlipXY,&lg)==Ok){ GdipFillPath(G,(GpBrush*)lg,p); GdipDeleteBrush((GpBrush*)lg); } GdipDeletePath(p); }
  st_img(c->art,11,11,206,15,1);
  txt(c->title,12,224,204,24,16,1,0xFFFFFFFF,1,1,1); txt(c->sub,12,247,204,20,13,0,0xB8FFFFFF,1,1,1);
  stroke_rr(1.5f,1.5f,225,279,22,0x66FFFFFF,1.4f);
  GdipFlush(g,FlushIntentionSync); G=sv; gA=sa; gGlassActive=sgl; GdipDeleteGraphics(g); c->faceOk=1;
}

/* ---------- drawing (design units: the scene is 1080 units tall) ---------- */
static void st_draw_clock(float a){
  SYSTEMTIME st; GetLocalTime(&st); float cx=gSt.X0+150, top=gSt.Y0+106;
  WCHAR date[64]=L""; GetDateFormatEx(UI_LOCALE[gUiLang%NUI],0,&st,gUiLang==2?L"M月d日 ddd":gUiLang==0?L"ddd MMM d":L"ddd, d MMM",date,64,NULL);
  txt(date,cx-170,gSt.Y0+80,340,26,17,1,st_a(st_mix(0xFFFFFFFF,gSt.accent,0.30f),0.92f*a),1,1,1);
  int minute=st.wHour*60+st.wMinute;
  if(!gSt.clockPath||gSt.clockMin!=minute){ if(gSt.clockPath){ GdipDeletePath(gSt.clockPath); gSt.clockPath=0; }
    WCHAR tb[32]=L""; if(!GetTimeFormatEx(LOCALE_NAME_USER_DEFAULT,TIME_NOSECONDS|TIME_NOTIMEMARKER,&st,NULL,tb,32)||!tb[0]) _snwprintf(tb,32,L"%d:%02d",st.wHour,st.wMinute);
    for(WCHAR* q=tb;*q;q++) if(*q==' '){ *q=0; break; }
    GpPath* p=0; GpStringFormat* f=0; GdipStringFormatGetGenericTypographic(&f); GpRectF lay={0,0,4000,2000};
    if(GdipCreatePath(FillModeWinding,&p)==Ok&&GdipAddPathString(p,tb,-1,gSt.famClock,FontStyleRegular,400,&lay,f)==Ok){ GpRectF bb={0}; GdipGetPathWorldBounds(p,&bb,NULL,NULL);
      if(bb.Width>1&&bb.Height>1){ float sy=212/bb.Height, sx=sy*0.62f; if(bb.Width*sx>240) sx=240/bb.Width; GpMatrix* m=0; GdipCreateMatrix2(sx,0,0,sy,-(bb.X+bb.Width/2)*sx,-bb.Y*sy,&m); if(m){ GdipTransformPath(p,m); GdipDeleteMatrix(m); } gSt.clockPath=p; p=0; } }
    if(p) GdipDeletePath(p); gSt.clockMin=minute; }
  if(gSt.clockPath){ GraphicsState gs; GdipSaveGraphics(G,&gs); GdipTranslateWorldTransform(G,cx,top,MatrixOrderPrepend);
    { GraphicsState sh; GdipSaveGraphics(G,&sh); GdipTranslateWorldTransform(G,0,4,MatrixOrderPrepend); GpSolidFill* b=0; if(GdipCreateSolidFill(st_a(0xFF000000,0.28f*a),&b)==Ok){ GdipFillPath(G,(GpBrush*)b,gSt.clockPath); GdipDeleteBrush((GpBrush*)b); } GdipRestoreGraphics(G,sh); }
    { GpPointF p0={0,0},p1={0,212}; GpLineGradient* lg=0; ARGB c0=st_a(st_mix(0xFFFFFFFF,gSt.accent,0.22f),0.95f*a), c1=st_a(st_mix(0xFFFFFFFF,gSt.accent,0.48f),0.90f*a);
      if(GdipCreateLineBrush(&p0,&p1,c0,c1,WrapModeTileFlipXY,&lg)==Ok){ GdipFillPath(G,(GpBrush*)lg,gSt.clockPath); GdipDeleteBrush((GpBrush*)lg); } }
    GdipRestoreGraphics(G,gs); }
}
static float gStTipX[64],gStTipY[64]; /* tooltip anchors */
typedef struct { const WCHAR* title; const WCHAR* sub; GpBitmap* art; } StRow;
static int st_rows(StRow* r,int cap){
  int n=0; if(gTrack[0]){ r[n].title=gTrack; r[n].sub=gArtist; r[n].art=gArt?gArt:(wall_current_history()?gWallHistory[0].art:0); n++; }
  for(int i=wall_current_history()?1:0;i<gWallHistoryN&&n<cap;i++){ r[n].title=gWallHistory[i].track; r[n].sub=gWallHistory[i].artist; r[n].art=gWallHistory[i].art; n++; }
  for(int i=0;i<gSt.nSongs&&n<cap;i++){ int dup=0; for(int k=0;k<n;k++) if(!_wcsicmp(r[k].title,gSt.songs[i].title)) dup=1; if(dup) continue; r[n].title=gSt.songs[i].title; r[n].sub=gSt.songs[i].sub; r[n].art=gSt.songs[i].art; n++; }
  return n;
}
static void st_eq(float cx,float cy,ARGB c){ double t=GetTickCount()/1000.0; for(int i=0;i<4;i++){ float lv=gPlaying?(float)(0.25+0.75*fabs(sin(t*(3.4+i*1.31)+i*1.7)))*(0.55f+0.45f*c01(gWallPeak*3)):0.22f; float hh=16*lv; fill_rr(cx-9+i*5,cy+8-hh,3,hh,1.5f,c); } }
static void st_draw_list(float a){
  if(a<0.01f) return; float x=gSt.X0, y=gSt.Y0; StRow r[8]; int n=st_rows(r,8);
  /* header */
  for(int i=0;i<4;i++){ GpBitmap* b=i<n?r[i].art:0; float cxx=x+(i%2)*24, cyy=y+326+(i/2)*24; if(b) st_img(b,cxx,cyy,22,5,a); else fill_rr(cxx,cyy,22,22,5,st_a(i%3==0?st_acc(0.75f):0xFF3A3640,a)); }
  const WCHAR* hd=WL("Continue Playing","Продолжить слушать","继续播放"); txt(hd,x+60,y+324,240,26,17.5f,1,st_a(0xFFFFFFFF,a),0,1,1);
  { float tw=txt_w(hd,17.5f,1), ax=x+60+tw+9, ay=y+338; line(ax-4,ay-2,ax,ay+2,st_a(0xD0FFFFFF,a),1.6f); line(ax,ay+2,ax+4,ay-2,st_a(0xD0FFFFFF,a),1.6f); }
  WCHAR sb[220]; if(n) _snwprintf(sb,220,WL("Songs like %ls","Похоже на %ls","类似 %ls 的歌曲"),r[0].title); else _snwprintf(sb,220,L"%ls",WL("Play something to begin","Включите музыку","播放音乐以开始")); sb[219]=0;
  txt(sb,x+60,y+349,196,20,13,0,st_a(0xB4FFFFFF,a),0,1,1);
  { gStTipX[13]=x+265; gStTipY[13]=y+359; int hot=st_reg(13,x+252,y+346,26,26); float h=st_hv(13); (void)hot; float cx=x+265,cy=y+359; if(h>0.01f) circle(cx,cy,13,st_a(0x26FFFFFF,a*h)); ARGB c=st_a(0xFFFFFFFF,a*(0.55f+0.45f*h)); arc(cx,cy,6.5f,-60,280,c,1.6f); line(cx+2.2f,cy-9.5f,cx+3.6f,cy-5.4f,c,1.6f); line(cx+3.6f,cy-5.4f,cx+7.6f,cy-6.6f,c,1.6f); }
  /* current track: glass card with an accent rim */
  if(n){ float cx=x-8, cy=y+384, cw=292, ch=92; st_reg(20,cx,cy,cw,ch); float h=st_hv(20);
    for(int k=3;k>=1;k--) stroke_rr(cx-k*1.6f,cy-k*1.6f,cw+k*3.2f,ch+k*3.2f,18+k*1.6f,st_acc(a*(0.10f+0.05f*gWallPeak*4)/k),2.2f);
    fill_rr(cx,cy,cw,ch,18,st_a(0x8C26242A,a)); { GpPath* p=rr_path(cx,cy,cw,ch,18); GpPointF p0={0,cy},p1={0,cy+ch}; GpLineGradient* lg=0; if(GdipCreateLineBrush(&p0,&p1,st_a(0x38FFFFFF,a*(1+0.5f*h)),st_a(0x08FFFFFF,a),WrapModeTileFlipXY,&lg)==Ok){ GdipFillPath(G,(GpBrush*)lg,p); GdipDeleteBrush((GpBrush*)lg); } GdipDeletePath(p); }
    stroke_rr(cx+0.8f,cy+0.8f,cw-1.6f,ch-1.6f,17.5f,st_mix(st_acc(a*0.95f),st_a(0xFFFFFFFF,a),0.42f),1.8f);
    st_img(r[0].art,cx+16,cy+19,54,9,a);
    txt(r[0].title,cx+84,cy+21,cw-84-44,24,16.5f,1,st_mix(st_acc(a),st_a(0xFFFFFFFF,a),0.08f),0,1,1);
    txt(r[0].sub,cx+84,cy+46,cw-84-44,22,14,0,st_a(0xEBFFFFFF,a),0,1,1);
    st_eq(cx+cw-26,cy+ch/2,st_acc(a)); }
  for(int i=1;i<n&&i<8;i++){ float ry=y+492+(i-1)*66; float f=a*(1.0f-(i-1)*0.115f); if(f<0.05f) break;
    st_reg(20+i,x-6,ry-6,288,58); float h=st_hv(20+i); if(h>0.01f) fill_rr(x-6,ry-6,288,58,12,st_a(0x1CFFFFFF,a*h));
    st_img(r[i].art,x+2,ry,46,8,f);
    txt(r[i].title,x+60,ry+1,220,22,15.5f,1,st_a(0xFFFFFFFF,f*0.96f),0,1,1); txt(r[i].sub,x+60,ry+24,220,20,12.5f,0,st_a(0xFFFFFFFF,f*0.58f),0,1,1); }
}
static int st_cyr(const WCHAR* s){ for(;*s;s++) if(*s>=0x250) return 1; return 0; }
typedef struct { int w0,nw; } StSpan;
static void st_lyric_block(int line,int a,int b,int ms,float alpha,int all,float cx,float cy){
  if(line<0||line>=gSt.nLines||alpha<0.01f) return; StLine* L=&gSt.lines[line]; int next=line+1<gSt.nLines?gSt.lines[line+1].ms:L->ms+L->nw*500+800;
  float dur=(float)(next-L->ms); float cap=L->nw*430.f+250; if(dur>cap) dur=cap; if(dur<200) dur=200;
  /* rows: one or two short words per row */
  StSpan rows[6]; int nr=0; for(int i=a;i<b&&nr<6;){ const WCHAR* w=gSt.words[L->w0+i]; int len=(int)wcslen(w); int take=1; if(i+1<b){ int l2=(int)wcslen(gSt.words[L->w0+i+1]); if(len+l2<=8&&len<=4) take=2; } rows[nr].w0=i; rows[nr].nw=take; nr++; i+=take; }
  float pitch=74, y0=cy-(nr-1)*pitch/2;
  GdipSetStringFormatFlags(gFmt,StringFormatFlagsNoWrap|StringFormatFlagsMeasureTrailingSpaces); GdipSetStringFormatAlign(gFmt,StringAlignmentNear); GdipSetStringFormatLineAlign(gFmt,StringAlignmentNear);
  ARGB fresh=st_mix(gSt.accent,0xFFFFFFFF,0.68f), deep=st_mix(gSt.accent,0xFFFF2A3C,0.25f);
  for(int r=0;r<nr;r++){ float ww[2]={0,0}, tot=0, gap=18; GpFont* fn[2];
    for(int k=0;k<rows[r].nw;k++){ const WCHAR* w=gSt.words[L->w0+rows[r].w0+k]; fn[k]=st_cyr(w)?gSt.fLyricAlt:gSt.fLyric; GpRectF lay={0,0,4000,200},bb={0}; GdipMeasureString(G,w,-1,fn[k],&lay,gFmt,&bb,0,0); ww[k]=bb.Width; tot+=bb.Width; }
    if(rows[r].nw==2) tot+=gap; float px=cx-tot/2;
    for(int k=0;k<rows[r].nw;k++){ int wi=rows[r].w0+k; const WCHAR* w=gSt.words[L->w0+wi]; float tw=L->ms+dur*((float)wi/(float)L->nw); float age=all?2000.f:(float)ms-tw;
      if(age>=0){ float t=age/1000.f; float wa=c01(age/110.f)*alpha; float sc=1.0f-0.24f*expf(-t*11)*cosf(t*17); float rot=((wi&1)?-1.0f:1.0f)*7.0f*expf(-t*7.5f)*cosf(t*9); float dy=14*expf(-t*12);
        ARGB col=st_a(st_mix(fresh,deep,(age-180)/820.f),wa); float wx=px+ww[k]/2, wy=y0+r*pitch+dy;
        GraphicsState gs; GdipSaveGraphics(G,&gs); GdipTranslateWorldTransform(G,wx,wy,MatrixOrderPrepend); GdipRotateWorldTransform(G,rot,MatrixOrderPrepend); GdipScaleWorldTransform(G,sc,sc,MatrixOrderPrepend);
        GpRectF rc={-ww[k]/2,-42,ww[k]+40,96}; GpSolidFill* sh=0; if(GdipCreateSolidFill(st_a(0x70000000,wa),&sh)==Ok){ GpRectF r2=rc; r2.Y+=3; GdipDrawString(G,w,-1,fn[k],&r2,gFmt,(GpBrush*)sh); GdipDeleteBrush((GpBrush*)sh); }
        GpSolidFill* br=0; if(GdipCreateSolidFill(col,&br)==Ok){ GdipDrawString(G,w,-1,fn[k],&rc,gFmt,(GpBrush*)br); GdipDeleteBrush((GpBrush*)br); }
        GdipRestoreGraphics(G,gs); }
      px+=ww[k]+gap; } }
}
static void st_draw_lyrics(float a,float cx,float cy){
  if(a<0.01f||gSt.lyricState!=2||!gSt.nLines) return; int ms=st_ms(); int li=-1; for(int i=0;i<gSt.nLines;i++){ if(gSt.lines[i].ms<=ms) li=i; else break; }
  int ca=0,cb=0;
  if(li>=0){ StLine* L=&gSt.lines[li]; int next=li+1<gSt.nLines?gSt.lines[li+1].ms:L->ms+L->nw*500+800; float dur=(float)(next-L->ms), cap=L->nw*430.f+250; if(dur>cap) dur=cap; if(dur<200) dur=200;
    if(ms>L->ms+dur+2600&&next-ms>600) li=-1; /* long instrumental gap: clear the stage */
    else { int cur=(int)(((float)(ms-L->ms)/dur)*L->nw); if(cur>=L->nw) cur=L->nw-1; if(cur<0) cur=0; int per=6; ca=(cur/per)*per; cb=ca+per; if(cb>L->nw) cb=L->nw; } }
  if(li!=gSt.chunkLine||ca!=gSt.chunkA){ gSt.prevLine=gSt.chunkLine; gSt.prevA=gSt.chunkA; gSt.prevB=gSt.chunkB; gSt.prevT=now(); gSt.chunkLine=li; gSt.chunkA=ca; gSt.chunkB=cb; }
  DWORD pt=now()-gSt.prevT; if(gSt.prevLine>=0&&pt<240) st_lyric_block(gSt.prevLine,gSt.prevA,gSt.prevB,ms,a*(1-pt/240.f),1,cx,cy-pt*0.06f);
  if(li>=0) st_lyric_block(li,ca,cb,ms,a,0,cx,cy);
}
static void st_cardgeo(float d,float spread,float* off,float* sc,float* wf,float* al,float* persp){
  float a=fabsf(d); static const float O[5]={0,0.80f,1.33f,1.70f,1.95f}, S2[5]={1,0.90f,0.77f,0.66f,0.58f}, WF[5]={1,0.70f,0.60f,0.54f,0.5f}, A[5]={1,1,0.74f,0.30f,0};
  if(a>4) a=4; int i=(int)a; float f=a-i; int j=i<4?i+1:4; float e=f*f*(3-2*f); if(i==0) e=f; /* linear near the centre keeps the hand-off smooth */
  *off=(O[i]+(O[j]-O[i])*f)*(d<0?-1:1)*spread; *sc=S2[i]+(S2[j]-S2[i])*f; *wf=1-(1-(WF[i]+(WF[j]-WF[i])*e))*c01(spread*1.2f); *al=(A[i]+(A[j]-A[i])*f)*(a<0.5f?1:c01(spread*1.5f-0.25f)); *persp=0.105f*c01(a)*spread;
}
static void st_draw_carousel(float car,float cx,float cy){
  if(car<0.01f) return; float k=gSt.k; int n=gSt.nCards; st_reg(15,cx-470,cy-170,940,340);
  float ca=c01(car*2.2f), ease=1-(1-c01(car))*(1-c01(car)), spread=c01((car-0.22f)/0.78f); spread=1-(1-spread)*(1-spread);
  if(!n){ GpGraphics* g=G; (void)g; const WCHAR* m=gTrack[0]?WL("Looking for albums…","Ищу альбомы…","正在查找专辑…"):WL("Play a track to see albums","Включите трек — появятся альбомы","播放歌曲以查看专辑"); txt(m,cx-300,cy-20,600,40,18,1,st_a(0xC8FFFFFF,ca),1,1,1); return; }
  GdipFlush(G,FlushIntentionSync);
  float pos=gSt.spPos.x; int c0=(int)floorf(pos+0.5f); float CW=228, CH=282;
  for(int i=0;i<8;i++) gSt.cardIdx[i]=-1;
  for(int pass=4;pass>=0;pass--) for(int side=0;side<2;side++){ if(!pass&&side) continue; int i=c0+(side?pass:-pass); if(i<0||i>=n) continue;
    float d=i-pos, off,sc,wf,al,pe; st_cardgeo(d,spread,&off,&sc,&wf,&al,&pe); if(al<0.01f) continue;
    StCard* c=&gSt.cards[i]; if(!c->faceOk){ st_face(c); c->ww=0; memset(c->wkey,0,sizeof c->wkey); } if(!c->facePx) continue;
    float s=sc*(0.86f+0.14f*ease), x=cx+off*CW, hw=CW*s*wf/2, hh=CH*s/2; float hl=hh, hr=hh; if(d<0) hl=hh*(1-pe); else hr=hh*(1-pe);
    float bright=1-0.26f*c01(fabsf(d)); float key[6]={(x-hw)*k,(x+hw)*k,cy*k,hl*k,hr*k,al*ca*bright+al*ca*7};
    int same=c->warp&&c->ww; for(int q=0;q<6&&same;q++) if(fabsf(key[q]-c->wkey[q])>0.05f) same=0;
    if(!same){ st_warp(c,c->facePx,ST_FW,ST_FH,key[0],key[1],key[2],key[3],key[4],al*ca,bright); memcpy(c->wkey,key,sizeof key); }
    st_blend(c);
    int slot=i-c0+3; if(slot>=0&&slot<7){ gSt.cardIdx[slot]=i; } }
  /* hit rectangles: nearest card last so it wins */
  for(int pass=3;pass>=0;pass--) for(int side=0;side<2;side++){ if(!pass&&side) continue; int i=c0+(side?pass:-pass); if(i<0||i>=n) continue; float d=i-pos, off,sc,wf,al,pe; st_cardgeo(d,spread,&off,&sc,&wf,&al,&pe); if(al<0.2f) continue; float hw=CW*sc*wf/2, hh=CH*sc/2; st_reg(40+(i-c0+3),cx+off*CW-hw,cy-hh,hw*2,hh*2); }
}
static void st_icon(int id,int kind,float cx,float cy,float a,int active){
  if(id>0&&id<64){ gStTipX[id]=cx; gStTipY[id]=cy; }
  st_reg(id,cx-18,cy-18,36,36); float h=st_hv(id), pr=id<64?gSt.press[id]:0; if(h>0.01f) circle(cx,cy,17,st_a(0x30FFFFFF,a*h));
  ARGB c=active?st_acc(a):st_a(0xFFFFFFFF,a*(0.80f+0.20f*h)); float s=1-0.12f*pr; GraphicsState gs; GdipSaveGraphics(G,&gs); GdipTranslateWorldTransform(G,cx,cy,MatrixOrderPrepend); GdipScaleWorldTransform(G,s,s,MatrixOrderPrepend);
  switch(kind){
    case 0: /* shuffle */ line(-8,-4,-3,-4,c,1.7f); line(-3,-4,3,4,c,1.7f); line(3,4,8,4,c,1.7f); line(-8,4,-3,4,c,1.7f); line(-3,4,-1,1,c,1.7f); line(1,-1,3,-4,c,1.7f); line(3,-4,8,-4,c,1.7f); line(5.5f,-6.5f,8,-4,c,1.7f); line(5.5f,-1.5f,8,-4,c,1.7f); line(5.5f,1.5f,8,4,c,1.7f); line(5.5f,6.5f,8,4,c,1.7f); break;
    case 1: ic_skip(2,0,17,c,0); break;
    case 2: if(gPlaying) ic_pause(0,0,19,c); else ic_play(1.5f,0,19,c); break;
    case 3: ic_skip(-2,0,17,c,1); break;
    case 4: /* repeat */ if(gRepeat==1){ circle(7,-7,4.2f,c); } line(-7,-4,6,-4,c,1.7f); arc(5,-0.5f,3.5f,-90,180,c,1.7f); line(6,3,-6,3,c,1.7f); arc(-5,-0.5f,3.5f,90,180,c,1.7f); line(3.5f,-6.5f,6,-4,c,1.7f); line(3.5f,-1.5f,6,-4,c,1.7f); line(-3.5f,0.5f,-6,3,c,1.7f); line(-3.5f,5.5f,-6,3,c,1.7f); break;
    case 5: circle(-6,0,1.7f,c); circle(0,0,1.7f,c); circle(6,0,1.7f,c); break;
    case 6: /* lyrics bubble */ stroke_rr(-8,-7,16,12.5f,3.5f,c,1.6f); line(-3,5.5f,-5,9,c,1.6f); line(-5,9,0.5f,5.5f,c,1.6f); circle(-3,-0.8f,1.3f,c); circle(3,-0.8f,1.3f,c); break;
    case 7: /* queue */ for(int i=-1;i<=1;i++){ circle(-7,i*5.0f,1.3f,c); line(-3,i*5.0f,8,i*5.0f,c,1.7f); } break;
    case 8: if(gMute) ic_speaker_mute(0,0,17,c); else { ic_speaker(-2,0,17,c); if(gVol>0.5f||gVol<0) arc(-0.3f,0,8.6f,-42,84,c,1.5f); } break;
    case 9: ic_search(0,0,17,c); break;
    case 10: ring(0,0,7,c,1.6f); circle(0,0,2.6f,c); break;
    case 11: /* settings gear */ ring(0,0,3,c,1.6f); for(int k=0;k<8;k++){ float an=k*0.785398f; line(cosf(an)*5.6f,sinf(an)*5.6f,cosf(an)*8.2f,sinf(an)*8.2f,c,2.2f); } ring(0,0,6,c,1.6f); break;
  }
  GdipRestoreGraphics(G,gs);
}
static void st_draw_player(float a,float car){
  if(a<0.01f) return; float bx=gSt.X0+268, bw=846, cy=gSt.Y0+912-120*car, sy=gSt.Y0+812-118*car;
  st_reg(14,bx-14,cy-52,bw+28,104); float h=st_hv(14);
  if(h>0.01f){ fill_rr(bx,cy-34,bw,68,34,st_a(0xA6121116,a*h)); stroke_rr(bx+0.5f,cy-33.5f,bw-1,67,33.5f,st_a(0x30FFFFFF,a*h),1); }
  st_icon(1,0,bx+34,cy,a,gShuffle==1); st_icon(2,1,bx+86,cy,a,0); st_icon(3,2,bx+138,cy,a,0); st_icon(4,3,bx+190,cy,a,0); st_icon(5,4,bx+242,cy,a,gRepeat>0);
  st_img(gArt?gArt:(wall_current_history()?gWallHistory[0].art:0),bx+280,cy-23,46,8,a);
  const WCHAR* t1=gTrack[0]?gTrack:WL("Nothing is playing","Ничего не играет","当前没有播放内容"); WCHAR t2[540]; if(gArtist[0]&&gAlbum[0]) _snwprintf(t2,540,L"%ls — %ls",gArtist,gAlbum); else _snwprintf(t2,540,L"%ls",gArtist[0]?gArtist:WL("Start music in any player","Включите музыку в любом плеере","在任意播放器中播放音乐")); t2[539]=0;
  txt(t1,bx+340,cy-25,352,22,15.5f,1,st_a(0xFFFFFFFF,a),0,1,1); txt(t2,bx+340,cy-3,352,20,13,0,st_a(0xC0FFFFFF,a),0,1,1);
  { float lx=bx+340, lw=356, ly=cy+23; if(gMediaDurMs>0) st_reg(16,lx-4,ly-9,lw+8,20); float hh=st_hv(16), th=2.6f+2.4f*hh; fill_rr(lx,ly+1.3f-th/2,lw,th,th/2,st_a(0x40FFFFFF,a)); float f=gMediaDurMs>0?c01((float)st_ms()/gMediaDurMs):0;
    if(f>0) fill_rr(lx,ly+1.3f-th/2,lw*f,th,th/2,st_a(0xF0FFFFFF,a)); if(hh>0.05f&&gMediaDurMs>0) circle(lx+lw*f,ly+1.3f,5*hh,st_a(0xFFFFFFFF,a));
    if(gMediaDurMs>0){ WCHAR tb[32]; int ms=st_ms(); _snwprintf(tb,32,L"%d:%02d",ms/60000,(ms/1000)%60); txt(tb,lx-56,ly-8,50,18,11,0,st_a(0x99FFFFFF,a*hh),2,1,1); _snwprintf(tb,32,L"%d:%02d",gMediaDurMs/60000,(gMediaDurMs/1000)%60); txt(tb,lx+lw+6,ly-8,50,18,11,0,st_a(0x99FFFFFF,a*hh),0,1,1); } }
  st_icon(6,5,bx+722,cy,a,0); st_icon(7,6,bx+760,cy,a,!(gSt.carousel||gSt.lyricState==3)); st_icon(8,7,bx+796,cy,a,!gSt.hideList); st_icon(9,8,bx+826,cy,a,gMute);
  st_icon(10,9,bx+bw-150,sy,a,0); st_icon(11,10,bx+bw-96,sy,a,gSt.zen); st_icon(12,11,bx+bw-42,sy,a,0);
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
}

/* ---------- cursor: polled for hover, a low-level hook only for clicks and the wheel ---------- */
static int st_on_desktop(POINT pt){
  HWND w=WindowFromPoint(pt); if(!w) return 0; if(w==gWall.window||(gWall.window&&IsChild(gWall.window,w))) return 1; if(gSt.preview) return 0;
  HWND root=GetAncestor(w,GA_ROOT); WCHAR c[64]=L""; GetClassNameW(root?root:w,c,64); return !wcscmp(c,L"Progman")||!wcscmp(c,L"WorkerW");
}
static int st_hit_screen(POINT pt){
  if(!gWall.enabled||gSt.covered||!st_on_desktop(pt)) return 0; float x=(pt.x-gSt.sx)/gSt.k, y=(pt.y-gSt.sy)/gSt.k; int id=0;
  EnterCriticalSection(&gSt.hcs); for(int i=gSt.npub-1;i>=0;i--){ StHit* h=&gSt.pub[i]; if(x>=h->x&&x<h->x+h->w&&y>=h->y&&y<h->y+h->h){ id=h->id; break; } } LeaveCriticalSection(&gSt.hcs); return id;
}
static LRESULT CALLBACK st_mouse(int code,WPARAM wp,LPARAM lp){
  if(code==HC_ACTION&&gWall.enabled&&ws_is_on()){ MSLLHOOKSTRUCT* m=(MSLLHOOKSTRUCT*)lp; int x=m->pt.x-gSt.sx, y=m->pt.y-gSt.sy;
    if(wp==WM_LBUTTONDOWN&&ws_hit(m->pt,0)){ gSt.downId=1; PostMessageW(gW,WM_WSIN,1,MAKELPARAM(x,y)); return 1; }
    if(wp==WM_LBUTTONUP&&gSt.downId){ gSt.downId=0; PostMessageW(gW,WM_WSIN,2,MAKELPARAM(x,y)); return 1; }
    if(wp==WM_LBUTTONDBLCLK&&ws_hit(m->pt,0)) return 1;
    if(wp==WM_MOUSEWHEEL&&ws_hit(m->pt,1)){ PostMessageW(gW,WM_WSIN,3|(((WPARAM)(WORD)(short)HIWORD(m->mouseData))<<8),MAKELPARAM(x,y)); return 1; }
    return CallNextHookEx(NULL,code,wp,lp); }
  if(code==HC_ACTION&&gWall.enabled&&gSt.hcsOk){ MSLLHOOKSTRUCT* m=(MSLLHOOKSTRUCT*)lp;
    if(wp==WM_LBUTTONDOWN){ int id=st_hit_screen(m->pt); if(id&&id!=14&&id!=15){ gSt.downId=id; PostMessageW(gW,WM_WALLCLICK,0x2000|id,0); return 1; } }
    else if(wp==WM_LBUTTONUP&&gSt.downId){ int id=st_hit_screen(m->pt), was=gSt.downId; gSt.downId=0; PostMessageW(gW,WM_WALLCLICK,id==was?id:0x3000,0); return 1; }
    else if(wp==WM_MOUSEWHEEL){ int id=st_hit_screen(m->pt); if(id==15||id==9||(id>=40&&id<48)){ PostMessageW(gW,WM_WALLCLICK,0x1000|id,(LPARAM)(short)HIWORD(m->mouseData)); return 1; } } }
  return CallNextHookEx(NULL,code,wp,lp);
}
static DWORD WINAPI st_hook_thread(void* p){ MSG m; PeekMessageW(&m,0,0,0,PM_NOREMOVE); gSt.hook=SetWindowsHookExW(WH_MOUSE_LL,st_mouse,gInst,0); while(GetMessageW(&m,0,0,0)>0){} if(gSt.hook){ UnhookWindowsHookEx(gSt.hook); gSt.hook=0; } return 0; }
static void st_open_search(const WCHAR* title,const WCHAR* artist){
  WCHAR q[420]; _snwprintf(q,420,L"%ls %ls",artist?artist:L"",title?title:L""); q[419]=0; char* u=to_u8(q); char* e=url_encode(u); free(u); WCHAR url[1400];
  if(gPlatform==PLATFORM_SPOTIFY){ _snwprintf(url,1400,L"spotify:search:%hs",e); url[1399]=0; if((INT_PTR)ShellExecuteW(NULL,L"open",url,NULL,NULL,SW_SHOWNORMAL)>32){ free(e); return; } }
  _snwprintf(url,1400,gPlatform==PLATFORM_YTMUSIC?L"https://music.youtube.com/search?q=%hs":gPlatform==PLATFORM_SOUNDCLOUD?L"https://soundcloud.com/search?q=%hs":L"https://open.spotify.com/search/%hs",e); url[1399]=0; free(e); platform_open(url);
}
static void wall_click(WPARAM wp,LPARAM lp){
  if(!gWall.enabled) return; int id=(int)(wp&0xFFF);
  if(wp&0x2000){ if(id<64) gSt.press[id]=1; return; }
  if(wp==0x3000) return;
  if(wp&0x1000){ int d=(int)(short)lp; if(id==9){ vol_nudge(d>0?0.04f:-0.04f); return; }
    if(gSt.nCards){ float t=gSt.spPos.t+(d>0?-1:1)*(float)((abs(d)+60)/120>0?(abs(d)+60)/120:1); gSt.spPos.t=clampf(t,0,(float)(gSt.nCards-1)); } return; }
  switch(id){
    case 1: media_send("SHUF"); if(gShuffle>=0) gShuffle=!gShuffle; break;
    case 2: platform_media(0); break; case 3: platform_media(1); break; case 4: platform_media(2); break;
    case 5: media_send("REP"); if(gRepeat>=0) gRepeat=(gRepeat+1)%3; break;
    case 6: platform_show_menu(gW); break;
    case 7: if(gSt.lyricState==3&&!gSt.carousel) break; gSt.carousel=!gSt.carousel; wall_save(); break;
    case 8: gSt.hideList=!gSt.hideList; wall_save(); break;
    case 9: vol_mute_toggle(); break;
    case 10: gSearchMusic=1; set_tab(T_SRCH); set_open(1); force_fg(); break;
    case 11: gSt.zen=!gSt.zen; break;
    case 12: set_tab(T_WALL); set_open(1); force_fg(); break;
    case 13: st_track_changed(); break;
    case 16: if(gMediaDurMs>0){ POINT pt; GetCursorPos(&pt); float x=(pt.x-gSt.sx)/gSt.k, lx=gSt.X0+268+340; float f=c01((x-lx)/356.f); int ms=(int)(f*gMediaDurMs); char c[48]; _snprintf(c,48,"SEEK %d",ms); media_send(c); gMediaPosMs=ms; gMediaPosTick=now(); gSt.fallbackMs=ms; } break;
    default:
      if(id>=20&&id<28){ StRow r[8]; int n=st_rows(r,8); if(id-20<n) st_open_search(r[id-20].title,r[id-20].sub); }
      else if(id>=40&&id<47){ int i=gSt.cardIdx[id-40]; if(i>=0&&i<gSt.nCards){ if(fabsf(gSt.spPos.t-i)<0.5f&&fabsf(gSt.spPos.x-i)<0.3f) st_open_search(gSt.cards[i].title,gArtist); else gSt.spPos.t=(float)i; } }
  }
}

#include "webstage.inc"
static int ws_is_on(void){ return gWs.on; }
/* ---------- frame ---------- */
static void st_frame(void){
  if(!gSt.bits||!gWall.window) return; DWORD t=now();
  if(t-gSt.coverChk>400){ gSt.coverChk=t; int cov=0; static int nocover=-1; if(nocover<0) nocover=gDev&&wcsstr(GetCommandLineW(),L"--stage-nocover"); if(!gSt.preview&&!nocover){ HWND f=GetForegroundWindow(); if(f&&f!=gW&&IsWindowVisible(f)&&!IsIconic(f)){ WCHAR c[64]=L""; GetClassNameW(f,c,64);
        if(wcscmp(c,L"Progman")&&wcscmp(c,L"WorkerW")&&wcscmp(c,L"Shell_TrayWnd")){ RECT r; MONITORINFO mi={sizeof mi}; if(GetWindowRect(f,&r)&&GetMonitorInfoW(MonitorFromWindow(f,MONITOR_DEFAULTTONEAREST),&mi)) cov=IsZoomed(f)||(r.left<=mi.rcWork.left&&r.top<=mi.rcWork.top&&r.right>=mi.rcWork.right&&r.bottom>=mi.rcWork.bottom); if(cov&&(mi.rcMonitor.left!=gSt.sx||mi.rcMonitor.top!=gSt.sy)) cov=0; } } }
    gSt.covered=cov; }
  LARGE_INTEGER q; QueryPerformanceCounter(&q); float dt=gSt.lastQ.QuadPart?(float)((double)(q.QuadPart-gSt.lastQ.QuadPart)/gQpf.QuadPart):0.016f; gSt.lastQ=q; if(dt>0.1f) dt=0.1f; if(dt<0.001f) dt=0.001f; gSt.dt=dt;
  if(gPlaying) gSt.fallbackMs+=(int)(dt*1000);
  { WCHAR key[520]; _snwprintf(key,519,L"%ls\x1F%ls",gArtist,gTrack); key[519]=0; if(wcscmp(key,gSt.key)){ wcscpy(gSt.key,key); st_track_changed(); } }
  wall_peak(); clip_sync();
  if(gSt.covered) return; /* a maximized window hides the desktop: nothing to draw */
  /* springs, hover */
  gSt.spCar.t=(gSt.carousel||gSt.lyricState==3)?1.0f:0.0f; gSt.spZen.t=gSt.zen?1.0f:0.0f; gSt.spList.t=gSt.hideList?1.0f:0.0f;
  int moving=sp_step(&gSt.spCar,dt,150,21,0.002f); moving|=sp_step(&gSt.spPos,dt,135,19,0.002f); moving|=sp_step(&gSt.spZen,dt,170,24,0.003f); moving|=sp_step(&gSt.spList,dt,170,24,0.003f);
  { POINT pt; GetCursorPos(&pt); gSt.hot=st_hit_screen(pt); float ka=1-expf(-dt*16), kp=1-expf(-dt*10); for(int i=1;i<64;i++){ float tg=gSt.hot==i?1.f:0.f; if(i==14&&gSt.hot&&gSt.hot<13) tg=1; if(fabsf(tg-gSt.hv[i])>0.004f){ gSt.hv[i]+=(tg-gSt.hv[i])*ka; moving=1; } else gSt.hv[i]=tg; if(gSt.press[i]>0.004f&&gSt.downId!=i){ gSt.press[i]-=gSt.press[i]*kp; moving=1; } } }
  if(!moving&&t-gSt.lastFrame<30) return; gSt.lastFrame=t;
  { DWORD rgb=gEdgeMode==2?(gEdgeColor&0xFFFFFF):wall_cover_color(); float ka=1-expf(-dt*4); gSt.accR+=(((rgb>>16)&255)-gSt.accR)*ka; gSt.accG+=(((rgb>>8)&255)-gSt.accG)*ka; gSt.accB+=((rgb&255)-gSt.accB)*ka; gSt.accent=0xFF000000|((DWORD)(int)gSt.accR<<16)|((DWORD)(int)gSt.accG<<8)|(DWORD)(int)gSt.accB; }
  LARGE_INTEGER tq0,tq1,tq2,tq3,tq4; QueryPerformanceCounter(&tq0);
  /* 1. background */
  size_t bytes=(size_t)gSt.W*gSt.H*4; int have=0;
  if(gWall.mode!=0){ EnterCriticalSection(&gWall.cs); if(gWall.frame){ memcpy(gSt.bits,gWall.frame,bytes); have=1; } LeaveCriticalSection(&gWall.cs); }
  if(!have){ if(!gSt.stillValid||gSt.stillSrc!=gArt||gSt.stillArtId!=gArtId) st_still(); if(gSt.still) memcpy(gSt.bits,gSt.still,bytes); else memset(gSt.bits,0,bytes); }
  QueryPerformanceCounter(&tq1); st_glow(); QueryPerformanceCounter(&tq2);
  /* 2. widgets */
  GpGraphics* sv=G; float sa=gA, sox=gOX, soy=gOY; int sgl=gGlassActive; G=gSt.g; gA=1; gOX=gOY=0; gGlassActive=0; gSt.nh=0;
  GdipResetWorldTransform(G); GdipScaleWorldTransform(G,gSt.k,gSt.k,MatrixOrderPrepend);
  float car=c01(gSt.spCar.x), zen=c01(gSt.spZen.x), ui=1-zen, bx=gSt.X0+268, mid=bx+423;
  LARGE_INTEGER u0,u1,u2,u3,u4,u5; QueryPerformanceCounter(&u0);
  st_draw_clock(1.0f); QueryPerformanceCounter(&u1);
  st_draw_list(ui*(1-c01(gSt.spList.x))); QueryPerformanceCounter(&u2);
  st_draw_lyrics(c01(1-car*1.7f),mid-14,gSt.Y0+540); QueryPerformanceCounter(&u3);
  st_draw_carousel(car*ui,mid,gSt.Y0+505); QueryPerformanceCounter(&u4);
  st_draw_player(ui,car); QueryPerformanceCounter(&u5);
  if(gDev){ static double b[5]; static int bn; b[0]+=st_qms(u0,u1); b[1]+=st_qms(u1,u2); b[2]+=st_qms(u2,u3); b[3]+=st_qms(u3,u4); b[4]+=st_qms(u4,u5); if(++bn>=60){ st_log("ui: clock=%.2f list=%.2f lyr=%.2f car=%.2f player=%.2f",b[0]/bn,b[1]/bn,b[2]/bn,b[3]/bn,b[4]/bn); memset(b,0,sizeof b); bn=0; } }
  if(zen>0.5f){ st_icon(11,10,bx+846-96,gSt.Y0+812-118*car,(zen-0.5f)*0.9f,1); }
  st_draw_tip();
  GdipFlush(G,FlushIntentionSync); G=sv; gA=sa; gOX=sox; gOY=soy; gGlassActive=sgl;
  EnterCriticalSection(&gSt.hcs); memcpy(gSt.pub,gSt.hits,sizeof(StHit)*(size_t)gSt.nh); gSt.npub=gSt.nh; LeaveCriticalSection(&gSt.hcs);
  QueryPerformanceCounter(&tq3);
  HDC dc=GetDC(gWall.window); if(dc){ BitBlt(dc,0,0,gSt.W,gSt.H,gSt.dc,0,0,SRCCOPY); ReleaseDC(gWall.window,dc); }
  QueryPerformanceCounter(&tq4);
  if(gDev){ static double a0,a1,a2,a3; static int fn; static DWORD lt; a0+=st_qms(tq0,tq1); a1+=st_qms(tq1,tq2); a2+=st_qms(tq2,tq3); a3+=st_qms(tq3,tq4); fn++;
    if(t-lt>=2000){ LONG dn=InterlockedExchange(&gStDecN,0), du=InterlockedExchange(&gStDecUs,0); st_log("fps=%.1f bg=%.2f glow=%.2f ui=%.2f blit=%.2f ms | decode-scale %.2f ms x%ld | moving=%d hot=%d",fn*1000.0/(t-lt),a0/fn,a1/fn,a2/fn,a3/fn,dn?du/1000.0/dn:0.0,(long)dn,moving,gSt.hot); a0=a1=a2=a3=0; fn=0; lt=t; } }
  if(gSt.preview){ /* test harness: --stage-dump "dir" [--stage-dump-ms N] writes frames as PNG */
    static WCHAR dir[MAX_PATH]; static int init,ms=1000,n; static DWORD last; static CLSID png;
    if(!init){ init=1; WCHAR* v=wcsstr(GetCommandLineW(),L"--stage-dump \""); if(v){ v+=14; WCHAR* e=wcschr(v,L'"'); if(e&&e-v<MAX_PATH-1){ memcpy(dir,v,(e-v)*sizeof(WCHAR)); dir[e-v]=0; } } WCHAR* m=wcsstr(GetCommandLineW(),L"--stage-dump-ms "); if(m) ms=_wtoi(m+16); if(ms<15) ms=15; if(!png_clsid(&png)) dir[0]=0; }
    if(dir[0]&&t-last>=(DWORD)ms&&n<2000){ last=t; WCHAR f[MAX_PATH+32]; _snwprintf(f,MAX_PATH+32,L"%ls\\f%04d.png",dir,n++); GdipSaveImageToFile((GpImage*)gSt.bmp,f,&png,NULL); } }
}
static void st_free(void){
  if(gSt.hookThread){ PostThreadMessageW(gSt.hookTid,WM_QUIT,0,0); WaitForSingleObject(gSt.hookThread,1500); CloseHandle(gSt.hookThread); gSt.hookThread=0; }
  InterlockedIncrement(&gSt.gen);
  if(gSt.g){ GdipDeleteGraphics(gSt.g); gSt.g=0; } if(gSt.bmp){ GdipDisposeImage((GpImage*)gSt.bmp); gSt.bmp=0; }
  if(gSt.dc){ if(gSt.old) SelectObject(gSt.dc,gSt.old); if(gSt.dib) DeleteObject(gSt.dib); DeleteDC(gSt.dc); gSt.dc=0; gSt.dib=0; gSt.old=0; gSt.bits=0; }
  free(gSt.still); gSt.still=0; gSt.stillValid=0; if(gSt.clockPath){ GdipDeletePath(gSt.clockPath); gSt.clockPath=0; }
  st_thumbs_reset(); st_lyrics_free(); st_cards_free(gSt.cards,gSt.nCards); gSt.nCards=0; st_cards_free(gSt.songs,gSt.nSongs); gSt.nSongs=0; gSt.key[0]=0; gSt.npub=0; gSt.hot=0; gSt.downId=0;
}
static LRESULT CALLBACK wall_proc(HWND h,UINT msg,WPARAM wp,LPARAM lp){
  switch(msg){
    case WM_ERASEBKGND: if(gWs.on){ RECT r; GetClientRect(h,&r); FillRect((HDC)wp,&r,(HBRUSH)GetStockObject(BLACK_BRUSH)); } return 1;
    case WM_TIMER: if(gWs.on) ws_tick(); else st_frame(); return 0;
    case WM_SIZE: if(gWs.ctl){ RECT r; GetClientRect(h,&r); ICoreWebView2Controller_put_Bounds(gWs.ctl,r); } return 0;
    case WM_PAINT: { PAINTSTRUCT ps; HDC dc=BeginPaint(h,&ps); if(gSt.dc&&!gWs.on) BitBlt(dc,0,0,gSt.W,gSt.H,gSt.dc,0,0,SRCCOPY); EndPaint(h,&ps); return 0; }
    case WM_SETTINGCHANGE: gSt.stillValid=0; return 0;
    case WM_CLOSE: if(gSt.preview){ PostMessageW(gW,WM_CLOSE,0,0); } return 0;
    case WM_DESTROY: KillTimer(h,1); if(gWs.on) ws_stop(); if(gWall.window==h){ gWall.window=NULL; gWall.enabled=0; wall_stop_decoder(); st_free(); } return 0;
  } return DefWindowProcW(h,msg,wp,lp);
}
static int wall_enable(void){
  if(gWall.enabled&&IsWindow(gWall.window)) return 1; wall_init(); gWallError=0; gWallStage=L"desktop discovery";
  gSt.preview=wcsstr(GetCommandLineW(),L"--stage-window")!=0; HWND host=gSt.preview?NULL:wall_host(); if(!host&&!gSt.preview) return 0;
  int web=ws_available(); /* web scene: a plain child window (WebView2 does not render inside layered windows) */
  WNDCLASSW wc={0}; wc.lpfnWndProc=wall_proc; wc.hInstance=gInst; wc.lpszClassName=L"NotchBarDesktopSkin"; wc.hCursor=LoadCursorW(NULL,IDC_ARROW); RegisterClassW(&wc);
  MONITORINFO mi={sizeof mi}; GetMonitorInfoW(MonitorFromPoint((POINT){0,0},MONITOR_DEFAULTTOPRIMARY),&mi); RECT mr=mi.rcMonitor; int w=mr.right-mr.left, h=mr.bottom-mr.top, x=0, y=0;
  if(gSt.preview){ w=1600; h=900; WCHAR* sz=wcsstr(GetCommandLineW(),L"--stage-size "); if(sz){ int a=_wtoi(sz+13); WCHAR* xx=wcschr(sz+13,L'x'); int b=xx?_wtoi(xx+1):0; if(a>=640&&b>=360){ w=a; h=b; } } x=mr.left+40; y=mr.top+40;
    gWall.window=CreateWindowExW(WS_EX_TOOLWINDOW,wc.lpszClassName,L"NotchBar Stage",WS_POPUP,x,y,w,h,NULL,NULL,gInst,NULL); gSt.sx=x; gSt.sy=y; }
  else { POINT p={mr.left,mr.top}; ScreenToClient(host,&p); x=p.x; y=p.y; gSt.sx=mr.left; gSt.sy=mr.top;
    DWORD ex=(gWallRaised&&!web)?(WS_EX_LAYERED|WS_EX_NOACTIVATE):WS_EX_NOACTIVATE;
    gWall.window=CreateWindowExW(ex,wc.lpszClassName,L"",WS_CHILD|WS_CLIPSIBLINGS|(web?WS_CLIPCHILDREN:0),x,y,w,h,host,NULL,gInst,NULL); }
  if(!gWall.window){ gWallStage=L"CreateWindowEx"; gWallError=GetLastError(); return 0; }
  if(!gSt.preview){
    if(gWallRaised&&!web&&!SetLayeredWindowAttributes(gWall.window,0,255,LWA_ALPHA)){ gWallStage=L"SetLayeredWindowAttributes"; gWallError=GetLastError(); DestroyWindow(gWall.window); gWall.window=NULL; return 0; }
    HWND after=gWallRaised?gWallShell:HWND_BOTTOM;
    if(!SetWindowPos(gWall.window,after,x,y,w,h,SWP_NOACTIVATE|SWP_SHOWWINDOW)){ gWallStage=L"SetWindowPos"; gWallError=GetLastError(); DestroyWindow(gWall.window); gWall.window=NULL; return 0; }
    if(gWallRaised&&gWallWorker) SetWindowPos(gWallWorker,HWND_BOTTOM,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE);
  } else ShowWindow(gWall.window,SW_SHOWNOACTIVATE);
  /* frame buffer */
  gSt.W=w; gSt.H=h; gSt.k=fminf(h/1080.0f,w/1500.0f); gSt.Wu=w/gSt.k; gSt.Hu=h/gSt.k; gSt.X0=gSt.Wu/2-560; gSt.Y0=(gSt.Hu-1080)/2;
  BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=w; bi.bmiHeader.biHeight=-h; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32; bi.bmiHeader.biCompression=BI_RGB;
  gSt.dc=CreateCompatibleDC(0); void* bits=0; gSt.dib=gSt.dc?CreateDIBSection(gSt.dc,&bi,DIB_RGB_COLORS,&bits,0,0):0;
  if(!gSt.dib||!bits){ gWallStage=L"CreateDIBSection"; gWallError=GetLastError(); DestroyWindow(gWall.window); gWall.window=NULL; st_free(); return 0; }
  gSt.bits=bits; gSt.old=SelectObject(gSt.dc,gSt.dib); memset(bits,0,(size_t)w*h*4);
  GdipCreateBitmapFromScan0(w,h,w*4,PixelFormat32bppPARGB,gSt.bits,&gSt.bmp); if(gSt.bmp) GdipGetImageGraphicsContext((GpImage*)gSt.bmp,&gSt.g);
  if(!gSt.g){ gWallStage=L"GDI+ surface"; DestroyWindow(gWall.window); gWall.window=NULL; st_free(); return 0; }
  GdipSetSmoothingMode(gSt.g,SmoothingModeAntiAlias); GdipSetTextRenderingHint(gSt.g,TextRenderingHintAntiAlias); GdipSetPixelOffsetMode(gSt.g,PixelOffsetModeHalf); GdipSetCompositingQuality(gSt.g,CompositingQualityHighSpeed);
  st_fonts(); wall_build_vig(w,h); gWall.outW=w; gWall.outH=h;
  if(!gSt.hcsOk){ InitializeCriticalSection(&gSt.hcs); gSt.hcsOk=1; }
  { HKEY k=open_key(); if(k){ gPlatform=platform_clamp((int)rd_dw(k,L"DesktopPlatform",0)); RegCloseKey(k); } }
  DWORD rgb=gEdgeMode==2?(gEdgeColor&0xFFFFFF):wall_cover_color(); gSt.accR=(float)((rgb>>16)&255); gSt.accG=(float)((rgb>>8)&255); gSt.accB=(float)(rgb&255); gSt.accent=0xFF000000|rgb;
  sp_set(&gSt.spCar,gSt.carousel?1.0f:0.0f); sp_set(&gSt.spZen,0); gSt.zen=0; sp_set(&gSt.spList,gSt.hideList?1.0f:0.0f); gSt.chunkLine=gSt.prevLine=-1; gSt.lastQ.QuadPart=0; gSt.covered=0; gSt.coverChk=0; gSt.lastFrame=0; gSt.clockMin=-1;
  gWall.enabled=1;
  gSt.hookThread=CreateThread(0,0,st_hook_thread,0,0,&gSt.hookTid);
  if(web&&!ws_start()){ gWs.failed=1; DestroyWindow(gWall.window); gWall.window=NULL; st_free(); return wall_enable(); }
  SetTimer(gWall.window,1,web?33:15,NULL); if(!web){ wall_start_decoder(); st_frame(); } return 1;
}
static void wall_disable(void){ if(gWs.on) ws_stop(); wall_cancel_search(); if(gMv.host) ShowWindow(gMv.host,SW_HIDE); wall_stop_decoder(); if(gAutoPath[0]){DeleteFileW(gAutoPath);gAutoPath[0]=0;} if(gWall.window) DestroyWindow(gWall.window); gWall.window=NULL; gWall.enabled=0; st_free(); }
static void wall_cleanup(void){ wall_disable(); clip_destroy(); wall_history_free(); free(gWall.vig); gWall.vig=0; if(gWallMeter){ gWallMeter->lpVtbl->Release(gWallMeter); gWallMeter=NULL; } if(gWall.initialized){ DeleteCriticalSection(&gWall.cs); gWall.initialized=0; } }
static void wall_choose(void){
  WCHAR path[MAX_PATH]=L""; OPENFILENAMEW of={0}; of.lStructSize=sizeof(of); of.hwndOwner=gW; of.lpstrFilter=L"Video (*.mp4;*.wmv;*.m4v;*.mov)\0*.mp4;*.wmv;*.m4v;*.mov\0All files (*.*)\0*.*\0\0"; of.lpstrFile=path; of.nMaxFile=MAX_PATH; of.Flags=OFN_FILEMUSTEXIST|OFN_PATHMUSTEXIST|OFN_NOCHANGEDIR;
  if(GetOpenFileNameW(&of)){ wall_cancel_search(); wall_stop_decoder(); if(gAutoPath[0]){DeleteFileW(gAutoPath);gAutoPath[0]=0;} wcsncpy(gWall.path,path,MAX_PATH-1); gWall.path[MAX_PATH-1]=0; gWall.mode=1; wall_save(); if(gWall.enabled) wall_start_decoder(); }
}
