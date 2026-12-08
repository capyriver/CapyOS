/* ---------- system data ---------- */
static void kick(void);
static void redraw(void);
static void toast(const WCHAR* s,int kind){ free(gToastText); gToastText=wd(s); gToastKind=kind; gToastOn=1; gToastUntil=now()+2300; kick(); }
static void face_anim(void){ gFaceT0=now(); toast(UI(17),5); gToastUntil=now()+2700; }
static int detect_cam(void){ static const GUID g1={0xca3e7ab9,0xb4c3,0x4ae6,{0x82,0x51,0x57,0x9e,0xf9,0x33,0x89,0x0f}}, g2={0x6bdd1fc6,0x810f,0x11d0,{0xbe,0xc7,0x08,0x00,0x2b,0xe2,0x09,0x2f}}; const GUID* gs[2]={&g1,&g2};
  for(int k=0;k<2;k++){ HDEVINFO h=SetupDiGetClassDevsW(gs[k],0,0,DIGCF_PRESENT); if(h==INVALID_HANDLE_VALUE) continue; SP_DEVINFO_DATA d; d.cbSize=sizeof d; BOOL ok=SetupDiEnumDeviceInfo(h,0,&d); SetupDiDestroyDeviceInfoList(h); if(ok) return 1; } return 0; }

static GpBitmap* icon_bmp(HICON hi,BYTE** keep){
  ICONINFO ii; *keep=0; if(!hi||!GetIconInfo(hi,&ii)) return 0;
  GpBitmap* res=0;
  if(ii.hbmColor){
    BITMAP bm; GetObject(ii.hbmColor,sizeof bm,&bm); int w=bm.bmWidth,h=bm.bmHeight;
    if(w>0&&h>0&&w<=256&&h<=256){
      BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=w; bi.bmiHeader.biHeight=-h; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32; bi.bmiHeader.biCompression=BI_RGB;
      BYTE* px=calloc(w*h,4); HDC dc=GetDC(0);
      GetDIBits(dc,ii.hbmColor,0,h,px,&bi,DIB_RGB_COLORS);
      int hasA=0; for(int i=0;i<w*h;i++) if(px[i*4+3]){hasA=1;break;}
      if(!hasA&&ii.hbmMask){ BYTE* m=calloc(w*h,4); GetDIBits(dc,ii.hbmMask,0,h,m,&bi,DIB_RGB_COLORS); for(int i=0;i<w*h;i++) px[i*4+3]=m[i*4]?0:255; free(m); }
      for(int i=0;i<w*h;i++){ unsigned a=px[i*4+3]; px[i*4]=px[i*4]*a/255; px[i*4+1]=px[i*4+1]*a/255; px[i*4+2]=px[i*4+2]*a/255; }
      ReleaseDC(0,dc);
      if(GdipCreateBitmapFromScan0(w,h,w*4,PixelFormat32bppPARGB,px,&res)==Ok) *keep=px; else { free(px); res=0; }
    }
  }
  if(ii.hbmColor) DeleteObject(ii.hbmColor); if(ii.hbmMask) DeleteObject(ii.hbmMask);
  return res;
}
static void free_wins(void){ for(int i=0;i<gNWin;i++){ if(gWins[i].icon) GdipDisposeImage((GpImage*)gWins[i].icon); free(gWins[i].bits); } gNWin=0; }
static BOOL CALLBACK win_enum(HWND h,LPARAM l){
  if(gNWin>=64) return FALSE;
  if(h==gW||!IsWindowVisible(h)||GetWindow(h,GW_OWNER)) return TRUE;
  if(GetWindowLongW(h,GWL_EXSTYLE)&WS_EX_TOOLWINDOW) return TRUE;
  int cl=0; DwmGetWindowAttribute(h,DWMWA_CLOAKED,&cl,sizeof cl); if(cl) return TRUE;
  WinItem* w=&gWins[gNWin]; if(GetWindowTextW(h,w->title,160)<=0) return TRUE;
  WCHAR c[64]; GetClassNameW(h,c,64); if(!wcscmp(c,L"Progman")||!wcscmp(c,L"WorkerW")||!wcscmp(c,L"Shell_TrayWnd")) return TRUE;
  w->h=h; w->icon=0; w->bits=0;
  DWORD_PTR r=0; HICON hi=0; int own=0;
  if(SendMessageTimeoutW(h,WM_GETICON,ICON_BIG,0,SMTO_ABORTIFHUNG,30,&r)&&r) hi=(HICON)r;
  if(!hi) hi=(HICON)GetClassLongPtrW(h,GCLP_HICON);
  if(!hi&&SendMessageTimeoutW(h,WM_GETICON,ICON_SMALL2,0,SMTO_ABORTIFHUNG,30,&r)&&r) hi=(HICON)r;
  if(!hi){ DWORD pid=0; GetWindowThreadProcessId(h,&pid); HANDLE p=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid);
    if(p){ WCHAR path[MAX_PATH]; DWORD n=MAX_PATH; if(QueryFullProcessImageNameW(p,0,path,&n)){ HICON big=0; if(ExtractIconExW(path,0,&big,NULL,1)>0&&big){hi=big;own=1;} } CloseHandle(p); } }
  if(hi){ w->icon=icon_bmp(hi,&w->bits); if(own) DestroyIcon(hi); }
  gNWin++; return TRUE;
}
static void refresh_wins(void){ free_wins(); EnumWindows(win_enum,0); if(gScrollWin>(gNWin+3)/4-4) gScrollWin=0; }

