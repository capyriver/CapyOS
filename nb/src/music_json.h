/* Minimal bounded JSON reader for the iTunes Search response. No external library. */
#ifndef MUSIC_JSON_H
#define MUSIC_JSON_H
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
typedef struct { const char *p; size_t n; } MJSpan;
typedef struct { MJSpan title, artist, url; } MJTrack;
typedef struct { const char *p,*end; int depth; } MJParser;
static void mj_ws(MJParser *j){while(j->p<j->end&&(*j->p==' '||*j->p=='\t'||*j->p=='\n'||*j->p=='\r'))j->p++;}
static int mj_string(MJParser *j,MJSpan *s){
 mj_ws(j); if(j->p==j->end||*j->p++!='"')return 0; const char *a=j->p;
 while(j->p<j->end){unsigned char c=(unsigned char)*j->p++; if(c=='"'){if(s){s->p=a;s->n=(size_t)(j->p-a-1);}return 1;} if(c<32)return 0;
  if(c=='\\'){if(j->p==j->end)return 0; char e=*j->p++; if(e=='u'){for(int i=0;i<4;i++){if(j->p==j->end||!((*j->p>='0'&&*j->p<='9')||(*j->p>='a'&&*j->p<='f')||(*j->p>='A'&&*j->p<='F')))return 0;j->p++;}}else if(!strchr("\"\\/bfnrt",e))return 0;}}
 return 0;
}
static int mj_value(MJParser *j){
 mj_ws(j); if(j->p==j->end||j->depth>=32)return 0;
 if(*j->p=='"')return mj_string(j,NULL);
 if(*j->p=='{'||*j->p=='['){char end=*j->p++=='{'?'}':']';int obj=end=='}'; j->depth++; mj_ws(j);if(j->p<j->end&&*j->p==end){j->p++;j->depth--;return 1;}
  for(;;){if(obj){if(!mj_string(j,NULL))return 0;mj_ws(j);if(j->p==j->end||*j->p++!=':')return 0;} if(!mj_value(j))return 0;mj_ws(j);if(j->p==j->end)return 0;char c=*j->p++;if(c==end){j->depth--;return 1;}if(c!=',')return 0;}}
 const char *a=j->p;while(j->p<j->end&&!strchr(",]} \t\r\n",*j->p))j->p++;return j->p>a;
}
static int mj_eq(MJSpan s,const char *key){return s.n==strlen(key)&&!memcmp(s.p,key,s.n);}
static int mj_object(MJParser *j,MJTrack *t){
 mj_ws(j);if(j->p==j->end||*j->p++!='{')return 0;memset(t,0,sizeof(*t));mj_ws(j);if(j->p<j->end&&*j->p=='}'){j->p++;return 1;}
 for(;;){MJSpan k,v={0};if(!mj_string(j,&k))return 0;mj_ws(j);if(j->p==j->end||*j->p++!=':')return 0;mj_ws(j);
  if(j->p<j->end&&*j->p=='"'){if(!mj_string(j,&v))return 0;}else if(!mj_value(j))return 0;
  if(mj_eq(k,"trackName"))t->title=v;else if(mj_eq(k,"artistName"))t->artist=v;else if(mj_eq(k,"trackViewUrl"))t->url=v;
  mj_ws(j);if(j->p==j->end)return 0;char c=*j->p++;if(c=='}')return 1;if(c!=',')return 0;}
}
/* Return -1 on invalid/missing results; retain at most cap complete tracks. */
static int music_json_parse(const char *buf,size_t len,MJTrack *out,int cap){
 MJParser j={buf,buf+len,0};int n=0,found=0;mj_ws(&j);if(j.p==j.end||*j.p++!='{')return -1;mj_ws(&j);
 if(j.p<j.end&&*j.p=='}')return -1;
 for(;;){MJSpan k;if(!mj_string(&j,&k))return -1;mj_ws(&j);if(j.p==j.end||*j.p++!=':')return -1;mj_ws(&j);
  if(mj_eq(k,"results")){if(found++||j.p==j.end||*j.p++!='[')return -1;mj_ws(&j);if(j.p<j.end&&*j.p==']')j.p++;else for(;;){MJTrack t;if(!mj_object(&j,&t))return -1;if(t.title.p&&t.artist.p&&t.url.p&&n<cap)out[n++]=t;mj_ws(&j);if(j.p==j.end)return -1;char c=*j.p++;if(c==']')break;if(c!=',')return -1;}}
  else if(!mj_value(&j))return -1;
  mj_ws(&j);if(j.p==j.end)return -1;char c=*j.p++;if(c=='}')break;if(c!=',')return -1;}
 mj_ws(&j);return found&&j.p==j.end?n:-1;
}
#endif
