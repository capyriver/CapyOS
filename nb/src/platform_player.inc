/* Player menu: which Windows media session to control, and which service opens clicked tracks. */
#include "platform_logic.h"
static int gPlatform=PLATFORM_SPOTIFY, gPlatformMenu;
static UINT wall_player_dpi(HWND h){typedef UINT (WINAPI *GetDpiFn)(HWND);GetDpiFn f=(GetDpiFn)GetProcAddress(GetModuleHandleW(L"user32.dll"),"GetDpiForWindow");UINT d=f?f(h):96;return d?d:96;}
static const WCHAR* platform_name(int p){static const WCHAR *n[]={L"Spotify",L"YouTube Music",L"SoundCloud"};return n[platform_clamp(p)];}
/* Simple Icons brand marks, embedded as high-resolution transparent PNGs. */
static GpBitmap *gPlatformIcons[PLATFORM_COUNT];static int gPlatformIconsLoaded;
static void platform_load_icons(void){
 if(gPlatformIconsLoaded)return;gPlatformIconsLoaded=1;
 for(int i=0;i<PLATFORM_COUNT;i++){HRSRC res=FindResourceW(gInst,MAKEINTRESOURCEW(401+i),RT_RCDATA);if(!res)continue;HGLOBAL data=LoadResource(gInst,res);DWORD size=SizeofResource(gInst,res);void *p=data?LockResource(data):NULL;if(!p||!size)continue;IStream *st=SHCreateMemStream(p,size);GpBitmap *src=NULL;if(st&&GdipCreateBitmapFromStream(st,&src)==Ok){GpBitmap *dst=NULL;if(GdipCreateBitmapFromScan0(192,192,0,PixelFormat32bppPARGB,NULL,&dst)==Ok){GpGraphics *g=NULL;if(GdipGetImageGraphicsContext((GpImage*)dst,&g)==Ok){GdipDrawImageRectI(g,(GpImage*)src,0,0,192,192);GdipDeleteGraphics(g);gPlatformIcons[i]=dst;}else GdipDisposeImage((GpImage*)dst);}GdipDisposeImage((GpImage*)src);}if(st)IStream_Release(st);}
}
static void platform_icon(GpGraphics *g,int p,float x,float y,float size){
 platform_load_icons();GpSolidFill *b=NULL;ARGB bg=p==PLATFORM_SPOTIFY?0xFF102D1A:p==PLATFORM_YTMUSIC?0xFFFF0033:0xFFFF5500;
 if(p==PLATFORM_SOUNDCLOUD)wall_round(g,x,y,size,size,size*.22f,bg,0);else if(GdipCreateSolidFill(bg,&b)==Ok){GdipFillEllipse(g,(GpBrush*)b,x,y,size,size);GdipDeleteBrush((GpBrush*)b);}
 if(gPlatformIcons[p]){float pad=p==PLATFORM_SOUNDCLOUD?size*.12f:0;GdipSetInterpolationMode(g,InterpolationModeHighQualityBicubic);GdipDrawImageRect(g,(GpImage*)gPlatformIcons[p],x+pad,y+pad,size-2*pad,size-2*pad);}
}
static void platform_open(const WCHAR *url){ if((INT_PTR)ShellExecuteW(NULL,L"open",url,NULL,NULL,SW_SHOWNORMAL)<=32) toast(WL("Could not open the link","Не удалось открыть ссылку","无法打开链接"),3); }
/* playback goes to the chosen Windows media session (any app: Spotify, YouTube Music tab or app, …) */
static void platform_media(int c){ music_cmd(c); }
static void platform_save(void){HKEY k=open_key();if(k){wr_dw(k,L"DesktopPlatform",gPlatform);RegCloseKey(k);}}
/* the service whose search opens when a track or album is clicked; follows the playing app automatically */
static void platform_auto(const WCHAR* source,const WCHAR* name){
  int p=-1; if(nb_contains_ci(source,L"spotify")||nb_contains_ci(name,L"spotify")) p=PLATFORM_SPOTIFY;
  else if(nb_contains_ci(source,L"cinhimbnkk")||nb_contains_ci(name,L"youtube music")||nb_contains_ci(name,L"youtube")) p=PLATFORM_YTMUSIC;
  else if(nb_contains_ci(source,L"soundcloud")||nb_contains_ci(name,L"soundcloud")) p=PLATFORM_SOUNDCLOUD;
  if(p>=0&&p!=gPlatform){ gPlatform=p; platform_save(); }
}
static void media_pick_send(const WCHAR* id){
  if(!id||!id[0]){ media_send("AUTO"); return; }
  char* u=to_u8(id); DWORD bl=0; CryptBinaryToStringA((BYTE*)u,(DWORD)strlen(u),CRYPT_STRING_BASE64|CRYPT_STRING_NOCRLF,NULL,&bl); char* b=malloc(bl+8);
  if(b&&CryptBinaryToStringA((BYTE*)u,(DWORD)strlen(u),CRYPT_STRING_BASE64|CRYPT_STRING_NOCRLF,b,&bl)){ char l[700]; _snprintf(l,700,"PICK %s",b); l[699]=0; media_send(l); } free(b); free(u);
}
#define PM_HDR1 3090
#define PM_AUTO 3100
#define PM_SESS0 3101
#define PM_HDR2 3119
#define PM_BASE 3120
static const WCHAR *platform_menu_label(int id){
  if(id==PM_HDR1) return WL("CONTROL PLAYER","УПРАВЛЯТЬ ПЛЕЕРОМ","控制播放器");
  if(id==PM_HDR2) return WL("OPEN CLICKED TRACKS IN","ОТКРЫВАТЬ ТРЕКИ В","点击曲目时打开");
  if(id==PM_AUTO) return WL("Automatic — what is playing now","Автоматически — что играет сейчас","自动 — 当前正在播放的");
  if(id>=PM_SESS0&&id<PM_SESS0+8) return gSessName[id-PM_SESS0];
  if(id>=PM_BASE&&id<PM_BASE+PLATFORM_COUNT) return platform_name(id-PM_BASE);
  return L"";
}
static int platform_menu_checked(int id){
  if(id==PM_AUTO) return !gMediaPick[0];
  if(id>=PM_SESS0&&id<PM_SESS0+8) return gMediaPick[0]&&!wcscmp(gMediaPick,gSessId[id-PM_SESS0]);
  if(id>=PM_BASE&&id<PM_BASE+PLATFORM_COUNT) return gPlatform==id-PM_BASE;
  return 0;
}
static void platform_menu_measure(MEASUREITEMSTRUCT *m,HWND h){ if(m->CtlType!=ODT_MENU)return; UINT dpi=wall_player_dpi(h); int id=(int)m->itemID;
  m->itemWidth=MulDiv(330,dpi,96); m->itemHeight=MulDiv(id==PM_HDR1||id==PM_HDR2?30:(id>=PM_BASE?46:40),dpi,96); }
