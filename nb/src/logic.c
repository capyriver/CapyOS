#include "logic.h"
#include <stdlib.h>
#include <string.h>

int wl(const WCH* s){int n=0; if(!s) return 0; while(s[n]) n++; return n;}
WCH* wdn(const WCH* s,int n){WCH* r=(WCH*)malloc((n+1)*sizeof(WCH)); if(n) memcpy(r,s,n*sizeof(WCH)); r[n]=0; return r;}
WCH* wd(const WCH* s){return wdn(s?s:(const WCH*)L"", s?wl(s):0);}
int is_cyr(WCH c){return (c>=0x410&&c<=0x44F)||c==0x401||c==0x451;}
int is_lat(WCH c){return (c>='a'&&c<='z')||(c>='A'&&c<='Z');}
int is_letter(WCH c){return is_cyr(c)||is_lat(c)||(c>=0xC0&&c<=0x24F);}
WCH up(WCH c){ if(c>='a'&&c<='z') return c-32; if(c>=0x430&&c<=0x44F) return c-0x20; if(c==0x451) return 0x401; if(c>=0xE0&&c<=0xFE&&c!=0xF7) return c-32; return c;}
WCH lo(WCH c){ if(c>='A'&&c<='Z') return c+32; if(c>=0x410&&c<=0x42F) return c+0x20; if(c==0x401) return 0x451; if(c>=0xC0&&c<=0xDE&&c!=0xD7) return c+32; return c;}
int cyr_ratio_pct(const WCH* s){int c=0,l=0; for(;*s;s++){ if(is_cyr(*s)) c++; else if(is_lat(*s)) l++; } if(c+l==0) return 0; return c*100/(c+l);}

static const WCH EN[] = L"`qwertyuiop[]asdfghjkl;'zxcvbnm,./~QWERTYUIOP{}ASDFGHJKL:\"ZXCVBNM<>?@#$^&";
static const WCH RU[] = L"ёйцукенгшщзхъфывапролджэячсмитьбю.ЁЙЦУКЕНГШЩЗХЪФЫВАПРОЛДЖЭЯЧСМИТЬБЮ,\"№;:?";

WCH* layout_convert(const WCH* s,int* toRu){
  int c=0,l=0,n=wl(s),i,j,m=wl(EN);
  for(i=0;i<n;i++){ if(is_cyr(s[i])) c++; else if(is_lat(s[i])) l++; }
  int dir = l>=c; /* 1: en->ru */
  if(toRu) *toRu=dir;
  WCH* r=wd(s);
  const WCH* from = dir?EN:RU; const WCH* to = dir?RU:EN;
  for(i=0;i<n;i++) for(j=0;j<m;j++) if(r[i]==from[j]){ r[i]=to[j]; break; }
  return r;
}

typedef struct {WCH* b; int n, cap;} SB;
static void sb_put(SB* s, WCH c){ if(s->n+2>s->cap){ s->cap=s->cap?s->cap*2:256; s->b=(WCH*)realloc(s->b,s->cap*sizeof(WCH)); } s->b[s->n++]=c; s->b[s->n]=0; }
static WCH* sb_done(SB* s){ if(!s->b) return wd((const WCH*)L""); return s->b; }
static int is_sp(WCH c){return c==' '||c=='\t'||c==0xA0;}

WCH* typograph(const WCH* s){
  SB o={0}; int n=wl(s), i, q=0;
  for(i=0;i<n;i++){
    WCH c=s[i];
    if(c=='.'&&i+2<n&&s[i+1]=='.'&&s[i+2]=='.'){ c=0x2026; i+=2; }
    if(is_sp(c)){
      int j=i; while(j<n&&is_sp(s[j])) j++;
      WCH nx = j<n?s[j]:0;
      if(nx==0||nx=='\n'||nx=='\r'){ i=j-1; continue; }               /* trailing spaces */
      if(o.n==0||o.b[o.n-1]=='\n'){ i=j-1; continue; }                 /* leading spaces */
      if(nx==','||nx=='.'||nx=='!'||nx=='?'||nx==';'||nx==':'||nx==')'||nx==0x2026||nx==0xBB){ i=j-1; continue; }
      if(o.b[o.n-1]=='('||o.b[o.n-1]==0xAB){ i=j-1; continue; }
      /* dash */
      if((nx=='-'&&j+1<n&&is_sp(s[j+1])) || (nx=='-'&&j+2<n&&s[j+1]=='-'&&is_sp(s[j+2]))){
        sb_put(&o,0xA0); sb_put(&o,0x2014); j += (s[j+1]=='-')?2:1;
        i=j-1; continue; /* following space handled next loop */
      }
      sb_put(&o,' '); i=j-1; continue;
    }
    if(c=='"'){
      WCH pv = o.n?o.b[o.n-1]:0;
      if(!q && (pv==0||is_sp(pv)||pv=='\n'||pv=='('||pv==0xA0)){ c=0xAB; q=1; }
      else if(q){ c=0xBB; q=0; }
      else { c=0xAB; q=1; }
    }
    sb_put(&o,c);
    if((c==','||c==';'||c==':'||c=='!'||c=='?'||c=='.'||c==0x2026) && i+1<n && is_letter(s[i+1])){
      if(c=='.'||c==0x2026){ if(up(s[i+1])==s[i+1] && lo(s[i+1])!=s[i+1] && i>0 && is_letter(s[i-1])) sb_put(&o,' '); }
      else if(c==':' && i+2<n && s[i+1]=='/' ) {}
      else sb_put(&o,' ');
    }
  }
  return sb_done(&o);
}

WCH* sentence_case(const WCH* s){
  WCH* r=wd(s); int n=wl(r), i, cap=1;
  for(i=0;i<n;i++){
    WCH c=r[i];
    if(is_letter(c)){ if(cap) r[i]=up(c); cap=0; }
    else if(c=='.'||c=='!'||c=='?'||c==0x2026||c=='\n') cap=1;
    else if(c>='0'&&c<='9') cap=0;
  }
  return r;
}

WCH* toggle_case(const WCH* s){
  WCH* r=wd(s); int n=wl(r), i, anyLow=0;
  for(i=0;i<n;i++) if(up(r[i])!=r[i]) {anyLow=1;break;}
  for(i=0;i<n;i++) r[i]= anyLow?up(r[i]):lo(r[i]);
  return r;
}

