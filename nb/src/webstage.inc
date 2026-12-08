/* Web desktop scene: the whole scene (video, 3D UI, lyrics, effects) is an HTML page (src/stage/stage.js)
   rendered by WebView2 inside the desktop layer, so video plays natively on the GPU at the screen's refresh rate.
   NotchBar.exe only supplies data, forwards the desktop mouse and executes the page's actions.
   Falls back to the GDI scene when WebView2 is not available. */
static const GUID NB_IID_ICoreWebView2_3={0xA0D6DF20,0x3B92,0x416D,{0xAA,0x0C,0x43,0x7A,0x9C,0x72,0x78,0x57}};
static struct { int on, failed, ready, nrect; ICoreWebView2Controller* ctl; ICoreWebView2* wv; ICoreWebView2Environment* env; LONG blocked;
  RECT rect[96]; RECT wheel; CRITICAL_SECTION cs; int csOk; int lastX,lastY; DWORD lastState,lastPk,coverChk,dumpAt; int dumpN;
  WCHAR sig[1400]; GpBitmap* artSent; int artIdSent; float pkSent; int visSent; WCHAR fileUrl[400]; DWORD showAt; } gWs;

/* ---------- small JSON builder ---------- */
typedef struct { WCHAR* b; size_t n,cap; } JB;
static void jb_s(JB* j,const WCHAR* s){ size_t l=wcslen(s); if(j->n+l+1>j->cap){ size_t c=(j->cap+l+1)*2; WCHAR* nb=realloc(j->b,c*sizeof(WCHAR)); if(!nb) return; j->b=nb; j->cap=c; } memcpy(j->b+j->n,s,l*sizeof(WCHAR)); j->n+=l; j->b[j->n]=0; }
static void jb_q(JB* j,const WCHAR* s){ WCHAR t[8]; jb_s(j,L"\""); for(;s&&*s;s++){ WCHAR c=*s; if(c==L'"') jb_s(j,L"\\\""); else if(c==L'\\') jb_s(j,L"\\\\"); else if(c<32){ _snwprintf(t,8,L"\\u%04x",c); t[7]=0; jb_s(j,t); } else { t[0]=c; t[1]=0; jb_s(j,t); } } jb_s(j,L"\""); }
static void jb_i(JB* j,long long v){ WCHAR t[32]; _snwprintf(t,32,L"%lld",v); t[31]=0; jb_s(j,t); }
static void ws_post(JB* j){ if(gWs.wv&&gWs.ready&&j->b) ICoreWebView2_PostWebMessageAsJson(gWs.wv,j->b); free(j->b); j->b=NULL; j->n=j->cap=0; }

/* current cover as a data: URL (PNG) */
static WCHAR* ws_art_url(void){
  if(!gArt) return wd(L""); CLSID png; if(!png_clsid(&png)) return wd(L"");
  IStream* st=NULL; if(FAILED(CreateStreamOnHGlobal(NULL,TRUE,&st))) return wd(L"");
  WCHAR* out=NULL;
  if(GdipSaveImageToStream((GpImage*)gArt,st,&png,NULL)==Ok){ HGLOBAL hg=NULL; GetHGlobalFromStream(st,&hg); SIZE_T sz=GlobalSize(hg); STATSTG ss; if(SUCCEEDED(IStream_Stat(st,&ss,STATFLAG_NONAME))) sz=(SIZE_T)ss.cbSize.QuadPart;
    BYTE* p=(BYTE*)GlobalLock(hg); DWORD n=0; if(p&&CryptBinaryToStringW(p,(DWORD)sz,CRYPT_STRING_BASE64|CRYPT_STRING_NOCRLF,NULL,&n)){ out=malloc((n+32)*sizeof(WCHAR)); if(out){ wcscpy(out,L"data:image/png;base64,"); CryptBinaryToStringW(p,(DWORD)sz,CRYPT_STRING_BASE64|CRYPT_STRING_NOCRLF,out+22,&n); } }
    if(p) GlobalUnlock(hg); }
  IStream_Release(st); return out?out:wd(L"");
}
static const WCHAR* svc_now(void); static void svc_running(WCHAR* out,int n); static const WCHAR* svc_key(const WCHAR* id); static int spa_connected(void); static int spa_state(void);
static void ws_state(int force){
  if(!gWs.ready) return;
  DWORD acc=wall_cover_color(); if(gEdgeMode==2) acc=gEdgeColor&0xFFFFFF; else if(gEdgeMode==1) acc=wall_rgb();
  /* the date comes from Windows: the page's own locale data lacks some languages (Kazakh, Uzbek...) */
  WCHAR date[64]=L""; { SYSTEMTIME st; GetLocalTime(&st); GetDateFormatEx(UI_LOCALE[gUiLang%NUI],0,&st,gUiLang==2?L"M月d日 ddd":gUiLang==0?L"ddd, MMM d":L"ddd, d MMM",date,64,NULL); }
  WCHAR sig[1400]; _snwprintf(sig,1400,L"%ls|%ls|%ls|%d|%d|%d|%d|%d|%06lx|%d|%d|%d|%d|%ls|%ls|%ls|%d",gTrack,gArtist,gAlbum,gPlaying,gMediaDurMs,gShuffle,gRepeat,gMute,(unsigned long)acc,gWall.mode,gUiLang,gSt.carousel,gSt.hideList,gWs.fileUrl,date,gSessCur,gSessN); sig[1399]=0;
  int artChanged=gWs.artSent!=gArt||gWs.artIdSent!=gArtId;
  if(!force&&!artChanged&&!wcscmp(sig,gWs.sig)&&now()-gWs.lastState<1000) return;
  wcscpy(gWs.sig,sig); gWs.lastState=now();
  JB j={0}; WCHAR acs[16]; _snwprintf(acs,16,L"#%06lx",(unsigned long)acc);
  jb_s(&j,L"{\"type\":\"state\",\"track\":"); jb_q(&j,gTrack); jb_s(&j,L",\"artist\":"); jb_q(&j,gArtist); jb_s(&j,L",\"album\":"); jb_q(&j,gAlbum);
  jb_s(&j,L",\"playing\":"); jb_s(&j,gPlaying?L"true":L"false"); jb_s(&j,L",\"pos\":"); jb_i(&j,st_ms()); jb_s(&j,L",\"dur\":"); jb_i(&j,gMediaDurMs);
  jb_s(&j,L",\"shuffle\":"); jb_i(&j,gShuffle); jb_s(&j,L",\"repeat\":"); jb_i(&j,gRepeat); jb_s(&j,L",\"mute\":"); jb_i(&j,gMute);
  jb_s(&j,L",\"accent\":"); jb_q(&j,acs); jb_s(&j,L",\"mode\":"); jb_i(&j,gWall.mode); jb_s(&j,L",\"file\":"); jb_q(&j,gWs.fileUrl);
  jb_s(&j,L",\"date\":"); jb_q(&j,date);
  { WCHAR run[64]; svc_running(run,64); jb_s(&j,L",\"svc\":"); jb_q(&j,svc_now()); jb_s(&j,L",\"svcs\":"); jb_q(&j,run);
    int pk=-1; jb_s(&j,L",\"sessions\":["); for(int i=0;i<gSessN&&i<8;i++){ if(i) jb_s(&j,L","); jb_s(&j,L"["); jb_q(&j,gSessName[i]); jb_s(&j,L","); jb_q(&j,svc_key(gSessId[i])); jb_s(&j,L","); jb_i(&j,!wcscmp(gSessId[i],gSessCur)); jb_s(&j,L"]"); if(gMediaPick[0]&&!wcscmp(gMediaPick,gSessId[i])) pk=i; }
    jb_s(&j,L"],\"pick\":"); jb_i(&j,pk); jb_s(&j,L",\"spapi\":"); jb_i(&j,spa_state()); }
  if(gClk[2]>0){ jb_s(&j,L",\"clock\":["); for(int i=0;i<4;i++){ if(i) jb_s(&j,L","); jb_i(&j,gClk[i]); } jb_s(&j,L"]"); }
  jb_s(&j,L",\"lang\":"); jb_q(&j,UI_CODE[gUiLang%NUI]); jb_s(&j,L",\"carousel\":"); jb_i(&j,gSt.carousel); jb_s(&j,L",\"hideList\":"); jb_i(&j,gSt.hideList);
  if(artChanged||force){ WCHAR* a=ws_art_url(); jb_s(&j,L",\"art\":"); jb_q(&j,a); free(a); gWs.artSent=gArt; gWs.artIdSent=gArtId; }
  jb_s(&j,L"}"); ws_post(&j);
}
static void ws_video(void){
  if(!gWs.ready) return; JB j={0}; jb_s(&j,L"{\"type\":\"video\",\"id\":");
  if(gWall.mode==2&&gMv.vid[0]) jb_q(&j,gMv.vid); else jb_s(&j,L"null");
  jb_s(&j,L",\"url\":"); jb_q(&j,(gWall.mode==2&&!gMv.vid[0])?gMv.vurl:L"");
  jb_s(&j,L",\"pos\":"); jb_i(&j,st_ms()); jb_s(&j,L"}"); ws_post(&j);
}
static void ws_lyrics(void){
  if(!gWs.ready) return; JB j={0}; jb_s(&j,L"{\"type\":\"lyrics\",\"state\":"); jb_i(&j,gSt.lyricState); jb_s(&j,L",\"lines\":[");
  for(int i=0;i<gSt.nLines;i++){ if(i) jb_s(&j,L","); jb_s(&j,L"{\"t\":"); jb_i(&j,gSt.lines[i].ms); jb_s(&j,L",\"w\":[");
    for(int k=0;k<gSt.lines[i].nw;k++){ if(k) jb_s(&j,L","); jb_q(&j,gSt.words[gSt.lines[i].w0+k]); } jb_s(&j,L"]}"); }
  jb_s(&j,L"]}"); ws_post(&j);
}
static void ws_cards(const WCHAR* type,StCard* c,int n,int center){
  if(!gWs.ready) return; JB j={0}; jb_s(&j,L"{\"type\":"); jb_q(&j,type); jb_s(&j,L",\"center\":"); jb_i(&j,center); jb_s(&j,L",\"items\":[");
  for(int i=0;i<n;i++){ if(i) jb_s(&j,L","); jb_s(&j,L"{\"t\":"); jb_q(&j,c[i].title); jb_s(&j,L",\"s\":"); jb_q(&j,c[i].sub); jb_s(&j,L",\"img\":"); jb_q(&j,c[i].url); jb_s(&j,L"}"); }
  jb_s(&j,L"]}"); ws_post(&j);
}
static void ws_albums(void){ int c=gSt.nCards/2; if(gAlbum[0]) for(int i=0;i<gSt.nCards;i++) if(!_wcsicmp(gSt.cards[i].title,gAlbum)) c=i; ws_cards(L"albums",gSt.cards,gSt.nCards,c); }
static void ws_songs(void){ ws_cards(L"songs",gSt.songs,gSt.nSongs,0); }
static void ws_all(void){ ws_state(1); ws_video(); ws_lyrics(); ws_albums(); ws_songs(); }
static void ws_in(const WCHAR* k,int x,int y,int d){ if(!gWs.ready) return; WCHAR b[160]; _snwprintf(b,160,L"{\"type\":\"in\",\"k\":\"%ls\",\"x\":%d,\"y\":%d,\"d\":%d}",k,x,y,d); b[159]=0; ICoreWebView2_PostWebMessageAsJson(gWs.wv,b); }