/* ---------- Spotify + album art ---------- */
static int is_spotify(HWND h){
  DWORD pid=0; GetWindowThreadProcessId(h,&pid); HANDLE p=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid); if(!p) return 0;
  WCHAR path[MAX_PATH]; DWORD n=MAX_PATH; int r=0;
  if(QueryFullProcessImageNameW(p,0,path,&n)){ WCHAR* b=wcsrchr(path,L'\\'); b=b?b+1:path; r=!_wcsicmp(b,L"Spotify.exe"); }
  CloseHandle(p); return r;
}
static BOOL CALLBACK spot_enum(HWND h,LPARAM l){ WCHAR c[64]; GetClassNameW(h,c,64); if(wcsncmp(c,L"Chrome_WidgetWin",16)) return TRUE; if(GetWindowTextLengthW(h)<=0) return TRUE; if(is_spotify(h)){ gSpot=h; return FALSE; } return TRUE; }
typedef struct {int id; WCHAR q[600]; GpBitmap* bmp;} ArtJob;
static GpBitmap* art_from_url(const char* url){
  if(strncmp(url,"https://",8)) return 0; char u2[1024]; snprintf(u2,sizeof u2,"%s",url+8);
  char* sl=strchr(u2,'/'); if(!sl) return 0; *sl=0; WCHAR* host=from_u8(u2); *sl='/'; WCHAR* wp=from_u8(sl); DWORD len=0; char* img=http(host,wp,0,&len); free(host); free(wp);
  GpBitmap* out=0;
  if(img&&len){ IStream* st=SHCreateMemStream((BYTE*)img,len); GpBitmap* src=0;
    if(st&&GdipCreateBitmapFromStream(st,&src)==Ok){ GpBitmap* dst=0; GdipCreateBitmapFromScan0(300,300,0,PixelFormat32bppPARGB,NULL,&dst);
      if(dst){ GpGraphics* g; GdipGetImageGraphicsContext((GpImage*)dst,&g); GdipSetInterpolationMode(g,InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g,PixelOffsetModeHalf); GdipDrawImageRectI(g,(GpImage*)src,0,0,300,300); GdipDeleteGraphics(g); out=dst; }
      GdipDisposeImage((GpImage*)src); }
    if(st) IStream_Release(st); }
  free(img); return out;
}
static void json_get_url(const char* r,const char* key,char* out,int n){ out[0]=0; const char* a=strstr(r,key); if(!a) return; a+=strlen(key); int k=0; while(*a&&*a!='"'&&k<n-1){ if(*a=='\\'&&a[1]=='/'){ out[k++]='/'; a+=2; } else out[k++]=*a++; } out[k]=0; }
static GpBitmap* art_itunes(const WCHAR* q){
  char* u=to_u8(q); char* e=url_encode(u); free(u);
  WCHAR* path=malloc((strlen(e)+80)*2); _snwprintf(path,strlen(e)+80,L"/search?term=%hs&entity=song&limit=3",e); free(e);
  char* r=http(L"itunes.apple.com",path,0,0); free(path); if(!r) return 0;
  char url[1024]; json_get_url(r,"\"artworkUrl100\":\"",url,sizeof url); free(r); if(!url[0]) return 0;
  char* s=strstr(url,"100x100bb"); if(s) memcpy(s,"300x300bb",9);
  return art_from_url(url);
}
static GpBitmap* art_deezer(const WCHAR* q){
  char* u=to_u8(q); char* e=url_encode(u); free(u);
  WCHAR* path=malloc((strlen(e)+60)*2); _snwprintf(path,strlen(e)+60,L"/search?q=%hs&limit=3",e); free(e);
  char* r=http(L"api.deezer.com",path,0,0); free(path); if(!r) return 0;
  char url[1024]; json_get_url(r,"\"cover_medium\":\"",url,sizeof url); free(r); if(!url[0]) return 0;
  return art_from_url(url);
}
static void clean_title(const WCHAR* in,WCHAR* out,int n){ int k=0,depth=0; for(const WCHAR* p=in;*p&&k<n-1;p++){ if(*p=='('||*p=='['){ depth++; continue; } if(*p==')'||*p==']'){ if(depth) depth--; continue; } if(depth) continue; if(p[0]==' '&&p[1]=='-'&&p[2]==' ') break; out[k++]=*p; } while(k>0&&out[k-1]==' ') k--; out[k]=0; }
static DWORD WINAPI art_thread(void* p){
  ArtJob* j=p; WCHAR art[256]=L"",trk[256]=L"";
  WCHAR* sep=wcschr(j->q,L'\x1F'); if(sep){ int n=(int)(sep-j->q); if(n>255)n=255; memcpy(art,j->q,n*2); art[n]=0; wcsncpy(trk,sep+1,255); trk[255]=0; } else wcsncpy(trk,j->q,255);
  WCHAR ct[256]; nb_lookup_title(trk,art,ct,256); WCHAR ca[256]; { int k=0; for(const WCHAR* q=art;*q&&k<255;q++){ if(*q==','||(q[0]==' '&&q[1]=='&')) break; ca[k++]=*q; } ca[k]=0; }
  WCHAR q1[600],q2[600]; _snwprintf(q1,600,L"%ls %ls",art,trk); q1[599]=0; _snwprintf(q2,600,L"%ls %ls",ca,ct); q2[599]=0;
  GpBitmap* b=art_itunes(q1);
  if(!b&&wcscmp(q1,q2)) b=art_itunes(q2);
  if(!b) b=art_deezer(q2);
  if(!b&&ct[0]) b=art_itunes(ct);
  j->bmp=b; PostMessageW(gW,WM_ARTDONE,0,(LPARAM)j); return 0;
}
static void request_art_now(void){ ArtJob* j=calloc(1,sizeof *j); j->id=++gArtId; _snwprintf(j->q,600,L"%ls\x1F%ls",gArtist,gTrack); j->q[599]=0; HANDLE h=CreateThread(0,0,art_thread,j,0,0); if(h) CloseHandle(h); else free(j); }
static void request_art(void){
  WCHAR k[512]; _snwprintf(k,512,L"%ls\x1F%ls",gArtist,gTrack); k[511]=0;
  if(!wcscmp(k,gArtKey)) return; wcscpy(gArtKey,k);
  gArtTries=0; gArtRetryAt=0; request_art_now();
}
static int upd_spotify(void){
  static DWORD last;
  if(gSpot&&!IsWindow(gSpot)) gSpot=0;
  if(gSpot&&GetWindowTextLengthW(gSpot)<=0) gSpot=0;
  if(!gSpot&&(!last||now()-last>4000)){ last=now(); EnumWindows(spot_enum,0); }
  WCHAR t[256]=L""; if(gSpot) GetWindowTextW(gSpot,t,256);
  if(!wcscmp(t,gSpotTitle)) return 0;
  wcscpy(gSpotTitle,t);
  WCHAR* d=wcsstr(t,L" - ");
  if(gSpot&&d){ *d=0; int nw=wcscmp(gTrack,d+3)!=0 || wcscmp(gArtist,t)!=0; wcsncpy(gArtist,t,255); gArtist[255]=0; wcsncpy(gTrack,d+3,255); gTrack[255]=0; gPlaying=1;
    if(nw){ request_art(); if(!gOpen){ WCHAR m[300]; _snwprintf(m,300,L"%ls — %ls",gTrack,gArtist); m[299]=0; toast(m,1); } } }
  else { gPlaying=0; /* keep last cover while paused; only clear when player closed */ if(!gSpot){ gTrack[0]=gArtist[0]=0; gArtKey[0]=0; ++gArtId; gArtRetryAt=0; KillTimer(gW,13); if(gArt){ GdipDisposeImage((GpImage*)gArt); gArt=0; } } }
  return 1;
}
static void media_send(const char* l){ HANDLE h=gMediaIn; if(!h) return; char b[720]; int n=_snprintf(b,716,"%s\n",l); if(n<0) return; DWORD w=0; WriteFile(h,b,(DWORD)n,&w,NULL); }
static void music_cmd(int c){
  if(gMediaIn){ static const char* C[3]={"PREV","PLAY","NEXT"}; media_send(C[c]); if(c==1){ gPlaying=!gPlaying; } return; }
  static const int ac[3]={APPCOMMAND_MEDIA_PREVIOUSTRACK,APPCOMMAND_MEDIA_PLAY_PAUSE,APPCOMMAND_MEDIA_NEXTTRACK};
  static const WORD vk[3]={VK_MEDIA_PREV_TRACK,VK_MEDIA_PLAY_PAUSE,VK_MEDIA_NEXT_TRACK};
  if(gSpot&&IsWindow(gSpot)) PostMessageW(gSpot,WM_APPCOMMAND,0,MAKELPARAM(0,ac[c])); else tap(vk[c]);
  SetTimer(gW,6,350,0); SetTimer(gW,7,1200,0);
}

