#ifndef NOTCH_PLATFORM_LOGIC_H
#define NOTCH_PLATFORM_LOGIC_H
/* Selection controls destination only; it is not an account or playback session. */
enum { PLATFORM_SPOTIFY=0, PLATFORM_YTMUSIC=1, PLATFORM_SOUNDCLOUD=2, PLATFORM_COUNT=3 };
static int platform_clamp(int p){return p>=0&&p<PLATFORM_COUNT?p:PLATFORM_SPOTIFY;}
static const wchar_t *platform_home(int p){ static const wchar_t *u[]={L"https://open.spotify.com/",L"https://music.youtube.com/",L"https://soundcloud.com/"};return u[platform_clamp(p)];}
static const wchar_t *platform_library(int p){static const wchar_t *u[]={L"https://open.spotify.com/collection/tracks",L"https://music.youtube.com/playlist?list=LM",L"https://soundcloud.com/you/likes"};return u[platform_clamp(p)];}
static const wchar_t *platform_install_help(int p){static const wchar_t *u[]={L"https://www.spotify.com/download/windows/",L"https://support.google.com/youtubemusic/answer/9231765",L"https://help.soundcloud.com/hc/en-us/articles/1260803560930-Desktop-Player"};return u[platform_clamp(p)];}
static int platform_hit(float x,float y,float w,int volume){if(y<4||y>=60)return 0;if(x>=8&&x<52)return 1;if(x>=55&&x<97)return 2;if(x>=97&&x<139)return 3;if(x>=139&&x<181)return 4;if(volume&&x>=w-136&&x<=w-12)return 5;return 0;}
#endif