/* local video file: served to the page from a virtual https host mapped to its folder */
static void ws_file(void){
  gWs.fileUrl[0]=0; if(gWall.mode!=1||!gWall.path[0]||!gWs.wv) return;
  ICoreWebView2_3* w3=NULL; if(FAILED(ICoreWebView2_QueryInterface(gWs.wv,&NB_IID_ICoreWebView2_3,(void**)&w3))||!w3) return;
  WCHAR dir[MAX_PATH]; wcsncpy(dir,gWall.path,MAX_PATH-1); dir[MAX_PATH-1]=0; PathRemoveFileSpecW(dir);
  if(SUCCEEDED(ICoreWebView2_3_SetVirtualHostNameToFolderMapping(w3,L"nbvideo.local",dir,COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW))){
    char* u=to_u8(PathFindFileNameW(gWall.path)); char* e=url_encode(u); free(u); _snwprintf(gWs.fileUrl,400,L"https://nbvideo.local/%hs",e); gWs.fileUrl[399]=0; free(e); }
  ICoreWebView2_3_Release(w3);
}

/* ---------- page -> NotchBar ---------- */
/* YouTube Music installed as a Chrome app: find chrome_proxy.exe and the profile that has it */
#define YTM_APP_ID L"cinhimbnkkaeohfgghhklpknlkffjgod"
static int ytm_app(WCHAR* proxy,WCHAR* profile){
  WCHAR chrome[MAX_PATH]=L""; DWORD n=sizeof chrome;
  if(RegGetValueW(HKEY_LOCAL_MACHINE,L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\chrome.exe",NULL,RRF_RT_REG_SZ,NULL,chrome,&n)!=ERROR_SUCCESS){ n=sizeof chrome; if(RegGetValueW(HKEY_CURRENT_USER,L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\chrome.exe",NULL,RRF_RT_REG_SZ,NULL,chrome,&n)!=ERROR_SUCCESS) return 0; }
  wcscpy(proxy,chrome); PathRemoveFileSpecW(proxy); wcscat(proxy,L"\\chrome_proxy.exe"); if(GetFileAttributesW(proxy)==INVALID_FILE_ATTRIBUTES) return 0;
  WCHAR base[MAX_PATH]; if(!GetEnvironmentVariableW(L"LOCALAPPDATA",base,MAX_PATH)) return 0;
  for(int k=-1;k<20;k++){ WCHAR prof[32]; if(k<0) wcscpy(prof,L"Default"); else _snwprintf(prof,32,L"Profile %d",k); prof[31]=0;
    WCHAR d[MAX_PATH*2]; _snwprintf(d,MAX_PATH*2,L"%ls\\Google\\Chrome\\User Data\\%ls\\Web Applications\\Manifest Resources\\%ls",base,prof,YTM_APP_ID); d[MAX_PATH*2-1]=0;
    if(GetFileAttributesW(d)!=INVALID_FILE_ATTRIBUTES){ wcscpy(profile,prof); return 1; } }
  return 0;
}
typedef struct { WCHAR q[600]; WCHAR artist[200]; WCHAR title[300]; int album; } WsPlay;
/* windows of the YouTube Music app (Chrome app windows titled "YouTube Music...") */
typedef struct { HWND w[8]; int n; } YtmWins;
static BOOL CALLBACK ytm_enum(HWND h,LPARAM lp){ YtmWins* s=(YtmWins*)lp; WCHAR c[64],tt[160]; if(!IsWindowVisible(h)||s->n>=8) return TRUE;
  GetClassNameW(h,c,64); if(wcscmp(c,L"Chrome_WidgetWin_1")) return TRUE; GetWindowTextW(h,tt,160); if(wcsncmp(tt,L"YouTube Music",13)) return TRUE; s->w[s->n++]=h; return TRUE; }
static int ytm_has(YtmWins* s,HWND h){ for(int i=0;i<s->n;i++) if(s->w[i]==h) return 1; return 0; }
/* the app opens the track in a new window: keep that one, close the old ones, stay in the background if the old one was */
static void ytm_handoff(YtmWins* old){
  if(!old->n) return; HWND fg=GetForegroundWindow(); int wasFg=ytm_has(old,fg);
  /* wait until the new window has loaded the track (its title becomes "YouTube Music - <track>"), closing the old one earlier stops it */
  for(int k=0;k<80;k++){ Sleep(250); YtmWins now={0}; EnumWindows(ytm_enum,(LPARAM)&now); HWND nw=NULL; for(int i=0;i<now.n;i++) if(!ytm_has(old,now.w[i])) nw=now.w[i];
    WCHAR tt[160]=L""; if(nw) GetWindowTextW(nw,tt,160);
    { static HWND pushed; if(nw&&nw!=pushed&&!wasFg){ pushed=nw; SetWindowPos(nw,HWND_BOTTOM,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE); if(fg) SetForegroundWindow(fg); } }
    if(gDev&&k%4==0) st_log("ytm wait k=%d new=%p '%ls'",k,(void*)nw,tt);
    if(gDev&&nw&&wcsstr(GetCommandLineW(),L"--stage-noclose")) continue;
    if(nw&&(wcsncmp(tt,L"YouTube Music - ",16)==0||k==79)){ Sleep(10000); for(int i=0;i<old->n;i++) if(IsWindow(old->w[i])) PostMessageW(old->w[i],WM_CLOSE,0,0); if(!wasFg) ShowWindow(nw,SW_SHOWMINNOACTIVE); st_log("ytm handoff: closed %d old window(s), new %s",old->n,wasFg?"shown":"minimized"); return; } }
}
/* which streaming service a Windows media session belongs to */
static const WCHAR* svc_key(const WCHAR* id){
  if(!id||!id[0]) return L"";
  if(nb_contains_ci(id,L"spotify")) return L"spotify";
  if(nb_contains_ci(id,L"cinhimbnkk")||nb_contains_ci(id,L"youtube music")) return L"ytm";
  if(nb_contains_ci(id,L"AppleMusic")||nb_contains_ci(id,L"AppleInc")) return L"apple";
  if(nb_contains_ci(id,L"amazon")) return L"amazon";
  return L""; }
