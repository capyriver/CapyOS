/* Windows media sessions through a local PowerShell WinRT bridge (media-session.ps1).
   stdout: metadata, position, shuffle/repeat, cover, list of media apps.  stdin: playback commands.
   Anonymous pipes are inherited only by the child; no network, no temp files. */
#include <wincrypt.h>
#define WM_MEDIASESSION (WM_APP+13)
typedef struct { WCHAR title[256], artist[256], source[256], album[256]; int valid, playing, pos, dur, shuffle, repeat; BYTE *art; DWORD artlen;
  int nsess; WCHAR sessId[8][200], sessName[8][64], cur[200], pick[200]; } MediaMsg;
static HANDLE gMediaProcess;
static BYTE* media_b64(const char* s,DWORD* size){ DWORD n=0; *size=0; if(!s||!*s||!CryptStringToBinaryA(s,0,CRYPT_STRING_BASE64,NULL,&n,NULL,NULL)||!n||n>524288) return NULL; BYTE* b=malloc(n+1); if(!b)return NULL; if(!CryptStringToBinaryA(s,0,CRYPT_STRING_BASE64,b,&n,NULL,NULL)){free(b);return NULL;} b[n]=0; *size=n; return b; }
static void media_textn(const char* s,WCHAR* dest,int cap){DWORD n;BYTE* b=media_b64(s,&n);dest[0]=0;if(b){MultiByteToWideChar(CP_UTF8,0,(char*)b,-1,dest,cap); dest[cap-1]=0;free(b);}}
static void media_text(const char* s,WCHAR* dest){ media_textn(s,dest,256); }
/* split s by tabs in place; returns field count */
static int media_split(char* s,char** f,int cap){ int n=0; while(s&&n<cap){ f[n++]=s; char* t=strchr(s,'\t'); if(!t) break; *t=0; s=t+1; } return n; }
static DWORD WINAPI media_thread(void* unused){
 WCHAR dir[MAX_PATH],script[MAX_PATH+32],ps[MAX_PATH+80],cmd[MAX_PATH*3];
 DWORD n=GetModuleFileNameW(NULL,dir,MAX_PATH); if(!n||n>=MAX_PATH)return 0; WCHAR* slash=wcsrchr(dir,L'\\'); if(!slash)return 0; *slash=0;
 _snwprintf(script,MAX_PATH+32,L"%ls\\media-session.ps1",dir); script[MAX_PATH+31]=0;
 if(GetFileAttributesW(script)==INVALID_FILE_ATTRIBUTES)return 0;
 if(!GetSystemDirectoryW(ps,MAX_PATH))return 0; wcscat(ps,L"\\WindowsPowerShell\\v1.0\\powershell.exe");
 _snwprintf(cmd,MAX_PATH*3,L"\"%ls\" -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File \"%ls\"",ps,script); cmd[MAX_PATH*3-1]=0;
 SECURITY_ATTRIBUTES sa={sizeof sa,NULL,TRUE}; HANDLE rd=0,wr=0,ird=0,iwr=0;
 if(!CreatePipe(&rd,&wr,&sa,0))return 0; SetHandleInformation(rd,HANDLE_FLAG_INHERIT,0);
 if(!CreatePipe(&ird,&iwr,&sa,0)){ CloseHandle(rd); CloseHandle(wr); return 0; } SetHandleInformation(iwr,HANDLE_FLAG_INHERIT,0);
 STARTUPINFOW si={sizeof si}; PROCESS_INFORMATION pi={0}; si.dwFlags=STARTF_USESTDHANDLES|STARTF_USESHOWWINDOW;si.wShowWindow=SW_HIDE;si.hStdOutput=wr;si.hStdError=wr;si.hStdInput=ird;
 if(!CreateProcessW(ps,cmd,NULL,NULL,TRUE,CREATE_NO_WINDOW,NULL,dir,&si,&pi)){CloseHandle(rd);CloseHandle(wr);CloseHandle(ird);CloseHandle(iwr);return 0;}
 CloseHandle(wr);CloseHandle(ird);CloseHandle(pi.hThread);gMediaProcess=pi.hProcess; gMediaIn=iwr;
 { static HANDLE job; if(!job){ job=CreateJobObjectW(NULL,NULL); if(job){ JOBOBJECT_EXTENDED_LIMIT_INFORMATION li; memset(&li,0,sizeof li); li.BasicLimitInformation.LimitFlags=JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE; SetInformationJobObject(job,JobObjectExtendedLimitInformation,&li,sizeof li); } } if(job) AssignProcessToJobObject(job,pi.hProcess); } /* the helper dies with NotchBar, even on a crash */
 if(gMediaPick[0]){ char* u=to_u8(gMediaPick); DWORD bl=0; CryptBinaryToStringA((BYTE*)u,(DWORD)strlen(u),CRYPT_STRING_BASE64|CRYPT_STRING_NOCRLF,NULL,&bl); char* b=malloc(bl+8); if(b&&CryptBinaryToStringA((BYTE*)u,(DWORD)strlen(u),CRYPT_STRING_BASE64|CRYPT_STRING_NOCRLF,b,&bl)){ char l[600]; _snprintf(l,600,"PICK %s",b); l[599]=0; media_send(l); } free(b); free(u); }
 char* line=malloc(720000); size_t pos=0; char buf[4096]; DWORD got;
 while(line&&ReadFile(rd,buf,sizeof buf,&got,NULL)&&got){ for(DWORD i=0;i<got;i++){ char c=buf[i]; if(c=='\n'){line[pos]=0; if(pos&&line[pos-1]=='\r')line[--pos]=0;
   MediaMsg* j=calloc(1,sizeof *j);
   if(j){ char* f[24]; int nf=media_split(line,f,24);
     if(nf>=6&&!strcmp(f[0],"DATA")){ media_text(f[1],j->title); media_text(f[2],j->artist); j->playing=!strcmp(f[3],"Playing"); j->art=media_b64(f[4],&j->artlen); media_text(f[5],j->source);
       j->pos=nf>6?atoi(f[6]):-1; j->dur=nf>7?atoi(f[7]):0; if(nf>8) media_text(f[8],j->album); j->shuffle=nf>9?atoi(f[9]):-1; j->repeat=nf>10?atoi(f[10]):-1; j->valid=1; }
     else if(nf>=1&&!strcmp(f[0],"NONE")) j->valid=2;
     else if(nf>=3&&!strcmp(f[0],"SESS")){ media_textn(f[1],j->cur,200); media_textn(f[2],j->pick,200);
       for(int k=3;k<nf&&j->nsess<8;k++){ char* bar=strchr(f[k],'|'); if(!bar) continue; *bar=0; media_textn(f[k],j->sessId[j->nsess],200); media_textn(bar+1,j->sessName[j->nsess],64); j->nsess++; } j->valid=3; }
     if(!j->valid||!PostMessageW(gW,WM_MEDIASESSION,0,(LPARAM)j)){free(j->art);free(j);} }
   pos=0;
  }else if(pos<719998)line[pos++]=c; else pos=0; }}
 free(line);CloseHandle(rd);CloseHandle(pi.hProcess);gMediaProcess=NULL; { HANDLE h=gMediaIn; gMediaIn=NULL; if(h) CloseHandle(h); } return 0;
}
static void media_start(void){HANDLE h=CreateThread(NULL,0,media_thread,NULL,0,NULL);if(h)CloseHandle(h);}
static GpBitmap* media_art(BYTE* data,DWORD len){ IStream* st=SHCreateMemStream(data,len); GpBitmap* src=NULL,*dst=NULL; if(st&&GdipCreateBitmapFromStream(st,&src)==Ok){ if(GdipCreateBitmapFromScan0(300,300,0,PixelFormat32bppPARGB,NULL,&dst)==Ok){ GpGraphics* g=NULL; if(GdipGetImageGraphicsContext((GpImage*)dst,&g)==Ok){ GdipSetInterpolationMode(g,InterpolationModeHighQualityBicubic);GdipDrawImageRectI(g,(GpImage*)src,0,0,300,300);GdipDeleteGraphics(g); } } GdipDisposeImage((GpImage*)src); } if(st)IStream_Release(st);return dst;}
