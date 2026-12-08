from pathlib import Path
p = Path('src/webstage.inc'); s = p.read_text(encoding='utf-8')
a = 'for(int n=0;n<4&&!id[0];n++){ const char* k=strstr(at,"\\"isrc\\":\\""); if(!k) break; char isrc[32]=""; js_str(k,"isrc",isrc,32); at=k+8; if(!isrc[0]) continue;'
assert a in s
b = ('char wn[300]; norm_title(want,wn,300); int used=0;\n'
     '  for(int n=0;n<8&&used<3&&!id[0];n++){ const char* k=strstr(at,"\\"isrc\\":\\""); if(!k) break; char isrc[32]=""; js_str(k,"isrc",isrc,32); at=k+8; if(!isrc[0]) continue;\n'
     '    { /* only results that are this song: the item title (just before its isrc) must match */ const char* tt=NULL; for(const char* q2=r;(q2=strstr(q2,"\\"title\\":\\""))&&q2<k;q2+=9) tt=q2; char it[300]="",itn[300]; if(tt) js_str(tt,"title",it,300); norm_title(it,itn,300);\n'
     '      if(!itn[0]||!wn[0]||!(strstr(itn,wn)||strstr(wn,itn))){ st_log("spotify: skip deezer \'%hs\'",it); continue; } used++; }')
s = s.replace(a, b, 1)
s = s.replace('/search?q=%hs&limit=4",e); path[1399]=0; free(e);\n  char* want=', '/search?q=%hs&limit=8",e); path[1399]=0; free(e);\n  char* want=', 1)
p.write_text(s, encoding='utf-8', newline='\n'); print('isrc match ok')