static const WCHAR* svc_now(void){ const WCHAR* k=svc_key(gSessCur); if(!k[0]) k=gPlatform==PLATFORM_YTMUSIC?L"ytm":gPlatform==PLATFORM_SPOTIFY&&gSessCur[0]?L"spotify":L""; return k; }
static void svc_running(WCHAR* out,int n){ out[0]=0; for(int i=0;i<gSessN&&i<8;i++){ const WCHAR* k=svc_key(gSessId[i]); if(k[0]&&!wcsstr(out,k)&&(int)(wcslen(out)+wcslen(k)+2)<n){ if(out[0]) wcscat(out,L","); wcscat(out,k); } } }
static int pkg_installed(const WCHAR* family){ WCHAR d[MAX_PATH]; if(!GetEnvironmentVariableW(L"LOCALAPPDATA",d,MAX_PATH-80)) return 0; wcscat(d,L"\\Packages\\"); wcscat(d,family); return GetFileAttributesW(d)!=INVALID_FILE_ATTRIBUTES; }
static int open_quiet(const WCHAR* what){ return (INT_PTR)ShellExecuteW(NULL,L"open",what,NULL,NULL,SW_SHOWNORMAL)>32; }
static int noexec(void){ return gDev&&wcsstr(GetCommandLineW(),L"--stage-noexec"); }
/* dock: switch to a service — control its running session, or start the app (web player when the app is missing) */
static DWORD WINAPI svc_start_thread(void* p){
  WCHAR k[16]; wcsncpy(k,(WCHAR*)p,15); k[15]=0; free(p);
  if(!wcscmp(k,L"spotify")){ if(!open_quiet(L"spotify:")) open_quiet(L"https://open.spotify.com/"); }
  else if(!wcscmp(k,L"ytm")){ WCHAR proxy[MAX_PATH],profile[64]; if(ytm_app(proxy,profile)){ WCHAR c0[600]; _snwprintf(c0,600,L"\"%ls\" --profile-directory=\"%ls\" --app-id=%ls",proxy,profile,YTM_APP_ID); c0[599]=0; STARTUPINFOW s0={sizeof s0}; PROCESS_INFORMATION p0={0}; if(CreateProcessW(proxy,c0,NULL,NULL,FALSE,0,NULL,NULL,&s0,&p0)){ CloseHandle(p0.hThread); CloseHandle(p0.hProcess); } } else open_quiet(L"https://music.youtube.com/"); }
  else if(!wcscmp(k,L"apple")){ if(!(pkg_installed(L"AppleInc.AppleMusicWin_nzyj5cx40ttqa")&&open_quiet(L"shell:AppsFolder\\AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"))) open_quiet(L"https://music.apple.com/"); }
  else if(!wcscmp(k,L"amazon")){ WCHAR exe[MAX_PATH]=L""; GetEnvironmentVariableW(L"LOCALAPPDATA",exe,MAX_PATH-40); wcscat(exe,L"\\Amazon Music\\Amazon Music.exe");
    if(GetFileAttributesW(exe)!=INVALID_FILE_ATTRIBUTES) open_quiet(exe);
    else if(!(pkg_installed(L"AmazonMobileLLC.AmazonMusic_kc6t79cpj4tp0")&&open_quiet(L"shell:AppsFolder\\AmazonMobileLLC.AmazonMusic_kc6t79cpj4tp0!AmazonMobileLLC.AmazonMusic"))) open_quiet(L"https://music.amazon.com/"); }
  return 0; }
static void ws_svc(const WCHAR* k){
  for(int i=0;i<gSessN&&i<8;i++) if(!wcscmp(svc_key(gSessId[i]),k)){ wcsncpy(gMediaPick,gSessId[i],199); gMediaPick[199]=0; media_pick_send(gMediaPick); platform_auto(gSessId[i],gSessName[i]); st_log("svc %ls -> session %ls",k,gSessId[i]); return; }
  if(!wcscmp(k,L"spotify")) gPlatform=PLATFORM_SPOTIFY; else if(!wcscmp(k,L"ytm")) gPlatform=PLATFORM_YTMUSIC; platform_save();
  st_log("svc %ls -> start app",k); if(noexec()) return;
  WCHAR* c=_wcsdup(k); HANDLE h=c?CreateThread(NULL,0,svc_start_thread,c,0,NULL):NULL; if(h) CloseHandle(h); else free(c); }

/* first JSON string value of "key" after p */
static int js_str(const char* p,const char* key,char* out,int n){ char pat[64]; _snprintf(pat,64,"\"%s\":\"",key); pat[63]=0; const char* k=strstr(p,pat); if(!k) return 0; k+=strlen(pat); int i=0; while(k[i]&&k[i]!='"'&&i<n-1){ out[i]=k[i]; i++; } out[i]=0; return i>0; }
/* Spotify: Deezer gives the recording's ISRC, MusicBrainz maps the ISRC to Spotify track ids */
/* MusicBrainz allows about one request per second: on a refusal wait and ask again */
static char* mb_get(const WCHAR* path){ for(int t=0;t<3;t++){ char* r=http(L"musicbrainz.org",path,0,0); if(r) return r; st_log("musicbrainz: http %ld, retry",(long)gHttpLastCode); Sleep(1600+t*1200); } return NULL; }
/* letters and digits only, lower case: "Pray for Me" == "pray-for-me!" */
static void norm_title(const char* in,char* out,int n){ int k=0; for(const unsigned char* p=(const unsigned char*)in;*p&&k<n-1;p++){ unsigned char c=*p; if(c>='A'&&c<='Z') c+=32; if((c>='a'&&c<='z')||(c>='0'&&c<='9')||c>=0x80) out[k++]=(char)c; } out[k]=0; }
#include "spotify_api.inc"
static int spotify_title_ok(const WCHAR* id,const char* want){
  WCHAR path[200]; _snwprintf(path,200,L"/oembed?url=https://open.spotify.com/track/%ls",id); path[199]=0;
  char* r=http(L"open.spotify.com",path,0,0); if(!r) return 0; char t[300]=""; js_str(r,"title",t,300); free(r);
  char a[300],b[300]; norm_title(t,a,300); norm_title(want,b,300); int ok=a[0]&&b[0]&&(strstr(a,b)||strstr(b,a));
  st_log("spotify: %ls is '%hs' -> %s",id,t,ok?"match":"no"); return ok; }
