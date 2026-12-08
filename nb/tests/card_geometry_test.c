#include <assert.h>
#include <math.h>
#include <stdio.h>
#include "../src/carousel_logic.h"
static void test_window(int aw,int ah){
 int w=aw*56/100;if(w>980)w=980;if(w<440)w=440;
 int h=ah*38/100;if(h>320)h=320;if(h<156)h=156;
 int y=ah*43/100;if(y+h>ah*82/100)y=ah*82/100-h;if(y<8)y=8;
 int player=ah*84/100;if(player+64>ah-12)player=ah-76;
 assert(y>=8&&y+h<=player&&player+64<=ah-12);
 for(int n=1;n<=6;n++)for(int step=0;step<=(n-1)*4;step++){
  float pos=step/4.f;int order[6],count=carousel_order(pos,n,order);assert(count>=1&&count<=6);
  for(int j=0;j<count;j++){
   CardShape c=carousel_shape(order[j]-pos,w,h);
   assert(c.x>=0&&c.y>=0&&c.x+c.w<=w&&c.y+c.h<=h&&c.w>0&&c.h>c.w);
   if(j)assert(carousel_abs(order[j-1]-pos)>=carousel_abs(order[j]-pos));
  }
  for(int py=0;py<h;py+=7)for(int px=0;px<w;px+=7){
   int expected=-1;for(int j=0;j<count;j++)if(carousel_contains(carousel_shape(order[j]-pos,w,h),(float)px,(float)py))expected=order[j];
   assert(carousel_hit_at(px,py,w,h,pos,n)==expected);
  }
  CardShape left=carousel_shape(-1,w,h),right=carousel_shape(1,w,h);
  assert(fabsf((left.x+left.w/2)+(right.x+right.w/2)-w)<.01f);
  assert(fabsf(left.w-right.w)<.01f&&fabsf(left.inset-right.inset)<.01f);
  assert(carousel_edge_inset(left,0)>carousel_edge_inset(left,1));
  assert(carousel_edge_inset(right,1)>carousel_edge_inset(right,0));
 }
}
int main(void){
 int sizes[][2]={{820,490},{1024,768},{1366,768},{1920,1080},{2560,1440},{3840,2160}};
 for(unsigned i=0;i<sizeof(sizes)/sizeof(sizes[0]);i++)test_window(sizes[i][0],sizes[i][1]);
 assert(carousel_on_insert(0,4)==0);assert(carousel_on_insert(2,4)==3);assert(carousel_on_insert(5,6)==5);
 int rem=0;assert(carousel_wheel(0,4,&rem,-60)==0&&rem==-60);assert(carousel_wheel(0,4,&rem,-60)==1&&rem==0);assert(carousel_wheel(1,4,&rem,120)==0);assert(carousel_wheel(0,4,&rem,120)==0);assert(carousel_wheel(3,4,&rem,-120)==3);
 assert(carousel_progress(0,3,0)==0&&carousel_progress(0,3,260)==3&&carousel_progress(0,3,300)==3);
 float previous=0;for(unsigned t=1;t<=260;t++){float current=carousel_progress(0,3,t);assert(current>=previous&&current<=3);previous=current;}
 puts("Multi-resolution symmetry, perspective geometry, animated hit order and selection: OK");return 0;
}
