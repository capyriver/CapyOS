#include <assert.h>
#include <wchar.h>
#include <stdio.h>
#include "../src/platform_logic.h"
int main(void){
 assert(platform_clamp(-1)==PLATFORM_SPOTIFY && platform_clamp(3)==PLATFORM_SPOTIFY);
 assert(!wcscmp(platform_library(0),L"https://open.spotify.com/collection/tracks"));
 assert(!wcscmp(platform_library(1),L"https://music.youtube.com/playlist?list=LM"));
 assert(!wcscmp(platform_library(2),L"https://soundcloud.com/you/likes"));
 for(int i=0;i<3;i++){assert(!wcsncmp(platform_home(i),L"https://",8));assert(!wcsncmp(platform_library(i),L"https://",8));assert(!wcsncmp(platform_install_help(i),L"https://",8));}
 for(int dpi=96;dpi<=288;dpi+=24){float s=dpi/96.f;float w=480*s;assert(platform_hit(16*s/s,32*s/s,w/s,1)==1);assert(platform_hit(70*s/s,32*s/s,w/s,1)==2);assert(platform_hit(112*s/s,32*s/s,w/s,1)==3);assert(platform_hit(155*s/s,32*s/s,w/s,1)==4);assert(platform_hit((w-100*s)/s,32*s/s,w/s,1)==5);assert(platform_hit((w-100*s)/s,32*s/s,w/s,0)==0);}
 assert(platform_hit(52,32,480,1)==0);assert(platform_hit(14,60,480,1)==0);puts("Platform URL and DPI-scaled hit tests passed");return 0;
}