/* Spotify: Deezer gives the recording's ISRC, MusicBrainz maps it to Spotify tracks; each candidate is checked by its title */
static int spotify_track_id(const WCHAR* q,const WCHAR* title,const WCHAR* artist_hint,WCHAR* id){
  id[0]=0; char* u=to_u8(q); char* e=url_encode(u); free(u); WCHAR path[1400]; _snwprintf(path,1400,L"/search?q=%hs&limit=8",e); path[1399]=0; free(e);
  char* want=to_u8(title&&title[0]?title:q); char* r=http(L"api.deezer.com",path,0,0); if(!r){ free(want); st_log("spotify: deezer search failed"); return 0; }
  WCHAR tried[12][24]; int nt=0; const char* at=r;
  char wn[300]; norm_title(want,wn,300); int used=0;
  for(int n=0;n<8&&used<3&&!id[0];n++){ const char* k=strstr(at,"\"isrc\":\""); if(!k) break; char isrc[32]=""; js_str(k,"isrc",isrc,32); at=k+8; if(!isrc[0]) continue;
    { /* only results that are this song: the item title (just before its isrc) must match */ const char* tt=NULL; for(const char* q2=r;(q2=strstr(q2,"\"title\":\""))&&q2<k;q2+=9) tt=q2; char it[300]="",itn[300]; if(tt) js_str(tt,"title",it,300); norm_title(it,itn,300);
      if(!itn[0]||!wn[0]||!(strstr(itn,wn)||strstr(wn,itn))){ st_log("spotify: skip deezer '%hs'",it); continue; } used++; }
    if(n) Sleep(1100); /* MusicBrainz allows one request per second */
    _snwprintf(path,1400,L"/ws/2/isrc/%hs?inc=url-rels&fmt=json",isrc); path[1399]=0; char* m=mb_get(path); if(!m) continue;
    for(const char* t=m;!id[0]&&(t=strstr(t,"open.spotify.com/track/"));){ t+=23; WCHAR cand[24]; int c=0; while(c<22&&((t[c]>='a'&&t[c]<='z')||(t[c]>='A'&&t[c]<='Z')||(t[c]>='0'&&t[c]<='9'))){ cand[c]=(WCHAR)t[c]; c++; } cand[c]=0; if(c!=22) continue;
      int seen=0; for(int z=0;z<nt;z++) if(!wcscmp(tried[z],cand)) seen=1; if(seen||nt>=12) continue; wcscpy(tried[nt++],cand);
      if(spotify_title_ok(cand,want)) wcscpy(id,cand); }
    free(m); }
  free(r);
  if(!id[0]&&title&&title[0]){
    char* t8=to_u8(title); char* a8=artist_hint[0]?to_u8(artist_hint):NULL; char qs[700]; if(a8) _snprintf(qs,700,"recording:\"%s\" AND artist:\"%s\"",t8,a8); else _snprintf(qs,700,"recording:\"%s\"",t8); qs[699]=0; free(t8); free(a8);
    char* qe=url_encode(qs); Sleep(1100); _snwprintf(path,1400,L"/ws/2/recording?query=%hs&fmt=json&limit=4",qe); path[1399]=0; free(qe);
    char* sr=mb_get(path); char rid[4][40]; int nr=0;
    if(sr){ const char* k=strstr(sr,"\"recordings\":["); for(const char* p2=k;p2&&nr<3&&(p2=strstr(p2,"{\"id\":\""));){ p2+=7; int c=0; while(c<36&&p2[c]&&p2[c]!='"'){ rid[nr][c]=p2[c]; c++; } rid[nr][c]=0; if(c==36) nr++; p2=strstr(p2,"\"releases\""); if(p2) p2=strstr(p2,"]}"); } free(sr); }
    for(int x=0;x<nr&&!id[0];x++){ Sleep(1100); _snwprintf(path,1400,L"/ws/2/recording/%hs?inc=url-rels+isrcs&fmt=json",rid[x]); path[1399]=0; char* m=mb_get(path); if(!m) continue;
      for(const char* t=m;!id[0]&&(t=strstr(t,"open.spotify.com/track/"));){ t+=23; WCHAR cand[24]; int c=0; while(c<22&&((t[c]>='a'&&t[c]<='z')||(t[c]>='A'&&t[c]<='Z')||(t[c]>='0'&&t[c]<='9'))){ cand[c]=(WCHAR)t[c]; c++; } cand[c]=0; if(c!=22) continue;
        int seen=0; for(int z=0;z<nt;z++) if(!wcscmp(tried[z],cand)) seen=1; if(seen||nt>=12) continue; wcscpy(tried[nt++],cand); if(spotify_title_ok(cand,want)) wcscpy(id,cand); }
      free(m); } }
  free(want); st_log("spotify: -> %ls",id[0]?id:L"none (search)"); return id[0]!=0; }
/* YouTube Music: the top result of its own search (the song itself) */
static int ytm_top(const WCHAR* q,const WCHAR* title,const WCHAR* artist,WCHAR* vid){
  char* u=to_u8(q); size_t n=strlen(u); char* esc=malloc(n*2+1); size_t k=0; for(size_t i=0;i<n;i++){ char ch=u[i]; if(ch=='"'||ch=='\\') esc[k++]='\\'; esc[k++]=(ch=='\n'||ch=='\r'||ch=='\t')?' ':ch; } esc[k]=0; free(u);
  char* body=malloc(k+200); sprintf(body,"{\"context\":{\"client\":{\"clientName\":\"WEB_REMIX\",\"clientVersion\":\"1.20241106.01.00\",\"hl\":\"en\"}},\"query\":\"%s\"}",esc); free(esc);
  char* r=http(L"music.youtube.com",L"/youtubei/v1/search?prettyPrint=false",body,NULL); free(body); vid[0]=0;
  /* the song itself (ATV), else the official video (OMV), else the first result: never a karaoke or cover upload first */
  if(r&&title&&title[0]){ /* score each result row: song (ATV) / official video (OMV), exact title run, artist run */
    char* t8=to_u8(title); char* a8=to_u8(artist?artist:L""); char* cut=a8?strpbrk(a8,",&("):NULL; if(cut) *cut=0; size_t al=a8?strlen(a8):0; while(al&&a8[al-1]==' ') a8[--al]=0;
    char needT[400],needA[300]; _snprintf(needT,400,"\"text\":\"%s",t8?t8:""); needT[399]=0; _snprintf(needA,300,"\"text\":\"%s\"",a8?a8:""); needA[299]=0;
    const char* RK="\"musicResponsiveListItemRenderer\""; int bestScore=0; const char* bestRow=NULL;
    for(const char* row=strstr(r,RK);row;){ const char* nx=strstr(row+10,RK); size_t wl=nx?(size_t)(nx-row):strlen(row); char* win=malloc(wl+1); memcpy(win,row,wl); win[wl]=0;
      int sc=0; if(strstr(win,needT)){ sc=2; if(strstr(win,"MUSIC_VIDEO_TYPE_ATV")) sc+=4; else if(strstr(win,"MUSIC_VIDEO_TYPE_OMV")) sc+=3; if(al>1&&strstr(win,a8)) sc+=2; }
      if(sc>bestScore&&strstr(win,"\"videoId\":\"")){ bestScore=sc; bestRow=row; } free(win); row=nx; }
    if(bestRow&&bestScore>=5){ const char* p=strstr(bestRow,"\"videoId\":\"")+11; int m=0; while(m<11&&p[m]&&p[m]!='"'){ vid[m]=(WCHAR)p[m]; m++; } vid[m==11?11:0]=0; }
    free(t8); free(a8); }
  if(r){ static const char* const T[3]={"\"musicVideoType\":\"MUSIC_VIDEO_TYPE_ATV\"","\"musicVideoType\":\"MUSIC_VIDEO_TYPE_OMV\"",NULL};
    for(int ti=0;ti<3&&!vid[0];ti++){ const char* lim=T[ti]?strstr(r,T[ti]):r+strlen(r); if(!lim) continue; const char* best=NULL;
      for(const char* p=r;(p=strstr(p,"\"videoId\":\""))&&p<lim;p+=11){ best=p; if(!T[ti]) break; }
      if(best){ best+=11; int m=0; while(m<11&&best[m]&&best[m]!='"'){ vid[m]=(WCHAR)best[m]; m++; } vid[m==11?11:0]=0; } }
    free(r); }
  st_log("ytm song %ls -> %ls",q,vid[0]?vid:L"none"); return vid[0]!=0; }
/* the app window state before we hand it a track, so it does not jump in front of the user */
typedef struct { HWND fg; HWND app; int iconic; } WinKeep;
static BOOL CALLBACK find_proc_win(HWND h,LPARAM lp){ WinKeep* w=(WinKeep*)lp; DWORD pid=0; GetWindowThreadProcessId(h,&pid); if(!IsWindowVisible(h)||GetWindow(h,GW_OWNER)) return TRUE;
  HANDLE ph=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid); if(!ph) return TRUE; WCHAR ex[MAX_PATH]; DWORD n=MAX_PATH; int ok=QueryFullProcessImageNameW(ph,0,ex,&n)&&nb_contains_ci(PathFindFileNameW(ex),L"spotify.exe"); CloseHandle(ph);
  if(ok){ WCHAR t[8]; if(GetWindowTextW(h,t,8)>0){ w->app=h; return FALSE; } } return TRUE; }
static void spotify_keep(WinKeep* w){ w->fg=GetForegroundWindow(); w->app=NULL; EnumWindows(find_proc_win,(LPARAM)w); w->iconic=w->app?IsIconic(w->app):1; }
/* Spotify brings itself forward a moment after it takes the link: keep putting it back for a few seconds */
/* Spotify shows its window when it takes a link, and minimizing it at once can stop it from switching the track.
   So the window is parked off-screen (still "open" for Spotify, invisible for the user) until the new track plays,
   then minimized and put back in its usual place for next time. */