/* ---------- settings ---------- */
static HKEY open_key(void){ HKEY k=0; RegCreateKeyExW(HKEY_CURRENT_USER,gDev?L"Software\\NotchBarDev":L"Software\\NotchBar",0,0,0,KEY_ALL_ACCESS,0,&k,0); return k; }
static DWORD rd_dw(HKEY k,const WCHAR* n,DWORD def){ DWORD v,sz=4,t; if(k&&RegQueryValueExW(k,n,0,&t,(BYTE*)&v,&sz)==ERROR_SUCCESS&&t==REG_DWORD) return v; return def; }
static void wr_dw(HKEY k,const WCHAR* n,DWORD v){ if(k) RegSetValueExW(k,n,0,REG_DWORD,(BYTE*)&v,4); }
static void save_settings(void){ HKEY k=open_key(); wr_dw(k,L"Dock",gDock); wr_dw(k,L"Along",(DWORD)(int)gAlong); wr_dw(k,L"Lang",gLang); wr_dw(k,L"UILanguage",gUiLang); wr_dw(k,L"HideFS",optHideFS); wr_dw(k,L"ClipToast",optClipToast); wr_dw(k,L"RecQ",gRecQ); wr_dw(k,L"RecAudio",optRecAudio); wr_dw(k,L"RecCursor",optRecCursor); wr_dw(k,L"HideCap",optHideCap); wr_dw(k,L"Glass",gGlass); wr_dw(k,L"GlassTint",gGlassTint); wr_dw(k,L"FaceId",optFaceId); wr_dw(k,L"IslandMode",gIslandMode); wr_dw(k,L"AIService",gAiWhich); if(k) RegCloseKey(k); }
static void load_settings(void){ HKEY k=open_key(); gDock=rd_dw(k,L"Dock",0)%3; gAlong=(float)(int)rd_dw(k,L"Along",(DWORD)-99999); gLang=rd_dw(k,L"Lang",0)%NLANG; gUiLang=rd_dw(k,L"UILanguage",0)%NUI; optHideFS=rd_dw(k,L"HideFS",0); optClipToast=rd_dw(k,L"ClipToast",1); gRecQ=rd_dw(k,L"RecQ",1)%4; optRecAudio=rd_dw(k,L"RecAudio",1); optRecCursor=rd_dw(k,L"RecCursor",1); optHideCap=rd_dw(k,L"HideCap",0); gGlass=rd_dw(k,L"Glass",2)&3; gGlassTint=rd_dw(k,L"GlassTint",0)%4; optFaceId=rd_dw(k,L"FaceId",0)&1; gIslandMode=rd_dw(k,L"IslandMode",0)&1; gAiWhich=rd_dw(k,L"AIService",0)&1; if(k) RegCloseKey(k); }
static const WCHAR* RUNK=L"Software\\Microsoft\\Windows\\CurrentVersion\\Run";
static int autostart_get(void){ HKEY k; int r=0; if(RegOpenKeyExW(HKEY_CURRENT_USER,RUNK,0,KEY_READ,&k)==ERROR_SUCCESS){ r=RegQueryValueExW(k,L"NotchBar",0,0,0,0)==ERROR_SUCCESS; RegCloseKey(k);} return r; }
static void autostart_set(int on){ HKEY k; if(RegOpenKeyExW(HKEY_CURRENT_USER,RUNK,0,KEY_SET_VALUE,&k)!=ERROR_SUCCESS) return;
  if(on){ WCHAR p[MAX_PATH+24]; p[0]=L'"'; GetModuleFileNameW(0,p+1,MAX_PATH); wcscat(p,L"\" --autostart"); RegSetValueExW(k,L"NotchBar",0,REG_SZ,(BYTE*)p,(DWORD)(wcslen(p)+1)*2); }
  else RegDeleteValueW(k,L"NotchBar"); RegCloseKey(k); }
