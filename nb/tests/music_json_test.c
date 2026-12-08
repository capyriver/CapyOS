#include <assert.h>
#include <string.h>
#include <stdio.h>
#include "../src/music_json.h"
int main(void){MJTrack t[2];const char *s="{\"resultCount\":2,\"results\":[{\"artistName\":\"Björk\",\"trackName\":\"A \\\"Song\\\"\",\"trackViewUrl\":\"https:\\/\\/music.apple.com\\/us\\/album\\/x\",\"extra\":{\"x\":[1,true,null]}},{\"trackName\":\"incomplete\"}]}";assert(music_json_parse(s,strlen(s),t,2)==1);assert(mj_eq(t[0].artist,"Björk"));assert(mj_eq(t[0].title,"A \\\"Song\\\""));assert(music_json_parse("{\"results\":[]}",14,t,2)==0);const char *bad="{\"results\":[{\"trackName\":\"x\"}";assert(music_json_parse(bad,strlen(bad),t,2)==-1);bad="{\"results\":[{\"trackName\":\"bad\\q\"}]}";assert(music_json_parse(bad,strlen(bad),t,2)==-1);puts("music JSON checks passed");}