static void platform_menu_draw(DRAWITEMSTRUCT *d,HWND h){
  if(d->CtlType!=ODT_MENU)return; float s=wall_player_dpi(h)/96.f; RECT r=d->rcItem; int id=(int)d->itemID; int hdr=id==PM_HDR1||id==PM_HDR2;
  HBRUSH bg=CreateSolidBrush((!hdr&&(d->itemState&ODS_SELECTED))?RGB(58,56,66):RGB(24,24,30)); FillRect(d->hDC,&r,bg); DeleteObject(bg);
  int live=id>=PM_SESS0&&id<PM_SESS0+8&&!wcscmp(gSessId[id-PM_SESS0],gSessCur);
  GpGraphics *g=NULL; if(GdipCreateFromHDC(d->hDC,&g)==Ok){ GdipSetSmoothingMode(g,SmoothingModeAntiAlias);
    if(id>=PM_BASE) platform_icon(g,id-PM_BASE,r.left+14*s,r.top+9*s,28*s);
    if(platform_menu_checked(id)){ GpSolidFill* b=0; if(GdipCreateSolidFill(0xFF000000|wall_cover_color(),&b)==Ok){ GdipFillEllipse(g,(GpBrush*)b,r.right-34*s,r.top+(r.bottom-r.top)/2.f-9*s,18*s,18*s); GdipDeleteBrush((GpBrush*)b); }
      GpPen* p=0; if(GdipCreatePen1(0xFFFFFFFF,2*s,UnitPixel,&p)==Ok){ float cx=r.right-25*s, cy=r.top+(r.bottom-r.top)/2.f; GdipSetPenStartCap(p,LineCapRound); GdipSetPenEndCap(p,LineCapRound); GdipDrawLine(g,p,cx-4*s,cy,cx-1*s,cy+3*s); GdipDrawLine(g,p,cx-1*s,cy+3*s,cx+4*s,cy-3*s); GdipDeletePen(p); } }
    if(live){ GpSolidFill* b=0; if(GdipCreateSolidFill(0xFF30D158,&b)==Ok){ GdipFillEllipse(g,(GpBrush*)b,r.left+16*s,r.top+(r.bottom-r.top)/2.f-4*s,8*s,8*s); GdipDeleteBrush((GpBrush*)b); } }
    GdipDeleteGraphics(g); }
  SetBkMode(d->hDC,TRANSPARENT); SetTextColor(d->hDC,hdr?RGB(142,142,154):RGB(245,242,244));
  HFONT f=CreateFontW(-(int)((hdr?11.5f:14)*s),0,0,0,hdr?FW_BOLD:FW_SEMIBOLD,FALSE,FALSE,FALSE,DEFAULT_CHARSET,0,0,CLEARTYPE_QUALITY,0,L"Segoe UI"); HGDIOBJ old=SelectObject(d->hDC,f);
  RECT t=r; t.left+=(int)((id>=PM_BASE?54:(id>=PM_SESS0&&id<PM_SESS0+8?32:16))*s); t.right-=(int)(42*s);
  DrawTextW(d->hDC,platform_menu_label(id),-1,&t,DT_LEFT|DT_VCENTER|DT_SINGLELINE|DT_END_ELLIPSIS|DT_NOPREFIX);
  SelectObject(d->hDC,old); DeleteObject(f);
}
static void platform_show_menu(HWND h){
  HMENU menu=CreatePopupMenu(); if(!menu) return;
  AppendMenuW(menu,MF_OWNERDRAW|MF_DISABLED,PM_HDR1,(LPCWSTR)(UINT_PTR)PM_HDR1);
  AppendMenuW(menu,MF_OWNERDRAW,PM_AUTO,(LPCWSTR)(UINT_PTR)PM_AUTO);
  for(int i=0;i<gSessN;i++) AppendMenuW(menu,MF_OWNERDRAW,PM_SESS0+i,(LPCWSTR)(UINT_PTR)(PM_SESS0+i));
  AppendMenuW(menu,MF_SEPARATOR,0,NULL);
  AppendMenuW(menu,MF_OWNERDRAW|MF_DISABLED,PM_HDR2,(LPCWSTR)(UINT_PTR)PM_HDR2);
  for(int i=0;i<PLATFORM_COUNT;i++) AppendMenuW(menu,MF_OWNERDRAW,PM_BASE+i,(LPCWSTR)(UINT_PTR)(PM_BASE+i));
  POINT cp; GetCursorPos(&cp); HWND prev=GetForegroundWindow(); gPlatformMenu=1; SetForegroundWindow(h);
  int cmd=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_LEFTALIGN|TPM_BOTTOMALIGN|TPM_RIGHTBUTTON,cp.x,cp.y-8,0,h,NULL);
  DestroyMenu(menu); gPlatformMenu=0; if(GetForegroundWindow()==h&&prev&&IsWindow(prev)) SetForegroundWindow(prev); PostMessageW(h,WM_NULL,0,0);
  if(cmd==PM_AUTO){ gMediaPick[0]=0; media_pick_send(NULL); toast(WL("Following whatever is playing","Слежу за тем, что играет","跟随当前播放"),0); }
  else if(cmd>=PM_SESS0&&cmd<PM_SESS0+gSessN){ wcsncpy(gMediaPick,gSessId[cmd-PM_SESS0],199); gMediaPick[199]=0; media_pick_send(gMediaPick); platform_auto(gMediaPick,gSessName[cmd-PM_SESS0]); WCHAR m[120]; _snwprintf(m,120,L"%ls: %ls",WL("Controlling","Управляю","正在控制"),gSessName[cmd-PM_SESS0]); m[119]=0; toast(m,0); }
  else if(cmd>=PM_BASE&&cmd<PM_BASE+PLATFORM_COUNT){ gPlatform=cmd-PM_BASE; platform_save(); }
}
