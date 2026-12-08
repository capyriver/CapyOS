from pathlib import Path
p = Path('src/webstage.inc'); s = p.read_text(encoding='utf-8')
def rep(a, b):
    global s
    assert a in s, a[:100]; s = s.replace(a, b, 1)
# second route: MusicBrainz recording search by title (+ artist), then each recording's links, still verified by title
rep("  free(r); free(want); st_log(\"spotify: -> %ls\",id[0]?id:L\"none (search)\"); return id[0]!=0; }",
r'''  free(r);
  if(!id[0]&&title&&title[0]){
    char* t8=to_u8(title); char* a8=artist_hint[0]?to_u8(artist_hint):NULL; char qs[700]; if(a8) _snprintf(qs,700,"recording:\"%s\" AND artist:\"%s\"",t8,a8); else _snprintf(qs,700,"recording:\"%s\"",t8); qs[699]=0; free(t8); free(a8);
    char* qe=url_encode(qs); Sleep(1100); _snwprintf(path,1400,L"/ws/2/recording?query=%hs&fmt=json&limit=4",qe); path[1399]=0; free(qe);
    char* sr=http(L"musicbrainz.org",path,0,0); char rid[4][40]; int nr=0;
    if(sr){ const char* k=strstr(sr,"\"recordings\":["); for(const char* p2=k;p2&&nr<3&&(p2=strstr(p2,"{\"id\":\""));){ p2+=7; int c=0; while(c<36&&p2[c]&&p2[c]!='"'){ rid[nr][c]=p2[c]; c++; } rid[nr][c]=0; if(c==36) nr++; p2=strstr(p2,"\"releases\""); if(p2) p2=strstr(p2,"]}"); } free(sr); }
    for(int x=0;x<nr&&!id[0];x++){ Sleep(1100); _snwprintf(path,1400,L"/ws/2/recording/%hs?inc=url-rels+isrcs&fmt=json",rid[x]); path[1399]=0; char* m=http(L"musicbrainz.org",path,0,0); if(!m) continue;
      for(const char* t=m;!id[0]&&(t=strstr(t,"open.spotify.com/track/"));){ t+=23; WCHAR cand[24]; int c=0; while(c<22&&((t[c]>='a'&&t[c]<='z')||(t[c]>='A'&&t[c]<='Z')||(t[c]>='0'&&t[c]<='9'))){ cand[c]=(WCHAR)t[c]; c++; } cand[c]=0; if(c!=22) continue;
        int seen=0; for(int z=0;z<nt;z++) if(!wcscmp(tried[z],cand)) seen=1; if(seen||nt>=12) continue; wcscpy(tried[nt++],cand); if(spotify_title_ok(cand,want)) wcscpy(id,cand); }
      free(m); } }
  free(want); st_log("spotify: -> %ls",id[0]?id:L"none (search)"); return id[0]!=0; }''')
rep("static int spotify_track_id(const WCHAR* q,const WCHAR* title,WCHAR* id){", "static int spotify_track_id(const WCHAR* q,const WCHAR* title,const WCHAR* artist_hint,WCHAR* id){")
rep("if(spotify_track_id(job->q,job->title,id))", "if(spotify_track_id(job->q,job->title,job->artist,id))")
# focus back if any Spotify window holds it
rep("HWND cur=GetForegroundWindow(); if(now.app&&cur==now.app&&w.fg", "HWND cur=GetForegroundWindow(); int spfg=0; { DWORD pid=0; GetWindowThreadProcessId(cur,&pid); HANDLE ph=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid); if(ph){ WCHAR ex[MAX_PATH]; DWORD n=MAX_PATH; if(QueryFullProcessImageNameW(ph,0,ex,&n)) spfg=nb_contains_ci(PathFindFileNameW(ex),L\"spotify.exe\"); CloseHandle(ph); } }\n      if(now.app&&spfg&&w.fg")
rep("&&w.fg&&w.fg!=now.app&&IsWindow(w.fg)){ DWORD ft", "&&w.fg&&IsWindow(w.fg)){ DWORD ft")
p.write_text(s, encoding='utf-8', newline='\n'); print('fallback ok')
