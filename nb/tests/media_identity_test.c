#include <assert.h>
#include <string.h>
#include <stdio.h>
#include "../src/media_identity.h"
int main(void) {wchar_t b[256];assert(nb_media_is_browser(L"Chrome"));assert(nb_media_is_browser(L"Chrome._crx_xyz"));assert(nb_media_is_browser(L"MSEDGE"));assert(!nb_media_is_browser(L"Spotify.exe"));nb_lookup_title(L"Rudeboy - Reason With Me [Official Video]",L"Rudeboy of P-Square",b,256);assert(!wcscmp(b,L"Reason With Me"));nb_lookup_title(L"A-Song - Remix (Audio)",L"Different Artist",b,256);assert(!wcscmp(b,L"A-Song - Remix"));nb_lookup_title(L"Look Alive",L"Rae Sremmurd",b,256);assert(!wcscmp(b,L"Look Alive"));puts("Browser source and song lookup tests passed");}