static void spotify_restore(WinKeep* w,const WCHAR* wantTitle){
  WINDOWPLACEMENT keep={sizeof keep}; HWND parked=NULL; LONG_PTR exs=0; DWORD t0=GetTickCount();
  for(;;){ Sleep(25); DWORD el=GetTickCount()-t0; WinKeep now; spotify_keep(&now);
    int switched=wantTitle&&wantTitle[0]&&nb_contains_ci(gTrack,wantTitle);
    if(now.app&&!parked){ HWND fg=GetForegroundWindow(); int jumped=(w->iconic||!w->app)?!IsIconic(now.app):(fg==now.app&&w->fg!=now.app);
      if(jumped){ if(w->iconic||!w->app){ GetWindowPlacement(now.app,&keep); parked=now.app; exs=GetWindowLongPtrW(now.app,GWL_EXSTYLE); SetWindowLongPtrW(now.app,GWL_EXSTYLE,exs|WS_EX_LAYERED|WS_EX_TRANSPARENT); SetLayeredWindowAttributes(now.app,0,0,LWA_ALPHA); }
        else SetWindowPos(now.app,HWND_BOTTOM,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE); } }

    if((switched&&el>600)||(parked&&el>3500)||el>7000) break; }
  if(parked&&IsWindow(parked)){ ShowWindow(parked,SW_SHOWMINNOACTIVE); SetWindowLongPtrW(parked,GWL_EXSTYLE,exs); SetWindowPos(parked,NULL,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOZORDER|SWP_NOACTIVATE|SWP_FRAMECHANGED); keep.showCmd=SW_SHOWMINIMIZED; keep.flags=0; SetWindowPlacement(parked,&keep); }
  st_log("spotify window %s, track %s",parked?"invisible, then minimized":"untouched",(wantTitle&&nb_contains_ci(gTrack,wantTitle))?"switched":"not confirmed"); }

static DWORD WINAPI ws_playtrack_thread(void* p){
  WsPlay* job=p; const WCHAR* sv=svc_now(); WCHAR svk[16]; wcsncpy(svk,sv,15); svk[15]=0;
  if(gDev&&wcsstr(GetCommandLineW(),L"--stage-ytm")) wcscpy(svk,L"ytm");
  if(gDev){ WCHAR* f=wcsstr(GetCommandLineW(),L"--stage-svc "); if(f){ swscanf(f+12,L"%15ls",svk); } }
  if(!svk[0]) wcscpy(svk,gPlatform==PLATFORM_YTMUSIC?L"ytm":L"spotify");
  if(!wcscmp(svk,L"spotify")&&!noexec()&&spa_connected()){ if(spa_play(job->title,job->artist,job->album)){ free(job); return 0; } st_log("spotify api: not played, using the app link"); }
  if(job->album){ /* an album: its first track */
    char* u0=to_u8(job->q); char* e0=url_encode(u0); free(u0); WCHAR p0[1400]; _snwprintf(p0,1400,L"/search/album?q=%hs&limit=1",e0); p0[1399]=0; free(e0);
    char* r0=http(L"api.deezer.com",p0,0,0); long long aid=0; if(r0){ const char* k=strstr(r0,"\"id\":"); if(k) aid=_atoi64(k+5); free(r0); }
    if(aid){ _snwprintf(p0,1400,L"/album/%lld/tracks?limit=1",aid); char* r1=http(L"api.deezer.com",p0,0,0); char t8[300]=""; if(r1){ js_str(r1,"title",t8,300); free(r1); }
      if(t8[0]){ WCHAR* tw=from_u8(t8); if(tw){ wcsncpy(job->title,tw,299); job->title[299]=0; _snwprintf(job->q,600,L"%ls %ls",job->artist,tw); job->q[599]=0; free(tw); } } }
    st_log("album -> first track '%ls'",job->title); }
  st_log("play '%ls' in %ls",job->q,svk);
  char* u=to_u8(job->q); char* e=url_encode(u); free(u); WCHAR url[1400];
  if(!wcscmp(svk,L"spotify")){
    WCHAR id[24]; if(spotify_track_id(job->q,job->title,job->artist,id)) _snwprintf(url,1400,L"spotify:track:%ls",id); else _snwprintf(url,1400,L"spotify:search:%hs",e); url[1399]=0;
    if(noexec()) st_log("would open: %ls",url); else { WinKeep w; spotify_keep(&w); BOOL lk=FALSE; /* no foreground lock: with it Spotify ignores the link */ open_quiet(url); spotify_restore(&w,job->title); if(lk) LockSetForegroundWindow(LSFW_UNLOCK); { WinKeep now; spotify_keep(&now); HWND cur=GetForegroundWindow(); int spfg=0; { DWORD pid=0; GetWindowThreadProcessId(cur,&pid); HANDLE ph=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid); if(ph){ WCHAR ex[MAX_PATH]; DWORD n=MAX_PATH; if(QueryFullProcessImageNameW(ph,0,ex,&n)) spfg=nb_contains_ci(PathFindFileNameW(ex),L"spotify.exe"); CloseHandle(ph); } }
      if(now.app&&spfg&&w.fg&&IsWindow(w.fg)){ DWORD ft=GetWindowThreadProcessId(cur,NULL), me=GetCurrentThreadId(); AttachThreadInput(me,ft,TRUE); keybd_event(VK_MENU,0,0,0); keybd_event(VK_MENU,0,KEYEVENTF_KEYUP,0); SetForegroundWindow(w.fg); SetFocus(w.fg); AttachThreadInput(me,ft,FALSE); st_log("focus back: %d",GetForegroundWindow()==w.fg); } } /* focus goes back where it was */ st_log("spotify fg lock %d",(int)lk); }
  } else if(!wcscmp(svk,L"apple")){
    _snwprintf(url,1400,L"https://music.apple.com/search?term=%hs",e); url[1399]=0;
    if(noexec()) st_log("would open: %ls",url); else open_quiet(url);
  } else if(!wcscmp(svk,L"amazon")){
    _snwprintf(url,1400,L"https://music.amazon.com/search/%hs",e); url[1399]=0;
    if(noexec()) st_log("would open: %ls",url); else open_quiet(url);
  } else {
    WCHAR vid[16]=L""; ytm_top(job->q,job->title,job->artist,vid);
    if(vid[0]) _snwprintf(url,1400,L"https://music.youtube.com/watch?v=%ls",vid); else _snwprintf(url,1400,L"https://music.youtube.com/search?q=%hs",e); url[1399]=0;
    WCHAR proxy[MAX_PATH],profile[64]; int launched=0;
    if(ytm_app(proxy,profile)){
      WCHAR cmd[2400]; _snwprintf(cmd,2400,L"\"%ls\" --profile-directory=\"%ls\" --app-id=%ls --app-launch-url-for-shortcuts-menu-item=\"%ls\"",proxy,profile,YTM_APP_ID,url); cmd[2399]=0;
      STARTUPINFOW si={sizeof si}; PROCESS_INFORMATION pi={0};
      if(noexec()){ st_log("would run: %ls",cmd); launched=1; }
      else { YtmWins old={0}; EnumWindows(ytm_enum,(LPARAM)&old);
        if(!old.n){ /* with no app window open the app ignores the link and opens its home page: start it first */
          WCHAR c0[600]; _snwprintf(c0,600,L"\"%ls\" --profile-directory=\"%ls\" --app-id=%ls",proxy,profile,YTM_APP_ID); c0[599]=0;
          STARTUPINFOW s0={sizeof s0}; PROCESS_INFORMATION p0={0}; if(CreateProcessW(proxy,c0,NULL,NULL,FALSE,0,NULL,NULL,&s0,&p0)){ CloseHandle(p0.hThread); CloseHandle(p0.hProcess); }
          for(int k=0;k<60&&!old.n;k++){ Sleep(250); EnumWindows(ytm_enum,(LPARAM)&old); } Sleep(2500); old.n=0; EnumWindows(ytm_enum,(LPARAM)&old); }
        if(CreateProcessW(proxy,cmd,NULL,NULL,FALSE,0,NULL,NULL,&si,&pi)){ CloseHandle(pi.hThread); CloseHandle(pi.hProcess); launched=1; ytm_handoff(&old); } }
    }
    if(!launched){ if(noexec()) st_log("would open: %ls",url); else open_quiet(url); }
  }
  free(e); free(job); return 0;
}
/* double-click on a track: start it in the service that is playing */
static void ws_play_track(const WCHAR* title,const WCHAR* artist,int album){
  WsPlay* j=calloc(1,sizeof *j); if(!j) return; _snwprintf(j->q,600,L"%ls %ls",artist?artist:L"",title?title:L""); j->q[599]=0; wcsncpy(j->artist,artist?artist:L"",199); wcsncpy(j->title,title?title:L"",299); j->album=album;
  HANDLE h=CreateThread(NULL,0,ws_playtrack_thread,j,0,NULL); if(h) CloseHandle(h); else free(j);
}
static void ws_action(WCHAR* m){
  if(wcsncmp(m,L"R|",2)) st_log("page: %.200ls",m);
  if(!wcscmp(m,L"READY")){ gWs.showAt=now()+300; /* our scene now covers the page: show it a moment later */ gWs.ready=1; gWs.visSent=-1; gWs.lastX=gWs.lastY=-9999; ws_file(); ws_all(); return; }
  if(!wcsncmp(m,L"V|playing",9)){ if(gAutoState!=2){ gAutoState=2; kick(); } return; }
  if(!wcsncmp(m,L"R|",2)){ EnterCriticalSection(&gWs.cs); gWs.nrect=0; SetRectEmpty(&gWs.wheel);
    for(WCHAR* p=m+2;*p&&gWs.nrect<96;){ int isW=*p==L'W'; if(isW) p++; int x=0,y=0,w=0,h=0; if(swscanf(p,L"%d,%d,%d,%d",&x,&y,&w,&h)==4){ RECT r={x,y,x+w,y+h}; if(isW) gWs.wheel=r; else gWs.rect[gWs.nrect++]=r; } WCHAR* s=wcschr(p,L';'); if(!s) break; p=s+1; }
    LeaveCriticalSection(&gWs.cs); return; }
  if(wcsncmp(m,L"A|",2)) return;
  if(gDev&&wcsstr(GetCommandLineW(),L"--stage-noexec")&&wcsncmp(m+2,L"playtrack",9)&&wcsncmp(m+2,L"playalbum",9)) return; /* test harness: log actions only */
  WCHAR* a=m+2; WCHAR* arg=wcschr(a,L'|'); if(arg) *arg++=0;
  if(!wcscmp(a,L"play")) music_cmd(1); else if(!wcscmp(a,L"next")) music_cmd(2); else if(!wcscmp(a,L"prev")) music_cmd(0);
  else if(!wcscmp(a,L"shuf")){ media_send("SHUF"); if(gShuffle>=0) gShuffle=!gShuffle; }
  else if(!wcscmp(a,L"rep")){ media_send("REP"); if(gRepeat>=0) gRepeat=(gRepeat+1)%3; }
  else if(!wcscmp(a,L"seek")&&arg){ int ms=_wtoi(arg); char c[48]; _snprintf(c,48,"SEEK %d",ms); media_send(c); gMediaPosMs=ms; gMediaPosTick=now(); gSt.fallbackMs=ms; }
  else if(!wcscmp(a,L"more")) platform_show_menu(gW);
  else if(!wcscmp(a,L"search")){ gSearchMusic=1; set_tab(T_SRCH); set_open(1); force_fg(); }
  else if(!wcscmp(a,L"settings")){ set_tab(T_WALL); set_open(1); force_fg(); }
  else if(!wcscmp(a,L"mute")) vol_mute_toggle();
  else if(!wcscmp(a,L"vol")&&arg) vol_nudge(_wtoi(arg)>0?0.04f:-0.04f);
  else if(!wcscmp(a,L"refresh")) st_track_changed();
  else if(!wcscmp(a,L"list")&&arg){ gSt.hideList=_wtoi(arg)?1:0; wall_save(); }
  else if(!wcscmp(a,L"svc")&&arg){ ws_svc(arg); ws_state(1); }
  else if(!wcscmp(a,L"spconnect")){ if(spa_connected()&&arg&&!wcscmp(arg,L"off")) spa_disconnect(); else spa_connect(); ws_state(1); }
  else if(!wcscmp(a,L"pick")&&arg){ int i=_wtoi(arg); if(i>=0&&i<gSessN){ wcsncpy(gMediaPick,gSessId[i],199); gMediaPick[199]=0; media_pick_send(gMediaPick); platform_auto(gSessId[i],gSessName[i]); } else { gMediaPick[0]=0; media_pick_send(L""); } ws_state(1); }
  else if(!wcscmp(a,L"clock")&&arg){ int v[4]={0}; if(swscanf(arg,L"%d,%d,%d,%d",&v[0],&v[1],&v[2],&v[3])==4){ memcpy(gClk,v,sizeof v); wall_save(); } }
  else if(!wcscmp(a,L"carousel")&&arg){ gSt.carousel=_wtoi(arg)?1:0; wall_save(); }
  else if((!wcscmp(a,L"playtrack")||!wcscmp(a,L"playalbum"))&&arg){ WCHAR* tab=wcschr(arg,L'\t'); if(tab) *tab++=0; ws_play_track(arg,tab?tab:L"",!wcscmp(a,L"playalbum")); }
  ws_state(1); kick();
}