static void notes_path(WCHAR* p){ GetEnvironmentVariableW(L"APPDATA",p,MAX_PATH); wcscat(p,L"\\NotchBar"); CreateDirectoryW(p,0); wcscat(p,L"\\notes.txt"); }
static void notes_save(void){ if(!gNotesDirty) return; gNotesDirty=0; WCHAR p[MAX_PATH+40]; notes_path(p); HANDLE f=CreateFileW(p,GENERIC_WRITE,0,0,CREATE_ALWAYS,0,0); if(f==INVALID_HANDLE_VALUE) return; char* u=to_u8(edNote.b?edNote.b:L""); DWORD w; WriteFile(f,u,(DWORD)strlen(u),&w,0); CloseHandle(f); free(u); }
static void notes_load(void){ WCHAR p[MAX_PATH+40]; notes_path(p); HANDLE f=CreateFileW(p,GENERIC_READ,FILE_SHARE_READ,0,OPEN_EXISTING,0,0); if(f==INVALID_HANDLE_VALUE){ ed_set(&edNote,L""); return; }
  DWORD sz=GetFileSize(f,0); char* b=calloc(sz+1,1); DWORD r; ReadFile(f,b,sz,&r,0); CloseHandle(f); WCHAR* w=from_u8(b); ed_set(&edNote,w); free(w); free(b); }
