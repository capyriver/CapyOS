#pragma once
#include <stddef.h>
typedef unsigned short WCH;  /* UTF-16 unit */
int   wl(const WCH* s);
WCH*  wd(const WCH* s);
WCH*  wdn(const WCH* s, int n);
int   is_cyr(WCH c);
int   is_lat(WCH c);
int   is_letter(WCH c);
WCH   up(WCH c);
WCH   lo(WCH c);
int   cyr_ratio_pct(const WCH* s);
WCH*  layout_convert(const WCH* s, int* toRu);
WCH*  typograph(const WCH* s);
WCH*  sentence_case(const WCH* s);
WCH*  toggle_case(const WCH* s);
WCH*  gtx_parse(const WCH* json, WCH lang[16]);
WCH*  speller_apply(const WCH* orig, const WCH* json, int* nfix);
WCH*  lt_apply(const WCH* orig, const WCH* json, int* nfix, int flags);
WCH*  grammar_local(const WCH* s, int* nfix);
char* url_encode(const char* utf8);