/* ---------- WebView2 plumbing ---------- */
typedef struct { void* vtbl; LONG ref; } WsH;
static HRESULT STDMETHODCALLTYPE ws_qi(void* s,REFIID r,void** o){ *o=s; return S_OK; }
static ULONG STDMETHODCALLTYPE ws_add(void* s){ return 2; }
static ULONG STDMETHODCALLTYPE ws_rel(void* s){ return 1; }
static HRESULT STDMETHODCALLTYPE ws_msg(void* s,ICoreWebView2* wv,ICoreWebView2WebMessageReceivedEventArgs* a){
  LPWSTR m=NULL; if(SUCCEEDED(ICoreWebView2WebMessageReceivedEventArgs_TryGetWebMessageAsString(a,&m))&&m){ ws_action(m); CoTaskMemFree(m); } return S_OK; }
static ICoreWebView2WebMessageReceivedEventHandlerVtbl gWsMsgV={(void*)ws_qi,(void*)ws_add,(void*)ws_rel,(void*)ws_msg}; static WsH gWsMsgH={&gWsMsgV,1};
static HRESULT STDMETHODCALLTYPE ws_nav(void* s,ICoreWebView2* wv,ICoreWebView2NavigationStartingEventArgs* a){ gWs.ready=0; gWs.showAt=0; if(gWs.ctl) ICoreWebView2Controller_put_IsVisible(gWs.ctl,FALSE); if(gDev){ LPWSTR u=NULL; ICoreWebView2NavigationStartingEventArgs_get_Uri(a,&u); st_log("stage nav %.120ls",u?u:L"?"); if(u) CoTaskMemFree(u); } return S_OK; }
static ICoreWebView2NavigationStartingEventHandlerVtbl gWsNavV={(void*)ws_qi,(void*)ws_add,(void*)ws_rel,(void*)ws_nav}; static WsH gWsNavH={&gWsNavV,1};
static HRESULT STDMETHODCALLTYPE ws_navdone(void* x,ICoreWebView2* wv,ICoreWebView2NavigationCompletedEventArgs* a){
  BOOL ok=FALSE; COREWEBVIEW2_WEB_ERROR_STATUS e=0; ICoreWebView2NavigationCompletedEventArgs_get_IsSuccess(a,&ok); ICoreWebView2NavigationCompletedEventArgs_get_WebErrorStatus(a,&e);
  st_log("stage nav done ok=%d err=%d",(int)ok,(int)e); return S_OK; }
static ICoreWebView2NavigationCompletedEventHandlerVtbl gWsNavDV={(void*)ws_qi,(void*)ws_add,(void*)ws_rel,(void*)ws_navdone}; static WsH gWsNavDH={&gWsNavDV,1};
/* ad servers and ad/tracking endpoints: answered with 403 inside the scene's browser */
static const WCHAR* const WS_ADBLOCK[]={ L"*doubleclick.net*",L"*googlesyndication.com*",L"*googleadservices.com*",L"*googletagservices.com*",L"*imasdk.googleapis.com*",
  L"*://*.youtube.com/pagead/*",L"*://www.youtube.com/api/stats/ads*",L"*://www.youtube.com/get_midroll_info*",L"*://www.youtube.com/ptracking*",L"*://www.youtube.com/pcs/activeview*",
  L"*://*.youtube.com/youtubei/v1/log_event*",L"*://www.youtube.com/generate_204*",L"*google-analytics.com*" };
static HRESULT STDMETHODCALLTYPE ws_req(void* s,ICoreWebView2* wv,ICoreWebView2WebResourceRequestedEventArgs* a){
  if(!gWs.env) return S_OK; ICoreWebView2WebResourceResponse* r=NULL;
  if(SUCCEEDED(ICoreWebView2Environment_CreateWebResourceResponse(gWs.env,NULL,403,L"Blocked",L"",&r))&&r){ ICoreWebView2WebResourceRequestedEventArgs_put_Response(a,r); ICoreWebView2WebResourceResponse_Release(r); InterlockedIncrement(&gWs.blocked); }
  return S_OK; }
