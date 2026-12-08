#ifndef NB_MEDIA_IDENTITY_H
#define NB_MEDIA_IDENTITY_H
#include <wchar.h>
#include <wctype.h>
#include <stddef.h>
static int nb_contains_ci(const wchar_t *s,const wchar_t *needle){
 if(!s||!needle||!*needle)return 0; for(;*s;s++){const wchar_t*a=s,*b=needle;while(*a&&*b&&towlower(*a)==towlower(*b)){a++;b++;}if(!*b)return 1;}return 0;
}
static int nb_media_is_browser(const wchar_t* s){
 return nb_contains_ci(s,L"chrome")||nb_contains_ci(s,L"msedge")||nb_contains_ci(s,L"firefox")||nb_contains_ci(s,L"brave")||nb_contains_ci(s,L"opera");
}
/* Preserve real hyphens. Strip an artist prefix only if it matches the artist field;
   remove parenthesized qualifiers for lookup, never for display. */
static void nb_lookup_title(const wchar_t* track,const wchar_t* artist,wchar_t* out,size_t cap){
 if(!cap)return;out[0]=0;if(!track)return;const wchar_t*start=track;while(*start==L' ')start++;
 const wchar_t*d=wcsstr(start,L" - ");if(d&&artist&&*artist){size_t n=(size_t)(d-start);if(n&&n<=wcslen(artist)){size_t i=0;while(i<n&&towlower(start[i])==towlower(artist[i]))i++;if(i==n&&(artist[n]==0||artist[n]==L' '||artist[n]==L','||artist[n]==L'&'))start=d+3;}}
 size_t k=0;int depth=0;for(const wchar_t*p=start;*p&&k+1<cap;p++){if(*p==L'('||*p==L'['){depth++;continue;}if(*p==L')'||*p==L']'){if(depth)depth--;continue;}if(depth)continue;if(*p==L' '&&(k==0||out[k-1]==L' '))continue;out[k++]=*p;}while(k&&out[k-1]==L' ')k--;out[k]=0;
}
#endif