/* ---- tiny JSON helpers on UTF-16 ---- */
static const WCH* jws(const WCH* p){ while(*p==' '||*p=='\n'||*p=='\r'||*p=='\t') p++; return p; }
static int hexv(WCH c){ if(c>='0'&&c<='9') return c-'0'; if(c>='a'&&c<='f') return c-'a'+10; if(c>='A'&&c<='F') return c-'A'+10; return -1; }
static const WCH* jstr(const WCH* p, SB* out){ /* p at '"' */
  p++;
  while(*p && *p!='"'){
    WCH c=*p++;
    if(c=='\\'){
      WCH e=*p++; if(!e) break;
      switch(e){ case 'n': c='\n'; break; case 't': c='\t'; break; case 'r': c='\r'; break; case 'b': c=8; break; case 'f': c=12; break;
        case 'u': { int v=0,k; for(k=0;k<4&&*p;k++){ int h=hexv(*p++); if(h<0) break; v=v*16+h; } c=(WCH)v; break; }
        default: c=e; }
    }
    if(out) sb_put(out,c);
  }
  if(*p=='"') p++;
  return p;
}
static const WCH* jskip(const WCH* p){
  p=jws(p);
  if(*p=='"') return jstr(p,0);
  if(*p=='['||*p=='{'){
    int d=0;
    while(*p){
      if(*p=='"'){ p=jstr(p,0); continue; }
      if(*p=='['||*p=='{') d++;
      else if(*p==']'||*p=='}'){ d--; if(d==0){ p++; break; } }
      p++;
    }
    return p;
  }
  while(*p && *p!=',' && *p!=']' && *p!='}') p++;
  return p;
}

WCH* gtx_parse(const WCH* s, WCH lang[16]){
  SB o={0}; const WCH* p=jws(s);
  if(lang) lang[0]=0;
  if(*p!='[') return 0; p=jws(p+1);
  if(*p!='[') return 0; p=jws(p+1);
  while(*p){
    p=jws(p);
    if(*p=='['){
      p=jws(p+1);
      if(*p=='"') p=jstr(p,&o);
      /* skip rest of sentence array */
      while(*p){ p=jws(p); if(*p==','){ p=jskip(p+1); continue; } if(*p==']'){ p++; break; } p++; }
    } else if(*p==','){ p++; }
    else if(*p==']'){ p++; break; }
    else p=jskip(p);
  }
  p=jws(p);
  if(*p==','){ p=jskip(p+1); p=jws(p); if(*p==','){ p=jws(p+1); if(*p=='"'){ SB l={0}; p=jstr(p,&l); if(l.b&&lang){ int k; for(k=0;k<15&&l.b[k];k++) lang[k]=l.b[k]; lang[k]=0; } free(l.b);} } }
  return sb_done(&o);
}

typedef struct {int pos,len; WCH* s;} Fix;
static int fixcmp(const void* a,const void* b){ return ((const Fix*)a)->pos-((const Fix*)b)->pos; }
WCH* speller_apply(const WCH* orig, const WCH* json, int* nfix){
  Fix fx[512]; int nf=0; const WCH* p=jws(json);
  if(nfix) *nfix=0;
  if(*p!='[') return 0;
  p++;
  while(*p){
    p=jws(p);
    if(*p=='{'){
      Fix f={-1,0,0}; p++;
      while(*p){
        p=jws(p);
        if(*p=='}'){ p++; break; }
        if(*p==','){ p++; continue; }
        if(*p=='"'){
          SB k={0}; p=jstr(p,&k); p=jws(p); if(*p==':') p++; p=jws(p);
          const WCH* key = k.b? k.b : (const WCH*)L"";
          if(wl(key)==3 && key[0]=='p'&&key[1]=='o'&&key[2]=='s'){ f.pos=0; while(*p>='0'&&*p<='9'){ f.pos=f.pos*10+(*p-'0'); p++; } }
          else if(wl(key)==3 && key[0]=='l'&&key[1]=='e'&&key[2]=='n'){ f.len=0; while(*p>='0'&&*p<='9'){ f.len=f.len*10+(*p-'0'); p++; } }
          else if(wl(key)==1 && key[0]=='s' && *p=='['){
            p=jws(p+1);
            if(*p=='"'){ SB v={0}; p=jstr(p,&v); f.s=sb_done(&v); }
            while(*p && *p!=']'){ if(*p=='"'){ p=jstr(p,0); continue; } p++; }
            if(*p==']') p++;
          }
          else p=jskip(p);
          free(k.b);
        } else p++;
      }
      if(f.pos>=0 && f.s && nf<512) fx[nf++]=f; else free(f.s);
    } else if(*p==']') break;
    else if(*p==',') p++;
    else p++;
  }
  qsort(fx,nf,sizeof(Fix),fixcmp);
  SB o={0}; int n=wl(orig), i=0, k, applied=0;
  for(k=0;k<nf;k++){
    if(fx[k].pos<i || fx[k].pos+fx[k].len>n){ continue; }
    while(i<fx[k].pos) sb_put(&o,orig[i++]);
    const WCH* r=fx[k].s; while(*r) sb_put(&o,*r++);
    i+=fx[k].len; applied++;
  }
  while(i<n) sb_put(&o,orig[i++]);
  for(k=0;k<nf;k++) free(fx[k].s);
  if(nfix) *nfix=applied;
  return sb_done(&o);
}

char* url_encode(const char* s){
  size_t n=strlen(s); char* r=(char*)malloc(n*3+1); char* o=r; const char* hx="0123456789ABCDEF";
  for(;*s;s++){ unsigned char c=(unsigned char)*s;
    if((c>='a'&&c<='z')||(c>='A'&&c<='Z')||(c>='0'&&c<='9')||c=='-'||c=='_'||c=='.'||c=='~') *o++=c;
    else { *o++='%'; *o++=hx[c>>4]; *o++=hx[c&15]; } }
  *o=0; return r;
}

/* ===== LanguageTool /v2/check response -> apply replacements =====
   flags&1: skip pure spelling rules (MORFOLOGIK / HUNSPELL / SPELLER) — spelling already fixed by Yandex */