static ICoreWebView2WebResourceRequestedEventHandlerVtbl gWsReqV={(void*)ws_qi,(void*)ws_add,(void*)ws_rel,(void*)ws_req}; static WsH gWsReqH={&gWsReqV,1};
static WCHAR* ws_script(void){
  /* stage.js and the lyrics font, both embedded in the exe */
  HRSRC rs=FindResourceW(gInst,MAKEINTRESOURCEW(420),RT_RCDATA); if(!rs) return NULL; DWORD n=SizeofResource(gInst,rs); const char* js=(const char*)LockResource(LoadResource(gInst,rs)); if(!js||!n) return NULL;
  char* z=malloc(n+1); if(!z) return NULL; memcpy(z,js,n); z[n]=0; WCHAR* wjs=from_u8(z); free(z);
  WCHAR* font=NULL; HRSRC fr=FindResourceW(gInst,MAKEINTRESOURCEW(411),RT_RCDATA);
  if(fr){ DWORD fn=SizeofResource(gInst,fr); const BYTE* fb=(const BYTE*)LockResource(LoadResource(gInst,fr)); DWORD bl=0; if(fb&&CryptBinaryToStringW(fb,fn,CRYPT_STRING_BASE64|CRYPT_STRING_NOCRLF,NULL,&bl)){ font=malloc((bl+2)*sizeof(WCHAR)); if(font) CryptBinaryToStringW(fb,fn,CRYPT_STRING_BASE64|CRYPT_STRING_NOCRLF,font,&bl); } }
  WCHAR* six=NULL; HRSRC sr=FindResourceW(gInst,MAKEINTRESOURCEW(410),RT_RCDATA);
  if(sr){ DWORD fn=SizeofResource(gInst,sr); const BYTE* fb=(const BYTE*)LockResource(LoadResource(gInst,sr)); DWORD bl=0; if(fb&&CryptBinaryToStringW(fb,fn,CRYPT_STRING_BASE64|CRYPT_STRING_NOCRLF,NULL,&bl)){ six=malloc((bl+2)*sizeof(WCHAR)); if(six) CryptBinaryToStringW(fb,fn,CRYPT_STRING_BASE64|CRYPT_STRING_NOCRLF,six,&bl); } }
  { WCHAR* o=gDev?wcsstr(GetCommandLineW(),L"--stage-opts "):NULL; if(o){ WCHAR v[200]=L""; swscanf(o+13,L"%199s",v); size_t l=wcslen(wjs)+400; WCHAR* nj=malloc((l+wcslen(v))*sizeof(WCHAR)); if(nj){ _snwprintf(nj,l+wcslen(v),L"window.__nbOpts='%ls';%ls",v,wjs); free(wjs); wjs=nj; } } }
  size_t tot=wcslen(wjs)+(font?wcslen(font):0)+(six?wcslen(six):0)+300; WCHAR* all=malloc(tot*sizeof(WCHAR));
  if(all) _snwprintf(all,tot,L"window.__nbFontCap=%ls%ls%ls;window.__nbFontSix=%ls%ls%ls;\n%ls",font?L"\"data:font/ttf;base64,":L"",font?font:L"null",font?L"\"":L"",six?L"\"data:font/ttf;base64,":L"",six?six:L"null",six?L"\"":L"",wjs);
  free(font); free(six); free(wjs); return all;
}
static HRESULT STDMETHODCALLTYPE ws_ctl_done(void* s,HRESULT hr,ICoreWebView2Controller* c){
  st_log("stage controller hr=%08lx",(unsigned long)hr);
  if(FAILED(hr)||!c||!gWall.window){ PostMessageW(gW,WM_WSFAIL,0,0); return S_OK; }
  gWs.ctl=c; ICoreWebView2Controller_AddRef(c); ICoreWebView2Controller_get_CoreWebView2(c,&gWs.wv);
  { ICoreWebView2Controller2* c2=NULL; if(SUCCEEDED(ICoreWebView2Controller_QueryInterface(c,&IID_ICoreWebView2Controller2,(void**)&c2))&&c2){ COREWEBVIEW2_COLOR k={255,0,0,0}; ICoreWebView2Controller2_put_DefaultBackgroundColor(c2,k); ICoreWebView2Controller2_Release(c2); } } /* black, never a white page */
  RECT r; GetClientRect(gWall.window,&r); ICoreWebView2Controller_put_Bounds(c,r); ICoreWebView2Controller_put_IsVisible(c,TRUE);
  if(!gWs.wv){ PostMessageW(gW,WM_WSFAIL,0,0); return S_OK; }
  { ICoreWebView2Settings* st=NULL; if(SUCCEEDED(ICoreWebView2_get_Settings(gWs.wv,&st))&&st){ ICoreWebView2Settings_put_AreDefaultContextMenusEnabled(st,FALSE); ICoreWebView2Settings_put_IsStatusBarEnabled(st,FALSE); ICoreWebView2Settings_put_AreDevToolsEnabled(st,gDev?TRUE:FALSE); ICoreWebView2Settings_put_IsZoomControlEnabled(st,FALSE); ICoreWebView2Settings_Release(st); } }
  EventRegistrationToken tok; ICoreWebView2_add_WebMessageReceived(gWs.wv,(ICoreWebView2WebMessageReceivedEventHandler*)&gWsMsgH,&tok);
  ICoreWebView2_add_NavigationStarting(gWs.wv,(ICoreWebView2NavigationStartingEventHandler*)&gWsNavH,&tok);
  ICoreWebView2_add_NavigationCompleted(gWs.wv,(ICoreWebView2NavigationCompletedEventHandler*)&gWsNavDH,&tok);
  for(size_t i=0;i<sizeof(WS_ADBLOCK)/sizeof(WS_ADBLOCK[0]);i++) ICoreWebView2_AddWebResourceRequestedFilter(gWs.wv,WS_ADBLOCK[i],COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
  ICoreWebView2_add_WebResourceRequested(gWs.wv,(ICoreWebView2WebResourceRequestedEventHandler*)&gWsReqH,&tok);
  WCHAR* sc=ws_script(); if(sc){ ICoreWebView2_AddScriptToExecuteOnDocumentCreated(gWs.wv,sc,NULL); free(sc); }
  ICoreWebView2_NavigateToString(gWs.wv,L"<!doctype html><html><head><meta charset='utf-8'><title>NotchBar</title></head><body style='margin:0;background:#000'></body></html>");
  return S_OK; }
static ICoreWebView2CreateCoreWebView2ControllerCompletedHandlerVtbl gWsCtlV={(void*)ws_qi,(void*)ws_add,(void*)ws_rel,(void*)ws_ctl_done}; static WsH gWsCtlH={&gWsCtlV,1};
static HRESULT STDMETHODCALLTYPE ws_env_done(void* s,HRESULT hr,ICoreWebView2Environment* e){
  st_log("stage env hr=%08lx",(unsigned long)hr);
  if(SUCCEEDED(hr)&&e&&!gWs.env){ gWs.env=e; ICoreWebView2Environment_AddRef(e); }
  if(FAILED(hr)||!e||!gWall.window||FAILED(ICoreWebView2Environment_CreateCoreWebView2Controller(e,gWall.window,(ICoreWebView2CreateCoreWebView2ControllerCompletedHandler*)&gWsCtlH))) PostMessageW(gW,WM_WSFAIL,0,0);
  return S_OK; }
static ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandlerVtbl gWsEnvV={(void*)ws_qi,(void*)ws_add,(void*)ws_rel,(void*)ws_env_done}; static WsH gWsEnvH={&gWsEnvV,1};
static int ws_available(void){
  if(gWs.failed||(gDev&&wcsstr(GetCommandLineW(),L"--stage-gdi"))) return 0;
  WCHAR dll[MAX_PATH]; if(!GetModuleFileNameW(NULL,dll,MAX_PATH)||!PathRemoveFileSpecW(dll)||wcslen(dll)+24>=MAX_PATH) return 0; wcscat(dll,L"\\WebView2Loader.dll");
  return GetFileAttributesW(dll)!=INVALID_FILE_ATTRIBUTES;
}
static int ws_start(void){
  if(!gWs.csOk){ InitializeCriticalSection(&gWs.cs); gWs.csOk=1; }
  WCHAR dll[MAX_PATH]; GetModuleFileNameW(NULL,dll,MAX_PATH); PathRemoveFileSpecW(dll); wcscat(dll,L"\\WebView2Loader.dll");
  HMODULE ld=LoadLibraryW(dll); ClipCreateEnvFn f=ld?(ClipCreateEnvFn)GetProcAddress(ld,"CreateCoreWebView2EnvironmentWithOptions"):NULL; if(!f) return 0;
  SetEnvironmentVariableW(L"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",L"--mute-audio --autoplay-policy=no-user-gesture-required --disable-features=CalculateNativeWinOcclusion,HardwareMediaKeyHandling,MediaSessionService --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-background-timer-throttling --enable-gpu-rasterization --ignore-gpu-blocklist");
  if(gDev&&wcsstr(GetCommandLineW(),L"--stage-debug")){ WCHAR a[1200]; GetEnvironmentVariableW(L"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",a,1100); wcscat(a,L" --remote-debugging-port=9333"); SetEnvironmentVariableW(L"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",a); } /* dev: inspect the scene page */
  WCHAR ud[MAX_PATH]; if(!GetEnvironmentVariableW(L"LOCALAPPDATA",ud,MAX_PATH-40)) GetTempPathW(MAX_PATH-40,ud); wcscat(ud,gDev?L"\\NotchBarDev\\Stage":L"\\NotchBar\\Stage");
  gWs.on=1; gWs.ready=0; gWs.sig[0]=0; gWs.artSent=NULL; gWs.artIdSent=-1; gWs.nrect=0; gWs.visSent=-1; gWs.lastX=gWs.lastY=-9999;
  if(FAILED(f(NULL,ud,NULL,(ICoreWebView2CreateCoreWebView2EnvironmentCompletedHandler*)&gWsEnvH))){ gWs.on=0; return 0; }
  return 1;
}
static void ws_stop(void){
  if(gWs.ctl){ ICoreWebView2Controller_Close(gWs.ctl); ICoreWebView2Controller_Release(gWs.ctl); gWs.ctl=NULL; }
  if(gWs.wv){ ICoreWebView2_Release(gWs.wv); gWs.wv=NULL; }
  if(gWs.env){ ICoreWebView2Environment_Release(gWs.env); gWs.env=NULL; }
  gWs.on=0; gWs.ready=0; gWs.nrect=0;
}
/* hook thread: does this desktop click belong to the scene? */
static int ws_hit(POINT pt,int wheel){
  if(!gWs.on||!gWs.ready||gSt.covered||!st_on_desktop(pt)) return 0; int x=pt.x-gSt.sx, y=pt.y-gSt.sy, hit=0; POINT c={x,y};
  EnterCriticalSection(&gWs.cs); for(int i=0;i<gWs.nrect&&!hit;i++) if(PtInRect(&gWs.rect[i],c)) hit=1; if(!hit&&wheel&&PtInRect(&gWs.wheel,c)) hit=1; LeaveCriticalSection(&gWs.cs);
  return hit;
}
/* dev: --stage-dump "dir" writes PNG snapshots of the page */
typedef struct { void* vtbl; LONG ref; IStream* st; } WsCap;
static HRESULT STDMETHODCALLTYPE ws_cap_done(void* s,HRESULT hr){ WsCap* c=s; if(c->st) IStream_Release(c->st); free(c); return S_OK; }
static ICoreWebView2CapturePreviewCompletedHandlerVtbl gWsCapV={(void*)ws_qi,(void*)ws_add,(void*)ws_rel,(void*)ws_cap_done};
static void ws_dump(void){
  static WCHAR dir[MAX_PATH]; static int init,ms=1000; if(!init){ init=1; WCHAR* v=wcsstr(GetCommandLineW(),L"--stage-dump \""); if(v){ v+=14; WCHAR* e=wcschr(v,L'"'); if(e&&e-v<MAX_PATH-1){ memcpy(dir,v,(e-v)*sizeof(WCHAR)); dir[e-v]=0; } } WCHAR* m=wcsstr(GetCommandLineW(),L"--stage-dump-ms "); if(m) ms=_wtoi(m+16); if(ms<100) ms=100; }
  if(!dir[0]||!gWs.wv||now()-gWs.dumpAt<(DWORD)ms||gWs.dumpN>=600) return; gWs.dumpAt=now();
  WCHAR f[MAX_PATH+32]; _snwprintf(f,MAX_PATH+32,L"%ls\\f%04d.png",dir,gWs.dumpN++); WsCap* c=calloc(1,sizeof *c); if(!c) return; c->vtbl=&gWsCapV;
  if(FAILED(SHCreateStreamOnFileEx(f,STGM_CREATE|STGM_WRITE,FILE_ATTRIBUTE_NORMAL,TRUE,NULL,&c->st))){ free(c); return; }
  if(FAILED(ICoreWebView2_CapturePreview(gWs.wv,COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,c->st,(ICoreWebView2CapturePreviewCompletedHandler*)c))){ IStream_Release(c->st); free(c); }
}
/* main-thread tick: track changes, covered state, pointer, audio level */
static void ws_tick(void){
  if(gWs.showAt&&now()>=gWs.showAt&&gWs.ctl){ gWs.showAt=0; ICoreWebView2Controller_put_IsVisible(gWs.ctl,TRUE); }
  DWORD t=now();
  if(t-gWs.coverChk>400){ gWs.coverChk=t; int cov=0; static int nocover=-1; if(nocover<0) nocover=gDev&&wcsstr(GetCommandLineW(),L"--stage-nocover");
    if(!gSt.preview&&!nocover){ HWND f=GetForegroundWindow(); if(f&&f!=gW&&IsWindowVisible(f)&&!IsIconic(f)){ WCHAR c[64]=L""; GetClassNameW(f,c,64);
        if(wcscmp(c,L"Progman")&&wcscmp(c,L"WorkerW")&&wcscmp(c,L"Shell_TrayWnd")){ RECT r; MONITORINFO mi={sizeof mi}; if(GetWindowRect(f,&r)&&GetMonitorInfoW(MonitorFromWindow(f,MONITOR_DEFAULTTONEAREST),&mi)) cov=IsZoomed(f)||(r.left<=mi.rcWork.left&&r.top<=mi.rcWork.top&&r.right>=mi.rcWork.right&&r.bottom>=mi.rcWork.bottom); if(cov&&(mi.rcMonitor.left!=gSt.sx||mi.rcMonitor.top!=gSt.sy)) cov=0; } } }
    gSt.covered=cov; if(gWs.ready&&gWs.visSent!=!cov){ gWs.visSent=!cov; WCHAR b[48]; _snwprintf(b,48,L"{\"type\":\"vis\",\"on\":%ls}",cov?L"false":L"true"); ICoreWebView2_PostWebMessageAsJson(gWs.wv,b); } }
  if(gPlaying) gSt.fallbackMs+=33;
  { WCHAR key[520]; _snwprintf(key,519,L"%ls\x1F%ls",gArtist,gTrack); key[519]=0; if(wcscmp(key,gSt.key)){ wcscpy(gSt.key,key); st_track_changed(); ws_state(1); } }
  if(!gWs.ready) return;
  { static DWORD ls; if(t-ls<250) goto pointer; ls=t; }
  { static int lm=-1; static WCHAR lp[MAX_PATH]; if(lm!=gWall.mode||wcscmp(lp,gWall.path)){ lm=gWall.mode; wcscpy(lp,gWall.path); ws_file(); ws_state(1); ws_video(); if(gWall.mode==2) wall_search_tick(); } }
  ws_state(0);
 pointer:
  if(gSt.covered) return;
  { POINT pt; GetCursorPos(&pt); int x=-1,y=-1; if(st_on_desktop(pt)){ x=pt.x-gSt.sx; y=pt.y-gSt.sy; }
    if(gDev){ WCHAR* v=wcsstr(GetCommandLineW(),L"--stage-ptr "); if(v) swscanf(v+12,L"%d,%d",&x,&y); } /* test harness: fixed pointer */
    if(gDev){ static int done; WCHAR* v=wcsstr(GetCommandLineW(),L"--stage-dblclick "); static DWORD t0; if(!t0) t0=t; if(v&&!done&&t-t0>14000){ int cx=0,cy=0; swscanf(v+17,L"%d,%d",&cx,&cy); done=1; ws_in(L"move",cx,cy,0); ws_in(L"down",cx,cy,0); ws_in(L"up",cx,cy,0); ws_in(L"down",cx,cy,0); ws_in(L"up",cx,cy,0); st_log("test dblclick at %d,%d",cx,cy); } }
    if(x!=gWs.lastX||y!=gWs.lastY){ gWs.lastX=x; gWs.lastY=y; ws_in(x<0?L"leave":L"move",x,y,0); } }
  if(t-gWs.lastPk>=50){ gWs.lastPk=t; float p=wall_peak(); if(fabsf(p-gWs.pkSent)>0.008f){ gWs.pkSent=p; WCHAR b[64]; _snwprintf(b,64,L"{\"type\":\"pk\",\"v\":%.3f}",p); ICoreWebView2_PostWebMessageAsJson(gWs.wv,b); } }
  if(gDev){ ws_dump(); static DWORD lb; if(t-lb>5000){ lb=t; st_log("adblock: %ld requests blocked",(long)gWs.blocked); } }
}
