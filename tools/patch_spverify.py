from pathlib import Path
p = Path('src/webstage.inc'); s = p.read_text(encoding='utf-8')
i = s.index('static int spotify_track_id(const WCHAR* q,WCHAR* id){'); j = s.index('/* YouTube Music: the top result of its own search')
s = s[:i] + r'''/* letters and digits only, lower case: "Pray for Me" == "pray-for-me!" */
static void norm_title(const char* in,char* out,int n){ int k=0; for(const unsigned char* p=(const unsigned char*)in;*p&&k<n-1;p++){ unsigned char c=*p; if(c>='A'&&c<='Z') c+=32; if((c>='a'&&c<='z')||(c>='0'&&c<='9')||c>=0x80) out[k++]=(char)c; } out[k]=0; }
static int spotify_title_ok(const WCHAR* id,const char* want){
  WCHAR path[200]; _snwprintf(path,200,L"/oembed?url=https://open.spotify.com/track/%ls",id); path[199]=0;
  char* r=http(L"open.spotify.com",path,0,0); if(!r) return 0; char t[300]=""; js_str(r,"title",t,300); free(r);
  char a[300],b[300]; norm_title(t,a,300); norm_title(want,b,300); int ok=a[0]&&b[0]&&(strstr(a,b)||strstr(b,a));
  st_log("spotify: %ls is '%hs' -> %s",id,t,ok?"match":"no"); return ok; }
/* Spotify: Deezer gives the recording's ISRC, MusicBrainz maps it to Spotify tracks; each candidate is checked by its title */
static int spotify_track_id(const WCHAR* q,const WCHAR* title,WCHAR* id){
  id[0]=0; char* u=to_u8(q); char* e=url_encode(u); free(u); WCHAR path[1400]; _snwprintf(path,1400,L"/search?q=%hs&limit=4",e); path[1399]=0; free(e);
  char* want=to_u8(title&&title[0]?title:q); char* r=http(L"api.deezer.com",path,0,0); if(!r){ free(want); st_log("spotify: deezer search failed"); return 0; }
  WCHAR tried[12][24]; int nt=0; const char* at=r;
  for(int n=0;n<4&&!id[0];n++){ const char* k=strstr(at,"\"isrc\":\""); if(!k) break; char isrc[32]=""; js_str(k,"isrc",isrc,32); at=k+8; if(!isrc[0]) continue;
    if(n) Sleep(1100); /* MusicBrainz allows one request per second */
    _snwprintf(path,1400,L"/ws/2/isrc/%hs?inc=url-rels&fmt=json",isrc); path[1399]=0; char* m=http(L"musicbrainz.org",path,0,0); if(!m) continue;
    for(const char* t=m;!id[0]&&(t=strstr(t,"open.spotify.com/track/"));){ t+=23; WCHAR cand[24]; int c=0; while(c<22&&((t[c]>='a'&&t[c]<='z')||(t[c]>='A'&&t[c]<='Z')||(t[c]>='0'&&t[c]<='9'))){ cand[c]=(WCHAR)t[c]; c++; } cand[c]=0; if(c!=22) continue;
      int seen=0; for(int z=0;z<nt;z++) if(!wcscmp(tried[z],cand)) seen=1; if(seen||nt>=12) continue; wcscpy(tried[nt++],cand);
      if(spotify_title_ok(cand,want)) wcscpy(id,cand); }
    free(m); }
  free(r); free(want); st_log("spotify: -> %ls",id[0]?id:L"none (search)"); return id[0]!=0; }
''' + s[j:]
a = 'if(spotify_track_id(job->q,id))'
assert a in s; s = s.replace(a, 'if(spotify_track_id(job->q,job->title,id))', 1)
# give the focus back even after Spotify took it: borrow its input queue for the call
a = 'if(now.app&&GetForegroundWindow()==now.app&&w.fg&&w.fg!=now.app&&IsWindow(w.fg)) SetForegroundWindow(w.fg); }'
assert a in s
s = s.replace(a, 'HWND cur=GetForegroundWindow(); if(now.app&&cur==now.app&&w.fg&&w.fg!=now.app&&IsWindow(w.fg)){ DWORD ft=GetWindowThreadProcessId(cur,NULL), me=GetCurrentThreadId(); AttachThreadInput(me,ft,TRUE); SetForegroundWindow(w.fg); SetFocus(w.fg); AttachThreadInput(me,ft,FALSE); } }', 1)
p.write_text(s, encoding='utf-8', newline='\n'); print('verify ok')