static int sbeq(const SB* k,const char* s){ int i=0; if(!k->b) return !*s; for(;s[i];i++) if(k->b[i]!=(WCH)(unsigned char)s[i]) return 0; return k->b[i]==0; }
static int sbpre(const SB* k,const char* s){ int i=0; if(!k->b) return 0; for(;s[i];i++) if(k->b[i]!=(WCH)(unsigned char)s[i]) return 0; return 1; }
static int sbhas(const SB* k,const char* s){ if(!k->b) return 0; int n=wl(k->b), m=(int)strlen(s), i, j; for(i=0;i+m<=n;i++){ for(j=0;j<m;j++) if(k->b[i+j]!=(WCH)(unsigned char)s[j]) break; if(j==m) return 1; } return 0; }
static const WCH* jnum(const WCH* p,int* v){ int neg=0,x=0; p=jws(p); if(*p=='-'){neg=1;p++;} while(*p>='0'&&*p<='9'){ x=x*10+(*p-'0'); p++; } while(*p=='.'||*p=='e'||*p=='E'||*p=='+'||*p=='-'||(*p>='0'&&*p<='9')) p++; *v=neg?-x:x; return p; }
static const WCH* jkey(const WCH* p,SB* k){ p=jstr(p,k); p=jws(p); if(*p==':') p++; return jws(p); }
static const WCH* lt_match(const WCH* p,Fix* f,SB* rule,SB* cat){
  p++;
  while(*p){
    p=jws(p);
    if(*p=='}'){ p++; break; }
    if(*p==','){ p++; continue; }
    if(*p!='"'){ p++; continue; }
    SB k={0}; p=jkey(p,&k);
    if(sbeq(&k,"offset")) p=jnum(p,&f->pos);
    else if(sbeq(&k,"length")) p=jnum(p,&f->len);
    else if(sbeq(&k,"replacements")&&*p=='['){
      p=jws(p+1);
      if(*p=='{'){ p++;
        while(*p){ p=jws(p); if(*p=='}'){ p++; break; } if(*p==','){ p++; continue; } if(*p!='"'){ p++; continue; }
          SB k2={0}; p=jkey(p,&k2);
          if(sbeq(&k2,"value")&&*p=='"'&&!f->s){ SB v={0}; p=jstr(p,&v); f->s=sb_done(&v); } else p=jskip(p);
          free(k2.b); }
      }
      { int d=1; while(*p&&d>0){ if(*p=='"'){ p=jstr(p,0); continue; } if(*p=='['||*p=='{') d++; else if(*p==']'||*p=='}') d--; p++; } }
    }
    else if(sbeq(&k,"rule")&&*p=='{'){ p++;
      while(*p){ p=jws(p); if(*p=='}'){ p++; break; } if(*p==','){ p++; continue; } if(*p!='"'){ p++; continue; }
        SB k2={0}; p=jkey(p,&k2);
        if(sbeq(&k2,"id")&&*p=='"') p=jstr(p,rule);
        else if(sbeq(&k2,"category")&&*p=='{'){ p++;
          while(*p){ p=jws(p); if(*p=='}'){ p++; break; } if(*p==','){ p++; continue; } if(*p!='"'){ p++; continue; }
            SB k3={0}; p=jkey(p,&k3); if(sbeq(&k3,"id")&&*p=='"') p=jstr(p,cat); else p=jskip(p); free(k3.b); }
        }
        else p=jskip(p);
        free(k2.b); }
    }
    else p=jskip(p);
    free(k.b);
  }
  return p;
}
WCH* lt_apply(const WCH* orig,const WCH* json,int* nfix,int flags){
  Fix fx[256]; int nf=0; const WCH* p=jws(json);
  if(nfix) *nfix=0;
  if(*p!='{') return 0;
  p++;
  while(*p){
    p=jws(p);
    if(*p=='}') break;
    if(*p==','){ p++; continue; }
    if(*p!='"'){ p++; continue; }
    SB k={0}; p=jkey(p,&k);
    if(sbeq(&k,"matches")&&*p=='['){
      p++;
      while(*p){
        p=jws(p);
        if(*p==']'){ p++; break; }
        if(*p==','){ p++; continue; }
        if(*p=='{'){
          Fix f={-1,0,0}; SB rule={0},cat={0}; p=lt_match(p,&f,&rule,&cat);
          int ok=f.pos>=0&&f.len>=0&&f.s&&nf<256;
          if(ok&&(sbeq(&cat,"STYLE")||sbeq(&cat,"REDUNDANCY")||sbeq(&cat,"PLAIN_ENGLISH")||sbeq(&cat,"WIKIPEDIA")||sbeq(&cat,"GENDER_NEUTRALITY")||sbeq(&cat,"COLLOQUIALISMS")||sbeq(&cat,"REPETITIONS_STYLE")||sbeq(&cat,"SEMANTICS"))) ok=0;
          if(ok&&sbeq(&rule,"Comma_before_kak")) ok=0; /* false positives after greetings: «Привет, как дела?» */
          if(ok&&(flags&1)&&(sbpre(&rule,"MORFOLOGIK")||sbpre(&rule,"HUNSPELL")||sbhas(&rule,"SPELLER")||sbhas(&rule,"SPELLING_RULE"))) ok=0;
          if(ok) fx[nf++]=f; else free(f.s);
          free(rule.b); free(cat.b);
        } else p=jskip(p);
      }
    } else p=jskip(p);
    free(k.b);
  }
  qsort(fx,nf,sizeof(Fix),fixcmp);
  SB o={0}; int n=wl(orig), i=0, kk, applied=0;
  for(kk=0;kk<nf;kk++){
    if(fx[kk].pos<i||fx[kk].pos+fx[kk].len>n) continue;
    { int same=wl(fx[kk].s)==fx[kk].len; for(int q=0;same&&q<fx[kk].len;q++) if(fx[kk].s[q]!=orig[fx[kk].pos+q]) same=0; if(same) continue; }
    while(i<fx[kk].pos) sb_put(&o,orig[i++]);
    const WCH* r=fx[kk].s; while(*r) sb_put(&o,*r++);
    i+=fx[kk].len; applied++;
  }
  while(i<n) sb_put(&o,orig[i++]);
  for(kk=0;kk<nf;kk++) free(fx[kk].s);
  if(nfix) *nfix=applied;
  return sb_done(&o);
}

/* ===== local grammar & punctuation rules (RU + EN), conservative ===== */
#define GW(x) (const WCH*)L##x
static WCH gl_lw(WCH c){ c=lo(c); return c==0x451?0x435:c; }
static int gl_wc(WCH c){ return is_letter(c)||(c>='0'&&c<='9'); }
static int gl_sp(WCH c){ return c==' '||c=='\t'||c==0xA0; }
static int gl_islow(WCH c){ return is_letter(c)&&up(c)!=c; }
static int gl_isup(WCH c){ return is_letter(c)&&lo(c)!=c; }
typedef struct { int s,e; unsigned char prot; } GT;
static int gl_eq(const WCH* t,const GT* k,const WCH* w){ int i=0; for(;k->s+i<k->e;i++){ if(!w[i]) return 0; if(gl_lw(t[k->s+i])!=gl_lw(w[i])) return 0; } return w[i]==0; }
static int gl_in(const WCH* t,const GT* k,const WCH* const* L){ for(;*L;L++) if(gl_eq(t,k,*L)) return 1; return 0; }

static const WCH* const GL_SUB[]={GW("что"),GW("чтобы"),GW("чтоб"),GW("если"),GW("когда"),GW("хотя"),GW("будто"),GW("словно"),GW("поскольку"),GW("ибо"),
  GW("где"),GW("куда"),GW("откуда"),GW("почему"),GW("зачем"),GW("отчего"),GW("зато"),GW("однако"),GW("но"),GW("а"),GW("как"),
  GW("кто"),GW("кого"),GW("кому"),GW("кем"),GW("чего"),GW("чему"),GW("чем"),GW("чём"),
  GW("который"),GW("которая"),GW("которое"),GW("которые"),GW("которого"),GW("которой"),GW("котором"),GW("которому"),GW("которым"),GW("которыми"),GW("которых"),GW("которую"),
  GW("чей"),GW("чья"),GW("чьё"),GW("чьи"),GW("чьего"),GW("чьей"),0};
