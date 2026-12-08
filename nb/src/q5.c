/* ---------- calculator ---------- */
static int c_isop(WCHAR c){ return c=='+'||c=='-'||c==0x2212||c==0xD7||c==0xF7||c=='*'||c=='/'; }
typedef struct {const WCHAR* p; int err; int pct;} CP;
static double c_expr(CP* c);
static void c_ws(CP* c){ while(*c->p==' ') c->p++; }
static double c_prim(CP* c){
  c_ws(c);
  if(*c->p=='('){ c->p++; double v=c_expr(c); c_ws(c); if(*c->p==')') c->p++; return v; }
  double v=0; int any=0;
  while(*c->p>='0'&&*c->p<='9'){ v=v*10+(*c->p-'0'); c->p++; any=1; }
  if(*c->p=='.'||*c->p==','){ c->p++; double f=0.1; while(*c->p>='0'&&*c->p<='9'){ v+=(*c->p-'0')*f; f/=10; c->p++; any=1; } }
  if(!any) c->err=1;
  return v;
}
static double c_fact(CP* c){
  c_ws(c);
  if(*c->p=='-'||*c->p==0x2212){ c->p++; return -c_fact(c); }
  if(*c->p=='+'){ c->p++; return c_fact(c); }
  double v=c_prim(c); c_ws(c);
  while(*c->p=='%'){ v/=100; c->p++; c_ws(c); c->pct=1; }
  return v;
}
static double c_term(CP* c){
  c->pct=0; double v=c_fact(c);
  for(;;){ c_ws(c); WCHAR o=*c->p; if(o==0xD7||o=='*'){ c->p++; c->pct=0; v*=c_fact(c); c->pct=0; } else if(o==0xF7||o=='/'){ c->p++; c->pct=0; double d=c_fact(c); c->pct=0; if(d==0) c->err=2; else v/=d; } else break; }
  return v;
}
static double c_expr(CP* c){
  double v=c_term(c);
  for(;;){ c_ws(c); WCHAR o=*c->p; if(o=='+'){ c->p++; double t=c_term(c); v+=c->pct?v*t:t; } else if(o=='-'||o==0x2212){ c->p++; double t=c_term(c); v-=c->pct?v*t:t; } else break; }
  return v;
}
static int calc_eval(const WCHAR* s,double* out){
  WCHAR tmp[128]; int n=wl(s); if(n>127) n=127; memcpy(tmp,s,n*2); tmp[n]=0;
  while(n>0&&(c_isop(tmp[n-1])||tmp[n-1]=='(')) tmp[--n]=0;
  if(!n) return 0;
  int open=0; for(int i=0;i<n;i++){ if(tmp[i]=='(') open++; else if(tmp[i]==')') open--; }
  while(open-->0&&n<126){ tmp[n++]=')'; tmp[n]=0; }
  CP c={tmp,0,0}; double v=c_expr(&c); c_ws(&c);
  if(c.err||*c.p) return c.err==2?-1:0;
  if(isnan(v)||isinf(v)) return -1;
  *out=v; return 1;
}
static void calc_fmt(double v,WCHAR* o,int n){
  if(fabs(v)<1e15&&fabs(v-(double)(long long)v)<1e-9){ long long iv=(long long)v; WCHAR raw[40]; _snwprintf(raw,40,L"%lld",iv<0?-iv:iv);
    int L=wl(raw),k=0; if(iv<0) o[k++]='-'; for(int i=0;i<L&&k<n-2;i++){ if(i&&(L-i)%3==0) o[k++]=0xA0; o[k++]=raw[i]; } o[k]=0; return; }
  WCHAR b[64]; _snwprintf(b,64,L"%.10g",v); for(WCHAR* p=b;*p;p++) if(*p=='.') *p=','; wcsncpy(o,b,n); o[n-1]=0;
}
static void calc_press(WCHAR k){
  int n=gCalcN;
  if(k=='C'){ gCalcN=0; gCalc[0]=0; gCalcJust=0; return; }
  if(k==8){ if(gCalcJust){ gCalcN=0; } else if(n) gCalcN--; gCalc[gCalcN]=0; gCalcJust=0; return; }
  if(k=='='){ double v; if(gCalcN&&calc_eval(gCalc,&v)==1){ WCHAR r[64]; calc_fmt(v,r,64);
      if(gNCalcHist==6){ memmove(gCalcHist[0],gCalcHist[1],5*128*2); gNCalcHist--; }
      _snwprintf(gCalcHist[gNCalcHist++],128,L"%ls = %ls",gCalc,r);
      int j=0; for(WCHAR* p=r;*p&&j<120;p++) if(*p!=0xA0) gCalc[j++]=*p; gCalc[j]=0; gCalcN=j; gCalcJust=1; } return; }
  if(k==0xB1){ int i=n; while(i>0&&((gCalc[i-1]>='0'&&gCalc[i-1]<='9')||gCalc[i-1]==','||gCalc[i-1]=='.')) i--;
    if(i>0&&(gCalc[i-1]=='-'||gCalc[i-1]==0x2212)&&(i==1||c_isop(gCalc[i-2])||gCalc[i-2]=='(')){ memmove(gCalc+i-1,gCalc+i,(n-i+1)*2); gCalcN--; }
    else if(n<120){ memmove(gCalc+i+1,gCalc+i,(n-i+1)*2); gCalc[i]='-'; gCalcN++; }
    gCalcJust=0; return; }
  if(k=='*') k=0xD7; if(k=='/') k=0xF7; if(k=='-') k=0x2212; if(k=='.') k=',';
  int isnum=(k>='0'&&k<='9')||k==','||k=='(';
  if(gCalcJust&&isnum){ gCalcN=0; n=0; }
  gCalcJust=0;
  if(c_isop(k)){ if(!n&&k!=0x2212) return; if(n&&c_isop(gCalc[n-1])){ gCalc[n-1]=k; return; } }
  if(k==','){ int i=n; while(i>0&&gCalc[i-1]>='0'&&gCalc[i-1]<='9') i--; if(i>0&&gCalc[i-1]==',') return; if(i==n){ if(n<120){gCalc[gCalcN++]='0';} } }
  if(gCalcN<120){ gCalc[gCalcN++]=k; gCalc[gCalcN]=0; }
}
