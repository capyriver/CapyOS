#include "conv.h"
#include <stdlib.h>
#include <string.h>
typedef unsigned char u8;
int conv_init(Conv* c, int sw, int sh, int ow, int oh){
  memset(c, 0, sizeof *c);
  c->sw=sw; c->sh=sh; c->ow=ow; c->oh=oh;
  int f=sh/oh; if(sw/ow<f) f=sw/ow; if(f<1) f=1; if(f>4) f=4;
  c->f=f; c->mw=sw/f; c->mh=sh/f;
  if(f>1){ c->mid=(u8*)malloc((size_t)c->mw*c->mh*4); if(!c->mid) return 0; }
  c->direct=(c->mw==ow&&c->mh==oh);
  c->xo=(int*)malloc(sizeof(int)*ow); c->xw=(int*)malloc(sizeof(int)*ow); c->yo=(int*)malloc(sizeof(int)*oh); c->yw=(int*)malloc(sizeof(int)*oh);
  if(!c->xo||!c->xw||!c->yo||!c->yw) return 0;
  for(int x=0;x<ow;x++){ double s=(x+0.5)*c->mw/ow-0.5; if(s<0) s=0; int i=(int)s; if(i>c->mw-2) i=c->mw-2; if(i<0) i=0; int w=(int)((s-i)*256+0.5); if(w>256) w=256; if(w<0) w=0; c->xo[x]=i; c->xw[x]=w; }
  for(int y=0;y<oh;y++){ double s=(y+0.5)*c->mh/oh-0.5; if(s<0) s=0; int i=(int)s; if(i>c->mh-2) i=c->mh-2; if(i<0) i=0; int w=(int)((s-i)*256+0.5); if(w>256) w=256; if(w<0) w=0; c->yo[y]=i; c->yw[y]=w; }
  return 1;
}
void conv_free(Conv* c){ free(c->mid); free(c->xo); free(c->xw); free(c->yo); free(c->yw); memset(c,0,sizeof *c); }

