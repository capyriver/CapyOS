from pathlib import Path
p = Path('src/webstage.inc'); s = p.read_text(encoding='utf-8')
i = s.index('static int spotify_track_id(const WCHAR* q,WCHAR* id){'); j = s.index('/* YouTube Music: the top result of its own search')
s = s[:i] + r'''static int spotify_track_id(const WCHAR* q,WCHAR* id){
  id[0]=0; char* u=to_u8(q); char* e=url_encode(u); free(u); WCHAR path[1400]; _snwprintf(path,1400,L"/search?q=%hs&limit=4",e); path[1399]=0; free(e);
  char* r=http(L"api.deezer.com",path,0,0); if(!r){ st_log("spotify: deezer search failed"); return 0; }
  /* releases of the same song carry different ISRCs; MusicBrainz knows the Spotify link for some of them */
  const char* at=r; for(int n=0;n<4&&!id[0];n++){ const char* k=strstr(at,"\"isrc\":\""); if(!k) break; char isrc[32]=""; js_str(k,"isrc",isrc,32); at=k+8; if(!isrc[0]) continue;
    if(n) Sleep(1100); /* MusicBrainz allows one request per second */
    _snwprintf(path,1400,L"/ws/2/isrc/%hs?inc=url-rels&fmt=json",isrc); path[1399]=0; char* m=http(L"musicbrainz.org",path,0,0);
    if(m){ const char* t=strstr(m,"open.spotify.com/track/"); if(t){ t+=23; int c=0; while(c<22&&((t[c]>='a'&&t[c]<='z')||(t[c]>='A'&&t[c]<='Z')||(t[c]>='0'&&t[c]<='9'))){ id[c]=(WCHAR)t[c]; c++; } id[c==22?22:0]=0; } free(m); }
    st_log("spotify: isrc %hs -> %ls",isrc,id[0]?id:L"none"); }
  free(r); return id[0]!=0; }
''' + s[j:]
p.write_text(s, encoding='utf-8', newline='\n'); print('ok')
