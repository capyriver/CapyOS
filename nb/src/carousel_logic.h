#ifndef NOTCHBAR_CAROUSEL_LOGIC_H
#define NOTCHBAR_CAROUSEL_LOGIC_H
#define CAROUSEL_DURATION_MS 260
static int carousel_clamp(int value,int n){return n<=0?0:(value<0?0:(value>=n?n-1:value));}
static int carousel_on_insert(int selected,int old_count){return old_count<=0||selected==0?0:carousel_clamp(selected+1,old_count<6?old_count+1:6);}
typedef struct {float x,y,w,h,inset,dist;} CardShape;
static float carousel_abs(float x){return x<0?-x:x;}
static float carousel_lerp(float a,float b,float t){return a+(b-a)*t;}
/* A shared geometric model for painting, clipping and hit testing. The outer
   edge of a side card is shorter, a modest projective-looking approximation. */
static CardShape carousel_shape(float dist,int width,int height){
  float unit=(float)(height-54);if(unit>(width-4)/3.5f)unit=(width-4)/3.5f;
  float a=carousel_abs(dist);if(a>2.5f)a=2.5f;
  float t=a<1?a:1, t2=a>1?(a-1):0;
  float scale=a<=1?carousel_lerp(1,.79f,t):carousel_lerp(.79f,.64f,t2);
  float off=a<=1?unit*.68f*a:unit*(.68f+.52f*t2);
  float cw=unit*scale,ch=cw+42;
  CardShape c={width*.5f+(dist<0?-off:off)-cw*.5f,(height-(unit+42))*.5f+(unit-cw)*.5f,cw,ch,ch*(a<1?a:1)*.10f,dist};return c;
}
static float carousel_edge_inset(CardShape c,float u){return c.inset*(c.dist<0?1-u:u);}
static int carousel_contains(CardShape c,float x,float y){if(x<c.x||x>=c.x+c.w)return 0;float inset=carousel_edge_inset(c,(x-c.x)/c.w);return y>=c.y+inset&&y<c.y+c.h-inset;}
static int carousel_order(float position,int n,int out[6]){int count=0;for(int i=0;i<n&&i<6;i++)if(carousel_abs(i-position)<=2.5f)out[count++]=i;
  for(int j=1;j<count;j++){int v=out[j],k=j-1;while(k>=0&&carousel_abs(out[k]-position)<carousel_abs(v-position)){out[k+1]=out[k];k--;}out[k+1]=v;}return count;}
static int carousel_hit_at(int x,int y,int width,int height,float position,int n){int order[6],count=carousel_order(position,n,order);for(int j=count-1;j>=0;j--){int i=order[j];if(carousel_contains(carousel_shape(i-position,width,height),(float)x,(float)y))return i;}return -1;}
static float carousel_progress(float from,float to,unsigned elapsed){if(elapsed>=CAROUSEL_DURATION_MS)return to;float t=(float)elapsed/CAROUSEL_DURATION_MS; t=1-(1-t)*(1-t)*(1-t);return carousel_lerp(from,to,t);}
static int carousel_wheel(int selected,int n,int* remainder,int delta){*remainder+=delta;while(*remainder>=120){selected=carousel_clamp(selected-1,n);*remainder-=120;}while(*remainder<=-120){selected=carousel_clamp(selected+1,n);*remainder+=120;}return carousel_clamp(selected,n);}
#endif
