from pathlib import Path
q=Path('src/webstage.inc'); t=q.read_text(encoding='utf-8')
i=t.index("static DWORD WINAPI ws_playtrack_thread(void* p){"); j=t.index("static void ws_action(WCHAR* m){")
t=t[:i]+r'''/* YouTube Music installed as a Chrome app: find chrome_proxy.exe and the profile that has it */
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
typedef struct { WCHAR q[600]; int album; } WsPlay;
static DWORD WINAPI ws_playtrack_thread(void* p){
  WsPlay* job=p; char* u=to_u8(job->q); char* e=url_encode(u); free(u); WCHAR* path=malloc((strlen(e)+80)*sizeof(WCHAR));
  _snwprintf(path,strlen(e)+80,L"/results?search_query=%hs&sp=EgIQAQ%%253D%%253D&hl=en",e);
  char* r=http(L"www.youtube.com",path,0,0); free(path); WCHAR vid[16]=L"";
  if(r){ const char* k=strstr(r,"\"videoId\":\""); if(k){ k+=11; int n=0; while(n<11&&k[n]&&k[n]!='"'){ vid[n]=(WCHAR)k[n]; n++; } vid[n==11?11:0]=0; } free(r); }
  WCHAR url[1400]; if(vid[0]) _snwprintf(url,1400,L"https://music.youtube.com/watch?v=%ls",vid); else _snwprintf(url,1400,L"https://music.youtube.com/search?q=%hs",e); url[1399]=0; free(e);
  WCHAR proxy[MAX_PATH],profile[64]; int launched=0;
  if(ytm_app(proxy,profile)){
    media_send("PAUSE"); /* the track playing now stops; the chosen one starts in the YouTube Music app */
    WCHAR cmd[2400]; _snwprintf(cmd,2400,L"\"%ls\" --profile-directory=\"%ls\" --app-id=%ls --app-launch-url-for-shortcuts-menu-item=\"%ls\"",proxy,profile,YTM_APP_ID,url); cmd[2399]=0;
    STARTUPINFOW si={sizeof si}; PROCESS_INFORMATION pi={0};
    if(gDev&&wcsstr(GetCommandLineW(),L"--stage-noexec")){ st_log("would run: %ls",cmd); launched=1; }
    else if(CreateProcessW(proxy,cmd,NULL,NULL,FALSE,0,NULL,NULL,&si,&pi)){ CloseHandle(pi.hThread); CloseHandle(pi.hProcess); launched=1; }
  }
  if(!launched){ if(gDev&&wcsstr(GetCommandLineW(),L"--stage-noexec")) st_log("would open: %ls",url); else ShellExecuteW(NULL,L"open",url,NULL,NULL,SW_SHOWNORMAL); }
  free(job); return 0;
}
/* double-click on a track: start it in the player CapyOS follows */
static void ws_play_track(const WCHAR* title,const WCHAR* artist,int album){
  int spotify=nb_contains_ci(gSessCur,L"spotify")||(gPlatform==PLATFORM_SPOTIFY&&!nb_contains_ci(gSessCur,L"cinhimbnkk"));
  if(spotify){ st_open_search(title,artist); return; }
  WsPlay* j=calloc(1,sizeof *j); if(!j) return; _snwprintf(j->q,600,L"%ls %ls",artist?artist:L"",title?title:L""); j->q[599]=0; j->album=album;
  HANDLE h=CreateThread(NULL,0,ws_playtrack_thread,j,0,NULL); if(h) CloseHandle(h); else free(j);
}
'''+t[j:]
# the noexec harness must still let playtrack through (it only logs inside the thread)
a="  if(gDev&&wcsstr(GetCommandLineW(),L\"--stage-noexec\")) return; /* test harness: log actions only */"
assert a in t
t=t.replace(a,"  if(gDev&&wcsstr(GetCommandLineW(),L\"--stage-noexec\")&&wcsncmp(m+2,L\"playtrack\",9)&&wcsncmp(m+2,L\"playalbum\",9)) return; /* test harness: log actions only */")
q.write_text(t,encoding='utf-8',newline='\n')
ps=Path('media-session.ps1'); s=ps.read_text(encoding='utf-8')
a="     elseif($cmd -eq 'NEXT') {"
assert a in s
s=s.replace(a,"     elseif($cmd -eq 'PAUSE') { [void](Await ($s.TryPauseAsync()) ([bool])) }\n"+a)
s=s.replace("# stdin  <- CapyOS: PLAY | NEXT","# stdin  <- CapyOS: PLAY | PAUSE | NEXT")
ps.write_text(s,encoding='utf-8',newline='\n')
print('play patched')
