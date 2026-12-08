from pathlib import Path
p = Path('src/webstage.inc'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:120]; s = s.replace(a, b, 1)

# keep the new YouTube Music window behind whatever the user was doing
rep("    WCHAR tt[160]=L\"\"; if(nw) GetWindowTextW(nw,tt,160);\n",
    "    WCHAR tt[160]=L\"\"; if(nw) GetWindowTextW(nw,tt,160);\n    { static HWND pushed; if(nw&&nw!=pushed&&!wasFg){ pushed=nw; SetWindowPos(nw,HWND_BOTTOM,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE); if(fg) SetForegroundWindow(fg); } }\n")

i = s.index("static DWORD WINAPI ws_playtrack_thread(void* p){"); j = s.index("static void ws_action(WCHAR* m){")
rep(s[i:j], r'''/* which streaming service a Windows media session belongs to */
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
static int spotify_track_id(const WCHAR* q,WCHAR* id){
  id[0]=0; char* u=to_u8(q); char* e=url_encode(u); free(u); WCHAR path[1400]; _snwprintf(path,1400,L"/search?q=%hs&limit=1",e); path[1399]=0; free(e);
  char* r=http(L"api.deezer.com",path,0,0); char isrc[32]=""; if(r){ js_str(r,"isrc",isrc,32); free(r); }
  if(!isrc[0]){ st_log("spotify: no isrc for %ls",q); return 0; }
  _snwprintf(path,1400,L"/ws/2/isrc/%hs?inc=url-rels&fmt=json",isrc); path[1399]=0;
  char* m=http(L"musicbrainz.org",path,0,0);
  if(m){ const char* k=strstr(m,"open.spotify.com/track/"); if(k){ k+=23; int i=0; while(i<22&&((k[i]>='a'&&k[i]<='z')||(k[i]>='A'&&k[i]<='Z')||(k[i]>='0'&&k[i]<='9'))){ id[i]=(WCHAR)k[i]; i++; } id[i==22?22:0]=0; } free(m); }
  st_log("spotify: isrc %hs -> %ls",isrc,id[0]?id:L"none"); return id[0]!=0; }
/* YouTube Music: the top result of its own search (the song itself) */
static int ytm_top(const WCHAR* q,WCHAR* vid){
  char* u=to_u8(q); size_t n=strlen(u); char* esc=malloc(n*2+1); size_t k=0; for(size_t i=0;i<n;i++){ char ch=u[i]; if(ch=='"'||ch=='\\') esc[k++]='\\'; esc[k++]=(ch=='\n'||ch=='\r'||ch=='\t')?' ':ch; } esc[k]=0; free(u);
  char* body=malloc(k+200); sprintf(body,"{\"context\":{\"client\":{\"clientName\":\"WEB_REMIX\",\"clientVersion\":\"1.20241106.01.00\",\"hl\":\"en\"}},\"query\":\"%s\"}",esc); free(esc);
  char* r=http(L"music.youtube.com",L"/youtubei/v1/search?prettyPrint=false",body,NULL); free(body); vid[0]=0;
  if(r){ const char* t=strstr(r,"\"videoId\":\""); if(t){ t+=11; int m=0; while(m<11&&t[m]&&t[m]!='"'){ vid[m]=(WCHAR)t[m]; m++; } vid[m==11?11:0]=0; } free(r); }
  return vid[0]!=0; }
/* the app window state before we hand it a track, so it does not jump in front of the user */
typedef struct { HWND fg; HWND app; int iconic; } WinKeep;
static BOOL CALLBACK find_proc_win(HWND h,LPARAM lp){ WinKeep* w=(WinKeep*)lp; DWORD pid=0; GetWindowThreadProcessId(h,&pid); if(!IsWindowVisible(h)||GetWindow(h,GW_OWNER)) return TRUE;
  HANDLE ph=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid); if(!ph) return TRUE; WCHAR ex[MAX_PATH]; DWORD n=MAX_PATH; int ok=QueryFullProcessImageNameW(ph,0,ex,&n)&&nb_contains_ci(PathFindFileNameW(ex),L"spotify.exe"); CloseHandle(ph);
  if(ok){ WCHAR t[8]; if(GetWindowTextW(h,t,8)>0){ w->app=h; return FALSE; } } return TRUE; }
static void spotify_keep(WinKeep* w){ w->fg=GetForegroundWindow(); w->app=NULL; EnumWindows(find_proc_win,(LPARAM)w); w->iconic=w->app?IsIconic(w->app):1; }
static void spotify_restore(WinKeep* w){ Sleep(1800); WinKeep now; spotify_keep(&now); if(!now.app) return;
  if(w->iconic||!w->app) ShowWindow(now.app,SW_SHOWMINNOACTIVE); else if(w->fg&&w->fg!=now.app){ SetWindowPos(now.app,HWND_BOTTOM,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE); SetForegroundWindow(w->fg); } }

static DWORD WINAPI ws_playtrack_thread(void* p){
  WsPlay* job=p; const WCHAR* sv=svc_now(); WCHAR svk[16]; wcsncpy(svk,sv,15); svk[15]=0;
  if(gDev&&wcsstr(GetCommandLineW(),L"--stage-ytm")) wcscpy(svk,L"ytm");
  if(gDev){ WCHAR* f=wcsstr(GetCommandLineW(),L"--stage-svc "); if(f){ swscanf(f+12,L"%15ls",svk); } }
  if(!svk[0]) wcscpy(svk,gPlatform==PLATFORM_YTMUSIC?L"ytm":L"spotify");
  st_log("play '%ls' in %ls",job->q,svk);
  char* u=to_u8(job->q); char* e=url_encode(u); free(u); WCHAR url[1400];
  if(!wcscmp(svk,L"spotify")){
    WCHAR id[24]; if(spotify_track_id(job->q,id)) _snwprintf(url,1400,L"spotify:track:%ls",id); else _snwprintf(url,1400,L"spotify:search:%hs",e); url[1399]=0;
    if(noexec()) st_log("would open: %ls",url); else { WinKeep w; spotify_keep(&w); open_quiet(url); spotify_restore(&w); }
  } else if(!wcscmp(svk,L"apple")){
    _snwprintf(url,1400,L"https://music.apple.com/search?term=%hs",e); url[1399]=0;
    if(noexec()) st_log("would open: %ls",url); else open_quiet(url);
  } else if(!wcscmp(svk,L"amazon")){
    _snwprintf(url,1400,L"https://music.amazon.com/search/%hs",e); url[1399]=0;
    if(noexec()) st_log("would open: %ls",url); else open_quiet(url);
  } else {
    WCHAR vid[16]=L""; ytm_top(job->q,vid);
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
  WsPlay* j=calloc(1,sizeof *j); if(!j) return; _snwprintf(j->q,600,L"%ls %ls",artist?artist:L"",title?title:L""); j->q[599]=0; j->album=album;
  HANDLE h=CreateThread(NULL,0,ws_playtrack_thread,j,0,NULL); if(h) CloseHandle(h); else free(j);
}
''')
# action + state
rep('  else if(!wcscmp(a,L"clock")&&arg){', '  else if(!wcscmp(a,L"svc")&&arg){ ws_svc(arg); ws_state(1); }\n  else if(!wcscmp(a,L"clock")&&arg){')
rep('  jb_s(&j,L",\\"date\\":"); jb_q(&j,date);', '  jb_s(&j,L",\\"date\\":"); jb_q(&j,date);\n  { WCHAR run[64]; svc_running(run,64); jb_s(&j,L",\\"svc\\":"); jb_q(&j,svc_now()); jb_s(&j,L",\\"svcs\\":"); jb_q(&j,run); }')
# signature must notice service changes
rep('|%ls|%ls",gTrack', '|%ls|%ls|%ls|%d",gTrack')
rep('gWs.fileUrl,date);', 'gWs.fileUrl,date,gSessCur,gSessN);')
p.write_text(s, encoding='utf-8', newline='\n'); print('svc patched')