static void rec_dir(void){ WCHAR v[MAX_PATH]; if(SHGetFolderPathW(0,CSIDL_MYVIDEO|CSIDL_FLAG_CREATE,0,0,v)!=S_OK){ GetEnvironmentVariableW(L"USERPROFILE",v,MAX_PATH); wcscat(v,L"\\Videos"); CreateDirectoryW(v,0); } _snwprintf(gRecDir,MAX_PATH,L"%ls\\NotchVideo",v); gRecDir[MAX_PATH-1]=0; CreateDirectoryW(gRecDir,0); }

/* ---------- clipboard history ---------- */
static void clip_free_item(ClipItem* it);
static void clip_sel_fix(void);
static void clip_hist_add(const WCHAR* s){
  if(!s||!*s) return;
  int n=wl(s); if(n>20000) n=20000;
  for(int i=0;i<gNClip;i++) if(!gClip[i].img&&!wcsncmp(gClip[i].t,s,n)&&wl(gClip[i].t)==n){ ClipItem it=gClip[i]; memmove(&gClip[1],&gClip[0],i*sizeof(ClipItem)); gClip[0]=it; gClip[0].tick=now(); return; }
  if(gNClip==30){ clip_free_item(&gClip[29]); gNClip--; clip_sel_fix(); }
  memmove(&gClip[1],&gClip[0],gNClip*sizeof(ClipItem)); memset(&gClip[0],0,sizeof(ClipItem)); gClip[0].t=wdn(s,n); gClip[0].tick=now(); gNClip++;
}
static void clip_hist_del(int i){ if(i<0||i>=gNClip) return; int s=gClip[i].sel; clip_free_item(&gClip[i]); memmove(&gClip[i],&gClip[i+1],(gNClip-i-1)*sizeof(ClipItem)); gNClip--; if(s) for(int k=0;k<gNClip;k++) if(gClip[k].sel>s) gClip[k].sel--; }
/* ---- multi-select in the clipboard tab: sel = 1..n is the pick order (= order of the photos in the chat album) ---- */
static int clip_nsel(void){ int n=0; for(int i=0;i<gNClip;i++) if(gClip[i].sel) n++; return n; }
static int clip_sel_max(void){ int m=0; for(int i=0;i<gNClip;i++) if(gClip[i].sel>m) m=gClip[i].sel; return m; }
static void clip_sel_fix(void){ int k=0; for(;;){ int b=-1; for(int i=0;i<gNClip;i++) if(gClip[i].sel>k&&(b<0||gClip[i].sel<gClip[b].sel)) b=i; if(b<0) break; gClip[b].sel=++k; } }
static void clip_sel_toggle(int i){ if(i<0||i>=gNClip) return; if(gClip[i].sel){ int s=gClip[i].sel; gClip[i].sel=0; for(int k=0;k<gNClip;k++) if(gClip[k].sel>s) gClip[k].sel--; } else gClip[i].sel=clip_sel_max()+1; }
static void clip_sel_none(void){ for(int k=0;k<gNClip;k++) gClip[k].sel=0; }
static void clip_sel_all(void){ int m=clip_sel_max(); for(int k=0;k<gNClip;k++) if(!gClip[k].sel) gClip[k].sel=++m; }
static void clip_sel_range(int i){ /* Shift: from the last picked entry up to i */
  if(i<0||i>=gNClip) return; int a=-1,m=0; for(int k=0;k<gNClip;k++) if(gClip[k].sel>m){ m=gClip[k].sel; a=k; }
  if(a<0){ clip_sel_toggle(i); return; } int d=i>a?1:-1; for(int k=a;k!=i;){ k+=d; if(!gClip[k].sel) gClip[k].sel=++m; } }
