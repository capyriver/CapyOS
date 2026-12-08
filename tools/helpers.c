/* next {...} object inside a JSON array; *p advances past it. Strings are skipped correctly. */
static int st_obj(const char** p,const char* end,const char** oa,const char** oe){
  const char* q=*p; while(q<end&&*q!='{'&&*q!=']') q++; if(q>=end||*q==']') return 0;
  int depth=0,str=0; const char* a=q;
  for(;q<end;q++){ char c=*q; if(str){ if(c=='\') q++; else if(c=='"') str=0; continue; } if(c=='"') str=1; else if(c=='{') depth++; else if(c=='}'){ if(--depth==0){ *oa=a; *oe=q+1; *p=q+1; return 1; } } }
  return 0;
}
static GpBitmap* art_from_url_w(const WCHAR* url){ if(!url||!url[0]) return NULL; char* u=to_u8(url); GpBitmap* b=art_from_url(u); free(u); return b; }