static const WCH* const GL_REL[]={GW("который"),GW("которая"),GW("которое"),GW("которые"),GW("которого"),GW("которой"),GW("котором"),GW("которому"),GW("которым"),GW("которыми"),GW("которых"),GW("которую"),
  GW("что"),GW("чего"),GW("чему"),GW("чем"),GW("чём"),GW("кто"),GW("кого"),GW("кому"),GW("кем"),GW("ком"),GW("чей"),GW("чья"),GW("чьё"),GW("чьи"),GW("чьего"),GW("чьей"),0};
static const WCH* const GL_PREP[]={GW("в"),GW("во"),GW("на"),GW("с"),GW("со"),GW("о"),GW("об"),GW("обо"),GW("к"),GW("ко"),GW("по"),GW("у"),GW("из"),GW("за"),GW("для"),GW("от"),GW("до"),
  GW("при"),GW("про"),GW("через"),GW("без"),GW("над"),GW("под"),GW("перед"),GW("между"),GW("из-за"),GW("из-под"),GW("около"),GW("после"),GW("ради"),0};
/* previous word blocks a comma before the conjunction */
static const WCH* const GL_NOPREV[]={GW("и"),GW("или"),GW("либо"),GW("а"),GW("но"),GW("да"),GW("не"),GW("ни"),GW("же"),GW("ли"),GW("бы"),GW("вот"),GW("только"),GW("лишь"),GW("именно"),
  GW("даже"),GW("ещё"),GW("уже"),GW("просто"),GW("особенно"),GW("тем"),GW("чем"),GW("так"),GW("потому"),GW("оттого"),GW("затем"),GW("того"),GW("тому"),GW("ну"),GW("хоть"),GW("хотя"),
  GW("что"),GW("как"),GW("когда"),GW("если"),GW("чтобы"),GW("где"),GW("кто"),GW("однако"),GW("зато"),GW("будто"),GW("словно"),GW("раз"),GW("пока"),GW("причём"),GW("притом"),
  GW("это"),GW("всё"),GW("все"),GW("почти"),GW("ровно"),GW("точно"),0};
static const WCH* const GL_KAK_PREV[]={GW("также"),GW("тогда"),GW("совсем"),GW("совершенно"),0};
static const WCH* const GL_KAK_NEXT[]={GW("раз"),GW("можно"),GW("минимум"),GW("максимум"),GW("следует"),GW("нельзя"),GW("бы"),GW("никогда"),GW("всегда"),GW("обычно"),GW("правило"),GW("ни"),GW("нибудь"),GW("то"),0};
/* multiword conjunctions: comma goes before the first word, none inside */
static const WCH* const GL_MW[][5]={
  {GW("потому"),GW("что"),0},{GW("потому"),GW("как"),0},{GW("так"),GW("как"),0},{GW("так"),GW("что"),0},{GW("тогда"),GW("как"),0},
  {GW("для"),GW("того"),GW("чтобы"),0},{GW("с"),GW("тем"),GW("чтобы"),0},{GW("несмотря"),GW("на"),GW("то"),GW("что")},{GW("в"),GW("то"),GW("время"),GW("как")},
  {GW("после"),GW("того"),GW("как"),0},{GW("до"),GW("того"),GW("как"),0},{GW("перед"),GW("тем"),GW("как"),0},{GW("с"),GW("тех"),GW("пор"),GW("как")},{GW("прежде"),GW("чем"),0},
  {GW("вместо"),GW("того"),GW("чтобы"),0},{GW("в"),GW("случае"),GW("если"),0},{GW("при"),GW("условии"),GW("что"),0},{GW("из-за"),GW("того"),GW("что"),0},
  {GW("благодаря"),GW("тому"),GW("что"),0},{GW("оттого"),GW("что"),0},{GW("тем"),GW("более"),GW("что"),0},{GW("так"),GW("же"),GW("как"),0},{GW("то"),GW("есть"),0},{0}};
/* introductory words: commas on both sides */
static const WCH* const GL_INTRO1[]={GW("конечно"),GW("наверное"),GW("наверно"),GW("кстати"),GW("например"),GW("во-первых"),GW("во-вторых"),GW("в-третьих"),GW("видимо"),GW("впрочем"),
  GW("вероятно"),GW("разумеется"),GW("безусловно"),GW("пожалуйста"),GW("по-моему"),GW("по-твоему"),GW("по-вашему"),GW("по-видимому"),GW("пожалуй"),GW("итак"),0};
static const WCH* const GL_INTRO2[][3]={{GW("к"),GW("сожалению")},{GW("к"),GW("счастью")},{GW("в"),GW("общем")},{GW("честно"),GW("говоря")},{GW("между"),GW("прочим")},
  {GW("скорее"),GW("всего")},{GW("в"),GW("принципе")},{GW("кроме"),GW("того")},{GW("как"),GW("правило")},{GW("как"),GW("обычно")},{GW("в"),GW("частности")},{0}};
static const WCH* const GL_CONJ[]={GW("и"),GW("а"),GW("но"),GW("или"),GW("да"),GW("ну"),GW("же"),GW("and"),GW("but"),GW("or"),0};
static const WCH* const GL_GREET[]={GW("привет"),GW("приветик"),GW("приветствую"),GW("здравствуй"),GW("здравствуйте"),GW("здорово"),GW("ок"),GW("окей"),GW("ладно"),
  GW("hi"),GW("hello"),GW("hey"),GW("ok"),GW("okay"),GW("yes"),GW("yeah"),0};
static const WCH* const GL_GREET2[][3]={{GW("доброе"),GW("утро")},{GW("добрый"),GW("день")},{GW("добрый"),GW("вечер")},{GW("доброй"),GW("ночи")},{GW("good"),GW("morning")},{GW("good"),GW("evening")},{GW("good"),GW("afternoon")},{0}};
static const WCH* const GL_DA_NEXT[]={GW("ладно"),GW("нет"),GW("ну"),GW("уж"),GW("и"),GW("ещё"),GW("вот"),GW("так"),GW("же"),GW("ли"),GW("здравствует"),GW("будет"),GW("разве"),0};
static const WCH* const GL_BUT_NOPREV[]={GW("and"),GW("or"),GW("not"),GW("nothing"),GW("anything"),GW("all"),GW("everything"),GW("everyone"),GW("nobody"),GW("last"),GW("but"),0};
/* question detection */
static const WCH* const GL_Q_RU[]={GW("как"),GW("что"),GW("где"),GW("когда"),GW("почему"),GW("зачем"),GW("кто"),GW("куда"),GW("откуда"),GW("сколько"),GW("отчего"),GW("чей"),GW("чья"),GW("чьё"),GW("чьи"),
  GW("который"),GW("которая"),GW("кого"),GW("кому"),GW("чего"),GW("чем"),GW("разве"),GW("неужели"),GW("доколе"),0};
