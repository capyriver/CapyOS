from pathlib import Path
c=Path('src/clip_web.inc'); s=c.read_text(encoding='utf-8')
def rep(t,a,b):
    assert a in t,a[:90]; return t.replace(a,b,1)
s=rep(s,"WCHAR pending[320]; WCHAR vid[16]; WCHAR key[520];","WCHAR pending[320]; WCHAR vid[16]; WCHAR vurl[700]; WCHAR key[520];")
# second source: Apple Music music video (no ads) when YouTube has nothing
s=rep(s,"  StRes* res=calloc(1,sizeof *res); if(res){ res->gen=j->gen; res->kind=6; res->lyrics=wd(vid); st_post(res); }",
"""  WCHAR* apple=NULL;
  if(!vid[0]){ WCHAR q2[600]; wcsncpy(q2,j->q,599); q2[599]=0; WCHAR* ov=wcsstr(q2,L" official video"); if(ov) *ov=0;
    char* u2=to_u8(q2); char* e2=url_encode(u2); free(u2); WCHAR* p2=malloc((strlen(e2)+80)*sizeof(WCHAR)); _snwprintf(p2,strlen(e2)+80,L"/search?term=%hs&entity=musicVideo&limit=1",e2); free(e2);
    char* r2=http(L"itunes.apple.com",p2,0,0); free(p2);
    if(r2){ const char* k=strstr(r2,"\\"previewUrl\\":\\""); if(k){ k+=14; const char* e=strchr(k,'"'); if(e&&e-k<690){ char t[700]; memcpy(t,k,(size_t)(e-k)); t[e-k]=0; apple=from_u8(t); } } free(r2); }
    st_log("clip apple music fallback: %ls",apple?apple:L"none"); }
  StRes* res=calloc(1,sizeof *res); if(res){ res->gen=j->gen; res->kind=6; res->lyrics=wd(vid); res->n=0; if(apple){ res->list=(StCard*)apple; res->n=1; apple=NULL; } st_post(res); }
  free(apple);""")
s=rep(s,"static void clip_found(LONG gen,const WCHAR* vid){\n","static void clip_found_url(LONG gen,const WCHAR* url){ if(gen!=gMv.gen||!gWall.enabled||gWall.mode!=2||!ws_is_on()) return; gMv.vid[0]=0; wcsncpy(gMv.vurl,url,699); gMv.vurl[699]=0; gAutoState=2; ws_video(); }\nstatic void clip_found(LONG gen,const WCHAR* vid){\n")
s=rep(s,"  gMv.accept=0; gMv.vid[0]=0;","  gMv.accept=0; gMv.vid[0]=0; gMv.vurl[0]=0;")
c.write_text(s,encoding='utf-8',newline='\n')
w=Path('src/wall.inc'); t=w.read_text(encoding='utf-8')
t=rep(t,"  if(r->kind==6){ clip_found(r->gen,r->lyrics); free(r->lyrics); free(r); return; }","  if(r->kind==6){ if(r->n==1&&r->list&&(!r->lyrics||!r->lyrics[0])) clip_found_url(r->gen,(WCHAR*)r->list); else clip_found(r->gen,r->lyrics); free(r->lyrics); free(r->list); free(r); return; }")
t=rep(t,"static void clip_found(LONG gen,const WCHAR* vid);","static void clip_found(LONG gen,const WCHAR* vid); static void clip_found_url(LONG gen,const WCHAR* url);")
w.write_text(t,encoding='utf-8',newline='\n')
ws=Path('src/webstage.inc'); u=ws.read_text(encoding='utf-8')
u=rep(u,"  if(gWall.mode==2&&gMv.vid[0]) jb_q(&j,gMv.vid); else jb_s(&j,L\"null\");","  if(gWall.mode==2&&gMv.vid[0]) jb_q(&j,gMv.vid); else jb_s(&j,L\"null\");\n  jb_s(&j,L\",\\\"url\\\":\"); jb_q(&j,(gWall.mode==2&&!gMv.vid[0])?gMv.vurl:L\"\");")
ws.write_text(u,encoding='utf-8',newline='\n')
j=Path('src/stage/stage.js'); v=j.read_text(encoding='utf-8')
v=rep(v,"      case 'video': S.video = m.id || null;","      case 'video': S.video = m.id || null; S.vurl = m.url || null;")
v=rep(v,"    const vid = S.mode === 2 && S.video, file = S.mode === 1 && S.file;","    const vid = S.mode === 2 && S.video, file = (S.mode === 1 && S.file) || (S.mode === 2 && !S.video && S.vurl) || null;")
v=rep(v,"if (el.fv.getAttribute('src') !== S.file) { el.fv.src = S.file;","if (el.fv.getAttribute('src') !== file) { el.fv.src = file;")
j.write_text(v,encoding='utf-8',newline='\n')
print('apple fallback patched')