static void pre_rows(Conv* c, int y0, int y1){
  int f=c->f, mw=c->mw; const u8* s=c->src; int sp=c->sp;
  for(int y=y0;y<y1;y++){
    u8* d=c->mid+(size_t)y*mw*4;
    if(f==2){
      const u8* a=s+(size_t)(y*2)*sp; const u8* b=a+sp;
      for(int x=0;x<mw;x++,a+=8,b+=8,d+=4){ d[0]=(u8)((a[0]+a[4]+b[0]+b[4]+2)>>2); d[1]=(u8)((a[1]+a[5]+b[1]+b[5]+2)>>2); d[2]=(u8)((a[2]+a[6]+b[2]+b[6]+2)>>2); d[3]=255; }
    } else {
      int ff=f*f;
      for(int x=0;x<mw;x++,d+=4){ unsigned s0=0,s1=0,s2=0;
        for(int j=0;j<f;j++){ const u8* q=s+(size_t)(y*f+j)*sp+(size_t)x*f*4; for(int i=0;i<f;i++,q+=4){ s0+=q[0]; s1+=q[1]; s2+=q[2]; } }
        d[0]=(u8)((s0+ff/2)/ff); d[1]=(u8)((s1+ff/2)/ff); d[2]=(u8)((s2+ff/2)/ff); d[3]=255; }
    }
  }
}
#define YV(r,g,b) (u8)((((47*(r)+157*(g)+16*(b)+128)>>8))+16)
static void nv_rows(Conv* c, int p0, int p1){
  const u8* s; int sp; if(c->f>1){ s=c->mid; sp=c->mw*4; } else { s=c->src; sp=c->sp; }
  int ow=c->ow, oh=c->oh; u8* Y=c->dst; u8* UV=c->dst+(size_t)ow*oh;
  unsigned short* tmp=c->direct?0:(unsigned short*)malloc(sizeof(unsigned short)*(size_t)c->mw*8);
  if(!c->direct&&!tmp) return;
  for(int p=p0;p<p1;p++){
    int y=p*2; u8* y0r=Y+(size_t)y*ow; u8* y1r=y0r+ow; u8* uv=UV+(size_t)p*ow;
    if(c->direct){
      const u8* a=s+(size_t)y*sp; const u8* b=a+sp;
      for(int x=0;x<ow;x+=2,a+=8,b+=8){
        int r0=a[2],g0=a[1],b0=a[0], r1=a[6],g1=a[5],b1=a[4], r2=b[2],g2=b[1],b2=b[0], r3=b[6],g3=b[5],b3=b[4];
        y0r[x]=YV(r0,g0,b0); y0r[x+1]=YV(r1,g1,b1); y1r[x]=YV(r2,g2,b2); y1r[x+1]=YV(r3,g3,b3);
        int R=r0+r1+r2+r3, G=g0+g1+g2+g3, B=b0+b1+b2+b3;
        uv[x]=(u8)(((-26*R-87*G+113*B+512)>>10)+128); uv[x+1]=(u8)(((112*R-102*G-10*B+512)>>10)+128);
      }
    } else {
      /* separable bilinear: vertical blend of two source rows into 8.8 fixed point, then horizontal taps */
      int mw4=c->mw*4; unsigned short* t0=tmp; unsigned short* t1=tmp+mw4;
      for(int j=0;j<2;j++){ unsigned short* t=j?t1:t0; int yy=y+j; const u8* a=s+(size_t)c->yo[yy]*sp; const u8* b=a+sp; unsigned wy=(unsigned)c->yw[yy], iy=256-wy;
        for(int i=0;i<mw4;i++) t[i]=(unsigned short)(a[i]*iy+b[i]*wy); }
      for(int x=0;x<ow;x+=2){
        int xo0=c->xo[x]*4, wx0=c->xw[x], ix0=256-wx0, xo1=c->xo[x+1]*4, wx1=c->xw[x+1], ix1=256-wx1;
        int b0=(t0[xo0]*ix0+t0[xo0+4]*wx0+32768)>>16, g0=(t0[xo0+1]*ix0+t0[xo0+5]*wx0+32768)>>16, r0=(t0[xo0+2]*ix0+t0[xo0+6]*wx0+32768)>>16;
        int b1=(t0[xo1]*ix1+t0[xo1+4]*wx1+32768)>>16, g1=(t0[xo1+1]*ix1+t0[xo1+5]*wx1+32768)>>16, r1=(t0[xo1+2]*ix1+t0[xo1+6]*wx1+32768)>>16;
        int b2=(t1[xo0]*ix0+t1[xo0+4]*wx0+32768)>>16, g2=(t1[xo0+1]*ix0+t1[xo0+5]*wx0+32768)>>16, r2=(t1[xo0+2]*ix0+t1[xo0+6]*wx0+32768)>>16;
        int b3=(t1[xo1]*ix1+t1[xo1+4]*wx1+32768)>>16, g3=(t1[xo1+1]*ix1+t1[xo1+5]*wx1+32768)>>16, r3=(t1[xo1+2]*ix1+t1[xo1+6]*wx1+32768)>>16;
        y0r[x]=YV(r0,g0,b0); y0r[x+1]=YV(r1,g1,b1); y1r[x]=YV(r2,g2,b2); y1r[x+1]=YV(r3,g3,b3);
        int R=r0+r1+r2+r3, G=g0+g1+g2+g3, B=b0+b1+b2+b3;
        uv[x]=(u8)(((-26*R-87*G+113*B+512)>>10)+128); uv[x+1]=(u8)(((112*R-102*G-10*B+512)>>10)+128);
      }
    }
  }
  free(tmp);
}
void conv_part(Conv* c, int stage, int idx, int n){
  if(stage==0){ if(c->f>1) pre_rows(c, c->mh*idx/n, c->mh*(idx+1)/n); }
  else { int P=c->oh/2; nv_rows(c, P*idx/n, P*(idx+1)/n); }
}
void nv12_blend(u8* dst, int ow, int oh, const CurImg* ci, int x0, int y0){
  if(!ci||!ci->px) return;
  u8* Y=dst; u8* UV=dst+(size_t)ow*oh;
  for(int j=0;j<ci->h;j++){ int y=y0+j; if(y<0||y>=oh) continue;
    for(int i=0;i<ci->w;i++){ int x=x0+i; if(x<0||x>=ow) continue;
      const u8* q=ci->px+((size_t)j*ci->w+i)*4; int a=q[3]; u8* yp=Y+(size_t)y*ow+x;
      if(ci->inv&&ci->inv[j*ci->w+i]){ *yp=(u8)(251-*yp); continue; }
      if(!a) continue;
      int v=(*yp*(255-a)+127)/255 + ((16*a+127)/255) + ((47*q[2]+157*q[1]+16*q[0]+128)>>8);
      *yp=(u8)(v>255?255:v);
    } }
  /* chroma per 2x2 block */
  int bx0=(x0<0?0:x0)&~1, by0=(y0<0?0:y0)&~1;
  for(int y=by0;y<y0+ci->h&&y<oh;y+=2) for(int x=bx0;x<x0+ci->w&&x<ow;x+=2){
    int A=0,R=0,G=0,B=0;
    for(int dy=0;dy<2;dy++) for(int dx=0;dx<2;dx++){ int i=x+dx-x0, j=y+dy-y0; if(i<0||j<0||i>=ci->w||j>=ci->h) continue; const u8* q=ci->px+((size_t)j*ci->w+i)*4; A+=q[3]; R+=q[2]; G+=q[1]; B+=q[0]; }
    if(!A) continue;
    u8* uv=UV+(size_t)(y/2)*ow+x; int a=A; /* sum of 4 alphas, 0..1020 */
    int u=(uv[0]*(1020-a)+510)/1020 + (128*a+510)/1020 + ((-26*R-87*G+113*B+512)>>10);
    int v=(uv[1]*(1020-a)+510)/1020 + (128*a+510)/1020 + ((112*R-102*G-10*B+512)>>10);
    uv[0]=(u8)(u<0?0:(u>255?255:u)); uv[1]=(u8)(v<0?0:(v>255?255:v));
  }
}