static const WCH* const GL_Q_ADJ[]={GW("какой"),GW("какая"),GW("какое"),GW("какие"),GW("каких"),GW("каким"),GW("какую"),GW("какого"),GW("какому"),GW("каком"),GW("какими"),0};
static const WCH* const GL_Q_VERB[]={GW("можешь"),GW("можете"),GW("сможешь"),GW("сможете"),GW("хочешь"),GW("хотите"),GW("знаешь"),GW("знаете"),GW("помнишь"),GW("помните"),
  GW("будешь"),GW("будете"),GW("пойдёшь"),GW("пойдете"),GW("придёшь"),GW("придёте"),GW("понимаешь"),GW("понимаете"),GW("слышишь"),GW("слышите"),GW("видишь"),GW("видите"),0};
static const WCH* const GL_Q_ANY[]={GW("разве"),GW("неужели"),0};
static const WCH* const GL_EXCL[]={GW("хорошо"),GW("здорово"),GW("прекрасно"),GW("красиво"),GW("классно"),GW("круто"),GW("интересно"),GW("приятно"),GW("жаль"),GW("странно"),
  GW("плохо"),GW("ужасно"),GW("страшно"),GW("весело"),GW("грустно"),GW("обидно"),GW("удивительно"),GW("замечательно"),GW("чудесно"),GW("мило"),GW("же"),0};
static const WCH* const GL_PRON[]={GW("ты"),GW("вы"),GW("а"),GW("он"),GW("она"),GW("оно"),GW("они"),GW("мы"),GW("и"),0};
static const WCH* const GL_Q_END[]={GW("как"),GW("где"),GW("что"),GW("куда"),GW("когда"),GW("почему"),GW("зачем"),GW("сколько"),GW("кто"),GW("откуда"),0};
static const WCH* const GL_ROLE[]={GW("работа"),GW("выступа"),GW("использ"),GW("рассматрива"),GW("восприн"),GW("извест"),GW("служ"),GW("подходит"),GW("годится"),GW("работу"),0};
static const WCH* const GL_PRON2[]={GW("я"),GW("ты"),GW("вы"),GW("он"),GW("она"),GW("оно"),GW("они"),GW("мы"),0};
static const WCH* const GL_Q_EN[]={GW("what"),GW("why"),GW("how"),GW("who"),GW("whom"),GW("whose"),GW("where"),GW("when"),GW("which"),0};
static const WCH* const GL_AUX_EN[]={GW("is"),GW("are"),GW("am"),GW("was"),GW("were"),GW("do"),GW("does"),GW("did"),GW("can"),GW("could"),GW("will"),GW("would"),GW("should"),GW("shall"),
  GW("may"),GW("might"),GW("have"),GW("has"),GW("had"),GW("isn't"),GW("aren't"),GW("wasn't"),GW("weren't"),GW("don't"),GW("doesn't"),GW("didn't"),GW("can't"),GW("couldn't"),
  GW("won't"),GW("wouldn't"),GW("shouldn't"),GW("haven't"),GW("hasn't"),0};
static const WCH* const GL_SUBJ_EN[]={GW("i"),GW("you"),GW("we"),GW("they"),GW("he"),GW("she"),GW("it"),GW("there"),GW("this"),GW("that"),GW("these"),GW("those"),GW("someone"),
  GW("somebody"),GW("anyone"),GW("anybody"),GW("everyone"),GW("everybody"),GW("your"),GW("my"),GW("his"),GW("her"),GW("their"),GW("our"),GW("its"),GW("u"),0};
static const WCH* const GL_LEAD[]={GW("привет"),GW("приветик"),GW("здравствуй"),GW("здравствуйте"),GW("ну"),GW("а"),GW("и"),GW("слушай"),GW("слушайте"),GW("кстати"),GW("ладно"),
  GW("ок"),GW("окей"),GW("так"),GW("hi"),GW("hello"),GW("hey"),GW("so"),GW("and"),GW("but"),GW("ok"),GW("okay"),GW("well"),GW("oh"),0};
static const WCH* const GL_ABBR[]={GW("etc"),GW("vs"),GW("ул"),GW("руб"),GW("тыс"),GW("млн"),GW("млрд"),GW("см"),GW("им"),GW("стр"),GW("рис"),GW("гл"),GW("др"),GW("пр"),
  GW("проф"),GW("акад"),GW("кв"),GW("корп"),GW("обл"),GW("тел"),GW("мин"),GW("сек"),GW("коп"),GW("доп"),GW("англ"),GW("рус"),GW("напр"),GW("jr"),GW("sr"),GW("dr"),GW("mr"),GW("mrs"),GW("ms"),GW("no"),0};

static int gl_tok(const WCH* t,int n,GT* T,int max){
  int nt=0,i=0;
  while(i<n&&nt<max){
    if(!gl_wc(t[i])){ i++; continue; }
    int s=i; while(i<n&&(gl_wc(t[i])||((t[i]=='-'||t[i]=='\''||t[i]==0x2019)&&i>s&&i+1<n&&gl_wc(t[i+1])))) i++;
    /* chunk = surrounding non-space run */
    int a=s,b=i; while(a>0&&!gl_sp(t[a-1])&&t[a-1]!='\n'&&t[a-1]!='\r') a--; while(b<n&&!gl_sp(t[b])&&t[b]!='\n'&&t[b]!='\r') b++;
    int prot=0;
    for(int k=a;k<b;k++){ WCH c=t[k];
      if(c=='@'||c=='/'||c=='\\'||c=='_'||c=='#'||c=='='||c=='<'||c=='>'||c=='{'||c=='}'||c=='['||c==']'||c=='|'||c=='~'||c=='$'||c=='%'||c=='^'||c=='&'||c=='*'||c=='+') prot=1;
      if(c=='.'&&k+1<b&&gl_wc(t[k+1])&&k>a&&gl_wc(t[k-1])) prot=1;
      if(c==':'&&k+1<b&&gl_wc(t[k+1])) prot=1; }
    GT g={s,i,(unsigned char)prot}; T[nt++]=g;
  }
  return nt;
}
/* is position p (index of '.', '!', '?', '…') a sentence end? */
static int gl_term_at(const WCH* t,int n,int p,const GT* T,int nt){
  WCH c=t[p];
  if(!(c=='.'||c=='!'||c=='?'||c==0x2026)) return 0;
  if(p+1<n&&!gl_sp(t[p+1])&&t[p+1]!='\n'&&t[p+1]!='\r'&&t[p+1]!='"'&&t[p+1]!=0xBB&&t[p+1]!=')'&&t[p+1]!='.'&&t[p+1]!='!'&&t[p+1]!='?') return 0;
  if(c=='.'){
    if(p+1<n&&t[p+1]=='.') return 0;
    if(p>0&&t[p-1]=='.'){ int q=p; while(q>0&&t[q-1]=='.') q--; if(p-q>=2) return 0; } /* "..." -> not a hard end */
    for(int k=0;k<nt;k++) if(T[k].e==p){ if(T[k].prot) return 0; int len=T[k].e-T[k].s; if(len<=1&&is_letter(t[T[k].s])) return 0; if(gl_in(t,&T[k],GL_ABBR)) return 0; if(len==2&&gl_isup(t[T[k].s])&&gl_islow(t[T[k].s+1])&&is_lat(t[T[k].s])) return 0; break; }
  }
  if(c==0x2026) return 0;
  return 1;
}
/* scan back from s over spaces/openers: 2 = sentence start, 1 = clause start, 0 = inside */
static int gl_ctx(const WCH* t,int n,int s,const GT* T,int nt,int* contLine){
  int p=s-1;
  while(p>=0&&(gl_sp(t[p])||t[p]==0xAB||t[p]=='"'||t[p]=='('||t[p]==0x201C||t[p]==0x201E||t[p]=='\'')) p--;
  if(p<0) return 2;
  if(t[p]=='\n'||t[p]=='\r') return (contLine&&*contLine)?0:2;
  if(gl_term_at(t,n,p,T,nt)) return 2;
  if(t[p]=='-'||t[p]==0x2014||t[p]==0x2013){ int q=p-1; while(q>=0&&gl_sp(t[q])) q--; if(q<0||t[q]=='\n') return 2; return 1; }
  if(t[p]==','||t[p]==';'||t[p]==':'||t[p]=='('||t[p]=='.'||t[p]=='!'||t[p]=='?'||t[p]==0x2026||t[p]==')'||t[p]=='"'||t[p]==0xBB) return 1;
  return 0;
}
static int gl_gap_sp(const WCH* t,int a,int b){ if(b<=a) return 0; for(int i=a;i<b;i++) if(!gl_sp(t[i])) return 0; return 1; }