static int clip_sel_list(int* idx){ int n=0; for(int k=0;k<gNClip;k++) if(gClip[k].sel){ int j=n++; while(j>0&&gClip[idx[j-1]].sel>gClip[k].sel){ idx[j]=idx[j-1]; j--; } idx[j]=k; } return n; }
static void clip_del_sel(void){ for(int k=gNClip-1;k>=0;k--) if(gClip[k].sel) clip_hist_del(k); clip_sel_fix(); { int mx=gNClip>6?gNClip-6:0; if(gScrollClip>mx) gScrollClip=mx; } }

/* ---------- translate + spelling workers ---------- */
typedef struct {int id; WCHAR* text; char tl[8]; WCHAR* out; WCHAR lang[16]; int nf;} TrJob;
static DWORD WINAPI tr_thread(void* p){ TrJob* j=p; InterlockedExchange(&gHttpLastCode,0); j->out=translate_sync(j->text,j->tl,j->lang); if(!j->out) j->nf=(int)gHttpLastCode; PostMessageW(gW,WM_TRDONE,0,(LPARAM)j); return 0; }
static DWORD WINAPI sp_thread(void* p){ TrJob* j=p; j->out=full_fix(j->text,&j->nf,(const volatile int*)&gSpId,j->id); PostMessageW(gW,WM_SPDONE,0,(LPARAM)j); return 0; }
static void start_spell(void){
  free(gSpFix); gSpFix=0; gSpN=0; gSpChecked=0;
  if(!edTr.n){ gSpLoading=0; return; }
  TrJob* j=calloc(1,sizeof *j); j->id=++gSpId; j->text=wd(edTr.b); gSpLoading=1;
  HANDLE h=CreateThread(0,0,sp_thread,j,0,0); if(h) CloseHandle(h);
}
static void start_translate(void){
  if(!edTr.n){ free(gTrOut); gTrOut=0; gTrLoading=0; gTrLang[0]=0; free(gSpFix); gSpFix=0; gSpChecked=0; redraw(); return; }
  TrJob* j=calloc(1,sizeof *j); j->id=++gTrId; j->text=wd(edTr.b);
  if(gLang==0) strcpy(j->tl,cyr_ratio_pct(edTr.b)>50?"en":"ru"); else strcpy(j->tl,LANGC[gLang]);
  gTrLoading=1; HANDLE h=CreateThread(0,0,tr_thread,j,0,0); if(h) CloseHandle(h);
  start_spell(); kick();
}