static WCH* gl_spacing(const WCH* s,int* cnt){
  SB o={0}; int n=wl(s), i;
  for(i=0;i<n;i++){
    WCH c=s[i];
    if(c==' '||c=='\t'){
      int j=i; while(j<n&&(s[j]==' '||s[j]=='\t')) j++;
      WCH nx=j<n?s[j]:0; int ls=(o.n==0||o.b[o.n-1]=='\n');
      if(nx==0||nx=='\n'||nx=='\r'){ i=j-1; continue; }
      if(ls){ while(i<j) sb_put(&o,s[i++]); i=j-1; continue; }
      if((nx==','||nx=='.'||nx=='!'||nx=='?'||nx==';')&&o.n&&gl_wc(o.b[o.n-1])&&!(nx=='.'&&j+1<n&&(s[j+1]=='.'||gl_wc(s[j+1])))&&!(j+1<n&&s[j+1]==nx)&&!(nx!=','&&nx!=';'&&j+1<n&&gl_wc(s[j+1]))){ (*cnt)++; i=j-1; continue; }
      if(nx=='-'&&j+1<n&&s[j+1]==' '&&o.n&&gl_wc(o.b[o.n-1])&&j+2<n&&gl_wc(s[j+2])){ sb_put(&o,' '); sb_put(&o,0x2014); (*cnt)++; i=j; continue; }
      if(j-i>1){ sb_put(&o,' '); i=j-1; continue; }
      sb_put(&o,c); continue;
    }
    sb_put(&o,c);
    if((c==','||c==';')&&o.n>=2&&i+1<n&&is_letter(o.b[o.n-2])&&is_letter(s[i+1])){
      int a=i; while(a>0&&!gl_sp(s[a-1])&&s[a-1]!='\n') a--; int b=i; while(b<n&&!gl_sp(s[b])&&s[b]!='\n') b++;
      int code=0; for(int k=a;k<b;k++) if(s[k]=='/'||s[k]=='@'||s[k]=='='||s[k]=='('||s[k]=='_'||s[k]=='.') code=1;
      if(!code){ sb_put(&o,' '); (*cnt)++; } }
    else if((c=='.'||c=='!'||c=='?')&&i>=2&&i+2<n&&gl_islow(s[i-1])&&gl_islow(s[i-2])&&gl_isup(s[i+1])&&gl_islow(s[i+2])){
      int b=i+1; int code=0; while(b<n&&!gl_sp(s[b])&&s[b]!='\n'){ if(s[b]=='/'||s[b]=='@'||s[b]=='.'||s[b]=='='||s[b]=='_') code=1; b++; }
      int a=i; while(a>0&&!gl_sp(s[a-1])&&s[a-1]!='\n'){ if(s[a-1]=='/'||s[a-1]=='@'||s[a-1]=='.'||s[a-1]=='_') code=1; a--; }
      if(!code){ sb_put(&o,' '); (*cnt)++; } }
    else if((c=='.'||c=='!'||c=='?')&&i>=3&&i+3<n&&is_cyr(s[i-1])&&is_cyr(s[i-2])&&is_cyr(s[i-3])&&is_cyr(s[i+1])&&is_cyr(s[i+2])&&is_cyr(s[i+3])){
      int a=i; while(a>0&&is_cyr(s[a-1])) a--; int ok=(a==0||gl_sp(s[a-1])||s[a-1]=='\n'||s[a-1]=='('||s[a-1]==',');
      int b=i+1; while(b<n&&is_cyr(s[b])) b++; if(b<n&&!(gl_sp(s[b])||s[b]=='\n'||s[b]==','||s[b]=='.'||s[b]=='!'||s[b]=='?'||s[b]==':'||s[b]==';')) ok=0;
      if(ok){ sb_put(&o,' '); (*cnt)++; } }
  }
  return sb_done(&o);
}

static int gl_bullet(const WCH* t,int ls,int le){
  int p=ls; while(p<le&&gl_sp(t[p])) p++;
  if(p>=le) return 0;
  WCH c=t[p];
  if(c=='-'||c==0x2014||c==0x2013||c==0x2022||c=='*'||c==0xB7||c=='>'||c==0x2023||c==0x25CF) return 1;
  if(c>='0'&&c<='9'){ while(p<le&&t[p]>='0'&&t[p]<='9') p++; if(p<le&&(t[p]=='.'||t[p]==')')) return 1; }
  return 0;
}
/* lines that continue a wrapped paragraph: previous line long and unterminated, this one starts lowercase */
static int gl_is_cont(const WCH* t,int ls,int prevLs,int prevLe){
  if(prevLs<0) return 0;
  int q=prevLe-1; while(q>=prevLs&&gl_sp(t[q])) q--;
  if(q<prevLs) return 0;
  if(prevLe-prevLs<70) return 0;
  if(!(gl_wc(t[q])||t[q]==','||t[q]=='-')) return 0;
  int p=ls; while(t[p]&&gl_sp(t[p])) p++;
  return gl_islow(t[p]);
}