static DWORD WINAPI inplace_thread(void* p){
  int op=(int)(INT_PTR)p;
  wait_mods();
  gIgnoreUntil=now()+3000;
  WCHAR* old=clip_get();
  WCHAR* sel=copy_wait();
  if(!sel||!*sel){ post_toast(UI(18),3); free(sel); if(old){clip_set(old);free(old);} gIgnoreUntil=now()+500; return 0; }
  if(op==OP_TR){ if(old){ clip_set(old); free(old);} gIgnoreUntil=now()+500; PostMessageW(gW,WM_SHOWTR,0,(LPARAM)sel); return 0; }
  int nf=0; WCHAR* res=full_fix(sel,&nf,0,0);
  if(!res) post_toast(UI(19),3);
  else { WCHAR m[64]; if(nf) _snwprintf(m,64,UI(20),nf); else wcscpy(m,UI(21)); post_toast(m,0);
    if(nf){ clip_set(res); Sleep(30); combo(VK_CONTROL,0,'V'); Sleep(250); } }
  if(old){ clip_set(old); free(old); }
  free(res); free(sel); gIgnoreUntil=now()+600; return 0;
}
static void run_inplace(int op){ HANDLE h=CreateThread(0,0,inplace_thread,(void*)(INT_PTR)op,0,0); if(h) CloseHandle(h); }
static void force_fg(void){
  HWND fg=GetForegroundWindow(); DWORD a=GetWindowThreadProcessId(fg,0),b=GetCurrentThreadId();
  if(fg!=gW&&a!=b){ AttachThreadInput(a,b,TRUE); SetForegroundWindow(gW); SetFocus(gW); AttachThreadInput(a,b,FALSE); } else SetForegroundWindow(gW);
}
static void sys_action(int i){
  switch(i){
    case 0: combo(VK_LWIN,VK_SHIFT,'S'); break;
    case 1: LockWorkStation(); break;
    case 2: PostMessageW(HWND_BROADCAST,WM_SYSCOMMAND,SC_MONITORPOWER,2); break;
    case 3: combo(VK_LWIN,0,'D'); break;
    case 4: ShellExecuteW(0,L"open",L"taskmgr.exe",0,0,SW_SHOW); break;
    case 5: ShellExecuteW(0,L"open",L"explorer.exe",0,0,SW_SHOW); break;
    case 6: ShellExecuteW(0,L"open",L"ms-settings:",0,0,SW_SHOW); break;
    case 7: ShellExecuteW(0,L"open",L"ms-settings:nightlight",0,0,SW_SHOW); break;
    case 8: SHEmptyRecycleBinW(gW,NULL,0); break;
  }
}