static WCH* gl_terminal(const WCH* s,int* cnt){
  int n=wl(s); GT* T=(GT*)malloc(sizeof(GT)*(n/2+4)); int nt=gl_tok(s,n,T,n/2+4);
  char* add=(char*)calloc(n+1,1);
  int ls=0, pls=-1, ple=-1;
  while(ls<=n){
    int le=ls; while(le<n&&s[le]!='\n') le++;
    int lineEnd=le; if(lineEnd>ls&&s[lineEnd-1]=='\r') lineEnd--;
    int q=lineEnd-1; while(q>=ls&&gl_sp(s[q])) q--;
    if(q>=ls&&gl_wc(s[q])&&!gl_bullet(s,ls,lineEnd)){
      /* next line continuation? */
      int cont=0; if(le<n){ int nl=le+1, nle=nl; while(nle<n&&s[nle]!='\n') nle++; if(gl_is_cont(s,nl,ls,lineEnd)) cont=1; }
      /* last sentence start */
      int ss=ls; for(int p=ls;p<q;p++) if(gl_term_at(s,n,p,T,nt)) ss=p+1;
      int k0=-1,k1=-1; for(int k=0;k<nt;k++){ if(T[k].s>=ss&&T[k].e<=q+1){ if(k0<0) k0=k; k1=k; } }
      if(!cont&&k0>=0&&!T[k1].prot&&T[k1].e==q+1){
        int nw=k1-k0+1, k=k0;
        for(;;){ if(k<k1&&gl_in(s,&T[k],GL_LEAD)){ k++; continue; } int g2=0; for(int g=0;GL_GREET2[g][0];g++) if(k+1<k1&&gl_eq(s,&T[k],GL_GREET2[g][0])&&gl_eq(s,&T[k+1],GL_GREET2[g][1])) g2=1; if(g2){ k+=2; continue; } break; }
        int comma=0; for(int p=T[k].s;p<=q;p++) if(s[p]==','||s[p]==';'||s[p]==':'||s[p]==0x2014) comma=1;
        int rest=k1-k+1, isq=0;
        if(gl_in(s,&T[k],GL_Q_RU)&&!comma) isq=1;
        if(gl_in(s,&T[k],GL_Q_ADJ)&&!comma&&rest>=3) isq=1;
        if(gl_in(s,&T[k],GL_Q_VERB)&&!comma&&rest>=2) isq=1;
        if(rest>=2&&gl_eq(s,&T[k+1],GW("ли"))&&!comma&&!gl_eq(s,&T[k],GW("вряд"))&&!gl_eq(s,&T[k],GW("едва"))) isq=1;
        if(isq&&gl_eq(s,&T[k],GW("как"))&&rest>=2&&gl_in(s,&T[k+1],GL_EXCL)) isq=0;
        if(!isq&&!comma&&nw<=4&&nw>=2&&gl_in(s,&T[k0],GL_PRON)&&gl_in(s,&T[k1],GL_Q_END)) isq=1;
        for(int j=k0;j<=k1;j++) if(gl_in(s,&T[j],GL_Q_ANY)) isq=1;
        if(gl_in(s,&T[k],GL_Q_EN)&&!comma&&!(rest>=2&&(gl_eq(s,&T[k+1],GW("a"))||gl_eq(s,&T[k+1],GW("an"))))) isq=1;
        if(gl_in(s,&T[k],GL_AUX_EN)&&rest>=2&&gl_in(s,&T[k+1],GL_SUBJ_EN)&&!comma) isq=1;
        int greet=1; for(int j=k0;j<=k1;j++) if(!gl_in(s,&T[j],GL_GREET)){ greet=0; break; }
        if(nw==2&&!greet){ for(int g=0;GL_GREET2[g][0];g++) if(gl_eq(s,&T[k0],GL_GREET2[g][0])&&gl_eq(s,&T[k0+1],GL_GREET2[g][1])) greet=1; }
        if(isq){ add[q+1]='?'; (*cnt)++; }
        else if(nw>=3&&!greet){ add[q+1]='.'; (*cnt)++; }
      }
    }
    pls=ls; ple=lineEnd; (void)pls; (void)ple;
    ls=le+1;
  }
  SB o={0};
  for(int i=0;i<=n;i++){ if(add[i]) sb_put(&o,(WCH)add[i]); if(i<n) sb_put(&o,s[i]); }
  free(add); free(T);
  return sb_done(&o);
}

static WCH* gl_commas(const WCH* s,int* cnt){
  int n=wl(s); GT* T=(GT*)malloc(sizeof(GT)*(n/2+4)); int nt=gl_tok(s,n,T,n/2+4);
  char* ins=(char*)calloc(n+2,1); char* blk=(char*)calloc(nt+2,1);
  for(int k=0;k<nt;k++){
    if(T[k].prot) continue;
    int cyr=is_cyr(s[T[k].s]);
    int ctx=gl_ctx(s,n,T[k].s,T,nt,0);
    /* multiword conjunctions */
    if(cyr){ for(int m=0;GL_MW[m][0];m++){ int L=0; while(L<4&&GL_MW[m][L]) L++; if(k+L>nt) continue; int ok=1;
        for(int j=0;j<L&&ok;j++){ if(!gl_eq(s,&T[k+j],GL_MW[m][j])) ok=0; if(j>0&&!gl_gap_sp(s,T[k+j-1].e,T[k+j].s)) ok=0; }
        if(!ok) continue;
        for(int j=1;j<L;j++) blk[k+j]=1;
        if(ctx==0&&k>0&&!blk[k]&&gl_gap_sp(s,T[k-1].e,T[k].s)&&!gl_in(s,&T[k-1],GL_CONJ)&&!gl_in(s,&T[k-1],GL_NOPREV)&&!gl_in(s,&T[k-1],GL_PREP)) ins[T[k-1].e]=1;
        break; } }
    if(blk[k]) continue;
    /* greetings / interjections at sentence start */
    if(ctx==2&&k+1<nt&&gl_gap_sp(s,T[k].e,T[k+1].s)){
      int g=gl_in(s,&T[k],GL_GREET);
      if(gl_eq(s,&T[k],GW("да"))&&cyr&&!gl_in(s,&T[k+1],GL_DA_NEXT)) g=1;
      if(g&&(gl_eq(s,&T[k],GW("ладно"))||gl_eq(s,&T[k],GW("ок"))||gl_eq(s,&T[k],GW("ok")))&&gl_in(s,&T[k+1],GL_CONJ)) g=0;
      if(g){ ins[T[k].e]=1; continue; }
      for(int q2=0;GL_GREET2[q2][0];q2++) if(k+2<nt&&gl_eq(s,&T[k],GL_GREET2[q2][0])&&gl_eq(s,&T[k+1],GL_GREET2[q2][1])&&gl_gap_sp(s,T[k].e,T[k+1].s)&&gl_gap_sp(s,T[k+1].e,T[k+2].s)){ ins[T[k+1].e]=1; blk[k+1]=1; }
      if(blk[k+1]) continue;
    }
    if(!cyr){
      if(gl_eq(s,&T[k],GW("but"))&&ctx==0&&k>0&&gl_gap_sp(s,T[k-1].e,T[k].s)&&!gl_in(s,&T[k-1],GL_BUT_NOPREV)&&k+1<nt) ins[T[k-1].e]=1;
      continue;
    }
    /* introductory words */
    { int L=0;
      if(gl_in(s,&T[k],GL_INTRO1)) L=1;
      else for(int q2=0;GL_INTRO2[q2][0];q2++) if(k+1<nt&&gl_eq(s,&T[k],GL_INTRO2[q2][0])&&gl_eq(s,&T[k+1],GL_INTRO2[q2][1])&&gl_gap_sp(s,T[k].e,T[k+1].s)){ L=2; break; }
      if(L){
        int last=k+L-1;
        if(ctx==0&&k>0&&gl_gap_sp(s,T[k-1].e,T[k].s)&&!gl_in(s,&T[k-1],GL_CONJ)&&!gl_eq(s,&T[k-1],GW("ну"))) ins[T[k-1].e]=1;
        if(last+1<nt&&gl_gap_sp(s,T[last].e,T[last+1].s)&&!(gl_eq(s,&T[k],GW("пожалуйста"))&&ctx==0&&gl_in(s,&T[last+1],GL_CONJ))) ins[T[last].e]=1;
        for(int j=k+1;j<=last;j++) blk[j]=1;
        k=last; continue;
      }
    }
    if(ctx!=0||k==0) continue;
    if(!gl_in(s,&T[k],GL_SUB)) continue;
    if(!gl_gap_sp(s,T[k-1].e,T[k].s)) continue;
    if(k+1>=nt&&!gl_in(s,&T[k],GL_REL)) {}
    if(gl_eq(s,&T[k],GW("как"))){
      if(gl_in(s,&T[k-1],GL_KAK_PREV)) continue;
      { int role=0; for(int r=0;GL_ROLE[r];r++){ const WCH* w=GL_ROLE[r]; int i=0; while(w[i]&&T[k-1].s+i<T[k-1].e&&gl_lw(s[T[k-1].s+i])==gl_lw(w[i])) i++; if(!w[i]) role=1; } if(role) continue; }
      if(k+1<nt&&gl_in(s,&T[k+1],GL_KAK_NEXT)) continue;
      if(k+1>=nt) continue;
    }
    if((gl_eq(s,&T[k],GW("а"))||gl_eq(s,&T[k],GW("но"))||gl_eq(s,&T[k],GW("однако"))||gl_eq(s,&T[k],GW("зато")))&&k+1>=nt) continue;
    if(gl_in(s,&T[k-1],GL_PREP)){
      if(!gl_in(s,&T[k],GL_REL)) continue;
      if(k-2<0||!gl_gap_sp(s,T[k-2].e,T[k-1].s)) continue;
      if(gl_ctx(s,n,T[k-1].s,T,nt,0)!=0) continue;
      if(gl_in(s,&T[k-2],GL_NOPREV)||gl_in(s,&T[k-2],GL_PREP)) continue;
      ins[T[k-2].e]=1; continue;
    }
    if(gl_in(s,&T[k-1],GL_NOPREV)) continue;
    if(gl_eq(s,&T[k-1],GW("то"))&&k>=2&&(gl_eq(s,&T[k-2],GW("не"))||gl_eq(s,&T[k-2],GW("а"))||gl_eq(s,&T[k-2],GW("и")))) continue;
    { int lastw=1; if(k+1<nt){ lastw=0; for(int i=T[k].e;i<T[k+1].s;i++) if(s[i]=='?'||s[i]=='!'||s[i]=='.'||s[i]=='\n') lastw=1; }
      if(lastw&&gl_in(s,&T[k-1],GL_PRON2)) continue; }
    if((gl_eq(s,&T[k],GW("чем"))||gl_eq(s,&T[k],GW("чего"))||gl_eq(s,&T[k],GW("кого"))||gl_eq(s,&T[k],GW("кому"))||gl_eq(s,&T[k],GW("кем"))||gl_eq(s,&T[k],GW("чему"))||gl_eq(s,&T[k],GW("чём")))&&k+1>=nt) continue;
    ins[T[k-1].e]=1;
  }
  SB o={0};
  for(int i=0;i<=n;i++){
    if(ins[i]&&i>0&&gl_wc(s[i-1])){ sb_put(&o,','); (*cnt)++; }
    if(i<n) sb_put(&o,s[i]);
  }
  free(ins); free(blk); free(T);
  return sb_done(&o);
}

static WCH* gl_caps(const WCH* s,int* cnt){
  int n=wl(s); WCH* r=wd(s); GT* T=(GT*)malloc(sizeof(GT)*(n/2+4)); int nt=gl_tok(s,n,T,n/2+4);
  /* continuation-line map */
  char* cont=(char*)calloc(n+2,1);
  { int ls=0, pls=-1, ple=-1; while(ls<=n){ int le=ls; while(le<n&&s[le]!='\n') le++; if(gl_is_cont(s,ls,pls,ple)) cont[ls]=1; pls=ls; ple=le; ls=le+1; } }
  for(int k=0;k<nt;k++){
    if(T[k].prot) continue;
    WCH c=s[T[k].s];
    int lat=(k>0&&is_lat(s[T[k-1].s]))||(k+1<nt&&is_lat(s[T[k+1].s]))||nt==1;
    if(lat&&(gl_eq(s,&T[k],GW("i"))||((T[k].e-T[k].s)>=3&&c=='i'&&(s[T[k].s+1]=='\''||s[T[k].s+1]==0x2019)))){ if(c=='i'){ r[T[k].s]='I'; (*cnt)++; } continue; }
    if(!gl_islow(c)) continue;
    int inner=0; for(int i=T[k].s+1;i<T[k].e;i++) if(gl_isup(s[i])||(s[i]>='0'&&s[i]<='9')) inner=1;
    if(inner) continue;
    if(T[k].e<n&&s[T[k].e]==')') continue;
    /* line start of continuation line? */
    int p=T[k].s-1; while(p>=0&&(gl_sp(s[p])||s[p]==0xAB||s[p]=='"'||s[p]=='('||s[p]==0x201C||s[p]==0x201E)) p--;
    int c2=0; if(p>=0&&s[p]=='\n'&&cont[p+1]) c2=1;
    if(p<0||(s[p]=='\n'&&!c2)||gl_term_at(s,n,p,T,nt)){ r[T[k].s]=up(c); (*cnt)++; }
  }
  free(cont); free(T);
  return r;
}

WCH* grammar_local(const WCH* s,int* nfix){
  int c=0; if(nfix) *nfix=0;
  WCH* a=gl_spacing(s,&c);
  WCH* b=gl_terminal(a,&c); free(a);
  WCH* d=gl_commas(b,&c); free(b);
  WCH* e=gl_caps(d,&c); free(d);
  if(nfix) *nfix=c;
  return e;
}
