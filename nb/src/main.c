#define UNICODE
#define _UNICODE
#define WIN32_LEAN_AND_MEAN
#define COBJMACROS
#define PSAPI_VERSION 2
#include <windows.h>
#include <windowsx.h>
#include <setupapi.h>
#include <wtsapi32.h>
#include <shellapi.h>
#include <shlobj.h>
#include <shlwapi.h>
#include <winhttp.h>
#include <dwmapi.h>
#include <mmsystem.h>
#include <mfapi.h>
#include <mfidl.h>
#include <mfreadwrite.h>
#include <mmdeviceapi.h>
#include <audioclient.h>
#include <endpointvolume.h>
#include <oleidl.h>
#include <shobjidl.h>
#include <gdiplus.h>
#include <math.h>
#include <stdio.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>
#include "logic.h"
#include "media_identity.h"

#define WW 760
#define WH 480
#define EXW 720
#define EXH 440
/* mac black palette */
#define C_BG    0xFF000000
#define C_CARD  0xFF17171C
#define C_CARD2 0xFF24242B
#define C_CARD3 0xFF32323B
#define C_LINE  0x1AFFFFFF
#define C_TXT   0xFFFFFFFF
#define C_TXT2  0xFFC9C9D3
#define C_TXT3  0xFF8E8E9A
#define C_RED   0xFFFF453A
#define C_GREEN 0xFF30D158
#define C_ORANGE 0xFFFF9F0A
#define C_BLUE  0xFF0A84FF

#define WM_TRAY   (WM_APP+1)
#define WM_TRDONE (WM_APP+2)
#define WM_TOASTM (WM_APP+3)
#define WM_SHOWTR (WM_APP+4)
#define WM_SPDONE (WM_APP+5)
#define WM_TOGGLE (WM_APP+6)
#define WM_ARTDONE (WM_APP+7)
#define WM_RECDONE (WM_APP+8)
#define WM_SUGDONE (WM_APP+9)
#define WM_SRCHDONE (WM_APP+10)
#define WM_GLASSDONE (WM_APP+11)
#define WM_GLASSCAP (WM_APP+12)
#ifndef CREATE_WAITABLE_TIMER_HIGH_RESOLUTION
#define CREATE_WAITABLE_TIMER_HIGH_RESOLUTION 0x00000002
#endif

enum { T_TR, T_WIN, T_CLIP, T_REC, T_CALC, T_NOTE, T_SRCH, T_SYS, T_WALL, T_SET, NT };
enum { ID_NONE=0, ID_PILL=1, ID_BG=2, ID_TAB0=10, ID_M_PREV=30, ID_M_PLAY, ID_M_NEXT,
  ID_TR_IN=40, ID_TR_PASTE, ID_TR_CLEAR, ID_TR_SWAP, ID_TR_COPY, ID_TR_FIX, ID_TR_SPELL, ID_LANG0=60,
  ID_WIN0=100, ID_WINX0=200, ID_CLIP0=300, ID_CLIPX0=350, ID_CLIP_CLEAR=400,
  ID_REC_MAIN=410, ID_REC_PAUSE, ID_REC_STOP, ID_REC_FOLDER, ID_REC_Q0=420, ID_REC_AUD=430, ID_REC_CUR,
  ID_NOTE=440, ID_CALC0=450 /* ..469 */, ID_CALCH0=470 /* ..479 */, ID_SYS0=480, ID_FACE=610, ID_HELLO=611, ID_VOLD=495, ID_VOLM, ID_VOLU, ID_TOG0=500,
  ID_REC_HIDE=436, ID_GLASS0=540 /* ..543 */, ID_GLASST=545, ID_VOL_SYS=550, ID_VOL_ISL=551, ID_VOL_MUTE=552,
  ID_SRCH_IN=560, ID_SRCH_GO=561, ID_SRES0=562 /* ..579 */, ID_SSUG0=580 /* ..587 */, ID_SRCH_WEB=590, ID_SRCH_BACK=591, ID_SRCH_MODE_WEB=592, ID_SRCH_MODE_MUSIC=593, ID_MUSIC_YT0=594 /* ..601 */,
  ID_CLIPS0=620 /* ..649 */, ID_CLIP_ALL=650, ID_CLIP_NONE=651, ID_CLIP_DEL=652, ID_UILANG0=660 /* ..662 */, ID_WALL_ON=670, ID_WALL_ALBUM, ID_WALL_VIDEO, ID_WALL_FILE, ID_WALL_AUTO, ID_RGB_AUTO, ID_RGB_FIXED, ID_RGB_OFF, ID_RGB_PICK, ID_RGB_WIDTH, ID_RGB_POWER, ID_RGB_MUSIC,
  ID_ST_CAR=690, ID_ST_LIST=691, ID_SET_LANG0=700 /* ..729 */, ID_SET_ISL0=735 /* ..736 */,
  ID_AI_IC0=740 /* ..741: header icons */, ID_AI_NEW=742, ID_AI_RELOAD=743, ID_AI_EXT=744, ID_AI_CLOSE=745,
  ID_RGB_SV=750, ID_RGB_HUE=751, ID_RGB_R=752, ID_RGB_G=753, ID_RGB_B=754, ID_RGB_DONE=755, ID_RGB_PRE0=760 /* ..775 */ };
enum { OP_TR=1, OP_SPELL };

typedef struct {float x,v,t;} Spring;
typedef struct {int id; float x,y,w,h;} Hit;
typedef struct {WCHAR* b; int n,cap; int all; int cur, anc; float scroll; int multi;} Ed;
typedef struct {HWND h; WCHAR title[160]; GpBitmap* icon; BYTE* bits;} WinItem;
typedef struct {WCHAR* t; DWORD tick; int img; int iw,ih; GpBitmap* thumb; BYTE* tbits; WCHAR* file; GpBitmap* big; int sel;} ClipItem; /* sel: 1..n pick order */

static HWND gW; static HINSTANCE gInst; static float S=1; static int PW,PH;
static HDC gMemDC; static HBITMAP gDib; static void* gBits; static GpBitmap* gBmp; static GpGraphics* G;
static GpFontFamily *famUI,*famSemi,*famLight,*famSym,*famCn,*famJa,*famKo; static GpStringFormat* gFmt; static float gA=1, gOX=0, gOY=0;
static RECT gMon; static int gBXp, gBYp; /* current window offset inside canvas (physical) */
static Spring spOpen,spHover,spToast,spW,spH,spTabX,spFade,spWX,spWY,spDrag,spTog[8],spCalc;
static int gOpen, gTab, gDock, gDockPrev, gDragging, gPressed, gPressId, gInside, gHot, gAnimOn, gAnimMs, gBlink, gHidden, gAway, gHiRes;
static float gAlong; static POINT gPressPt; static float gMX=-1,gMY=-1;
static Hit gHits[400]; static int gNH;
static Ed edTr, edNote, edSrch; static Ed* gFocus; static int gSelDrag;
static WinItem gWins[64]; static int gNWin, gScrollWin, gScrollClip;
static ClipItem gClip[30]; static int gNClip; static volatile DWORD gIgnoreUntil;
static WCHAR* gToastText; static int gToastOn, gToastKind; static DWORD gToastUntil;
static WCHAR* gTrOut; static WCHAR gTrLang[16]; static int gTrId, gTrLoading, gLang;
static WCHAR* gSpFix; static int gSpN, gSpId, gSpLoading, gSpChecked;
static int gMediaAvailable;
static HWND gSpot; static WCHAR gSpotTitle[256], gTrack[256], gArtist[256]; static int gPlaying;
static GpBitmap* gArt; static int gArtId; static WCHAR gArtKey[512]; static int gArtTries; static DWORD gArtRetryAt;
static int optFaceId, gHasCam=-1, gSysAnim; static DWORD gFaceT0;
static int optAuto, optHideFS, optClipToast=1, optRecAudio=1, optRecCursor=1, gRecQ=1;
static int gDemo; static int optHideCap=0, gGlass=2, gGlassTint=0, gOleDrag, gScrollRes, gGlassActive; static GpBitmap* gGlassBmp; static GpBitmap* gGlassTex; static GpTexture* gGlassBrush; static DWORD gGlassT0; static int gGlassJobId;
/* frame pacing: frames are driven by the message loop at the display refresh rate (>=144) */
static int gFast, gShowFps, gVsync; static HANDLE gFrameTmr; static LONGLONG gFrameNext, gFramePer; static int gFrameHz=144; static float gRenderMs; static float gVol=-1; static int gMute, gVolDrag; static DWORD gVolShowUntil;
static int gNotesDirty; static int gPendingSys=-1;
static float gUiDt=0.007f; static LONGLONG gUiLastQ; /* UI animation step of the current frame, seconds */
static float gRipX, gRipY; static DWORD gRipT; static LARGE_INTEGER gQpf, gLastQ;
static NOTIFYICONDATAW gNid; static UINT gTaskbarMsg; static int gLastMin=-1;
/* recording state */
static volatile LONG gRecOn, gRecPaused; static int gRecBusy; static LONGLONG gRecStartQ, gRecPauseQ, gRecPausedTotal;
static WCHAR gRecLast[MAX_PATH], gRecDir[MAX_PATH];
/* calculator */
static WCHAR gCalc[128]; static int gCalcN; static WCHAR gCalcHist[6][128]; static int gNCalcHist; static int gCalcJust;

static const WCHAR* TABS[NT]={L"Перевод",L"Окна",L"Буфер",L"Запись",L"Калькул.",L"Заметки",L"Поиск",L"Система",L"Обои",L"Настройки"};
static const char* LANGC[]={"","ru","en","kk","de","fr","es","it","pt","tr","pl","zh-CN","ja","ko","ar","hi","uz","be","az","hy","ka","ky","tg","tk","mn","fa","iw","nl","sv","fi","cs","ro","hu","el","bg","sr","id","vi","th","no"};
static const WCHAR* LANGN[]={L"Авто",L"RU",L"EN",L"KK",L"DE",L"FR",L"ES",L"IT",L"PT",L"TR",L"PL",L"ZH",L"JA",L"KO",L"AR",L"HI",L"UZ",L"BE",L"AZ",L"HY",L"KA",L"KY",L"TG",L"TK",L"MN",L"FA",L"HE",L"NL",L"SV",L"FI",L"CS",L"RO",L"HU",L"EL",L"BG",L"SR",L"ID",L"VI",L"TH",L"NO"};
static const WCHAR* LANGNN[]={L"Auto",L"Русский",L"English",L"Қазақша",L"Deutsch",L"Français",L"Español",L"Italiano",L"Português",L"Türkçe",L"Polski",L"中文",L"日本語",L"한국어",L"العربية",L"Hindi",L"Oʻzbekcha",L"Беларуская",L"Azərbaycan",L"Հայերեն",L"ქართული",L"Кыргызча",L"Тоҷикӣ",L"Türkmen",L"Монгол",L"فارسی",L"עברית",L"Nederlands",L"Svenska",L"Suomi",L"Čeština",L"Română",L"Magyar",L"Ελληνικά",L"Български",L"Српски",L"Indonesia",L"Tiếng Việt",L"Thai",L"Norsk"}; /* native names for the full list */
#define NLANG 40 /* ids ID_LANG0..ID_LANG0+39 */
#define ID_LANG_MORE 58
static int gLangGrid; /* translator: the full language list is open */
typedef struct {const WCHAR* name; const WCHAR* sub; int h, fps, br;} RecQ;
static const RecQ RQ[4]={{L"720p · 30 к/с",L"Лёгкая нагрузка",720,30,8000000},{L"1080p · 30 к/с",L"Чёткое",1080,30,14000000},{L"1080p · 60 к/с",L"Плавно и чётко",1080,60,22000000},{L"Максимум · 60 к/с",L"Родное разрешение",0,60,44000000}};


static int gUiLang; /* 0 English, 1 Russian, 2 Simplified Chinese, 3.. see UI_CODE */
#define NUI 15
static const WCHAR* const UI_LANG_NAME[NUI]={L"English",L"Русский",L"中文",L"Қазақша",L"Беларуская",L"Oʻzbekcha",L"Deutsch",L"Français",L"Español",L"Italiano",L"Português",L"Türkçe",L"Polski",L"日本語",L"한국어"};
static const WCHAR* const UI_LANG_EN[NUI]={L"English",L"Russian",L"Chinese",L"Kazakh",L"Belarusian",L"Uzbek",L"German",L"French",L"Spanish",L"Italian",L"Portuguese",L"Turkish",L"Polish",L"Japanese",L"Korean"};
static const WCHAR* const UI_CODE[NUI]={L"en",L"ru",L"zh",L"kk",L"be",L"uz",L"de",L"fr",L"es",L"it",L"pt",L"tr",L"pl",L"ja",L"ko"};
static const WCHAR* const UI_LOCALE[NUI]={L"en-US",L"ru-RU",L"zh-CN",L"kk-KZ",L"be-BY",L"uz-Latn-UZ",L"de-DE",L"fr-FR",L"es-ES",L"it-IT",L"pt-BR",L"tr-TR",L"pl-PL",L"ja-JP",L"ko-KR"};
#include "i18n.inc"
/* languages after the first three: look the English text up in the generated table */
static const WCHAR* tr_x(const WCHAR* en){ if(gUiLang<3||gUiLang>=NUI||!en) return en; int lo=0,hi=I18N_N-1; while(lo<=hi){ int m=(lo+hi)/2, c=wcscmp(en,I18N_EN[m]); if(!c) return I18N_TR[gUiLang-3][m]; if(c<0) hi=m-1; else lo=m+1; } return en; }
#define WL(en,ru,zh) (gUiLang==1?L##ru:(gUiLang==2?L##zh:(gUiLang==0?L##en:tr_x(L##en)))) /* text in the interface language */
static HANDLE gMediaIn; /* stdin of media-session.ps1: playback commands */
static WCHAR gMediaPick[200]; /* chosen media app (empty: follow the current session) */
static int gShuffle=-1, gRepeat=-1, gSessN; static WCHAR gSessId[8][200], gSessName[8][64], gSessCur[200];
/* playback timeline from the media-session helper (ms); -1 = unknown */
static double gMediaPosMs=-1; static int gMediaDurMs; static DWORD gMediaPosTick; static WCHAR gAlbum[256];
static int gAiWhich, gAiOpen; /* chat opened from the header icons: 0 Claude, 1 ChatGPT */
static void ai_header_icons(float x,float y);
static int gIslandMode; /* 0: as now (attached notch), 1: floating island always */
static ARGB gAcc=0xFFE8324F, gAcc2=0xFF9B3CF0; /* interface accent, follows the album cover */
static float gHv[800]; /* eased hover state per hit id */
static int gDev; /* --dev: separate settings key and instance, for testing next to an installed copy */
static const WCHAR* const gUiStrings[][3]={
  {L"Translate",L"Перевод",L"翻译"},
  {L"Windows",L"Окна",L"窗口"},
  {L"Clipboard",L"Буфер",L"剪贴板"},
  {L"Record",L"Запись",L"录屏"},
  {L"Calculator",L"Калькул.",L"计算器"},
  {L"Notes",L"Заметки",L"笔记"},
  {L"Search",L"Поиск",L"搜索"},
  {L"System",L"Система",L"系统"},
  {L"Auto",L"Авто",L"自动"},
  {L"720p · 30 fps",L"720p · 30 к/с",L"720p · 30 帧/秒"},
  {L"Light load",L"Лёгкая нагрузка",L"低负载"},
  {L"1080p · 30 fps",L"1080p · 30 к/с",L"1080p · 30 帧/秒"},
  {L"Sharp",L"Чёткое",L"清晰"},
  {L"1080p · 60 fps",L"1080p · 60 к/с",L"1080p · 60 帧/秒"},
  {L"Smooth and sharp",L"Плавно и чётко",L"流畅清晰"},
  {L"Maximum · 60 fps",L"Максимум · 60 к/с",L"最高 · 60 帧/秒"},
  {L"Native resolution",L"Родное разрешение",L"原始分辨率"},
  {L"Unlocked · welcome back",L"Разблокировано · с возвращением",L"已解锁 · 欢迎回来"},
  {L"Select text first",L"Сначала выделите текст",L"请先选择文本"},
  {L"Cannot reach the spelling service",L"Нет связи с сервисом орфографии",L"无法连接拼写检查服务"},
  {L"Errors corrected: %d",L"Исправлено ошибок: %d",L"已纠正错误：%d"},
  {L"No errors found",L"Ошибок не найдено",L"未发现错误"},
  {L"Image · %u×%u",L"Изображение · %u×%u",L"图片 · %u×%u"},
  {L"Text copied — paste with Ctrl+V",L"Текст в буфере — вставьте его Ctrl+V",L"文本已复制 — 按 Ctrl+V 粘贴"},
  {L"NotchBar is saving your recording",L"NotchBar сохраняет видеозапись",L"NotchBar 正在保存录屏"},
  {L"Recording started · Ctrl+Alt+R to stop",L"Запись началась · Ctrl+Alt+R — стоп",L"录制已开始 · Ctrl+Alt+R 停止"},
  {L"Recording resumed",L"Запись продолжена",L"录制已继续"},
  {L"Recording paused",L"Запись на паузе",L"录制已暂停"},
  {L"Saving video…",L"Сохраняю видео…",L"正在保存视频…"},
  {L"Pause",L"Пауза",L"暂停"},
  {L"Sunday",L"Воскресенье",L"星期日"},
  {L"Monday",L"Понедельник",L"星期一"},
  {L"Tuesday",L"Вторник",L"星期二"},
  {L"Wednesday",L"Среда",L"星期三"},
  {L"Thursday",L"Четверг",L"星期四"},
  {L"Friday",L"Пятница",L"星期五"},
  {L"Saturday",L"Суббота",L"星期六"},
  {L"January",L"января",L"1月"},
  {L"February",L"февраля",L"2月"},
  {L"March",L"марта",L"3月"},
  {L"April",L"апреля",L"4月"},
  {L"May",L"мая",L"5月"},
  {L"June",L"июня",L"6月"},
  {L"July",L"июля",L"7月"},
  {L"August",L"августа",L"8月"},
  {L"September",L"сентября",L"9月"},
  {L"October",L"октября",L"10月"},
  {L"November",L"ноября",L"11月"},
  {L"December",L"декабря",L"12月"},
  {L"Nothing is playing",L"Ничего не играет",L"当前没有播放内容"},
  {L"Open Spotify or control another player",L"Откройте Spotify — или управляйте любым плеером",L"打开 Spotify 或控制其他播放器"},
  {L"paused",L"пауза",L"已暂停"},
  {L"Type or paste text",L"Введите или вставьте текст",L"输入或粘贴文本"},
  {L"Fix error",L"Исправить ошибку",L"修正错误"},
  {L"Fix errors (%d)",L"Исправить ошибки (%d)",L"修正错误（%d）"},
  {L"No errors",L"Без ошибок",L"无错误"},
  {L"Paste",L"Вставить",L"粘贴"},
  {L"Clear",L"Очистить",L"清空"},
  {L"Ctrl+Alt+T — translate selection\nCtrl+Alt+S — fix errors",L"Ctrl+Alt+T — перевести выделенное\nCtrl+Alt+S — исправить ошибки",L"Ctrl+Alt+T — 翻译所选内容\nCtrl+Alt+S — 修正错误"},
  {L"Copy",L"Копировать",L"复制"},
  {L"No open windows",L"Нет открытых окон",L"没有打开的窗口"},
  {L"Selected · %d",L"Выбрано · %d",L"已选择 · %d"},
  {L"%d images + %d %ls — drag to chat",L"%d фото + %d %ls — тяните в чат",L"%d 张图片 + %d %ls — 拖入聊天"},
  {L"text item(s)",L"текст",L"条文本"},
  {L"text item(s)",L"текста",L"条文本"},
  {L"text item(s)",L"текстов",L"条文本"},
  {L"%d images — drag to chat as an album",L"%d фото — тяните в чат альбомом",L"%d 张图片 — 作为相册拖入聊天"},
  {L"%d image(s) — drag to chat",L"%d фото — тяните в чат",L"%d 张图片 — 拖入聊天"},
  {L"%d %ls — drag to chat",L"%d %ls — тяните в чат",L"%d %ls — 拖入聊天"},
  {L"All",L"Все",L"全选"},
  {L"Delete",L"Удалить",L"删除"},
  {L"Cancel",L"Отмена",L"取消"},
  {L"Clipboard · %d",L"Буфер обмена · %d",L"剪贴板 · %d"},
  {L"Copy text or take a screenshot (Win+Shift+S) to see it here.\nClick to copy again, or hold and drag an item to a chat.\nSelect several images and text with the circles to drag them together.",L"Скопируйте текст или сделайте скриншот (Win+Shift+S) — он появится здесь.\nКлик — снова в буфер. Зажмите и перетащите запись в любой чат.\nОтметьте кружками несколько фото и текст — и перетащите их разом.",L"复制文本或截图（Win+Shift+S），内容将显示在这里。\n点击可重新复制，按住并拖动可发送到聊天。\n点击圆圈选择多张图片和文本，可一起拖动。"},
  {L"Drag to chat · use circles to select multiple",L"Тяните в чат · кружок — выбрать несколько",L"拖入聊天 · 点击圆圈多选"},
  {L"now",L"сейчас",L"刚刚"},
  {L"%u min",L"%u мин",L"%u 分钟"},
  {L"%u hr",L"%u ч",L"%u 小时"},
  {L"Recording",L"Идёт запись",L"正在录制"},
  {L"Resume",L"Продолжить",L"继续"},
  {L"Start screen recording",L"Начать запись экрана",L"开始录屏"},
  {L"%ls · ≈ %d MB/min",L"%ls · ≈ %d МБ/мин",L"%ls · 约 %d MB/分钟"},
  {L"Open folder",L"Открыть папку",L"打开文件夹"},
  {L"Ctrl+Alt+R — start/stop · Ctrl+Alt+P — pause",L"Ctrl+Alt+R — старт/стоп · Ctrl+Alt+P — пауза",L"Ctrl+Alt+R — 开始/停止 · Ctrl+Alt+P — 暂停"},
  {L"Quality",L"Качество",L"画质"},
  {L"≈ %d MB/min",L"≈ %d МБ/мин",L"约 %d MB/分钟"},
  {L"System audio",L"Звук системы",L"系统声音"},
  {L"Cursor",L"Курсор",L"鼠标指针"},
  {L"Hide from recordings and sharing",L"Скрывать на записи и показе",L"录屏和共享时隐藏"},
  {L"Last: %ls",L"Последнее: %ls",L"最近：%ls"},
  {L"Saved to Videos\\NotchVideo",L"Сохраняется в «Видео\\NotchVideo»",L"保存到 视频\\NotchVideo"},
  {L"Error",L"Ошибка",L"错误"},
  {L"Quick notes — saved automatically.\nSelect with mouse or Shift+arrows, Ctrl+C to copy, right-click for menu.",L"Быстрые заметки — сохраняются автоматически.\nВыделяйте мышью или Shift+стрелки, Ctrl+C — копировать, ПКМ — меню.",L"快速笔记 — 自动保存。\n用鼠标或 Shift+方向键选择，Ctrl+C 复制，右键打开菜单。"},
  {L"%d selected · right-click for menu",L"выделено %d · ПКМ — меню",L"已选择 %d · 右键打开菜单"},
  {L"%d characters",L"%d симв.",L"%d 个字符"},
  {L"Screenshot",L"Скриншот",L"截图"},
  {L"Lock",L"Блокировка",L"锁定"},
  {L"Display off",L"Выключить экран",L"关闭屏幕"},
  {L"Show desktop",L"Свернуть всё",L"显示桌面"},
  {L"Task Manager",L"Диспетчер задач",L"任务管理器"},
  {L"File Explorer",L"Проводник",L"文件资源管理器"},
  {L"Settings",L"Параметры",L"设置"},
  {L"Night light",L"Ночной свет",L"夜间模式"},
  {L"Recycle Bin",L"Корзина",L"回收站"},
  {L"Sleep display",L"Монитор в сон",L"关闭显示器"},
  {L"Desktop",L"Рабочий стол",L"桌面"},
  {L"Processes",L"Процессы",L"进程"},
  {L"Files",L"Файлы",L"文件"},
  {L"Display settings",L"Настройки экрана",L"显示设置"},
  {L"Glass",L"Стекло",L"玻璃"},
  {L"Off",L"Нет",L"关闭"},
  {L"Light",L"Лёгкое",L"轻度"},
  {L"Medium",L"Среднее",L"中度"},
  {L"Strong",L"Сильное",L"强烈"},
  {L"Auto-start",L"Автозапуск",L"开机启动"},
  {L"Hide in games",L"Прятать в играх",L"游戏中隐藏"},
  {L"Clip alerts",L"Тосты буфера",L"剪贴板通知"},
  {L"Tint: black",L"Тон: чёрный",L"色调：黑色"},
  {L"Tint: blue",L"Тон: синий",L"色调：蓝色"},
  {L"Tint: warm",L"Тон: тёплый",L"色调：暖色"},
  {L"Tint: graphite",L"Тон: графит",L"色调：石墨色"},
  {L"Face ID on unlock",L"Face ID при разблокировке",L"解锁时显示 Face ID"},
  {L"Set up Windows Hello (face sign-in)",L"Настроить Windows Hello (вход по лицу)",L"设置 Windows Hello（人脸登录）"},
  {L"No webcam detected · Ctrl+Alt+N — panel · Ctrl+Alt+V — clipboard",L"Веб-камера не найдена — Face ID недоступен · Ctrl+Alt+N — шторка · Ctrl+Alt+V — буфер",L"未检测到摄像头 · Ctrl+Alt+N — 面板 · Ctrl+Alt+V — 剪贴板"},
  {L"Search the web here",L"Поиск в интернете — прямо здесь",L"在此搜索互联网"},
  {L"Search",L"Найти",L"搜索"},
  {L"Searching…",L"Ищу…",L"正在搜索…"},
  {L"Results: “%ls”",L"Результаты: «%ls»",L"搜索结果：“%ls”"},
  {L"Open browser",L"В браузере",L"浏览器打开"},
  {L"Reset",L"Сброс",L"重置"},
  {L"Suggestions appear as you type. Press Enter for results here.\nClick a result to open it. You can hide the panel from screen capture.",L"Подсказки появляются по мере набора. Enter — результаты прямо в шторке,\nклик по результату откроет страницу. Шторку можно скрыть с записи и показа экрана.",L"输入时显示搜索建议。按 Enter 在此查看结果。\n点击结果打开网页。可以在录屏和屏幕共享时隐藏面板。"},
  {L"Panel hidden from recordings and sharing",L"Шторка скрыта на записи и демонстрации",L"录屏和共享时已隐藏面板"},
  {L"Panel visible in recordings and sharing",L"Шторка видна на записи и демонстрации",L"录屏和共享时面板可见"},
  {L"Translation copied",L"Перевод скопирован",L"翻译已复制"},
  {L"Errors corrected",L"Ошибки исправлены",L"错误已修正"},
  {L"Image copied — paste with Ctrl+V",L"Картинка в буфере — вставьте Ctrl+V",L"图片已复制 — 按 Ctrl+V 粘贴"},
  {L"Copied to clipboard",L"Скопировано в буфер",L"已复制到剪贴板"},
  {L"Deleted: %d",L"Удалено: %d",L"已删除：%d"},
  {L"Result copied",L"Результат скопирован",L"结果已复制"},
  {L"Selection copied",L"Выделенное скопировано",L"所选内容已复制"},
  {L"All copied",L"Скопировано всё",L"全部已复制"},
  {L"Cut",L"Вырезано",L"已剪切"},
  {L"Open panel\tCtrl+Alt+N",L"Открыть шторку\tCtrl+Alt+N",L"打开面板\tCtrl+Alt+N"},
  {L"Stop recording\tCtrl+Alt+R",L"Остановить запись\tCtrl+Alt+R",L"停止录制\tCtrl+Alt+R"},
  {L"Start screen recording\tCtrl+Alt+R",L"Начать запись экрана\tCtrl+Alt+R",L"开始录屏\tCtrl+Alt+R"},
  {L"NotchVideo folder",L"Папка NotchVideo",L"NotchVideo 文件夹"},
  {L"Start with Windows",L"Запускать вместе с Windows",L"随 Windows 启动"},
  {L"Hide in fullscreen apps",L"Прятать в полноэкранных приложениях",L"全屏应用中隐藏"},
  {L"Clipboard notifications",L"Уведомления о копировании",L"复制通知"},
  {L"Hide from recordings and screen sharing",L"Скрывать на записи и демонстрации экрана",L"录屏和屏幕共享时隐藏"},
  {L"Move panel to top center",L"Вернуть шторку наверх по центру",L"将面板移至顶部中央"},
  {L"Exit",L"Выход",L"退出"},
  {L"Stress test · checking animations",L"Стресс-тест · проверка анимаций",L"压力测试 · 检查动画"},
  {L"Copied · %d characters",L"Скопировано · %d симв.",L"已复制 · %d 个字符"},
  {L"Screenshot copied · %u×%u",L"Снимок скопирован · %u×%u",L"截图已复制 · %u×%u"},
  {L"Copy\tCtrl+C",L"Копировать\tCtrl+C",L"复制\tCtrl+C"},
  {L"Cut\tCtrl+X",L"Вырезать\tCtrl+X",L"剪切\tCtrl+X"},
  {L"Paste\tCtrl+V",L"Вставить\tCtrl+V",L"粘贴\tCtrl+V"},
  {L"Select all\tCtrl+A",L"Выделить всё\tCtrl+A",L"全选\tCtrl+A"},
  {L"Copy all",L"Копировать всё",L"全部复制"},
  {L"Note copied",L"Заметка скопирована",L"笔记已复制"},
  {L"Translation failed — check your connection.",L"Не удалось перевести — проверьте интернет.",L"翻译失败 — 请检查网络连接。"},
  {L"No results or connection unavailable",L"Ничего не нашлось или нет связи",L"未找到结果或网络不可用"},
  {L"Video saved to NotchVideo",L"Видео сохранено в NotchVideo",L"视频已保存到 NotchVideo"},
  {L"Could not record video",L"Не удалось записать видео",L"无法录制视频"},
  {L"NotchBar started · Ctrl+Alt+N",L"NotchBar запущен · Ctrl+Alt+N",L"NotchBar 已启动 · Ctrl+Alt+N"},
  {L"Wallpaper",L"Обои",L"壁纸"},
  {L"Settings",L"Настройки",L"设置"},
  {L"AI",L"ИИ",L"AI"},
};
#define UI(n) (gUiLang<3?gUiStrings[(n)][gUiLang]:tr_x(gUiStrings[(n)][0]))
static const WCHAR* ui_lookup(const WCHAR* s){ if(!s||gUiLang==1) return s; for(unsigned i=0;i<sizeof(gUiStrings)/sizeof(gUiStrings[0]);i++) if(!wcscmp(s,gUiStrings[i][1])) return gUiLang<3?gUiStrings[i][gUiLang]:tr_x(gUiStrings[i][0]); return s; }

static float clampf(float v,float a,float b){return v<a?a:(v>b?b:v);}
static float c01(float v){return clampf(v,0,1);}
static DWORD now(void){return GetTickCount();}
static void sp_set(Spring*s,float v){s->x=s->t=v;s->v=0;}
static int sp_step(Spring*s,float dt,float k,float c,float eps){
  if(s->x==s->t&&s->v==0) return 0;
  int n=(int)ceilf(dt/0.004f); if(n<1)n=1; float h=dt/n;
  for(int i=0;i<n;i++){ float a=k*(s->t-s->x)-c*s->v; s->v+=a*h; s->x+=s->v*h; }
  if(fabsf(s->t-s->x)<eps && fabsf(s->v)<eps*8){ s->x=s->t; s->v=0; return 0; }
  return 1;
}

static char* to_u8(const WCHAR* w){int n=WideCharToMultiByte(CP_UTF8,0,w,-1,0,0,0,0); char* r=malloc(n+1); WideCharToMultiByte(CP_UTF8,0,w,-1,r,n,0,0); r[n]=0; return r;}
static WCHAR* from_u8(const char* s){int n=MultiByteToWideChar(CP_UTF8,0,s,-1,0,0); WCHAR* r=malloc((n+1)*2); MultiByteToWideChar(CP_UTF8,0,s,-1,r,n); r[n]=0; return r;}
static WCHAR* clip_get(void){
  for(int i=0;i<12;i++){ if(OpenClipboard(NULL)){ WCHAR* r=0; HANDLE h=GetClipboardData(CF_UNICODETEXT);
      if(h){ WCHAR* p=GlobalLock(h); if(p){ r=wd(p); GlobalUnlock(h);} } CloseClipboard(); return r; } Sleep(15); }
  return 0;
}
static void clip_set(const WCHAR* s){
  if(!s) return;
  for(int i=0;i<12;i++){ if(OpenClipboard(gW)){ EmptyClipboard(); size_t n=(wl(s)+1)*2; HGLOBAL g=GlobalAlloc(GMEM_MOVEABLE,n);
      if(g){ memcpy(GlobalLock(g),s,n); GlobalUnlock(g); if(!SetClipboardData(CF_UNICODETEXT,g)) GlobalFree(g);} CloseClipboard(); return; } Sleep(15); }
}
static volatile LONG gHttpLastCode; /* status of the last HTTP answer (0: no answer) */
static char* http(const WCHAR* host,const WCHAR* path,const char* body,DWORD* outLen){
  HINTERNET s=WinHttpOpen(L"Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36",WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,WINHTTP_NO_PROXY_NAME,WINHTTP_NO_PROXY_BYPASS,0);
  if(!s) s=WinHttpOpen(L"Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36",WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,WINHTTP_NO_PROXY_NAME,WINHTTP_NO_PROXY_BYPASS,0);
  if(!s) return 0;
  WinHttpSetTimeouts(s,6000,6000,9000,9000);
  char* out=0; size_t on=0;
  HINTERNET c=WinHttpConnect(s,host,INTERNET_DEFAULT_HTTPS_PORT,0);
  if(c){
    HINTERNET r=WinHttpOpenRequest(c,body?L"POST":L"GET",path,NULL,WINHTTP_NO_REFERER,WINHTTP_DEFAULT_ACCEPT_TYPES,WINHTTP_FLAG_SECURE);
    if(r){
      const WCHAR* hd=body?(body[0]=='{'?L"Content-Type: application/json\r\nOrigin: https://music.youtube.com\r\n":L"Content-Type: application/x-www-form-urlencoded; charset=UTF-8\r\n"):WINHTTP_NO_ADDITIONAL_HEADERS;
      DWORD bl=body?(DWORD)strlen(body):0;
      if(WinHttpSendRequest(r,hd,body?(DWORD)-1L:0,(LPVOID)body,bl,bl,0) && WinHttpReceiveResponse(r,NULL)){
        DWORD code=0,sz=sizeof(code); WinHttpQueryHeaders(r,WINHTTP_QUERY_STATUS_CODE|WINHTTP_QUERY_FLAG_NUMBER,WINHTTP_HEADER_NAME_BY_INDEX,&code,&sz,WINHTTP_NO_HEADER_INDEX);
        InterlockedExchange(&gHttpLastCode,(LONG)code); out=malloc(1); on=0;
        for(;;){ DWORD av=0; if(!WinHttpQueryDataAvailable(r,&av)||!av) break; out=realloc(out,on+av+1); DWORD rd=0; if(!WinHttpReadData(r,out+on,av,&rd)) break; on+=rd; }
        out[on]=0;
        if(code!=200){ free(out); out=0; }
      }
      WinHttpCloseHandle(r);
    }
    WinHttpCloseHandle(c);
  }
  WinHttpCloseHandle(s);
  if(outLen) *outLen=(DWORD)on;
  return out;
}
static WCHAR* spell_fix(const WCHAR* text,int* nfix){
  char* u=to_u8(text); char* e=url_encode(u); free(u);
  char* body=malloc(strlen(e)+64); sprintf(body,"text=%s&lang=ru,en&options=6",e); free(e);
  char* r=http(L"speller.yandex.net",L"/services/spellservice.json/checkText",body,0); free(body);
  if(!r) return 0;
  WCHAR* w=from_u8(r); free(r);
  WCHAR* res=speller_apply(text,w,nfix); free(w); return res;
}
/* LanguageTool: grammar, punctuation, casing (free public API: throttle to 1 call / 3 s) */
static volatile LONG gLtLast;
static WCHAR* lt_fix(const WCHAR* text,int* nfix,int skipSpell,const volatile int* idp,int myid){
  if(nfix) *nfix=0;
  int n=(int)wcslen(text); if(!n||n>9000) return 0;
  DWORD t=GetTickCount(), last=(DWORD)gLtLast; if(last&&t-last<3000){ Sleep(3000-(t-last)); }
  if(idp&&*idp!=myid) return 0;
  InterlockedExchange(&gLtLast,(LONG)GetTickCount());
  char* u=to_u8(text); char* e=url_encode(u); free(u);
  char* body=malloc(strlen(e)+160);
  if(cyr_ratio_pct(text)>50) sprintf(body,"text=%s&language=ru-RU&level=default",e);
  else sprintf(body,"text=%s&language=auto&preferredVariants=en-US,de-DE,pt-PT,ca-ES&level=default",e);
  free(e);
  char* r=http(L"api.languagetool.org",L"/v2/check",body,0); free(body);
  if(!r) return 0;
  WCHAR* w=from_u8(r); free(r);
  WCHAR* res=lt_apply(text,w,nfix,skipSpell?1:0); free(w); return res;
}
/* spelling (Yandex) -> grammar/punctuation (LanguageTool) -> local rules; always returns text */
static WCHAR* full_fix(const WCHAR* text,int* nfix,const volatile int* idp,int myid){
  int n1=0,n2=0,n3=0; WCHAR* cur=wd(text);
  WCHAR* a=spell_fix(cur,&n1); int ya=a!=0; if(a){ free(cur); cur=a; } else n1=0;
  if(!idp||*idp==myid){ WCHAR* b=lt_fix(cur,&n2,ya,idp,myid); if(b){ free(cur); cur=b; } else n2=0; }
  WCHAR* c=grammar_local(cur,&n3); if(c){ free(cur); cur=c; } else n3=0;
  if(nfix) *nfix=wcscmp(cur,text)?(n1+n2+n3>0?n1+n2+n3:1):0;
  return cur;
}
static WCHAR* translate_sync(const WCHAR* text,const char* tl,WCHAR lang[16]){
  char* u=to_u8(text); char* e=url_encode(u); free(u);
  char* body=malloc(strlen(e)+8); sprintf(body,"q=%s",e); free(e);
  WCHAR path[200]; _snwprintf(path,200,L"/translate_a/single?client=gtx&sl=auto&tl=%hs&dt=t",tl);
  char* r=http(L"translate.googleapis.com",path,body,0);
  if(!r) r=http(L"translate.google.com",path,body,0); /* googleapis answers 429 on some networks */
  if(!r) r=http(L"clients5.google.com",path,body,0);
  free(body);
  if(!r) return 0;
  WCHAR* w=from_u8(r); free(r);
  WCHAR* res=gtx_parse(w,lang); free(w); return res;
}

static void key(WORD vk,int up){
  INPUT in={0}; in.type=INPUT_KEYBOARD; in.ki.wVk=vk; in.ki.wScan=(WORD)MapVirtualKeyW(vk,0);
  in.ki.dwFlags=(up?KEYEVENTF_KEYUP:0);
  if(vk==VK_LEFT||vk==VK_RIGHT||vk==VK_UP||vk==VK_DOWN||vk==VK_LWIN||vk==VK_MEDIA_PLAY_PAUSE||vk==VK_MEDIA_NEXT_TRACK||vk==VK_MEDIA_PREV_TRACK||vk==VK_VOLUME_UP||vk==VK_VOLUME_DOWN||vk==VK_VOLUME_MUTE) in.ki.dwFlags|=KEYEVENTF_EXTENDEDKEY;
  SendInput(1,&in,sizeof(INPUT));
}
static void tap(WORD vk){ key(vk,0); key(vk,1); }
static void combo(WORD m1,WORD m2,WORD vk){ if(m1)key(m1,0); if(m2)key(m2,0); key(vk,0); key(vk,1); if(m2)key(m2,1); if(m1)key(m1,1); }
static void wait_mods(void){
  for(int i=0;i<120;i++){ if(!(GetAsyncKeyState(VK_CONTROL)&0x8000)&&!(GetAsyncKeyState(VK_MENU)&0x8000)&&!(GetAsyncKeyState(VK_SHIFT)&0x8000)&&!(GetAsyncKeyState(VK_LWIN)&0x8000)) break; Sleep(12); }
  Sleep(30);
}
static WCHAR* copy_wait(void){
  DWORD seq=GetClipboardSequenceNumber(); combo(VK_CONTROL,0,'C');
  for(int i=0;i<40;i++){ Sleep(15); if(GetClipboardSequenceNumber()!=seq){ Sleep(40); return clip_get(); } }
  return 0;
}
static void post_toast(const WCHAR* s,int kind){ PostMessageW(gW,WM_TOASTM,kind,(LPARAM)wd(s)); }
/* ---------- drawing helpers ---------- */
static ARGB AC(ARGB c){ float a=((c>>24)&255)*gA; if(a>255)a=255; if(a<0)a=0; return (c&0xFFFFFF)|((ARGB)(a+0.5f)<<24); }
static ARGB lerpc(ARGB a,ARGB b,float t){ ARGB r=0; for(int s=0;s<32;s+=8){ float x=((a>>s)&255)*(1-t)+((b>>s)&255)*t; r|=((ARGB)(x+0.5f)&255)<<s; } return r; }
static ARGB glass_bg(void){ static const BYTE AL[4]={255,228,192,150}; BYTE a=AL[gGlass&3]; ARGB tint=gGlassTint==1?0x0E1424:(gGlassTint==2?0x24180E:(gGlassTint==3?0x1C1C1E:0x000000)); return ((ARGB)a<<24)|tint; }
static int reg(int id,float x,float y,float w,float h){ if(gNH<400 && gA>0.4f){ Hit hh={id,x+gOX,y+gOY,w,h}; gHits[gNH++]=hh; } int hot=gHot==id;
  if(id>0&&id<800){ float t=hot?1.f:0.f, v=gHv[id]; if(fabsf(t-v)>0.004f){ gHv[id]=v+(t-v)*(1-expf(-gUiDt*(hot?20.f:11.f))); gSysAnim=1; } else gHv[id]=t; }
  return hot; }
static float hv(int id){ return id>0&&id<800?gHv[id]:0; }
static ARGB acc_a(int a){ return (gAcc&0xFFFFFF)|((ARGB)(a&255)<<24); }
static ARGB acc_ink(void){ int r=(gAcc>>16)&255,g=(gAcc>>8)&255,b=gAcc&255; return (0.299f*r+0.587f*g+0.114f*b)>168?0xFF111114:0xFFFFFFFF; }
static Hit* hit_find(int id){ for(int i=gNH-1;i>=0;i--) if(gHits[i].id==id) return &gHits[i]; return 0; }
static int hit_at(float x,float y){ for(int i=gNH-1;i>=0;i--){ Hit*h=&gHits[i]; if(x>=h->x&&x<h->x+h->w&&y>=h->y&&y<h->y+h->h) return h->id; } return 0; }
static GpPath* rr_path(float x,float y,float w,float h,float r){
  GpPath* p; GdipCreatePath(FillModeAlternate,&p);
  if(r>w/2)r=w/2; if(r>h/2)r=h/2; float d=r*2;
  if(d<0.5f){ GdipAddPathRectangle(p,x,y,w,h); return p; }
  GdipAddPathArc(p,x,y,d,d,180,90); GdipAddPathArc(p,x+w-d,y,d,d,270,90);
  GdipAddPathArc(p,x+w-d,y+h-d,d,d,0,90); GdipAddPathArc(p,x,y+h-d,d,d,90,90);
  GdipClosePathFigure(p); return p;
}
static void fill_path(GpPath* p,ARGB c){ GpSolidFill* b; GdipCreateSolidFill(AC(c),&b); GdipFillPath(G,(GpBrush*)b,p); GdipDeleteBrush((GpBrush*)b); }
static ARGB glass_map(ARGB c){ if(!gGlassActive) return c; switch(c){ case C_CARD: return 0x24FFFFFF; case C_CARD2: return 0x36FFFFFF; case C_CARD3: return 0x4AFFFFFF; case 0xFF242426: return 0x2CFFFFFF; case 0xFF39393D: return 0x40FFFFFF; default: return c; } }
static void fill_rr(float x,float y,float w,float h,float r,ARGB c){ if(w<=0||h<=0) return; GpPath* p=rr_path(x,y,w,h,r); fill_path(p,glass_map(c)); GdipDeletePath(p); }
static void stroke_rr(float x,float y,float w,float h,float r,ARGB c,float pw){ GpPath* p=rr_path(x,y,w,h,r); GpPen* pen; GdipCreatePen1(AC(c),pw,UnitPixel,&pen); GdipDrawPath(G,pen,p); GdipDeletePen(pen); GdipDeletePath(p); }
static void fill_grad_rr(float x,float y,float w,float h,float r,ARGB c1,ARGB c2){ if(w<=0||h<=0) return; GpPath* p=rr_path(x,y,w,h,r); GpPointF a={x,y},b={x+w,y+h}; GpLineGradient* lg=0;
  if(GdipCreateLineBrush(&a,&b,AC(c1),AC(c2),WrapModeTileFlipXY,&lg)==Ok){ GdipFillPath(G,(GpBrush*)lg,p); GdipDeleteBrush((GpBrush*)lg); } GdipDeletePath(p); }
static void circle(float cx,float cy,float r,ARGB c){ GpSolidFill* b; GdipCreateSolidFill(AC(glass_map(c)),&b); GdipFillEllipse(G,(GpBrush*)b,cx-r,cy-r,2*r,2*r); GdipDeleteBrush((GpBrush*)b); }
static void ring(float cx,float cy,float r,ARGB c,float pw){ GpPen* p; GdipCreatePen1(AC(c),pw,UnitPixel,&p); GdipDrawEllipse(G,p,cx-r,cy-r,2*r,2*r); GdipDeletePen(p); }
static void line(float x1,float y1,float x2,float y2,ARGB c,float pw){ GpPen* p; GdipCreatePen1(AC(c),pw,UnitPixel,&p); GdipSetPenStartCap(p,LineCapRound); GdipSetPenEndCap(p,LineCapRound); GdipDrawLine(G,p,x1,y1,x2,y2); GdipDeletePen(p); }
static void arc(float cx,float cy,float r,float a0,float sw,ARGB c,float pw){ if(fabsf(sw)<0.1f) return; GpPen* p; GdipCreatePen1(AC(c),pw,UnitPixel,&p); GdipSetPenStartCap(p,LineCapRound); GdipSetPenEndCap(p,LineCapRound); GdipDrawArc(G,p,cx-r,cy-r,2*r,2*r,a0,sw); GdipDeletePen(p); }
static void poly(const GpPointF* pts,int n,ARGB c){ GpPath* p; GdipCreatePath(FillModeAlternate,&p); GdipAddPathPolygon(p,pts,n); fill_path(p,c); GdipDeletePath(p); }
static void image_rr(GpBitmap* b,float x,float y,float w,float h,float r){
  if(!b) return; GraphicsState st; GdipSaveGraphics(G,&st); GpPath* p=rr_path(x,y,w,h,r); GdipSetClipPath(G,p,CombineModeIntersect); GdipDeletePath(p);
  GpImageAttributes* ia=0; if(gA<0.99f){ ColorMatrix cm={{{1,0,0,0,0},{0,1,0,0,0},{0,0,1,0,0},{0,0,0,gA,0},{0,0,0,0,1}}}; GdipCreateImageAttributes(&ia); GdipSetImageAttributesColorMatrix(ia,ColorAdjustTypeDefault,TRUE,&cm,NULL,ColorMatrixFlagsDefault); }
  UINT iw,ih; GdipGetImageWidth((GpImage*)b,&iw); GdipGetImageHeight((GpImage*)b,&ih);
  GdipSetInterpolationMode(G,InterpolationModeHighQualityBicubic);
  GdipDrawImageRectRect(G,(GpImage*)b,x,y,w,h,0,0,(REAL)iw,(REAL)ih,UnitPixel,ia,NULL,NULL);
  if(ia) GdipDisposeImageAttributes(ia); GdipRestoreGraphics(G,st);
}

typedef struct {float sz; int st, lang; GpFont* f;} FC; static FC gFC[192]; static int gNFC;
/* st: 0 regular, 1 semibold, 2 symbol, 3 light */
static GpFont* font(float sz,int st){
  for(int i=0;i<gNFC;i++) if(gFC[i].sz==sz&&gFC[i].st==st&&gFC[i].lang==gUiLang) return gFC[i].f;
  GpFont* f=0; GpFontFamily* fam=st==1?famSemi:(st==2?famSym:(st==3?famLight:(st>=6?(st==6?famJa:famKo):(st>=4?famCn:famUI))));
  if(st<4&&st!=2){ if(gUiLang==2&&famCn) fam=famCn; else if(gUiLang==13&&famJa) fam=famJa; else if(gUiLang==14&&famKo) fam=famKo; }
  int style=((st==1||st==4||st==6||st==7)&&(fam==famUI||fam==famCn||fam==famJa||fam==famKo))?FontStyleBold:FontStyleRegular; /* 4/5: Chinese, 6: Japanese, 7: Korean */
  GdipCreateFont(fam,sz,style,UnitPixel,&f);
  if(gNFC<192){ FC fc={sz,st,gUiLang,f}; gFC[gNFC++]=fc; } return f;
}
/* fl: 1 nowrap */
static void txtf(const WCHAR* s,float x,float y,float w,float h,float sz,int st,ARGB c,int al,int val,int fl){
  if(!s||!*s||gA<0.01f) return;
  GdipSetStringFormatAlign(gFmt,al==0?StringAlignmentNear:(al==1?StringAlignmentCenter:StringAlignmentFar));
  GdipSetStringFormatLineAlign(gFmt,val==0?StringAlignmentNear:(val==1?StringAlignmentCenter:StringAlignmentFar));
  GdipSetStringFormatFlags(gFmt,((fl&1)?StringFormatFlagsNoWrap:0)|StringFormatFlagsMeasureTrailingSpaces|StringFormatFlagsLineLimit);
  GpRectF r={x,y,w,h}; GpSolidFill* b; GdipCreateSolidFill(AC(c),&b);
  GdipDrawString(G,s,-1,font(sz,st),&r,gFmt,(GpBrush*)b); GdipDeleteBrush((GpBrush*)b);
}
#define txt(s,x,y,w,h,sz,st,c,al,val,fl) txtf(s,x,y,w,h,sz,st,c,al,val,fl)
static float txt_h(const WCHAR* s,float w,float sz){
  GdipSetStringFormatFlags(gFmt,StringFormatFlagsMeasureTrailingSpaces); GdipSetStringFormatAlign(gFmt,StringAlignmentNear); GdipSetStringFormatLineAlign(gFmt,StringAlignmentNear);
  GpRectF lay={0,0,w,100000},bb={0}; GdipMeasureString(G,s,-1,font(sz,0),&lay,gFmt,&bb,0,0); return bb.Height;
}
static float txt_w(const WCHAR* s,float sz,int st){
  GdipSetStringFormatFlags(gFmt,StringFormatFlagsNoWrap|StringFormatFlagsMeasureTrailingSpaces); GdipSetStringFormatAlign(gFmt,StringAlignmentNear);
  GpRectF lay={0,0,100000,1000},bb={0}; GdipMeasureString(G,s,-1,font(sz,st),&lay,gFmt,&bb,0,0); return bb.Width;
}
static void save_g(GraphicsState* st){ GdipSaveGraphics(G,st); }
static void rest_g(GraphicsState st){ GdipRestoreGraphics(G,st); }
static void clip_rect(float x,float y,float w,float h){ GdipSetClipRect(G,x,y,w,h,CombineModeIntersect); }

/* ---------- vector icons ---------- */
static void ic_play(float cx,float cy,float s,ARGB c){ GpPath* p; GdipCreatePath(FillModeAlternate,&p); GpPointF pt[3]={{cx-s*0.36f,cy-s*0.5f},{cx-s*0.36f,cy+s*0.5f},{cx+s*0.5f,cy}}; GdipAddPathPolygon(p,pt,3); fill_path(p,c); GpPen* pen; GdipCreatePen1(AC(c),s*0.12f,UnitPixel,&pen); GdipSetPenLineJoin(pen,LineJoinRound); GdipDrawPath(G,pen,p); GdipDeletePen(pen); GdipDeletePath(p); }
static void ic_pause(float cx,float cy,float s,ARGB c){ fill_rr(cx-s*0.4f,cy-s*0.5f,s*0.28f,s,s*0.1f,c); fill_rr(cx+s*0.12f,cy-s*0.5f,s*0.28f,s,s*0.1f,c); }
static void ic_stop(float cx,float cy,float s,ARGB c){ fill_rr(cx-s/2,cy-s/2,s,s,s*0.2f,c); }
static void ic_skip(float cx,float cy,float s,ARGB c,int dir){
  float d=dir?1.0f:-1.0f;
  for(int k=0;k<2;k++){ float bx=cx+(k?0.0f:-0.5f)*s*d; GpPointF p[3]={{bx,cy-s*0.4f},{bx,cy+s*0.4f},{bx+d*s*0.5f,cy}}; poly(p,3,c); }
}
static void ic_speaker(float cx,float cy,float s,ARGB c){
  GpPointF p[6]={{cx-s*0.5f,cy-s*0.18f},{cx-s*0.22f,cy-s*0.18f},{cx+s*0.08f,cy-s*0.45f},{cx+s*0.08f,cy+s*0.45f},{cx-s*0.22f,cy+s*0.18f},{cx-s*0.5f,cy+s*0.18f}}; poly(p,6,c);
  arc(cx+s*0.1f,cy,s*0.3f,-45,90,c,1.6f);
}
static void ic_speaker_mute(float cx,float cy,float s,ARGB c){ GpPointF p[6]={{cx-s*0.55f,cy-s*0.18f},{cx-s*0.27f,cy-s*0.18f},{cx+s*0.03f,cy-s*0.45f},{cx+s*0.03f,cy+s*0.45f},{cx-s*0.27f,cy+s*0.18f},{cx-s*0.55f,cy+s*0.18f}}; poly(p,6,c); line(cx+s*0.2f,cy-s*0.26f,cx+s*0.58f,cy+s*0.26f,c,1.7f); line(cx+s*0.58f,cy-s*0.26f,cx+s*0.2f,cy+s*0.26f,c,1.7f); }
static void ic_search(float cx,float cy,float s,ARGB c){ ring(cx-s*0.1f,cy-s*0.1f,s*0.32f,c,1.8f); line(cx+s*0.14f,cy+s*0.14f,cx+s*0.42f,cy+s*0.42f,c,2.0f); }
static void ic_globe(float cx,float cy,float s,ARGB c){ ring(cx,cy,s*0.45f,c,1.5f); line(cx-s*0.45f,cy,cx+s*0.45f,cy,c,1.2f); GpPen* p; GdipCreatePen1(AC(c),1.2f,UnitPixel,&p); GdipDrawEllipse(G,p,cx-s*0.2f,cy-s*0.45f,s*0.4f,s*0.9f); GdipDeletePen(p); }
static void ic_lock(float cx,float cy,float s,ARGB c){ fill_rr(cx-s*0.4f,cy-s*0.05f,s*0.8f,s*0.55f,3,c); arc(cx,cy-s*0.12f,s*0.24f,180,180,c,2.2f); line(cx-s*0.24f,cy-s*0.12f,cx-s*0.24f,cy,c,2.2f); line(cx+s*0.24f,cy-s*0.12f,cx+s*0.24f,cy,c,2.2f); }
static void ic_check(float cx,float cy,float s,ARGB c){ line(cx-s*0.35f,cy,cx-s*0.1f,cy+s*0.28f,c,2.2f); line(cx-s*0.1f,cy+s*0.28f,cx+s*0.38f,cy-s*0.3f,c,2.2f); }
static void ic_x(float cx,float cy,float s,ARGB c){ line(cx-s/2,cy-s/2,cx+s/2,cy+s/2,c,1.6f); line(cx+s/2,cy-s/2,cx-s/2,cy+s/2,c,1.6f); }
static void ic_note(float cx,float cy,float s,ARGB c){ circle(cx-s*0.18f,cy+s*0.28f,s*0.2f,c); line(cx+0.0f,cy+s*0.28f,cx,cy-s*0.42f,c,1.8f); line(cx,cy-s*0.42f,cx+s*0.32f,cy-s*0.28f,c,1.8f); }
static void ic_folder(float cx,float cy,float s,ARGB c){ fill_rr(cx-s/2,cy-s*0.38f,s*0.45f,s*0.3f,2,c); fill_rr(cx-s/2,cy-s*0.25f,s,s*0.65f,2.5f,c); }
static void eq_bars(float cx,float cy,int n,float bw,float gap,float mh,ARGB c,int vert){
  double t=GetTickCount()/1000.0; float tot=n*bw+(n-1)*gap;
  for(int i=0;i<n;i++){
    float k=gPlaying?(float)(0.3+0.7*fabs(sin(t*(3.1+i*1.17)+i*1.9))):0.25f; float hh=mh*k;
    if(!vert) fill_rr(cx-tot/2+i*(bw+gap),cy-hh/2,bw,hh,bw/2,c);
    else fill_rr(cx-hh/2,cy-tot/2+i*(bw+gap),hh,bw,bw/2,c);
  }
}
static void spinner(float cx,float cy,float r,ARGB c){ float a=(float)fmod(GetTickCount()*0.45,360.0); arc(cx,cy,r,a,260,c,2.2f); }

/* ---------- widgets (mac dark) ---------- */
static int button(int id,float x,float y,float w,float h,const WCHAR* label,int primary){
  int hot=reg(id,x,y,w,h); float t=hv(id);
  if(primary){ fill_grad_rr(x,y,w,h,h/2,lerpc(gAcc,0xFFFFFFFF,0.12f*t),lerpc(gAcc2,0xFFFFFFFF,0.12f*t)); fill_rr(x+1,y+1,w-2,h*0.48f,h/2,0x16FFFFFF); }
  else { fill_rr(x,y,w,h,h/2,lerpc(C_CARD2,C_CARD3,t)); stroke_rr(x+0.5f,y+0.5f,w-1,h-1,h/2,lerpc(0x12FFFFFF,0x2AFFFFFF,t),1); }
  txt(label,x,y,w,h,13,1,primary?acc_ink():C_TXT,1,1,1);
  return hot;
}
static void chip(int id,float x,float y,float w,float h,const WCHAR* label,int sel){
  reg(id,x,y,w,h); float t=hv(id);
  if(sel){ fill_grad_rr(x,y,w,h,h/2,acc_a(0x52),(gAcc2&0xFFFFFF)|0x52000000); stroke_rr(x+0.5f,y+0.5f,w-1,h-1,h/2,acc_a(0xB4),1); }
  else if(t>0.01f) fill_rr(x,y,w,h,h/2,(C_CARD3&0xFFFFFF)|((ARGB)(t*255)<<24));
  txt(label,x,y,w,h,12,1,sel?C_TXT:lerpc(C_TXT2,C_TXT,t),1,1,1);
}
static void toggle(int id,float x,float y,float w,float h,const WCHAR* label,float t){
  reg(id,x,y,w,h); float hvv=hv(id);
  fill_rr(x,y,w,h,12,lerpc(C_CARD,C_CARD2,hvv));
  txt(label,x+14,y,w-70,h,12.5f,0,C_TXT,0,1,1);
  float sx=x+w-50,sy=y+(h-22)/2;
  fill_rr(sx,sy,38,22,11,lerpc(glass_map(0xFF39393D),gAcc,c01(t)));
  circle(sx+11+16*t,sy+12,9,0x40000000); circle(sx+11+16*t,sy+11,9,0xFFFFFFFF);
}
static void draw_slider(int id,float x,float y,float w,float v,int vert){ v=c01(v); int hot; float t;
  if(!vert){ hot=reg(id,x-6,y-12,w+12,24); t=hv(id); fill_rr(x,y-2.5f,w,5,2.5f,0x33FFFFFF); fill_grad_rr(x,y-2.5f,w*v,5,2.5f,gAcc,gAcc2); circle(x+w*v,y,(hot||gVolDrag==id)?8:6.5f+t,0xFFFFFFFF); }
  else { hot=reg(id,x-12,y-6,24,w+12); t=hv(id); fill_rr(x-2.5f,y,5,w,2.5f,0x33FFFFFF); fill_grad_rr(x-2.5f,y+w*(1-v),5,w*v,2.5f,gAcc2,gAcc); circle(x,y+w*(1-v),(hot||gVolDrag==id)?7.5f:6+t,0xFFFFFFFF); }
}
/* ===== rich text editor: wrap, caret, selection, hit-test ===== */
#define ED_MAXL 4096
static int gLayNL; static int gLayStart[ED_MAXL]; static Ed* gLayEd; static float gLayIx,gLayIy,gLayIw,gLayLineH,gLayFs,gLayScroll,gLayOX,gLayOY;
static float ed_measure(Ed* e,int a,int b,float fs){ if(b<=a) return 0; WCHAR save=e->b[b]; e->b[b]=0; float wv=txt_w(e->b+a,fs,0); e->b[b]=save; return wv; }
static int ed_wrap(Ed* e,float w,float fs,int* starts,int maxL){
  int n=e->n, nl=0; starts[nl++]=0; int lineStart=0,i=0,lastSpace=-1;
  while(i<n && nl<maxL){
    WCHAR c=e->b[i];
    if(c=='\n'){ i++; starts[nl++]=i; lineStart=i; lastSpace=-1; continue; }
    if(c==' '){ lastSpace=i; i++; continue; }
    int we=i; while(we<n && e->b[we]!=' ' && e->b[we]!='\n') we++;
    float wd=ed_measure(e,lineStart,we,fs);
    if(wd>w && lineStart<i){ int brk=(lastSpace>=lineStart)?lastSpace+1:i; starts[nl++]=brk; lineStart=brk; lastSpace=-1; i=brk; continue; }
    if(wd>w && lineStart==i){ int k=i+1; while(k<we){ if(ed_measure(e,lineStart,k,fs)>w){ int b2=(k-1>lineStart)?k-1:k; starts[nl++]=b2; lineStart=b2; break; } k++; } if(lineStart!=i){ i=lineStart; continue; } i=we; continue; }
    i=we;
  }
  return nl;
}
static int ed_line_of(int idx){ int lo=0; for(int i=0;i<gLayNL;i++){ if(gLayStart[i]<=idx) lo=i; else break; } return lo; }
static void ed_sel(Ed* e,int* a,int* b){ int c=e->all?e->n:e->cur, an=e->all?0:e->anc; int lo=c<an?c:an, hi=c<an?an:c; *a=lo; *b=hi; }
static int ed_caret(Ed* e){ return e->all?e->n:e->cur; }
static int ed_hit(float px,float py){
  Ed* e=gLayEd; if(!e) return 0; float fs=gLayFs;
  int line=(int)((py-(gLayIy-gLayScroll))/gLayLineH); if(line<0)line=0; if(line>=gLayNL)line=gLayNL-1;
  int ls=gLayStart[line], le=(line+1<gLayNL)?gLayStart[line+1]:e->n;
  if(le>ls && e->b[le-1]=='\n') le--;
  int best=ls; float bestdx=1e9f;
  for(int k=ls;k<=le;k++){ float cx=gLayIx+ed_measure(e,ls,k,fs); float dx=px-cx; if(dx<0)dx=-dx; if(dx<bestdx){bestdx=dx; best=k;} }
  return best;
}
static void ed_draw(Ed* e,int id,float x,float y,float w,float h,const WCHAR* ph,float fs){
  int hot=reg(id,x,y,w,h); int foc=gFocus==e;
  int sa,sb; ed_sel(e,&sa,&sb); int hassel=sb>sa;
  fill_rr(x,y,w,h,16,(e->all&&e->n)?0xFF26324A:C_CARD);
  if(foc) stroke_rr(x+0.5f,y+0.5f,w-1,h-1,16,acc_a(0xA0),1.2f); else if(hot) stroke_rr(x+0.5f,y+0.5f,w-1,h-1,16,0x1CFFFFFF,1);
  float ix=x+16,iy=y+13,iw=w-32,ih=h-26;
  if(!e->n){ txt(ph,ix,iy,iw,ih,fs,0,C_TXT3,0,0,0); if(foc&&gBlink) fill_rr(ix,iy+2,1.6f,fs+4,0.8f,0xFFFFFFFF);
    gLayEd=e; gLayNL=1; gLayStart[0]=0; gLayIx=ix; gLayIy=iy; gLayIw=iw; gLayFs=fs; gLayLineH=fs+4; gLayScroll=0; gLayOX=gOX; gLayOY=gOY; return; }
  int nl=ed_wrap(e,iw,fs,gLayStart,ED_MAXL); gLayNL=nl;
  float lineH=txt_h(L"Ag",iw,fs); if(lineH<fs+2) lineH=fs+2;
  int cl=ed_line_of(ed_caret(e));
  float caretY=cl*lineH; float total=nl*lineH;
  if(total<=ih) e->scroll=0; else { if(!e->multi){ if(caretY-e->scroll<0) e->scroll=caretY; if(caretY+lineH-e->scroll>ih) e->scroll=caretY+lineH-ih; } if(e->scroll>total-ih) e->scroll=total-ih; if(e->scroll<0) e->scroll=0; }
  if(total>ih){ float th=ih*ih/total; float ty=iy+(ih-th)*(e->scroll/(total-ih)); fill_rr(x+w-7,ty,3,th,1.5f,0x40FFFFFF); }
  gLayEd=e; gLayNL=nl; gLayIx=ix; gLayIy=iy; gLayIw=iw; gLayFs=fs; gLayLineH=lineH; gLayScroll=e->scroll; gLayOX=gOX; gLayOY=gOY;
  GraphicsState st; save_g(&st); clip_rect(ix-2,iy-1,iw+6,ih+2);
  /* selection */
  if(hassel){ for(int i=0;i<nl;i++){ int ls=gLayStart[i], le=(i+1<nl)?gLayStart[i+1]:e->n; int a=sa>ls?sa:ls, b=sb<le?sb:le; if(b<=a) continue; int lend=le; if(lend>ls && e->b[lend-1]=='\n') lend--; int bb=b>lend?lend:b; float x1=ix+ed_measure(e,ls,a,fs), x2=ix+ed_measure(e,ls,bb,fs); float ly=iy+i*lineH-e->scroll; int nlsel=(b>lend); fill_rr(x1,ly,(x2-x1)+(nlsel?6:0),lineH,3,0x553A74C6); } }
  /* text per line */
  for(int i=0;i<nl;i++){ int ls=gLayStart[i], le=(i+1<nl)?gLayStart[i+1]:e->n; float ly=iy+i*lineH-e->scroll; if(ly>iy+ih||ly+lineH<iy) continue; int lend=le; while(lend>ls && (e->b[lend-1]=='\n')) lend--; if(lend>ls){ WCHAR save=e->b[lend]; e->b[lend]=0; txt(e->b+ls,ix,ly,iw+4,lineH+4,fs,0,C_TXT,0,0,1); e->b[lend]=save; } }
  /* caret */
  if(foc&&gBlink&&!(e->all&&e->n)){ int c=ed_caret(e); int cline=ed_line_of(c); int ls=gLayStart[cline]; float cx=ix+ed_measure(e,ls,c,fs); float cy=iy+cline*lineH-e->scroll; fill_rr(cx,cy+1,1.7f,fs+3,0.8f,0xFFFFFFFF); }
  rest_g(st);
}
static void ed_set(Ed* e,const WCHAR* s){ int n=s?wl(s):0; if(n+1>e->cap||!e->b){ e->cap=n+256; e->b=realloc(e->b,e->cap*2);} e->n=0; for(int i=0;i<n;i++) if(s[i]!='\r') e->b[e->n++]=s[i]; e->b[e->n]=0; e->all=0; e->cur=e->anc=e->n; e->scroll=0; }
static void ed_del_range(Ed* e,int a,int b){ if(b<=a) return; memmove(e->b+a,e->b+b,(e->n-b)*2); e->n-=(b-a); e->b[e->n]=0; e->cur=e->anc=a; e->all=0; }
static int ed_del_sel(Ed* e){ int a,b; ed_sel(e,&a,&b); if(b>a){ ed_del_range(e,a,b); return 1; } return 0; }
static void ed_ins(Ed* e,const WCHAR* s,int n){
  ed_del_sel(e); e->all=0;
  int cnt=0; for(int i=0;i<n;i++) if(s[i]!='\r') cnt++;
  if(e->n+cnt+1>e->cap){ e->cap=e->n+cnt+512; e->b=realloc(e->b,e->cap*2); }
  int c=e->cur; if(c<0||c>e->n) c=e->n;
  memmove(e->b+c+cnt,e->b+c,(e->n-c)*2);
  int k=c; for(int i=0;i<n;i++) if(s[i]!='\r') e->b[k++]=s[i];
  e->n+=cnt; e->b[e->n]=0; e->cur=e->anc=c+cnt;
}
static void ed_copy_sel(Ed* e){ int a,b; ed_sel(e,&a,&b); if(b<=a){ if(e->n){ clip_set(e->b);} return; } WCHAR save=e->b[b]; e->b[b]=0; clip_set(e->b+a); e->b[b]=save; }
/* ---------- system data ---------- */
static void kick(void);
static void redraw(void);
static void toast(const WCHAR* s,int kind){ free(gToastText); gToastText=wd(s); gToastKind=kind; gToastOn=1; gToastUntil=now()+2300; kick(); }
static void face_anim(void){ gFaceT0=now(); toast(UI(17),5); gToastUntil=now()+2700; }
static int detect_cam(void){ static const GUID g1={0xca3e7ab9,0xb4c3,0x4ae6,{0x82,0x51,0x57,0x9e,0xf9,0x33,0x89,0x0f}}, g2={0x6bdd1fc6,0x810f,0x11d0,{0xbe,0xc7,0x08,0x00,0x2b,0xe2,0x09,0x2f}}; const GUID* gs[2]={&g1,&g2};
  for(int k=0;k<2;k++){ HDEVINFO h=SetupDiGetClassDevsW(gs[k],0,0,DIGCF_PRESENT); if(h==INVALID_HANDLE_VALUE) continue; SP_DEVINFO_DATA d; d.cbSize=sizeof d; BOOL ok=SetupDiEnumDeviceInfo(h,0,&d); SetupDiDestroyDeviceInfoList(h); if(ok) return 1; } return 0; }

static GpBitmap* icon_bmp(HICON hi,BYTE** keep){
  ICONINFO ii; *keep=0; if(!hi||!GetIconInfo(hi,&ii)) return 0;
  GpBitmap* res=0;
  if(ii.hbmColor){
    BITMAP bm; GetObject(ii.hbmColor,sizeof bm,&bm); int w=bm.bmWidth,h=bm.bmHeight;
    if(w>0&&h>0&&w<=256&&h<=256){
      BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=w; bi.bmiHeader.biHeight=-h; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32; bi.bmiHeader.biCompression=BI_RGB;
      BYTE* px=calloc(w*h,4); HDC dc=GetDC(0);
      GetDIBits(dc,ii.hbmColor,0,h,px,&bi,DIB_RGB_COLORS);
      int hasA=0; for(int i=0;i<w*h;i++) if(px[i*4+3]){hasA=1;break;}
      if(!hasA&&ii.hbmMask){ BYTE* m=calloc(w*h,4); GetDIBits(dc,ii.hbmMask,0,h,m,&bi,DIB_RGB_COLORS); for(int i=0;i<w*h;i++) px[i*4+3]=m[i*4]?0:255; free(m); }
      for(int i=0;i<w*h;i++){ unsigned a=px[i*4+3]; px[i*4]=px[i*4]*a/255; px[i*4+1]=px[i*4+1]*a/255; px[i*4+2]=px[i*4+2]*a/255; }
      ReleaseDC(0,dc);
      if(GdipCreateBitmapFromScan0(w,h,w*4,PixelFormat32bppPARGB,px,&res)==Ok) *keep=px; else { free(px); res=0; }
    }
  }
  if(ii.hbmColor) DeleteObject(ii.hbmColor); if(ii.hbmMask) DeleteObject(ii.hbmMask);
  return res;
}
static void free_wins(void){ for(int i=0;i<gNWin;i++){ if(gWins[i].icon) GdipDisposeImage((GpImage*)gWins[i].icon); free(gWins[i].bits); } gNWin=0; }
static BOOL CALLBACK win_enum(HWND h,LPARAM l){
  if(gNWin>=64) return FALSE;
  if(h==gW||!IsWindowVisible(h)||GetWindow(h,GW_OWNER)) return TRUE;
  if(GetWindowLongW(h,GWL_EXSTYLE)&WS_EX_TOOLWINDOW) return TRUE;
  int cl=0; DwmGetWindowAttribute(h,DWMWA_CLOAKED,&cl,sizeof cl); if(cl) return TRUE;
  WinItem* w=&gWins[gNWin]; if(GetWindowTextW(h,w->title,160)<=0) return TRUE;
  WCHAR c[64]; GetClassNameW(h,c,64); if(!wcscmp(c,L"Progman")||!wcscmp(c,L"WorkerW")||!wcscmp(c,L"Shell_TrayWnd")) return TRUE;
  w->h=h; w->icon=0; w->bits=0;
  DWORD_PTR r=0; HICON hi=0; int own=0;
  if(SendMessageTimeoutW(h,WM_GETICON,ICON_BIG,0,SMTO_ABORTIFHUNG,30,&r)&&r) hi=(HICON)r;
  if(!hi) hi=(HICON)GetClassLongPtrW(h,GCLP_HICON);
  if(!hi&&SendMessageTimeoutW(h,WM_GETICON,ICON_SMALL2,0,SMTO_ABORTIFHUNG,30,&r)&&r) hi=(HICON)r;
  if(!hi){ DWORD pid=0; GetWindowThreadProcessId(h,&pid); HANDLE p=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid);
    if(p){ WCHAR path[MAX_PATH]; DWORD n=MAX_PATH; if(QueryFullProcessImageNameW(p,0,path,&n)){ HICON big=0; if(ExtractIconExW(path,0,&big,NULL,1)>0&&big){hi=big;own=1;} } CloseHandle(p); } }
  if(hi){ w->icon=icon_bmp(hi,&w->bits); if(own) DestroyIcon(hi); }
  gNWin++; return TRUE;
}
static void refresh_wins(void){ free_wins(); EnumWindows(win_enum,0); if(gScrollWin>(gNWin+3)/4-4) gScrollWin=0; }

/* ---------- Spotify + album art ---------- */
static int is_spotify(HWND h){
  DWORD pid=0; GetWindowThreadProcessId(h,&pid); HANDLE p=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid); if(!p) return 0;
  WCHAR path[MAX_PATH]; DWORD n=MAX_PATH; int r=0;
  if(QueryFullProcessImageNameW(p,0,path,&n)){ WCHAR* b=wcsrchr(path,L'\\'); b=b?b+1:path; r=!_wcsicmp(b,L"Spotify.exe"); }
  CloseHandle(p); return r;
}
static BOOL CALLBACK spot_enum(HWND h,LPARAM l){ WCHAR c[64]; GetClassNameW(h,c,64); if(wcsncmp(c,L"Chrome_WidgetWin",16)) return TRUE; if(GetWindowTextLengthW(h)<=0) return TRUE; if(is_spotify(h)){ gSpot=h; return FALSE; } return TRUE; }
typedef struct {int id; WCHAR q[600]; GpBitmap* bmp;} ArtJob;
static GpBitmap* art_from_url(const char* url){
  if(strncmp(url,"https://",8)) return 0; char u2[1024]; snprintf(u2,sizeof u2,"%s",url+8);
  char* sl=strchr(u2,'/'); if(!sl) return 0; *sl=0; WCHAR* host=from_u8(u2); *sl='/'; WCHAR* wp=from_u8(sl); DWORD len=0; char* img=http(host,wp,0,&len); free(host); free(wp);
  GpBitmap* out=0;
  if(img&&len){ IStream* st=SHCreateMemStream((BYTE*)img,len); GpBitmap* src=0;
    if(st&&GdipCreateBitmapFromStream(st,&src)==Ok){ GpBitmap* dst=0; GdipCreateBitmapFromScan0(300,300,0,PixelFormat32bppPARGB,NULL,&dst);
      if(dst){ GpGraphics* g; GdipGetImageGraphicsContext((GpImage*)dst,&g); GdipSetInterpolationMode(g,InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g,PixelOffsetModeHalf); GdipDrawImageRectI(g,(GpImage*)src,0,0,300,300); GdipDeleteGraphics(g); out=dst; }
      GdipDisposeImage((GpImage*)src); }
    if(st) IStream_Release(st); }
  free(img); return out;
}
static void json_get_url(const char* r,const char* key,char* out,int n){ out[0]=0; const char* a=strstr(r,key); if(!a) return; a+=strlen(key); int k=0; while(*a&&*a!='"'&&k<n-1){ if(*a=='\\'&&a[1]=='/'){ out[k++]='/'; a+=2; } else out[k++]=*a++; } out[k]=0; }
static GpBitmap* art_itunes(const WCHAR* q){
  char* u=to_u8(q); char* e=url_encode(u); free(u);
  WCHAR* path=malloc((strlen(e)+80)*2); _snwprintf(path,strlen(e)+80,L"/search?term=%hs&entity=song&limit=3",e); free(e);
  char* r=http(L"itunes.apple.com",path,0,0); free(path); if(!r) return 0;
  char url[1024]; json_get_url(r,"\"artworkUrl100\":\"",url,sizeof url); free(r); if(!url[0]) return 0;
  char* s=strstr(url,"100x100bb"); if(s) memcpy(s,"300x300bb",9);
  return art_from_url(url);
}
static GpBitmap* art_deezer(const WCHAR* q){
  char* u=to_u8(q); char* e=url_encode(u); free(u);
  WCHAR* path=malloc((strlen(e)+60)*2); _snwprintf(path,strlen(e)+60,L"/search?q=%hs&limit=3",e); free(e);
  char* r=http(L"api.deezer.com",path,0,0); free(path); if(!r) return 0;
  char url[1024]; json_get_url(r,"\"cover_medium\":\"",url,sizeof url); free(r); if(!url[0]) return 0;
  return art_from_url(url);
}
static void clean_title(const WCHAR* in,WCHAR* out,int n){ int k=0,depth=0; for(const WCHAR* p=in;*p&&k<n-1;p++){ if(*p=='('||*p=='['){ depth++; continue; } if(*p==')'||*p==']'){ if(depth) depth--; continue; } if(depth) continue; if(p[0]==' '&&p[1]=='-'&&p[2]==' ') break; out[k++]=*p; } while(k>0&&out[k-1]==' ') k--; out[k]=0; }
static DWORD WINAPI art_thread(void* p){
  ArtJob* j=p; WCHAR art[256]=L"",trk[256]=L"";
  WCHAR* sep=wcschr(j->q,L'\x1F'); if(sep){ int n=(int)(sep-j->q); if(n>255)n=255; memcpy(art,j->q,n*2); art[n]=0; wcsncpy(trk,sep+1,255); trk[255]=0; } else wcsncpy(trk,j->q,255);
  WCHAR ct[256]; nb_lookup_title(trk,art,ct,256); WCHAR ca[256]; { int k=0; for(const WCHAR* q=art;*q&&k<255;q++){ if(*q==','||(q[0]==' '&&q[1]=='&')) break; ca[k++]=*q; } ca[k]=0; }
  WCHAR q1[600],q2[600]; _snwprintf(q1,600,L"%ls %ls",art,trk); q1[599]=0; _snwprintf(q2,600,L"%ls %ls",ca,ct); q2[599]=0;
  GpBitmap* b=art_itunes(q1);
  if(!b&&wcscmp(q1,q2)) b=art_itunes(q2);
  if(!b) b=art_deezer(q2);
  if(!b&&ct[0]) b=art_itunes(ct);
  j->bmp=b; PostMessageW(gW,WM_ARTDONE,0,(LPARAM)j); return 0;
}
static void request_art_now(void){ ArtJob* j=calloc(1,sizeof *j); j->id=++gArtId; _snwprintf(j->q,600,L"%ls\x1F%ls",gArtist,gTrack); j->q[599]=0; HANDLE h=CreateThread(0,0,art_thread,j,0,0); if(h) CloseHandle(h); else free(j); }
static void request_art(void){
  WCHAR k[512]; _snwprintf(k,512,L"%ls\x1F%ls",gArtist,gTrack); k[511]=0;
  if(!wcscmp(k,gArtKey)) return; wcscpy(gArtKey,k);
  gArtTries=0; gArtRetryAt=0; request_art_now();
}
static int upd_spotify(void){
  static DWORD last;
  if(gSpot&&!IsWindow(gSpot)) gSpot=0;
  if(gSpot&&GetWindowTextLengthW(gSpot)<=0) gSpot=0;
  if(!gSpot&&(!last||now()-last>4000)){ last=now(); EnumWindows(spot_enum,0); }
  WCHAR t[256]=L""; if(gSpot) GetWindowTextW(gSpot,t,256);
  if(!wcscmp(t,gSpotTitle)) return 0;
  wcscpy(gSpotTitle,t);
  WCHAR* d=wcsstr(t,L" - ");
  if(gSpot&&d){ *d=0; int nw=wcscmp(gTrack,d+3)!=0 || wcscmp(gArtist,t)!=0; wcsncpy(gArtist,t,255); gArtist[255]=0; wcsncpy(gTrack,d+3,255); gTrack[255]=0; gPlaying=1;
    if(nw){ request_art(); if(!gOpen){ WCHAR m[300]; _snwprintf(m,300,L"%ls — %ls",gTrack,gArtist); m[299]=0; toast(m,1); } } }
  else { gPlaying=0; /* keep last cover while paused; only clear when player closed */ if(!gSpot){ gTrack[0]=gArtist[0]=0; gArtKey[0]=0; ++gArtId; gArtRetryAt=0; KillTimer(gW,13); if(gArt){ GdipDisposeImage((GpImage*)gArt); gArt=0; } } }
  return 1;
}
static void media_send(const char* l){ HANDLE h=gMediaIn; if(!h) return; char b[720]; int n=_snprintf(b,716,"%s\n",l); if(n<0) return; DWORD w=0; WriteFile(h,b,(DWORD)n,&w,NULL); }
static void music_cmd(int c){
  if(gMediaIn){ static const char* C[3]={"PREV","PLAY","NEXT"}; media_send(C[c]); if(c==1){ gPlaying=!gPlaying; } return; }
  static const int ac[3]={APPCOMMAND_MEDIA_PREVIOUSTRACK,APPCOMMAND_MEDIA_PLAY_PAUSE,APPCOMMAND_MEDIA_NEXTTRACK};
  static const WORD vk[3]={VK_MEDIA_PREV_TRACK,VK_MEDIA_PLAY_PAUSE,VK_MEDIA_NEXT_TRACK};
  if(gSpot&&IsWindow(gSpot)) PostMessageW(gSpot,WM_APPCOMMAND,0,MAKELPARAM(0,ac[c])); else tap(vk[c]);
  SetTimer(gW,6,350,0); SetTimer(gW,7,1200,0);
}

/* ---------- settings ---------- */
static HKEY open_key(void){ HKEY k=0; RegCreateKeyExW(HKEY_CURRENT_USER,gDev?L"Software\\NotchBarDev":L"Software\\NotchBar",0,0,0,KEY_ALL_ACCESS,0,&k,0); return k; }
static DWORD rd_dw(HKEY k,const WCHAR* n,DWORD def){ DWORD v,sz=4,t; if(k&&RegQueryValueExW(k,n,0,&t,(BYTE*)&v,&sz)==ERROR_SUCCESS&&t==REG_DWORD) return v; return def; }
static void wr_dw(HKEY k,const WCHAR* n,DWORD v){ if(k) RegSetValueExW(k,n,0,REG_DWORD,(BYTE*)&v,4); }
static void save_settings(void){ HKEY k=open_key(); wr_dw(k,L"Dock",gDock); wr_dw(k,L"Along",(DWORD)(int)gAlong); wr_dw(k,L"Lang",gLang); wr_dw(k,L"UILanguage",gUiLang); wr_dw(k,L"HideFS",optHideFS); wr_dw(k,L"ClipToast",optClipToast); wr_dw(k,L"RecQ",gRecQ); wr_dw(k,L"RecAudio",optRecAudio); wr_dw(k,L"RecCursor",optRecCursor); wr_dw(k,L"HideCap",optHideCap); wr_dw(k,L"Glass",gGlass); wr_dw(k,L"GlassTint",gGlassTint); wr_dw(k,L"FaceId",optFaceId); wr_dw(k,L"IslandMode",gIslandMode); wr_dw(k,L"AIService",gAiWhich); if(k) RegCloseKey(k); }
static void load_settings(void){ HKEY k=open_key(); gDock=rd_dw(k,L"Dock",0)%3; gAlong=(float)(int)rd_dw(k,L"Along",(DWORD)-99999); gLang=rd_dw(k,L"Lang",0)%NLANG; gUiLang=rd_dw(k,L"UILanguage",0)%NUI; optHideFS=rd_dw(k,L"HideFS",0); optClipToast=rd_dw(k,L"ClipToast",1); gRecQ=rd_dw(k,L"RecQ",1)%4; optRecAudio=rd_dw(k,L"RecAudio",1); optRecCursor=rd_dw(k,L"RecCursor",1); optHideCap=rd_dw(k,L"HideCap",0); gGlass=rd_dw(k,L"Glass",2)&3; gGlassTint=rd_dw(k,L"GlassTint",0)%4; optFaceId=rd_dw(k,L"FaceId",0)&1; gIslandMode=rd_dw(k,L"IslandMode",0)&1; gAiWhich=rd_dw(k,L"AIService",0)&1; if(k) RegCloseKey(k); }
static const WCHAR* RUNK=L"Software\\Microsoft\\Windows\\CurrentVersion\\Run";
static int autostart_get(void){ HKEY k; int r=0; if(RegOpenKeyExW(HKEY_CURRENT_USER,RUNK,0,KEY_READ,&k)==ERROR_SUCCESS){ r=RegQueryValueExW(k,L"NotchBar",0,0,0,0)==ERROR_SUCCESS; RegCloseKey(k);} return r; }
static void autostart_set(int on){ HKEY k; if(RegOpenKeyExW(HKEY_CURRENT_USER,RUNK,0,KEY_SET_VALUE,&k)!=ERROR_SUCCESS) return;
  if(on){ WCHAR p[MAX_PATH+24]; p[0]=L'"'; GetModuleFileNameW(0,p+1,MAX_PATH); wcscat(p,L"\" --autostart"); RegSetValueExW(k,L"NotchBar",0,REG_SZ,(BYTE*)p,(DWORD)(wcslen(p)+1)*2); }
  else RegDeleteValueW(k,L"NotchBar"); RegCloseKey(k); }
static void notes_path(WCHAR* p){ GetEnvironmentVariableW(L"APPDATA",p,MAX_PATH); wcscat(p,L"\\NotchBar"); CreateDirectoryW(p,0); wcscat(p,L"\\notes.txt"); }
static void notes_save(void){ if(!gNotesDirty) return; gNotesDirty=0; WCHAR p[MAX_PATH+40]; notes_path(p); HANDLE f=CreateFileW(p,GENERIC_WRITE,0,0,CREATE_ALWAYS,0,0); if(f==INVALID_HANDLE_VALUE) return; char* u=to_u8(edNote.b?edNote.b:L""); DWORD w; WriteFile(f,u,(DWORD)strlen(u),&w,0); CloseHandle(f); free(u); }
static void notes_load(void){ WCHAR p[MAX_PATH+40]; notes_path(p); HANDLE f=CreateFileW(p,GENERIC_READ,FILE_SHARE_READ,0,OPEN_EXISTING,0,0); if(f==INVALID_HANDLE_VALUE){ ed_set(&edNote,L""); return; }
  DWORD sz=GetFileSize(f,0); char* b=calloc(sz+1,1); DWORD r; ReadFile(f,b,sz,&r,0); CloseHandle(f); WCHAR* w=from_u8(b); ed_set(&edNote,w); free(w); free(b); }
static void rec_dir(void){ WCHAR v[MAX_PATH]; if(SHGetFolderPathW(0,CSIDL_MYVIDEO|CSIDL_FLAG_CREATE,0,0,v)!=S_OK){ GetEnvironmentVariableW(L"USERPROFILE",v,MAX_PATH); wcscat(v,L"\\Videos"); CreateDirectoryW(v,0); } _snwprintf(gRecDir,MAX_PATH,L"%ls\\NotchVideo",v); gRecDir[MAX_PATH-1]=0; CreateDirectoryW(gRecDir,0); }

/* ---------- clipboard history ---------- */
static void clip_free_item(ClipItem* it);
static void clip_sel_fix(void);
static void clip_hist_add(const WCHAR* s){
  if(!s||!*s) return;
  int n=wl(s); if(n>20000) n=20000;
  for(int i=0;i<gNClip;i++) if(!gClip[i].img&&!wcsncmp(gClip[i].t,s,n)&&wl(gClip[i].t)==n){ ClipItem it=gClip[i]; memmove(&gClip[1],&gClip[0],i*sizeof(ClipItem)); gClip[0]=it; gClip[0].tick=now(); return; }
  if(gNClip==30){ clip_free_item(&gClip[29]); gNClip--; clip_sel_fix(); }
  memmove(&gClip[1],&gClip[0],gNClip*sizeof(ClipItem)); memset(&gClip[0],0,sizeof(ClipItem)); gClip[0].t=wdn(s,n); gClip[0].tick=now(); gNClip++;
}
static void clip_hist_del(int i){ if(i<0||i>=gNClip) return; int s=gClip[i].sel; clip_free_item(&gClip[i]); memmove(&gClip[i],&gClip[i+1],(gNClip-i-1)*sizeof(ClipItem)); gNClip--; if(s) for(int k=0;k<gNClip;k++) if(gClip[k].sel>s) gClip[k].sel--; }
/* ---- multi-select in the clipboard tab: sel = 1..n is the pick order (= order of the photos in the chat album) ---- */
static int clip_nsel(void){ int n=0; for(int i=0;i<gNClip;i++) if(gClip[i].sel) n++; return n; }
static int clip_sel_max(void){ int m=0; for(int i=0;i<gNClip;i++) if(gClip[i].sel>m) m=gClip[i].sel; return m; }
static void clip_sel_fix(void){ int k=0; for(;;){ int b=-1; for(int i=0;i<gNClip;i++) if(gClip[i].sel>k&&(b<0||gClip[i].sel<gClip[b].sel)) b=i; if(b<0) break; gClip[b].sel=++k; } }
static void clip_sel_toggle(int i){ if(i<0||i>=gNClip) return; if(gClip[i].sel){ int s=gClip[i].sel; gClip[i].sel=0; for(int k=0;k<gNClip;k++) if(gClip[k].sel>s) gClip[k].sel--; } else gClip[i].sel=clip_sel_max()+1; }
static void clip_sel_none(void){ for(int k=0;k<gNClip;k++) gClip[k].sel=0; }
static void clip_sel_all(void){ int m=clip_sel_max(); for(int k=0;k<gNClip;k++) if(!gClip[k].sel) gClip[k].sel=++m; }
static void clip_sel_range(int i){ /* Shift: from the last picked entry up to i */
  if(i<0||i>=gNClip) return; int a=-1,m=0; for(int k=0;k<gNClip;k++) if(gClip[k].sel>m){ m=gClip[k].sel; a=k; }
  if(a<0){ clip_sel_toggle(i); return; } int d=i>a?1:-1; for(int k=a;k!=i;){ k+=d; if(!gClip[k].sel) gClip[k].sel=++m; } }
static int clip_sel_list(int* idx){ int n=0; for(int k=0;k<gNClip;k++) if(gClip[k].sel){ int j=n++; while(j>0&&gClip[idx[j-1]].sel>gClip[k].sel){ idx[j]=idx[j-1]; j--; } idx[j]=k; } return n; }
static void clip_del_sel(void){ for(int k=gNClip-1;k>=0;k--) if(gClip[k].sel) clip_hist_del(k); clip_sel_fix(); { int mx=gNClip>6?gNClip-6:0; if(gScrollClip>mx) gScrollClip=mx; } }

/* ---------- translate + spelling workers ---------- */
typedef struct {int id; WCHAR* text; char tl[8]; WCHAR* out; WCHAR lang[16]; int nf;} TrJob;
static DWORD WINAPI tr_thread(void* p){ TrJob* j=p; InterlockedExchange(&gHttpLastCode,0); j->out=translate_sync(j->text,j->tl,j->lang); if(!j->out) j->nf=(int)gHttpLastCode; PostMessageW(gW,WM_TRDONE,0,(LPARAM)j); return 0; }
static DWORD WINAPI sp_thread(void* p){ TrJob* j=p; j->out=full_fix(j->text,&j->nf,(const volatile int*)&gSpId,j->id); PostMessageW(gW,WM_SPDONE,0,(LPARAM)j); return 0; }
static void start_spell(void){
  free(gSpFix); gSpFix=0; gSpN=0; gSpChecked=0;
  if(!edTr.n){ gSpLoading=0; return; }
  TrJob* j=calloc(1,sizeof *j); j->id=++gSpId; j->text=wd(edTr.b); gSpLoading=1;
  HANDLE h=CreateThread(0,0,sp_thread,j,0,0); if(h) CloseHandle(h);
}
static void start_translate(void){
  if(!edTr.n){ free(gTrOut); gTrOut=0; gTrLoading=0; gTrLang[0]=0; free(gSpFix); gSpFix=0; gSpChecked=0; redraw(); return; }
  TrJob* j=calloc(1,sizeof *j); j->id=++gTrId; j->text=wd(edTr.b);
  if(gLang==0) strcpy(j->tl,cyr_ratio_pct(edTr.b)>50?"en":"ru"); else strcpy(j->tl,LANGC[gLang]);
  gTrLoading=1; HANDLE h=CreateThread(0,0,tr_thread,j,0,0); if(h) CloseHandle(h);
  start_spell(); kick();
}

static DWORD WINAPI inplace_thread(void* p){
  int op=(int)(INT_PTR)p;
  wait_mods();
  gIgnoreUntil=now()+3000;
  WCHAR* old=clip_get();
  WCHAR* sel=copy_wait();
  if(!sel||!*sel){ post_toast(UI(18),3); free(sel); if(old){clip_set(old);free(old);} gIgnoreUntil=now()+500; return 0; }
  if(op==OP_TR){ if(old){ clip_set(old); free(old);} gIgnoreUntil=now()+500; PostMessageW(gW,WM_SHOWTR,0,(LPARAM)sel); return 0; }
  int nf=0; WCHAR* res=full_fix(sel,&nf,0,0);
  if(!res) post_toast(UI(19),3);
  else { WCHAR m[64]; if(nf) _snwprintf(m,64,UI(20),nf); else wcscpy(m,UI(21)); post_toast(m,0);
    if(nf){ clip_set(res); Sleep(30); combo(VK_CONTROL,0,'V'); Sleep(250); } }
  if(old){ clip_set(old); free(old); }
  free(res); free(sel); gIgnoreUntil=now()+600; return 0;
}
static void run_inplace(int op){ HANDLE h=CreateThread(0,0,inplace_thread,(void*)(INT_PTR)op,0,0); if(h) CloseHandle(h); }
static void force_fg(void){
  HWND fg=GetForegroundWindow(); DWORD a=GetWindowThreadProcessId(fg,0),b=GetCurrentThreadId();
  if(fg!=gW&&a!=b){ AttachThreadInput(a,b,TRUE); SetForegroundWindow(gW); SetFocus(gW); AttachThreadInput(a,b,FALSE); } else SetForegroundWindow(gW);
}
static void sys_action(int i){
  switch(i){
    case 0: combo(VK_LWIN,VK_SHIFT,'S'); break;
    case 1: LockWorkStation(); break;
    case 2: PostMessageW(HWND_BROADCAST,WM_SYSCOMMAND,SC_MONITORPOWER,2); break;
    case 3: combo(VK_LWIN,0,'D'); break;
    case 4: ShellExecuteW(0,L"open",L"taskmgr.exe",0,0,SW_SHOW); break;
    case 5: ShellExecuteW(0,L"open",L"explorer.exe",0,0,SW_SHOW); break;
    case 6: ShellExecuteW(0,L"open",L"ms-settings:",0,0,SW_SHOW); break;
    case 7: ShellExecuteW(0,L"open",L"ms-settings:nightlight",0,0,SW_SHOW); break;
    case 8: SHEmptyRecycleBinW(gW,NULL,0); break;
  }
}
/* ===================== q3b.c : v2.2 subsystems ===================== */
/* ---- system volume (IAudioEndpointVolume) ---- */
static const GUID BV_CLSID_MMDE={0xBCDE0395,0xE52F,0x467C,{0x8E,0x3D,0xC4,0x57,0x92,0x91,0x69,0x2E}};
static const GUID BV_IID_IMMDE={0xA95664D2,0x9614,0x4F35,{0xA7,0x46,0xDE,0x8D,0xB6,0x36,0x17,0xE6}};
static const GUID BV_IID_EPV={0x5CDF2C82,0x841E,0x4546,{0x97,0x22,0x0C,0xF7,0x40,0x78,0x22,0x9A}};
static IAudioEndpointVolume* gEpv;
static int vol_open(void){
  if(gEpv) return 1;
  IMMDeviceEnumerator* en=0; IMMDevice* dev=0; int ok=0;
  if(SUCCEEDED(CoCreateInstance(&BV_CLSID_MMDE,0,CLSCTX_ALL,&BV_IID_IMMDE,(void**)&en))){
    if(SUCCEEDED(IMMDeviceEnumerator_GetDefaultAudioEndpoint(en,eRender,eConsole,&dev))){
      if(SUCCEEDED(IMMDevice_Activate(dev,&BV_IID_EPV,CLSCTX_ALL,0,(void**)&gEpv))) ok=1;
      IMMDevice_Release(dev);
    }
    IMMDeviceEnumerator_Release(en);
  }
  return ok;
}
static void vol_sync(void){
  if(!vol_open()) return; float v=0; BOOL m=0;
  if(SUCCEEDED(IAudioEndpointVolume_GetMasterVolumeLevelScalar(gEpv,&v))) gVol=v;
  if(SUCCEEDED(IAudioEndpointVolume_GetMute(gEpv,&m))) gMute=m?1:0;
}
static void vol_set(float v){ if(!vol_open()) return; v=c01(v); IAudioEndpointVolume_SetMasterVolumeLevelScalar(gEpv,v,0); gVol=v; if(gMute&&v>0){ IAudioEndpointVolume_SetMute(gEpv,0,0); gMute=0; } gVolShowUntil=now()+1500; }
static void vol_mute_toggle(void){ if(!vol_open()) return; IAudioEndpointVolume_SetMute(gEpv,gMute?0:1,0); gMute=!gMute; gVolShowUntil=now()+1500; }
static void vol_nudge(float d){ if(gVol<0) vol_sync(); vol_set((gVol<0?0.5f:gVol)+d); }

/* ---- PNG encoder + image clipboard history (disk-backed) ---- */
static int png_clsid(CLSID* out){
  UINT num=0,sz=0; GdipGetImageEncodersSize(&num,&sz); if(!sz) return 0;
  ImageCodecInfo* ci=malloc(sz); GdipGetImageEncoders(num,sz,ci);
  int ok=0; for(UINT i=0;i<num;i++){ if(!wcscmp(ci[i].MimeType,L"image/png")){ *out=ci[i].Clsid; ok=1; break; } }
  free(ci); return ok;
}
static void clip_dir(WCHAR* p){ GetEnvironmentVariableW(L"APPDATA",p,MAX_PATH); wcscat(p,L"\\NotchBar"); CreateDirectoryW(p,0); wcscat(p,L"\\clip"); CreateDirectoryW(p,0); }
static GpBitmap* dib_to_bitmap(HGLOBAL h){
  if(!h) return 0; BITMAPINFO* bi=(BITMAPINFO*)GlobalLock(h); if(!bi){ return 0; }
  GpBitmap* out=0; BITMAPINFOHEADER* bh=&bi->bmiHeader;
  int w=bh->biWidth, hh=bh->biHeight<0?-bh->biHeight:bh->biHeight; int topdown=bh->biHeight<0;
  if(w>0&&hh>0&&w<=8000&&hh<=8000&&(bh->biBitCount==32||bh->biBitCount==24)){
    int clr=bh->biClrUsed?bh->biClrUsed:0; if(bh->biBitCount<=8&&!clr) clr=1<<bh->biBitCount;
    BYTE* bits=(BYTE*)bi+bh->biSize+clr*4;
    int srcstride=((w*bh->biBitCount+31)/32)*4;
    GdipCreateBitmapFromScan0(w,hh,0,PixelFormat32bppARGB,0,&out);
    if(out){ GpRect rc={0,0,w,hh}; BitmapData bd;
      if(GdipBitmapLockBits(out,&rc,ImageLockModeWrite,PixelFormat32bppARGB,&bd)==Ok){
        for(int y=0;y<hh;y++){ BYTE* d=(BYTE*)bd.Scan0+y*bd.Stride; BYTE* s=bits+(topdown?y:(hh-1-y))*srcstride;
          for(int x=0;x<w;x++){ int bpp=bh->biBitCount/8; d[x*4+0]=s[x*bpp+0]; d[x*4+1]=s[x*bpp+1]; d[x*4+2]=s[x*bpp+2]; d[x*4+3]=bpp==4?s[x*bpp+3]:255; int any=bpp==4; if(any){} }
          if(bh->biBitCount==32){ int hasA=0; for(int x=0;x<w;x++) if(d[x*4+3]){hasA=1;break;} if(!hasA) for(int x=0;x<w;x++) d[x*4+3]=255; }
        }
        GdipBitmapUnlockBits(out,&bd);
      } else { GdipDisposeImage((GpImage*)out); out=0; }
    }
  }
  GlobalUnlock(h); return out;
}
static GpBitmap* make_thumb(GpBitmap* src,int maxw,int maxh,int* ow,int* oh){
  UINT iw=0,ih=0; GdipGetImageWidth((GpImage*)src,&iw); GdipGetImageHeight((GpImage*)src,&ih);
  if(ow)*ow=iw; if(oh)*oh=ih; if(!iw||!ih) return 0;
  float k=1; if((int)iw>maxw) k=(float)maxw/iw; if(ih*k>maxh) k=(float)maxh/ih; int tw=(int)(iw*k+0.5f),th=(int)(ih*k+0.5f); if(tw<1)tw=1; if(th<1)th=1;
  GpBitmap* d=0; GdipCreateBitmapFromScan0(tw,th,0,PixelFormat32bppPARGB,0,&d); if(!d) return 0;
  GpGraphics* g; GdipGetImageGraphicsContext((GpImage*)d,&g); GdipSetInterpolationMode(g,InterpolationModeHighQualityBicubic); GdipSetPixelOffsetMode(g,PixelOffsetModeHalf);
  GdipDrawImageRectI(g,(GpImage*)src,0,0,tw,th); GdipDeleteGraphics(g); return d;
}
static void clip_free_item(ClipItem* it){ free(it->t); if(it->thumb) GdipDisposeImage((GpImage*)it->thumb); if(it->big) GdipDisposeImage((GpImage*)it->big); if(it->file){ DeleteFileW(it->file); free(it->file); } it->t=0; it->thumb=0; it->big=0; it->file=0; it->sel=0; }
static void clip_hist_add_img(GpBitmap* full){
  if(!full) return; int iw=0,ih=0; GpBitmap* th=make_thumb(full,120,90,&iw,&ih); if(!iw||!ih) return; GpBitmap* big=make_thumb(full,196,124,0,0); /* for the multi-drag preview */
  WCHAR dir[MAX_PATH]; clip_dir(dir); WCHAR path[MAX_PATH+40]; _snwprintf(path,MAX_PATH+40,L"%ls\\clip_%08X_%u.png",dir,(unsigned)now(),(unsigned)(GetTickCount()&0xFFFF)); path[MAX_PATH+39]=0;
  CLSID pc; if(png_clsid(&pc)) GdipSaveImageToFile((GpImage*)full,path,&pc,0);
  if(gNClip==30){ clip_free_item(&gClip[29]); gNClip--; clip_sel_fix(); }
  memmove(&gClip[1],&gClip[0],gNClip*sizeof(ClipItem)); memset(&gClip[0],0,sizeof(ClipItem));
  gClip[0].img=1; gClip[0].iw=iw; gClip[0].ih=ih; gClip[0].thumb=th; gClip[0].big=big; gClip[0].file=wd(path); gClip[0].tick=now();
  WCHAR lbl[48]; _snwprintf(lbl,48,UI(22),iw,ih); gClip[0].t=wd(lbl); gNClip++;
}
static int clipboard_has_image(void){ return IsClipboardFormatAvailable(CF_DIB)||IsClipboardFormatAvailable(CF_BITMAP); }
static DWORD gLastImgHash; static DWORD gLastImgTick;
static void capture_clip_image(void){
  for(int i=0;i<10;i++){ if(OpenClipboard(gW)){ HANDLE h=GetClipboardData(CF_DIB); DWORD hs=0; if(h){ SIZE_T n=GlobalSize(h); BYTE* p=GlobalLock(h); if(p){ hs=(DWORD)n; for(SIZE_T k=0;k<n;k+=61) hs=hs*31+p[k]; GlobalUnlock(h); } }
      if(h&&hs==gLastImgHash&&now()-gLastImgTick<4000){ CloseClipboard(); return; }
      GpBitmap* b=h?dib_to_bitmap(h):0; CloseClipboard(); if(b){ gLastImgHash=hs; gLastImgTick=now(); clip_hist_add_img(b); GdipDisposeImage((GpImage*)b);} return; } Sleep(15); }
}
static void set_clip_image(ClipItem* it){
  if(!it->file) return; GpBitmap* b=0; if(GdipCreateBitmapFromFile(it->file,&b)!=Ok||!b) return;
  HBITMAP hb=0; GdipCreateHBITMAPFromBitmap(b,&hb,0);
  /* build CF_DIB */ UINT iw=0,ih=0; GdipGetImageWidth((GpImage*)b,&iw); GdipGetImageHeight((GpImage*)b,&ih);
  int stride=iw*4; DWORD sz=sizeof(BITMAPINFOHEADER)+stride*ih; HGLOBAL g=GlobalAlloc(GMEM_MOVEABLE,sz);
  if(g){ BYTE* p=GlobalLock(g); BITMAPINFOHEADER* bh=(BITMAPINFOHEADER*)p; memset(bh,0,sizeof *bh);
    bh->biSize=sizeof *bh; bh->biWidth=iw; bh->biHeight=ih; bh->biPlanes=1; bh->biBitCount=32; bh->biCompression=BI_RGB; bh->biSizeImage=stride*ih;
    GpRect rc={0,0,iw,ih}; BitmapData bd; if(GdipBitmapLockBits(b,&rc,ImageLockModeRead,PixelFormat32bppARGB,&bd)==Ok){
      for(UINT y=0;y<ih;y++) memcpy(p+sizeof(BITMAPINFOHEADER)+y*stride,(BYTE*)bd.Scan0+(ih-1-y)*bd.Stride,stride);
      GdipBitmapUnlockBits(b,&bd); }
    GlobalUnlock(g);
    for(int i=0;i<10;i++){ if(OpenClipboard(gW)){ EmptyClipboard(); SetClipboardData(CF_DIB,g); if(hb) SetClipboardData(CF_BITMAP,hb); CloseClipboard(); break; } Sleep(15); }
  }
  GdipDisposeImage((GpImage*)b);
}

/* ---- OLE drag source (text or image/file) with preview ---- */
static const GUID BV_IID_IDropSource={0x00000121,0,0,{0xC0,0,0,0,0,0,0,0x46}};
static const GUID BV_IID_IDataObject={0x0000010E,0,0,{0xC0,0,0,0,0,0,0,0x46}};
static const GUID BV_IID_IUnknown={0,0,0,{0xC0,0,0,0,0,0,0,0x46}};
static const GUID BV_CLSID_DragHelper={0x4657278A,0x411B,0x11D2,{0x83,0x9A,0x00,0xC0,0x4F,0xD9,0x18,0xD0}};
static const GUID BV_IID_IDragSourceHelper={0xDE5BF786,0x477A,0x11D2,{0x83,0x9D,0x00,0xC0,0x4F,0xD9,0x18,0xD0}};
typedef struct { IDropSourceVtbl* lpVtbl; LONG ref; } DropSrc;
static HRESULT STDMETHODCALLTYPE ds_qi(IDropSource* o,REFIID r,void** pp){ if(IsEqualGUID(r,&BV_IID_IDropSource)||IsEqualGUID(r,&BV_IID_IUnknown)){ *pp=o; ((DropSrc*)o)->ref++; return S_OK; } *pp=0; return E_NOINTERFACE; }
static ULONG STDMETHODCALLTYPE ds_add(IDropSource* o){ return ++((DropSrc*)o)->ref; }
static ULONG STDMETHODCALLTYPE ds_rel(IDropSource* o){ return --((DropSrc*)o)->ref; }
static HRESULT STDMETHODCALLTYPE ds_qcd(IDropSource* o,BOOL esc,DWORD keys){ (void)o; if(esc) return DRAGDROP_S_CANCEL; if(!(keys&(MK_LBUTTON|MK_RBUTTON))) return DRAGDROP_S_DROP; return S_OK; }
static HRESULT STDMETHODCALLTYPE ds_gf(IDropSource* o,DWORD eff){ (void)o;(void)eff; return DRAGDROP_S_USEDEFAULTCURSORS; }
static IDropSourceVtbl g_dsv={ds_qi,ds_add,ds_rel,ds_qcd,ds_gf};
static HBITMAP drag_hbitmap_from_text(const WCHAR* s,int* ow,int* oh){
  int w=260,h=58; GpBitmap* bm=0; if(GdipCreateBitmapFromScan0(w,h,0,PixelFormat32bppPARGB,0,&bm)!=Ok||!bm) return 0;
  GpGraphics* g=0; GdipGetImageGraphicsContext((GpImage*)bm,&g); GdipSetSmoothingMode(g,SmoothingModeAntiAlias); GdipSetTextRenderingHint(g,TextRenderingHintAntiAliasGridFit); GdipGraphicsClear(g,0);
  GpGraphics* sv=G; float sa=gA; int sg=gGlassActive; G=g; gA=1; gGlassActive=0;
  fill_rr(1,1,w-2,h-2,14,0xF22C2C2E); stroke_rr(1.5f,1.5f,w-3,h-3,14,0x40FFFFFF,1);
  fill_rr(12,14,30,30,8,C_BLUE); txt(L"T",12,14,30,30,15,1,C_TXT,1,1,1);
  WCHAR pv[120]; int k=0; for(const WCHAR* p=s;*p&&k<110;p++){ WCHAR c=*p; if(c=='\r')continue; if(c=='\n'||c=='\t')c=' '; pv[k++]=c; } pv[k]=0;
  txt(pv,52,6,w-62,h-12,12.5f,0,C_TXT,0,1,0);
  G=sv; gA=sa; gGlassActive=sg; GdipDeleteGraphics(g);
  void* bits=0; BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=w; bi.bmiHeader.biHeight=-h; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
  HBITMAP hb=CreateDIBSection(0,&bi,DIB_RGB_COLORS,&bits,0,0);
  if(hb&&bits){ GpRect rc={0,0,w,h}; BitmapData bd; if(GdipBitmapLockBits(bm,&rc,ImageLockModeRead,PixelFormat32bppPARGB,&bd)==Ok){ for(int y=0;y<h;y++) memcpy((BYTE*)bits+y*w*4,(BYTE*)bd.Scan0+y*bd.Stride,w*4); GdipBitmapUnlockBits(bm,&bd); } }
  GdipDisposeImage((GpImage*)bm); if(ow)*ow=w; if(oh)*oh=h; return hb;
}
static HBITMAP drag_hbitmap_img(GpBitmap* src,int* ow,int* oh){
  GpBitmap* th=make_thumb(src,200,150,0,0); if(!th) return 0; UINT tw=0,tht=0; GdipGetImageWidth((GpImage*)th,&tw); GdipGetImageHeight((GpImage*)th,&tht);
  int w=tw+12,h=tht+12; GpBitmap* bm=0; GdipCreateBitmapFromScan0(w,h,0,PixelFormat32bppPARGB,0,&bm); if(!bm){ GdipDisposeImage((GpImage*)th); return 0; }
  GpGraphics* g=0; GdipGetImageGraphicsContext((GpImage*)bm,&g); GdipSetSmoothingMode(g,SmoothingModeAntiAlias); GdipGraphicsClear(g,0);
  GpGraphics* sv=G; float sa=gA; int sg=gGlassActive; G=g; gA=1; gGlassActive=0;
  fill_rr(0,0,w,h,12,0xE62C2C2E); image_rr(th,6,6,tw,tht,8); stroke_rr(0.5f,0.5f,w-1,h-1,12,0x40FFFFFF,1);
  G=sv; gA=sa; gGlassActive=sg; GdipDeleteGraphics(g); GdipDisposeImage((GpImage*)th);
  void* bits=0; BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=w; bi.bmiHeader.biHeight=-h; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
  HBITMAP hb=CreateDIBSection(0,&bi,DIB_RGB_COLORS,&bits,0,0);
  if(hb&&bits){ GpRect rc={0,0,w,h}; BitmapData bd; if(GdipBitmapLockBits(bm,&rc,ImageLockModeRead,PixelFormat32bppPARGB,&bd)==Ok){ for(int y=0;y<h;y++) memcpy((BYTE*)bits+y*w*4,(BYTE*)bd.Scan0+y*bd.Stride,w*4); GdipBitmapUnlockBits(bm,&bd); } }
  GdipDisposeImage((GpImage*)bm); if(ow)*ow=w; if(oh)*oh=h; return hb;
}
/* ---- several entries at once: photos travel as files (chats build an album in pick order), texts are joined.
   Photos + text: the drop carries the photos and the text is pasted into the chat right after it
   (Telegram / WhatsApp put it into the caption, Discord / VK into the message box). ---- */
static HWND gDropPasteWnd; static int gDropPasteTry;
static HBITMAP pargb_hbitmap(GpBitmap* bm,int w,int h){
  void* bits=0; BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=w; bi.bmiHeader.biHeight=-h; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
  HBITMAP hb=CreateDIBSection(0,&bi,DIB_RGB_COLORS,&bits,0,0);
  if(hb&&bits){ GpRect rc={0,0,w,h}; BitmapData bd; if(GdipBitmapLockBits(bm,&rc,ImageLockModeRead,PixelFormat32bppPARGB,&bd)==Ok){ for(int y=0;y<h;y++) memcpy((BYTE*)bits+(size_t)y*w*4,(BYTE*)bd.Scan0+(size_t)y*bd.Stride,(size_t)w*4); GdipBitmapUnlockBits(bm,&bd); } }
  return hb;
}
static HBITMAP drag_hbitmap_multi(const int* idx,int n,int ni,int nt,int* ow,int* oh){
  int w=240, h=ni?(nt?204:172):68; GpBitmap* bm=0; if(GdipCreateBitmapFromScan0(w,h,0,PixelFormat32bppPARGB,0,&bm)!=Ok||!bm) return 0;
  GpGraphics* g=0; GdipGetImageGraphicsContext((GpImage*)bm,&g); GdipSetSmoothingMode(g,SmoothingModeAntiAlias); GdipSetPixelOffsetMode(g,PixelOffsetModeHalf); GdipSetTextRenderingHint(g,TextRenderingHintAntiAliasGridFit); GdipGraphicsClear(g,0);
  GpGraphics* sv=G; float sa=gA; int sg=gGlassActive; G=g; gA=1; gGlassActive=0;
  if(ni){ /* up to three photos fanned out like a stack, first pick on top */
    int sh[3], ns=0; for(int k=0;k<n&&ns<3;k++){ ClipItem* it=&gClip[idx[k]]; if(it->img&&(it->big||it->thumb)) sh[ns++]=idx[k]; }
    for(int s=ns-1;s>=0;s--){ ClipItem* it=&gClip[sh[s]]; GpBitmap* th=it->big?it->big:it->thumb; UINT tw=0,tht=0; GdipGetImageWidth((GpImage*)th,&tw); GdipGetImageHeight((GpImage*)th,&tht); if(!tw||!tht) continue;
      float k=fminf(196.0f/tw,124.0f/tht), iw=tw*k, ih=tht*k, fw=iw+8, fh=ih+8;
      float ang=s==0?0.0f:(s==1?-7.0f:7.0f), dx=s==0?0.0f:(s==1?-12.0f:12.0f), dy=s==0?0.0f:4.0f;
      GraphicsState st; GdipSaveGraphics(g,&st); GdipTranslateWorldTransform(g,w/2.0f+dx,80+dy,MatrixOrderPrepend); GdipRotateWorldTransform(g,ang,MatrixOrderPrepend);
      fill_rr(-fw/2,-fh/2+3,fw,fh,12,0x46000000); fill_rr(-fw/2,-fh/2,fw,fh,12,0xFA2C2C2E); image_rr(th,-iw/2,-ih/2,iw,ih,8); stroke_rr(-fw/2+0.5f,-fh/2+0.5f,fw-1,fh-1,12,0x40FFFFFF,1);
      GdipRestoreGraphics(g,st); } }
  if(nt){ int first=-1; for(int k=0;k<n;k++) if(!gClip[idx[k]].img&&gClip[idx[k]].t){ first=idx[k]; break; }
    float ty=ni?(float)h-52:14.0f, tw2=w-24.0f;
    fill_rr(12,ty+2,tw2,44,13,0x46000000); fill_rr(12,ty,tw2,44,13,0xFA2C2C2E); stroke_rr(12.5f,ty+0.5f,tw2-1,43,13,0x40FFFFFF,1);
    fill_rr(20,ty+9,26,26,8,C_BLUE); txt(L"T",20,ty+9,26,26,13,1,C_TXT,1,1,1);
    WCHAR pv[120]; int k=0; if(first>=0) for(const WCHAR* p=gClip[first].t;*p&&k<110;p++){ WCHAR c=*p; if(c=='\r') continue; if(c=='\n'||c=='\t') c=' '; pv[k++]=c; } pv[k]=0;
    txt(pv,54,ty,tw2-48-(nt>1?34:10),44,12,0,C_TXT,0,1,1);
    if(nt>1){ WCHAR c2[16]; _snwprintf(c2,16,L"+%d",nt-1); txt(c2,12+tw2-42,ty,34,44,12,1,C_TXT2,2,1,1); } }
  { WCHAR c[8]; _snwprintf(c,8,L"%d",n); float bx=w-20.0f, by=ni?16.0f:14.0f; circle(bx,by,12,C_BLUE); ring(bx,by,12,0xFFFFFFFF,2); txt(c,bx-12,by-12,24,24,12,1,C_TXT,1,1,1); }
  G=sv; gA=sa; gGlassActive=sg; GdipDeleteGraphics(g);
  HBITMAP hb=pargb_hbitmap(bm,w,h); GdipDisposeImage((GpImage*)bm); if(ow)*ow=w; if(oh)*oh=h; return hb;
}
static void drag_clip_multi(const int* idx,int n){
  int ni=0,nt=0; size_t flen=0,tlen=0;
  for(int k=0;k<n;k++){ ClipItem* it=&gClip[idx[k]]; if(it->img){ if(it->file){ ni++; flen+=wl(it->file)+1; } } else if(it->t){ nt++; tlen+=wl(it->t)+2; } }
  if(!ni&&!nt) return;
  IDataObject* dobj=0; if(FAILED(SHCreateDataObject(0,0,0,0,&BV_IID_IDataObject,(void**)&dobj))||!dobj) return;
  WCHAR* text=0;
  if(nt){ text=malloc((tlen+1)*2); if(text){ WCHAR* q=text; int first=1; for(int k=0;k<n;k++){ ClipItem* it=&gClip[idx[k]]; if(it->img||!it->t) continue; if(!first){ *q++='\r'; *q++='\n'; } first=0; int L=wl(it->t); memcpy(q,it->t,(size_t)L*2); q+=L; } *q=0; } }
  if(ni){ /* CF_HDROP with every photo, in pick order */
    HGLOBAL g=GlobalAlloc(GMEM_MOVEABLE|GMEM_ZEROINIT,sizeof(DROPFILES)+(flen+1)*2);
    if(g){ BYTE* p=GlobalLock(g); DROPFILES df={sizeof(DROPFILES),{0,0},0,1}; memcpy(p,&df,sizeof df); WCHAR* q=(WCHAR*)(p+sizeof(DROPFILES));
      for(int k=0;k<n;k++){ ClipItem* it=&gClip[idx[k]]; if(!it->img||!it->file) continue; int L=wl(it->file); memcpy(q,it->file,(size_t)L*2); q+=L; *q++=0; } *q=0; GlobalUnlock(g);
      FORMATETC fe={CF_HDROP,0,DVASPECT_CONTENT,-1,TYMED_HGLOBAL}; STGMEDIUM sm={TYMED_HGLOBAL}; sm.hGlobal=g; if(FAILED(IDataObject_SetData(dobj,&fe,&sm,TRUE))) GlobalFree(g); } }
  else if(text){ int L=wl(text); HGLOBAL g=GlobalAlloc(GMEM_MOVEABLE,((size_t)L+1)*2);
    if(g){ WCHAR* p=GlobalLock(g); memcpy(p,text,((size_t)L+1)*2); GlobalUnlock(g); FORMATETC fe={CF_UNICODETEXT,0,DVASPECT_CONTENT,-1,TYMED_HGLOBAL}; STGMEDIUM sm={TYMED_HGLOBAL}; sm.hGlobal=g; if(FAILED(IDataObject_SetData(dobj,&fe,&sm,TRUE))) GlobalFree(g); } }
  int bw=0,bh=0; HBITMAP hb=drag_hbitmap_multi(idx,n,ni,nt,&bw,&bh);
  DropSrc src={&g_dsv,1}; IDragSourceHelper* hlp=0;
  if(hb&&SUCCEEDED(CoCreateInstance(&BV_CLSID_DragHelper,0,CLSCTX_INPROC_SERVER,&BV_IID_IDragSourceHelper,(void**)&hlp))&&hlp){
    SHDRAGIMAGE di; di.sizeDragImage.cx=bw; di.sizeDragImage.cy=bh; di.ptOffset.x=bw/2; di.ptOffset.y=bh-8; di.hbmpDragImage=hb; di.crColorKey=0xFFFFFFFF;
    if(FAILED(IDragSourceHelper_InitializeFromBitmap(hlp,&di,dobj))) DeleteObject(hb);
  } else if(hb) DeleteObject(hb);
  DWORD eff=0; HRESULT hr=DoDragDrop(dobj,(IDropSource*)&src,DROPEFFECT_COPY|DROPEFFECT_LINK,&eff);
  if(hlp) IDragSourceHelper_Release(hlp);
  IDataObject_Release(dobj);
  if(hr==DRAGDROP_S_DROP&&eff!=DROPEFFECT_NONE){
    if(ni&&text&&*text){ POINT p; GetCursorPos(&p); HWND t=WindowFromPoint(p); t=t?GetAncestor(t,GA_ROOT):0; WCHAR cn[64]=L""; if(t) GetClassNameW(t,cn,64);
      int shell=!wcscmp(cn,L"CabinetWClass")||!wcscmp(cn,L"ExploreWClass")||!wcscmp(cn,L"Progman")||!wcscmp(cn,L"WorkerW")||!wcscmp(cn,L"Shell_TrayWnd"); /* files dropped into a folder: no text to paste */
      if(t&&t!=gW&&!shell){ gIgnoreUntil=now()+1500; clip_set(text); gDropPasteWnd=t; gDropPasteTry=0; SetForegroundWindow(t); SetTimer(gW,21,450,0); } }
    clip_sel_none();
  }
  free(text);
}
/* timer 21: the chat has taken the photos and opened its caption / message box -> paste the text there */
static void drop_paste_tick(void){
  HWND fg=GetForegroundWindow(), r=fg?GetAncestor(fg,GA_ROOT):0; DWORD p1=0,p2=0;
  if(r) GetWindowThreadProcessId(r,&p1); if(gDropPasteWnd) GetWindowThreadProcessId(gDropPasteWnd,&p2);
  int busy=((GetAsyncKeyState(VK_CONTROL)|GetAsyncKeyState(VK_SHIFT)|GetAsyncKeyState(VK_MENU)|GetAsyncKeyState(VK_LWIN)|GetAsyncKeyState(VK_LBUTTON))&0x8000)!=0;
  if(!gDropPasteWnd) return;
  if(r&&r!=gW&&(r==gDropPasteWnd||(p1&&p1==p2))&&!busy){ gDropPasteWnd=0; combo(VK_CONTROL,0,'V'); return; }
  if(++gDropPasteTry<8){ SetTimer(gW,21,200,0); return; }
  gDropPasteWnd=0; toast(UI(23),0);
}
static void drag_clip_item(int i,int mx,int my){
  if(i<0||i>=gNClip) return; ClipItem* it=&gClip[i];
  if(it->sel&&clip_nsel()>1){ int idx[30]; int n=clip_sel_list(idx); drag_clip_multi(idx,n); return; } /* grabbed a picked entry: drag the whole pick */
  IDataObject* dobj=0; if(FAILED(SHCreateDataObject(0,0,0,0,&BV_IID_IDataObject,(void**)&dobj))||!dobj) return;
  HBITMAP hb=0; int bw=0,bh=0;
  if(it->img&&it->file){
    /* CF_HDROP of the PNG so it drops as a real file into chats */
    int nlen=wl(it->file); DROPFILES df={sizeof(DROPFILES),{0,0},0,1}; DWORD sz=sizeof(DROPFILES)+(nlen+2)*2; HGLOBAL g=GlobalAlloc(GMEM_MOVEABLE,sz);
    BYTE* p=GlobalLock(g); memcpy(p,&df,sizeof df); memcpy(p+sizeof(DROPFILES),it->file,nlen*2); *((WCHAR*)(p+sizeof(DROPFILES)+nlen*2))=0; *((WCHAR*)(p+sizeof(DROPFILES)+(nlen+1)*2))=0; GlobalUnlock(g);
    FORMATETC fe={CF_HDROP,0,DVASPECT_CONTENT,-1,TYMED_HGLOBAL}; STGMEDIUM sm={TYMED_HGLOBAL}; sm.hGlobal=g; IDataObject_SetData(dobj,&fe,&sm,TRUE);
    GpBitmap* b=0; if(GdipCreateBitmapFromFile(it->file,&b)==Ok&&b){ hb=drag_hbitmap_img(b,&bw,&bh); GdipDisposeImage((GpImage*)b); }
  } else if(it->t){
    int n=wl(it->t); HGLOBAL g=GlobalAlloc(GMEM_MOVEABLE,(n+1)*2); WCHAR* p=GlobalLock(g); memcpy(p,it->t,n*2); p[n]=0; GlobalUnlock(g);
    FORMATETC fe={CF_UNICODETEXT,0,DVASPECT_CONTENT,-1,TYMED_HGLOBAL}; STGMEDIUM sm={TYMED_HGLOBAL}; sm.hGlobal=g; IDataObject_SetData(dobj,&fe,&sm,TRUE);
    hb=drag_hbitmap_from_text(it->t,&bw,&bh);
  }
  DropSrc src={&g_dsv,1};
  IDragSourceHelper* hlp=0;
  if(hb&&SUCCEEDED(CoCreateInstance(&BV_CLSID_DragHelper,0,CLSCTX_INPROC_SERVER,&BV_IID_IDragSourceHelper,(void**)&hlp))&&hlp){
    SHDRAGIMAGE di; di.sizeDragImage.cx=bw; di.sizeDragImage.cy=bh; di.ptOffset.x=bw/2; di.ptOffset.y=bh-8; di.hbmpDragImage=hb; di.crColorKey=0xFFFFFFFF;
    if(FAILED(IDragSourceHelper_InitializeFromBitmap(hlp,&di,dobj))){ if(hb) DeleteObject(hb); }
  } else if(hb) DeleteObject(hb);
  DWORD eff=0; DoDragDrop(dobj,(IDropSource*)&src,DROPEFFECT_COPY|DROPEFFECT_LINK,&eff);
  if(hlp) IDragSourceHelper_Release(hlp);
  IDataObject_Release(dobj);
}

/* ---- search backend (Google suggest + DuckDuckGo lite results) ---- */
#include "music_json.h"
typedef struct { WCHAR* title; WCHAR* url; WCHAR* snip; } SRes;
static int gSearchMusic, gMusicState; /* 0 initial, 1 success (possibly empty), 2 error */
static WCHAR* gSug[8]; static int gNSug; static SRes gRes[8]; static int gNRes; static int gSrchLoading, gSugId, gResId; static WCHAR gResQuery[256];
typedef struct { int id; WCHAR q[256]; WCHAR* sug[8]; int nsug; SRes res[8]; int nres; int kind; int error; } SrchJob;
static void json_unescape(WCHAR* s){ WCHAR* d=s; for(WCHAR* p=s;*p;){ if(*p=='\\'&&p[1]){ p++; if(*p=='n')*d++='\n'; else if(*p=='t')*d++=' '; else if(*p=='u'){ int v=0; for(int i=0;i<4&&p[1];i++){ p++; WCHAR c=*p; v=v*16+((c>='0'&&c<='9')?c-'0':(c|32)-'a'+10);} *d++=(WCHAR)v; } else *d++=*p; p++; } else *d++=*p++; } *d=0; }
static void html_unescape(WCHAR* s){ struct{const WCHAR* e; WCHAR c;} T[]={{L"&amp;",'&'},{L"&lt;",'<'},{L"&gt;",'>'},{L"&quot;",'"'},{L"&#39;",'\''},{L"&#x27;",'\''},{L"&nbsp;",' '}};
  WCHAR* d=s; for(WCHAR* p=s;*p;){ int m=0; for(unsigned i=0;i<sizeof(T)/sizeof(T[0]);i++){ int l=wl(T[i].e); if(!wcsncmp(p,T[i].e,l)){ *d++=T[i].c; p+=l; m=1; break; } } if(!m)*d++=*p++; } *d=0; }
static WCHAR* strip_tags(const char* a,const char* b){ int n=(int)(b-a); char* t=malloc(n+1); memcpy(t,a,n); t[n]=0; WCHAR* w=from_u8(t); free(t); WCHAR* d=w; int depth=0; for(WCHAR* p=w;*p;p++){ if(*p=='<')depth++; else if(*p=='>'){ if(depth)depth--; } else if(!depth)*d++=*p; } *d=0; html_unescape(w); return w; }
static DWORD WINAPI suggest_thread(void* p){
  SrchJob* j=p; char* u=to_u8(j->q); char* e=url_encode(u); free(u);
  char* path=malloc(strlen(e)+80); sprintf(path,"/complete/search?client=firefox&hl=ru&q=%s",e); free(e);
  WCHAR wp[400]; _snwprintf(wp,400,L"%hs",path); free(path);
  char* r=http(L"suggestqueries.google.com",wp,0,0);
  if(r){ WCHAR* w=from_u8(r); free(r); WCHAR* br=wcschr(w,L'['); if(br) br=wcschr(br+1,L'['); /* second array = suggestions */
    if(br){ WCHAR* q=br+1; while(*q&&j->nsug<8){ if(*q=='\"'){ WCHAR* s=q+1; WCHAR* end=s; while(*end){ if(*end=='\\'&&end[1]) end+=2; else if(*end=='\"') break; else end++; } int n=(int)(end-s); WCHAR* it=wdn(s,n); json_unescape(it); j->sug[j->nsug++]=it; q=end+1; } else if(*q==']') break; else q++; } }
    free(w); }
  PostMessageW(gW,WM_SUGDONE,0,(LPARAM)j); return 0;
}
static WCHAR* ddg_url(const char* href,const char* he){
  int n=(int)(he-href); char* t=malloc(n+1); memcpy(t,href,n); t[n]=0; WCHAR* w=from_u8(t); free(t); html_unescape(w);
  WCHAR* uq=wcsstr(w,L"uddg=");
  if(uq){ uq+=5; WCHAR* amp=wcschr(uq,L'&'); if(amp)*amp=0; char* du=to_u8(uq); char* dec=malloc(strlen(du)+1); char* o=dec;
    for(char* s=du;*s;s++){ if(*s=='%'&&s[1]&&s[2]){ int hv=0; for(int k=0;k<2;k++){ s++; char c=*s; hv=hv*16+((c>='0'&&c<='9')?c-'0':(c|32)-'a'+10);} *o++=(char)hv; } else if(*s=='+')*o++=' '; else *o++=*s; }
    *o=0; free(du); WCHAR* dw=from_u8(dec); free(dec); free(w); return dw; }
  return w;
}
static void parse_ddg(SrchJob* j,char* r,const char* linkcls,const char* snipcls,const char* snipend){
  char* p2=r;
  while(j->nres<8){ char* a=strstr(p2,linkcls); if(!a) break; char* href=strstr(a,"href=\""); if(!href) break; href+=6; char* he=strchr(href,'\"'); if(!he) break;
    char* gt=strchr(he,'>'); if(!gt) break; char* close=strstr(gt,"</a>"); if(!close) break;
    if(strstr(href,"y.js?")||strstr(href,"ad_domain")){ p2=close+4; continue; }
    j->res[j->nres].url=ddg_url(href,he);
    j->res[j->nres].title=strip_tags(gt+1,close);
    WCHAR* snw=0; char* nx=strstr(close,linkcls); char* sn=strstr(close,snipcls);
    if(sn&&(!nx||sn<nx)){ char* s2=strchr(sn,'>'); char* se=s2?strstr(s2,snipend):0; if(s2&&se) snw=strip_tags(s2+1,se); }
    j->res[j->nres].snip=snw?snw:wd(L""); j->nres++; p2=close+4;
  }
}
static WCHAR* music_span(MJSpan s){
  if(!s.p||s.n>8192) return 0;
  char* z=malloc(s.n+1); if(!z) return 0; memcpy(z,s.p,s.n); z[s.n]=0;
  WCHAR* w=from_u8(z); free(z); if(w) json_unescape(w); return w;
}
static int music_safe_url(const WCHAR* u){
  return u&&(!wcsncmp(u,L"https://music.apple.com/",24)||!wcsncmp(u,L"https://itunes.apple.com/",25));
}
/* value of "key":"..." inside [a,end) with JSON escapes decoded; malloc'ed wide string or NULL */
static WCHAR* dz_str(const char* a,const char* end,const char* key){
  size_t kl=strlen(key); for(const char* p=a;p+kl+3<end;p++){ if(*p!='"'||strncmp(p+1,key,kl)||p[kl+1]!='"') continue; const char* q=p+kl+2; while(q<end&&(*q==' '||*q==':')) q++; if(q>=end||*q!='"') continue; q++;
    WCHAR* w=malloc(((size_t)(end-q)+2)*sizeof(WCHAR)); if(!w) return NULL; size_t n=0; char tmp[8];
    while(q<end&&*q!='"'){ if(*q=='\\'&&q+1<end){ char e=q[1]; q+=2; if(e=='u'&&q+4<=end){ memcpy(tmp,q,4); tmp[4]=0; w[n++]=(WCHAR)strtol(tmp,NULL,16); q+=4; } else if(e=='n') w[n++]=' '; else w[n++]=(WCHAR)e; }
      else { /* UTF-8 sequence */ unsigned char c=(unsigned char)*q; int len=c<0x80?1:c<0xE0?2:c<0xF0?3:4; if(q+len>end) break; WCHAR out[4]; int m=MultiByteToWideChar(CP_UTF8,0,q,len,out,4); for(int k=0;k<m;k++) w[n++]=out[k]; q+=len; } }
    w[n]=0; return w; }
  return NULL;
}
static int music_deezer(SrchJob* j,const char* e){
  size_t n=strlen(e)+60; WCHAR* path=calloc(n,sizeof(WCHAR)); if(!path) return 0; _snwprintf(path,n,L"/search?q=%hs&limit=8",e);
  char* r=http(L"api.deezer.com",path,0,0); free(path); if(!r) return 0;
  const char* end=r+strlen(r); const char* p=strstr(r,"\"readable\"");
  while(p&&j->nres<8){ const char* nx=strstr(p+10,"\"readable\""); const char* oe=nx?nx:end;
    WCHAR* title=dz_str(p,oe,"title"); const char* ar=strstr(p,"\"artist\""); WCHAR* artist=(ar&&ar<oe)?dz_str(ar,oe,"name"):NULL; WCHAR* url=dz_str(p,oe,"link");
    if(title&&*title&&artist&&*artist){ j->res[j->nres].title=title; j->res[j->nres].snip=artist; j->res[j->nres].url=url?url:wd(L""); j->nres++; } else { free(title); free(artist); free(url); }
    p=nx; }
  free(r); return 1;
}
static DWORD WINAPI music_thread(void* p){
  SrchJob* j=p; char* u=to_u8(j->q); char* e=u?url_encode(u):0; free(u);
  if(e){ size_t n=strlen(e)+100; WCHAR* path=calloc(n,sizeof(WCHAR));
    if(path){ _snwprintf(path,n,L"/search?term=%hs&media=music&entity=song&limit=8",e);
      char* r=http(L"itunes.apple.com",path,0,0); free(path);
      if(r){ MJTrack tracks[8]; int count=music_json_parse(r,strlen(r),tracks,8);
        if(count<0) j->error=1;
        else for(int i=0;i<count;i++){
          WCHAR* title=music_span(tracks[i].title),*artist=music_span(tracks[i].artist),*url=music_span(tracks[i].url);
          if(title&&*title&&artist&&*artist&&music_safe_url(url)){
            j->res[j->nres].title=title; j->res[j->nres].snip=artist; j->res[j->nres].url=url; j->nres++;
          }else {free(title);free(artist);free(url);}
        }
        free(r);
      }else j->error=1;
    }else j->error=1;
    if(!j->nres){ for(int i=0;i<j->nres;i++){} j->error=music_deezer(j,e)?0:1; }
    free(e);
  }else j->error=1;
  if(!PostMessageW(gW,WM_SRCHDONE,0,(LPARAM)j)){ for(int i=0;i<j->nres;i++){free(j->res[i].title);free(j->res[i].snip);free(j->res[i].url);}free(j); }
  return 0;
}
/* Bing results page (used when DuckDuckGo answers with its anti-bot page) */
static WCHAR* bing_url(const char* href,const char* he){
  int n=(int)(he-href); char* t=malloc((size_t)n+1); if(!t) return wd(L""); memcpy(t,href,(size_t)n); t[n]=0; WCHAR* w=from_u8(t); free(t); html_unescape(w);
  WCHAR* u=wcsstr(w,L"&u=a1"); if(!u) u=wcsstr(w,L"?u=a1");
  if(u){ u+=5; WCHAR* amp=wcschr(u,L'&'); if(amp) *amp=0; char* b=to_u8(u); size_t l=strlen(b); for(size_t i=0;i<l;i++){ if(b[i]=='-') b[i]='+'; else if(b[i]=='_') b[i]='/'; }
    char* pad=malloc(l+4); if(pad){ memcpy(pad,b,l); size_t m=l; while(m%4) pad[m++]='='; pad[m]=0; DWORD dl=0;
      if(CryptStringToBinaryA(pad,0,CRYPT_STRING_BASE64,NULL,&dl,NULL,NULL)&&dl){ char* d=malloc(dl+1); if(d&&CryptStringToBinaryA(pad,0,CRYPT_STRING_BASE64,(BYTE*)d,&dl,NULL,NULL)){ d[dl]=0; if(!strncmp(d,"http",4)){ WCHAR* r=from_u8(d); free(d); free(pad); free(b); free(w); return r; } } free(d); } free(pad); }
    free(b); }
  return w;
}
static void parse_bing(SrchJob* j,char* r){
  char* p2=r;
  while(j->nres<8){ char* li=strstr(p2,"class=\"b_algo\""); if(!li) break; char* nx=strstr(li+14,"class=\"b_algo\"");
    char* h2=strstr(li,"<h2"); if(!h2||(nx&&h2>nx)){ p2=li+14; continue; } char* href=strstr(h2,"href=\""); if(!href||(nx&&href>nx)){ p2=li+14; continue; } href+=6; char* he=strchr(href,'"'); if(!he) break;
    char* gt=strchr(he,'>'); char* close=gt?strstr(gt,"</a>"):0; if(!close) break;
    j->res[j->nres].url=bing_url(href,he); j->res[j->nres].title=strip_tags(gt+1,close);
    WCHAR* snw=0; char* pp=strstr(close,"<p"); if(pp&&(!nx||pp<nx)){ char* s2=strchr(pp,'>'); char* se=s2?strstr(s2,"</p>"):0; if(s2&&se) snw=strip_tags(s2+1,se); }
    j->res[j->nres].snip=snw?snw:wd(L""); j->nres++; p2=close+4; }
}
static DWORD WINAPI results_thread(void* p){
  SrchJob* j=p; char* u=to_u8(j->q); char* e=url_encode(u); free(u);
  { WCHAR path[1200]; _snwprintf(path,1200,L"/html/?q=%hs&kl=%hs",e,gUiLang==1?"ru-ru":(gUiLang==2?"cn-zh":"us-en")); path[1199]=0; char* r=http(L"html.duckduckgo.com",path,0,0);
    if(r){ parse_ddg(j,r,"class=\"result__a\"","class=\"result__snippet\"","</a>"); free(r); } }
  if(!j->nres){ char* body=malloc(strlen(e)+16); sprintf(body,"q=%s",e); char* r=http(L"lite.duckduckgo.com",L"/lite/",body,0); free(body);
    if(r){ parse_ddg(j,r,"class=\"result-link\"","result-snippet","</td>"); free(r); } }
  if(!j->nres){ WCHAR path[1200]; _snwprintf(path,1200,L"/search?q=%hs&setlang=%hs",e,gUiLang==1?"ru":(gUiLang==2?"zh-hans":"en")); path[1199]=0; char* r=http(L"www.bing.com",path,0,0);
    if(r){ parse_bing(j,r); free(r); } }
  free(e);
  PostMessageW(gW,WM_SRCHDONE,0,(LPARAM)j); return 0;
}
static void srch_clear_sug(void){ for(int i=0;i<gNSug;i++) free(gSug[i]); gNSug=0; }
static void srch_clear_res(void){ for(int i=0;i<gNRes;i++){ free(gRes[i].title); free(gRes[i].url); free(gRes[i].snip); } gNRes=0; }
static void start_suggest(void){ if(gSearchMusic) return; srch_clear_sug(); if(!edSrch.n){ redraw(); return; } SrchJob* j=calloc(1,sizeof *j); j->id=++gSugId; memcpy(j->q,edSrch.b,(edSrch.n<255?edSrch.n:255)*2); HANDLE h=CreateThread(0,0,suggest_thread,j,0,0); if(h) CloseHandle(h); else free(j); }
static void start_results(const WCHAR* q){ srch_clear_res(); gSrchLoading=1; gMusicState=0; wcsncpy(gResQuery,q,255); gResQuery[255]=0;
  SrchJob* j=calloc(1,sizeof *j); if(!j){gSrchLoading=0;gMusicState=2;kick();return;}
  j->id=++gResId; j->kind=gSearchMusic; wcsncpy(j->q,q,255); j->q[255]=0;
  HANDLE h=CreateThread(0,0,gSearchMusic?music_thread:results_thread,j,0,0); if(h) CloseHandle(h); else { free(j); gSrchLoading=0; gMusicState=2; } kick(); }
static void music_open_youtube(const WCHAR* title,const WCHAR* artist){
  size_t n=wcslen(title)+wcslen(artist)+2; WCHAR* q=calloc(n,sizeof(WCHAR)); if(!q)return;
  _snwprintf(q,n,L"%ls %ls",artist,title); char* u=to_u8(q); free(q); if(!u)return; char* e=url_encode(u); free(u); if(!e)return;
  size_t m=strlen(e)+64; WCHAR* url=calloc(m,sizeof(WCHAR)); if(url){_snwprintf(url,m,L"https://music.youtube.com/search?q=%hs",e);
    if((INT_PTR)ShellExecuteW(0,L"open",url,0,0,SW_SHOW)<=32) toast(gUiLang==1?L"Не удалось открыть браузер":gUiLang==2?L"无法打开浏览器":L"Could not open browser",3);free(url);} free(e);
}
static void srch_open_browser(const WCHAR* q){ char* u=to_u8(q); char* e=url_encode(u); free(u); WCHAR url[600]; _snwprintf(url,600,L"https://www.google.com/search?q=%hs",e); url[599]=0; free(e); ShellExecuteW(0,L"open",url,0,0,SW_SHOW); }
/* ---------- screen recorder ----------
   capture: DXGI Desktop Duplication (GPU, near-zero cost) with GDI BitBlt fallback
   convert: multithreaded high-quality downscale + BGRA->NV12 (BT.709), cursor blended in NV12
   encode : Media Foundation H.264 (hardware MFT when available, High profile, VBR, 2 s GOP) + AAC, CFR timestamps */
#include <d3d11.h>
#include <dxgi1_2.h>
#include "conv.h"
static const GUID MY_CLSID_MMDevEnum={0xBCDE0395,0xE52F,0x467C,{0x8E,0x3D,0xC4,0x57,0x92,0x91,0x69,0x2E}};
static const GUID MY_IID_IMMDevEnum={0xA95664D2,0x9614,0x4F35,{0xA7,0x46,0xDE,0x8D,0xB6,0x36,0x17,0xE6}};
static const GUID MY_IID_IAudioClient={0x1CB9AD4C,0xDBFA,0x4C32,{0xB1,0x78,0xC2,0xF5,0x68,0xA7,0x03,0xB2}};
static const GUID MY_IID_IAudioCapture={0xC8ADBD64,0xE71E,0x48A0,{0xA4,0xDE,0x18,0x5C,0x39,0x5C,0xD3,0x17}};
static const GUID MY_FLOAT={0x00000003,0x0000,0x0010,{0x80,0x00,0x00,0xAA,0x00,0x38,0x9B,0x71}};
static const GUID MY_PCM={0x00000001,0x0000,0x0010,{0x80,0x00,0x00,0xAA,0x00,0x38,0x9B,0x71}};
static const GUID MY_IID_IDXGIFactory1={0x770aae78,0xf26f,0x4dba,{0xa8,0x29,0x25,0x3c,0x83,0xd1,0xb3,0x87}};
static const GUID MY_IID_IDXGIOutput1={0x00cddea8,0x939b,0x4b83,{0xa3,0x40,0xa6,0x85,0x22,0x66,0x66,0xcc}};
static const GUID MY_IID_ID3D11Texture2D={0x6f15aaf2,0xd208,0x4e89,{0x9a,0xb4,0x48,0x95,0x35,0xd3,0x4f,0x9c}};
static const GUID MY_MF_TRANSCODE_CONTAINERTYPE={0x150ff23f,0x4abc,0x478b,{0xac,0x4f,0xe1,0x91,0x6f,0xba,0x1c,0xca}};
static const GUID MY_MFTranscodeContainerType_MPEG4={0xdc6cd05d,0xb9d0,0x40ef,{0xbd,0x35,0xfa,0x62,0x2c,0x1a,0xb2,0x8a}};
static const GUID MY_MF_MT_MPEG2_PROFILE={0xad76a80b,0x2d5c,0x4e0b,{0xb3,0x75,0x64,0xe5,0x20,0x13,0x70,0x36}};
static const GUID MY_MF_MT_YUV_MATRIX={0x3e23d450,0x2c75,0x4d25,{0xa0,0x0e,0xb9,0x16,0x70,0xd1,0x23,0x27}};
static const GUID MY_MF_MT_VIDEO_NOMINAL_RANGE={0xc21b8ee5,0xb956,0x4071,{0x8d,0xaf,0x32,0x5e,0xdf,0x5c,0xab,0x11}};
static const GUID MY_MF_MT_VIDEO_PRIMARIES={0xdbfbe4d7,0x0740,0x4ee0,{0x81,0x92,0x85,0x0a,0xb0,0xe2,0x19,0x35}};
static const GUID MY_MF_MT_TRANSFER_FUNCTION={0x5fb0fce9,0xbe5c,0x4935,{0xa8,0x11,0xec,0x83,0x8f,0x8e,0xed,0x93}};
static const GUID MY_CODECAPI_RCMode={0x1c0608e9,0x370c,0x4710,{0x8a,0x58,0xcb,0x61,0x81,0xc4,0x24,0x23}};
static const GUID MY_CODECAPI_MeanBR={0xf7222374,0x2144,0x4815,{0xb5,0x50,0xa3,0x7f,0x8e,0x12,0xee,0x52}};
static const GUID MY_CODECAPI_GOP={0x95f31b26,0x95a4,0x41aa,{0x93,0x03,0x24,0x6a,0x7f,0xc6,0xee,0xf1}};

typedef struct { IMFSinkWriter* w; DWORD vs, as; int hasAudio; CRITICAL_SECTION cs; int ow,oh,fps; RECT src; WCHAR path[MAX_PATH]; int ok;
  IAudioClient* ac; IAudioCaptureClient* cc; int ach, afloat, abits; UINT32 sr; LONGLONG vframes; int dda; volatile LONG done; } Rec;
static Rec* gRec;

static LONGLONG rec_time(void){ /* 100ns, excluding pauses */
  LARGE_INTEGER q; QueryPerformanceCounter(&q);
  LONGLONG t=q.QuadPart-gRecStartQ-gRecPausedTotal; if(gRecPaused) t-=q.QuadPart-gRecPauseQ;
  return (LONGLONG)((double)t*10000000.0/gQpf.QuadPart);
}
static DWORD rec_secs(void){ return gRecOn?(DWORD)(rec_time()/10000000):0; }

static int audio_init(Rec* r){
  IMMDeviceEnumerator* en=0; IMMDevice* dev=0; WAVEFORMATEX* wf=0; int ok=0;
  if(FAILED(CoCreateInstance(&MY_CLSID_MMDevEnum,NULL,CLSCTX_ALL,&MY_IID_IMMDevEnum,(void**)&en))) return 0;
  if(SUCCEEDED(IMMDeviceEnumerator_GetDefaultAudioEndpoint(en,eRender,eConsole,&dev))&&
     SUCCEEDED(IMMDevice_Activate(dev,&MY_IID_IAudioClient,CLSCTX_ALL,NULL,(void**)&r->ac))&&
     SUCCEEDED(IAudioClient_GetMixFormat(r->ac,&wf))){
    r->ach=wf->nChannels; r->sr=wf->nSamplesPerSec; r->abits=wf->wBitsPerSample;
    if(wf->wFormatTag==WAVE_FORMAT_IEEE_FLOAT) r->afloat=1;
    else if(wf->wFormatTag==WAVE_FORMAT_EXTENSIBLE){ WAVEFORMATEXTENSIBLE* x=(WAVEFORMATEXTENSIBLE*)wf; r->afloat=IsEqualGUID(&x->SubFormat,&MY_FLOAT); if(!r->afloat&&!IsEqualGUID(&x->SubFormat,&MY_PCM)) r->abits=0; }
    if((r->sr==48000||r->sr==44100)&&((r->afloat&&r->abits==32)||(!r->afloat&&r->abits==16))&&r->ach>=1&&
       SUCCEEDED(IAudioClient_Initialize(r->ac,AUDCLNT_SHAREMODE_SHARED,AUDCLNT_STREAMFLAGS_LOOPBACK,10000000,0,wf,NULL))&&
       SUCCEEDED(IAudioClient_GetService(r->ac,&MY_IID_IAudioCapture,(void**)&r->cc))) ok=1;
  }
  if(wf) CoTaskMemFree(wf); if(dev) IMMDevice_Release(dev); if(en) IMMDeviceEnumerator_Release(en);
  if(!ok){ if(r->cc){IAudioCaptureClient_Release(r->cc); r->cc=0;} if(r->ac){IAudioClient_Release(r->ac); r->ac=0;} }
  return ok;
}
static IMFMediaType* mk_type(const GUID* major,const GUID* sub){ IMFMediaType* t=0; MFCreateMediaType(&t); IMFMediaType_SetGUID(t,&MF_MT_MAJOR_TYPE,major); IMFMediaType_SetGUID(t,&MF_MT_SUBTYPE,sub); return t; }
static void set_709(IMFMediaType* t){ IMFMediaType_SetUINT32(t,&MY_MF_MT_YUV_MATRIX,1); IMFMediaType_SetUINT32(t,&MY_MF_MT_VIDEO_NOMINAL_RANGE,2); IMFMediaType_SetUINT32(t,&MY_MF_MT_VIDEO_PRIMARIES,2); IMFMediaType_SetUINT32(t,&MY_MF_MT_TRANSFER_FUNCTION,5); }
/* lvl 0: High profile + BT.709 tags + VBR/GOP encoder params; 1: without encoder params; 2: plain; 3: plain software encoder */
static int writer_init(Rec* r,int br,int lvl){
  IMFAttributes* at=0; MFCreateAttributes(&at,2);
  IMFAttributes_SetUINT32(at,&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS,lvl<3);
  IMFAttributes_SetGUID(at,&MY_MF_TRANSCODE_CONTAINERTYPE,&MY_MFTranscodeContainerType_MPEG4);
  HRESULT hr=MFCreateSinkWriterFromURL(r->path,NULL,at,&r->w); IMFAttributes_Release(at);
  if(FAILED(hr)){ r->w=0; return 0; }
  UINT64 fs=((UINT64)r->ow<<32)|(UINT32)r->oh, fr=((UINT64)r->fps<<32)|1, par=((UINT64)1<<32)|1;
  IMFMediaType* o=mk_type(&MFMediaType_Video,&MFVideoFormat_H264);
  IMFMediaType_SetUINT32(o,&MF_MT_AVG_BITRATE,br); IMFMediaType_SetUINT32(o,&MF_MT_INTERLACE_MODE,MFVideoInterlace_Progressive);
  IMFMediaType_SetUINT64(o,&MF_MT_FRAME_SIZE,fs); IMFMediaType_SetUINT64(o,&MF_MT_FRAME_RATE,fr); IMFMediaType_SetUINT64(o,&MF_MT_PIXEL_ASPECT_RATIO,par);
  if(lvl<2){ IMFMediaType_SetUINT32(o,&MY_MF_MT_MPEG2_PROFILE,100); set_709(o); }
  hr=IMFSinkWriter_AddStream(r->w,(IMFMediaType*)o,&r->vs); IMFMediaType_Release(o); if(FAILED(hr)) return 0;
  IMFMediaType* in=mk_type(&MFMediaType_Video,&MFVideoFormat_NV12);
  IMFMediaType_SetUINT32(in,&MF_MT_INTERLACE_MODE,MFVideoInterlace_Progressive);
  IMFMediaType_SetUINT64(in,&MF_MT_FRAME_SIZE,fs); IMFMediaType_SetUINT64(in,&MF_MT_FRAME_RATE,fr); IMFMediaType_SetUINT64(in,&MF_MT_PIXEL_ASPECT_RATIO,par);
  IMFMediaType_SetUINT32(in,&MF_MT_DEFAULT_STRIDE,(UINT32)r->ow); IMFMediaType_SetUINT32(in,&MF_MT_ALL_SAMPLES_INDEPENDENT,TRUE);
  if(lvl<2) set_709(in);
  IMFAttributes* ep=0;
  if(lvl==0){ MFCreateAttributes(&ep,3); IMFAttributes_SetUINT32(ep,&MY_CODECAPI_RCMode,2); /* unconstrained VBR: static screens cost few bits */ IMFAttributes_SetUINT32(ep,&MY_CODECAPI_MeanBR,(UINT32)br); IMFAttributes_SetUINT32(ep,&MY_CODECAPI_GOP,(UINT32)(r->fps*2)); }
  hr=IMFSinkWriter_SetInputMediaType(r->w,r->vs,in,ep); IMFMediaType_Release(in); if(ep) IMFAttributes_Release(ep); if(FAILED(hr)) return 0;
  if(r->cc){
    IMFMediaType* ao=mk_type(&MFMediaType_Audio,&MFAudioFormat_AAC);
    IMFMediaType_SetUINT32(ao,&MF_MT_AUDIO_BITS_PER_SAMPLE,16); IMFMediaType_SetUINT32(ao,&MF_MT_AUDIO_SAMPLES_PER_SECOND,r->sr);
    IMFMediaType_SetUINT32(ao,&MF_MT_AUDIO_NUM_CHANNELS,2); IMFMediaType_SetUINT32(ao,&MF_MT_AUDIO_AVG_BYTES_PER_SECOND,24000);
    IMFMediaType* ai=mk_type(&MFMediaType_Audio,&MFAudioFormat_PCM);
    IMFMediaType_SetUINT32(ai,&MF_MT_AUDIO_BITS_PER_SAMPLE,16); IMFMediaType_SetUINT32(ai,&MF_MT_AUDIO_SAMPLES_PER_SECOND,r->sr);
    IMFMediaType_SetUINT32(ai,&MF_MT_AUDIO_NUM_CHANNELS,2); IMFMediaType_SetUINT32(ai,&MF_MT_AUDIO_BLOCK_ALIGNMENT,4); IMFMediaType_SetUINT32(ai,&MF_MT_AUDIO_AVG_BYTES_PER_SECOND,r->sr*4);
    if(SUCCEEDED(IMFSinkWriter_AddStream(r->w,ao,&r->as))&&SUCCEEDED(IMFSinkWriter_SetInputMediaType(r->w,r->as,ai,NULL))) r->hasAudio=1;
    IMFMediaType_Release(ao); IMFMediaType_Release(ai);
  }
  return SUCCEEDED(IMFSinkWriter_BeginWriting(r->w));
}
static void write_sample(Rec* r,DWORD stream,const BYTE* data,DWORD len,LONGLONG t,LONGLONG dur){
  IMFMediaBuffer* b=0; IMFSample* s=0; BYTE* p=0;
  if(FAILED(MFCreateMemoryBuffer(len,&b))) return;
  if(SUCCEEDED(IMFMediaBuffer_Lock(b,&p,NULL,NULL))){ memcpy(p,data,len); IMFMediaBuffer_Unlock(b); }
  IMFMediaBuffer_SetCurrentLength(b,len);
  if(SUCCEEDED(MFCreateSample(&s))){ IMFSample_AddBuffer(s,b); IMFSample_SetSampleTime(s,t); IMFSample_SetSampleDuration(s,dur);
    EnterCriticalSection(&r->cs); IMFSinkWriter_WriteSample(r->w,stream,s); LeaveCriticalSection(&r->cs); IMFSample_Release(s); }
  IMFMediaBuffer_Release(b);
}
static int write_vbuf(Rec* r,IMFMediaBuffer* b,LONGLONG t,LONGLONG dur){
  IMFSample* s=0; HRESULT hr=E_FAIL;
  if(SUCCEEDED(MFCreateSample(&s))){ IMFSample_AddBuffer(s,b); IMFSample_SetSampleTime(s,t); IMFSample_SetSampleDuration(s,dur);
    EnterCriticalSection(&r->cs); hr=IMFSinkWriter_WriteSample(r->w,r->vs,s); LeaveCriticalSection(&r->cs); IMFSample_Release(s); }
  if(SUCCEEDED(hr)) r->vframes++;
  return SUCCEEDED(hr);
}

/* ---- DXGI desktop duplication ---- */
typedef struct { ID3D11Device* dev; ID3D11DeviceContext* ctx; IDXGIOutputDuplication* dup; ID3D11Texture2D* stage; int w,h, have, dirty; } Dda;
static void dda_free(Dda* d){
  if(d->stage) ID3D11Texture2D_Release(d->stage); if(d->dup) IDXGIOutputDuplication_Release(d->dup);
  if(d->ctx) ID3D11DeviceContext_Release(d->ctx); if(d->dev) ID3D11Device_Release(d->dev); memset(d,0,sizeof *d);
}
static int dda_init(Dda* d,RECT mon){
  memset(d,0,sizeof *d);
  IDXGIFactory1* f=0; if(FAILED(CreateDXGIFactory1(&MY_IID_IDXGIFactory1,(void**)&f))||!f) return 0;
  IDXGIAdapter1* ad=0; IDXGIOutput* out=0; int found=0;
  for(UINT i=0;!found&&IDXGIFactory1_EnumAdapters1(f,i,&ad)!=DXGI_ERROR_NOT_FOUND;i++){
    for(UINT k=0;IDXGIAdapter1_EnumOutputs(ad,k,&out)!=DXGI_ERROR_NOT_FOUND;k++){
      DXGI_OUTPUT_DESC od; memset(&od,0,sizeof od); IDXGIOutput_GetDesc(out,&od);
      if(od.AttachedToDesktop&&od.DesktopCoordinates.left==mon.left&&od.DesktopCoordinates.top==mon.top&&od.DesktopCoordinates.right==mon.right&&od.DesktopCoordinates.bottom==mon.bottom
         &&(od.Rotation==DXGI_MODE_ROTATION_IDENTITY||od.Rotation==DXGI_MODE_ROTATION_UNSPECIFIED)){ found=1; break; }
      IDXGIOutput_Release(out); out=0;
    }
    if(!found){ IDXGIAdapter1_Release(ad); ad=0; }
  }
  IDXGIFactory1_Release(f);
  if(!found) return 0;
  D3D_FEATURE_LEVEL fl[4]={D3D_FEATURE_LEVEL_11_0,D3D_FEATURE_LEVEL_10_1,D3D_FEATURE_LEVEL_10_0,D3D_FEATURE_LEVEL_9_3}, got;
  HRESULT hr=D3D11CreateDevice((IDXGIAdapter*)ad,D3D_DRIVER_TYPE_UNKNOWN,NULL,D3D11_CREATE_DEVICE_BGRA_SUPPORT,fl,4,D3D11_SDK_VERSION,&d->dev,&got,&d->ctx);
  IDXGIAdapter1_Release(ad);
  if(FAILED(hr)||!d->dev){ IDXGIOutput_Release(out); dda_free(d); return 0; }
  IDXGIOutput1* o1=0; hr=IDXGIOutput_QueryInterface(out,&MY_IID_IDXGIOutput1,(void**)&o1); IDXGIOutput_Release(out);
  if(FAILED(hr)||!o1){ dda_free(d); return 0; }
  hr=IDXGIOutput1_DuplicateOutput(o1,(IUnknown*)d->dev,&d->dup); IDXGIOutput1_Release(o1);
  if(FAILED(hr)||!d->dup){ d->dup=0; dda_free(d); return 0; }
  DXGI_OUTDUPL_DESC dd; memset(&dd,0,sizeof dd); IDXGIOutputDuplication_GetDesc(d->dup,&dd);
  d->w=(int)dd.ModeDesc.Width; d->h=(int)dd.ModeDesc.Height;
  if(d->w!=mon.right-mon.left||d->h!=mon.bottom-mon.top){ dda_free(d); return 0; }
  D3D11_TEXTURE2D_DESC td; memset(&td,0,sizeof td); td.Width=d->w; td.Height=d->h; td.MipLevels=1; td.ArraySize=1; td.Format=DXGI_FORMAT_B8G8R8A8_UNORM;
  td.SampleDesc.Count=1; td.Usage=D3D11_USAGE_STAGING; td.CPUAccessFlags=D3D11_CPU_ACCESS_READ;
  if(FAILED(ID3D11Device_CreateTexture2D(d->dev,&td,NULL,&d->stage))||!d->stage){ d->stage=0; dda_free(d); return 0; }
  return 1;
}
/* 1: new desktop image copied into stage, 0: nothing new, -1: duplication lost */
static int dda_grab(Dda* d,UINT timeout){
  DXGI_OUTDUPL_FRAME_INFO fi; IDXGIResource* res=0; memset(&fi,0,sizeof fi);
  HRESULT hr=IDXGIOutputDuplication_AcquireNextFrame(d->dup,timeout,&fi,&res);
  if(hr==DXGI_ERROR_WAIT_TIMEOUT) return 0;
  if(FAILED(hr)) return -1;
  int got=0;
  if(res&&(fi.LastPresentTime.QuadPart!=0||fi.AccumulatedFrames>0||!d->have)){
    ID3D11Texture2D* tex=0;
    if(SUCCEEDED(IDXGIResource_QueryInterface(res,&MY_IID_ID3D11Texture2D,(void**)&tex))&&tex){ ID3D11DeviceContext_CopyResource(d->ctx,(ID3D11Resource*)d->stage,(ID3D11Resource*)tex); ID3D11Texture2D_Release(tex); got=1; d->have=1; d->dirty=1; }
  }
  if(res) IDXGIResource_Release(res);
  IDXGIOutputDuplication_ReleaseFrame(d->dup);
  return got;
}

/* ---- conversion worker pool ---- */
typedef struct { HANDLE go, done, th; Conv* c; int stage, idx, n; volatile LONG quit; } CWk;
static DWORD WINAPI conv_worker(void* p){ CWk* w=p; for(;;){ WaitForSingleObject(w->go,INFINITE); if(w->quit) break; conv_part(w->c,w->stage,w->idx,w->n); SetEvent(w->done); } return 0; }
static void conv_run(Conv* c,CWk* wk,int nw,int stage){
  int n=nw+1;
  for(int i=0;i<nw;i++){ wk[i].c=c; wk[i].stage=stage; wk[i].idx=i+1; wk[i].n=n; SetEvent(wk[i].go); }
  conv_part(c,stage,0,n);
  for(int i=0;i<nw;i++) WaitForSingleObject(wk[i].done,INFINITE);
}
static void conv_frame(Conv* c,CWk* wk,int nw,const BYTE* src,int pitch,BYTE* dst){
  c->src=src; c->sp=pitch; c->dst=dst;
  if(c->f>1) conv_run(c,wk,nw,0);
  conv_run(c,wk,nw,1);
}

/* ---- cursor: rendered once per shape on black & white to recover alpha (+ invert mask for XOR cursors) ---- */
typedef struct { HCURSOR hc; CurImg im; } CurCache;
static void cur_free(CurCache* cc){ free(cc->im.px); free(cc->im.inv); memset(cc,0,sizeof *cc); }
static void cur_make(CurCache* cc,HCURSOR hc,float k){
  cur_free(cc); cc->hc=hc;
  ICONINFO ii; if(!GetIconInfo(hc,&ii)) return;
  BITMAP bm; int bw=32,bh=32;
  if(ii.hbmColor&&GetObject(ii.hbmColor,sizeof bm,&bm)){ bw=bm.bmWidth; bh=bm.bmHeight; }
  else if(ii.hbmMask&&GetObject(ii.hbmMask,sizeof bm,&bm)){ bw=bm.bmWidth; bh=bm.bmHeight/2; }
  int hx=(int)ii.xHotspot, hy=(int)ii.yHotspot;
  if(ii.hbmColor) DeleteObject(ii.hbmColor); if(ii.hbmMask) DeleteObject(ii.hbmMask);
  int w=(int)(bw*k+0.5f), h=(int)(bh*k+0.5f); if(w<4) w=4; if(h<4) h=4; if(w>256) w=256; if(h>256) h=256;
  HDC sdc=GetDC(0); HDC m=CreateCompatibleDC(sdc); ReleaseDC(0,sdc);
  BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=w; bi.bmiHeader.biHeight=-h; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
  void* pb=0; void* pw=0; HBITMAP b1=CreateDIBSection(m,&bi,DIB_RGB_COLORS,&pb,0,0), b2=CreateDIBSection(m,&bi,DIB_RGB_COLORS,&pw,0,0);
  if(b1&&b2&&pb&&pw){
    memset(pb,0,(size_t)w*h*4); memset(pw,255,(size_t)w*h*4);
    HGDIOBJ o=SelectObject(m,b1); DrawIconEx(m,0,0,hc,w,h,0,NULL,DI_NORMAL); GdiFlush();
    SelectObject(m,b2); DrawIconEx(m,0,0,hc,w,h,0,NULL,DI_NORMAL); GdiFlush(); SelectObject(m,o);
    cc->im.px=malloc((size_t)w*h*4); cc->im.inv=calloc((size_t)w*h,1);
    const BYTE* B=pb; const BYTE* W=pw; int any=0;
    for(int i=0;i<w*h;i++){
      int db=(W[i*4+0]-B[i*4+0]), dg=(W[i*4+1]-B[i*4+1]), dr=(W[i*4+2]-B[i*4+2]);
      int a=255-(db+dg+dr)/3; BYTE* q=cc->im.px+i*4;
      if(B[i*4+1]>200&&W[i*4+1]<55){ cc->im.inv[i]=1; q[0]=q[1]=q[2]=q[3]=0; any=1; continue; }
      if(a<=0){ q[0]=q[1]=q[2]=q[3]=0; continue; }
      if(a>255) a=255; any=1;
      q[0]=B[i*4+0]; q[1]=B[i*4+1]; q[2]=B[i*4+2]; q[3]=(BYTE)a;
      if(q[0]>a) q[0]=(BYTE)a; if(q[1]>a) q[1]=(BYTE)a; if(q[2]>a) q[2]=(BYTE)a;
    }
    if(!any){ free(cc->im.px); free(cc->im.inv); cc->im.px=0; cc->im.inv=0; }
    cc->im.w=w; cc->im.h=h; cc->im.hx=(int)(hx*k+0.5f); cc->im.hy=(int)(hy*k+0.5f);
  }
  if(b1) DeleteObject(b1); if(b2) DeleteObject(b2); DeleteDC(m);
}

static DWORD WINAPI video_thread(void* p){
  Rec* r=p; int sw=r->src.right-r->src.left, sh=r->src.bottom-r->src.top;
  SetThreadPriority(GetCurrentThread(),THREAD_PRIORITY_ABOVE_NORMAL);
  Dda dd; int useDda=dda_init(&dd,r->src); r->dda=useDda;
  HDC sdc=0, mdc=0; HBITMAP dib=0; HGDIOBJ old=0; void* gbits=0;
  Conv cv; if(!conv_init(&cv,sw,sh,r->ow,r->oh)){ conv_free(&cv); if(useDda) dda_free(&dd); gRecOn=0; return 0; }
  SYSTEM_INFO si; GetSystemInfo(&si); int nth=(int)si.dwNumberOfProcessors-1; if(nth>4) nth=4; if(nth<1) nth=1; int nw=nth-1;
  CWk wk[4]; memset(wk,0,sizeof wk);
  for(int i=0;i<nw;i++){ wk[i].go=CreateEventW(0,FALSE,FALSE,0); wk[i].done=CreateEventW(0,FALSE,FALSE,0); wk[i].th=CreateThread(0,0,conv_worker,&wk[i],0,0); if(wk[i].th) SetThreadPriority(wk[i].th,THREAD_PRIORITY_ABOVE_NORMAL); else { nw=i; break; } }
  LONGLONG fd=10000000/r->fps; DWORD len=(DWORD)r->ow*r->oh*3/2;
  BYTE* clean=malloc(len); int cleanOk=0;
  IMFMediaBuffer* last=0; int lastCur=0, lastX=0, lastY=0; HCURSOR lastHc=0; int changed=1;
  CurCache cc; memset(&cc,0,sizeof cc); float k=(float)r->ow/sw;
  LONGLONG frame=0; DWORD ddaRetry=GetTickCount();
  timeBeginPeriod(1);
  while(gRecOn&&clean){
    if(gRecPaused){ if(useDda) dda_grab(&dd,10); else Sleep(10); continue; }
    LONGLONG t=rec_time(), want=frame*fd;
    if(t<want){
      LONGLONG ms=(want-t)/10000;
      if(useDda&&ms>=2){ int g=dda_grab(&dd,(UINT)(ms-1)); if(g<0){ dda_free(&dd); useDda=dda_init(&dd,r->src); } }
      else if(ms>=2) Sleep((DWORD)(ms-1)); else Sleep(0);
      continue;
    }
    if(t>want+fd*4){ frame=t/fd; want=frame*fd; } /* far behind (system stall): skip ahead */
    /* 1. desktop image -> clean NV12 (only when it changed) */
    if(!useDda&&r->dda&&GetTickCount()-ddaRetry>2000){ ddaRetry=GetTickCount(); useDda=dda_init(&dd,r->src); }
    if(useDda){
      int g=dda_grab(&dd,0); if(g<0){ dda_free(&dd); useDda=dda_init(&dd,r->src); if(useDda) dda_grab(&dd,50); }
      if(useDda&&dd.have&&dd.dirty){
        D3D11_MAPPED_SUBRESOURCE mp; memset(&mp,0,sizeof mp);
        if(SUCCEEDED(ID3D11DeviceContext_Map(dd.ctx,(ID3D11Resource*)dd.stage,0,D3D11_MAP_READ,0,&mp))&&mp.pData){ conv_frame(&cv,wk,nw,(const BYTE*)mp.pData,(int)mp.RowPitch,clean); ID3D11DeviceContext_Unmap(dd.ctx,(ID3D11Resource*)dd.stage,0); cleanOk=1; changed=1; dd.dirty=0; }
      }
    }
    if(!useDda||!dd.have){
      if(!mdc){ sdc=GetDC(NULL); mdc=CreateCompatibleDC(sdc);
        BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=sw; bi.bmiHeader.biHeight=-sh; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
        dib=CreateDIBSection(mdc,&bi,DIB_RGB_COLORS,&gbits,0,0); old=SelectObject(mdc,dib); }
      if(gbits){ BitBlt(mdc,0,0,sw,sh,sdc,r->src.left,r->src.top,SRCCOPY); GdiFlush(); conv_frame(&cv,wk,nw,(const BYTE*)gbits,sw*4,clean); cleanOk=1; changed=1; }
    }
    if(!cleanOk){ frame++; continue; }
    /* 2. cursor */
    int curOn=0, cx=0, cy=0; HCURSOR hc=0;
    if(optRecCursor){ CURSORINFO ci={sizeof ci}; if(GetCursorInfo(&ci)&&(ci.flags&CURSOR_SHOWING)&&ci.hCursor){ hc=ci.hCursor; if(hc!=cc.hc) cur_make(&cc,hc,k);
        if(cc.im.px){ curOn=1; cx=(int)((ci.ptScreenPos.x-r->src.left)*k+0.5f)-cc.im.hx; cy=(int)((ci.ptScreenPos.y-r->src.top)*k+0.5f)-cc.im.hy; } } }
    /* 3. sample: reuse the previous buffer when nothing changed (static screen costs ~nothing) */
    IMFMediaBuffer* b=0;
    if(!changed&&last&&curOn==lastCur&&(!curOn||(cx==lastX&&cy==lastY&&hc==lastHc))){ b=last; IMFMediaBuffer_AddRef(b); }
    else if(SUCCEEDED(MFCreateMemoryBuffer(len,&b))){ BYTE* q=0; if(SUCCEEDED(IMFMediaBuffer_Lock(b,&q,NULL,NULL))){ memcpy(q,clean,len); if(curOn) nv12_blend(q,r->ow,r->oh,&cc.im,cx,cy); IMFMediaBuffer_Unlock(b); } IMFMediaBuffer_SetCurrentLength(b,len);
      if(last) IMFMediaBuffer_Release(last); last=b; IMFMediaBuffer_AddRef(last); }
    else b=0;
    changed=0; lastCur=curOn; lastX=cx; lastY=cy; lastHc=hc;
    if(b){ write_vbuf(r,b,want,fd); IMFMediaBuffer_Release(b); }
    frame++;
  }
  timeEndPeriod(1);
  for(int i=0;i<nw;i++){ wk[i].quit=1; SetEvent(wk[i].go); }
  for(int i=0;i<nw;i++){ if(wk[i].th){ WaitForSingleObject(wk[i].th,2000); CloseHandle(wk[i].th); } CloseHandle(wk[i].go); CloseHandle(wk[i].done); }
  if(last) IMFMediaBuffer_Release(last);
  cur_free(&cc); free(clean); conv_free(&cv);
  if(mdc){ SelectObject(mdc,old); DeleteObject(dib); DeleteDC(mdc); ReleaseDC(NULL,sdc); }
  if(useDda) dda_free(&dd);
  return 0;
}
static DWORD WINAPI rec_thread(void* p){
  Rec* r=p; CoInitializeEx(NULL,COINIT_MULTITHREADED); MFStartup(MF_VERSION,MFSTARTUP_FULL);
  if(optRecAudio) audio_init(r);
  int ok=0;
  for(int lvl=0;lvl<4&&!ok;lvl++){
    ok=writer_init(r,RQ[gRecQ].br,lvl);
    if(!ok){ if(r->w){ IMFSinkWriter_Release(r->w); r->w=0; } DeleteFileW(r->path); r->hasAudio=0; }
  }
  if(!ok&&r->cc){ /* retry without audio */ IAudioCaptureClient_Release(r->cc); r->cc=0; for(int lvl=0;lvl<4&&!ok;lvl++){ ok=writer_init(r,RQ[gRecQ].br,lvl); if(!ok){ if(r->w){ IMFSinkWriter_Release(r->w); r->w=0; } DeleteFileW(r->path); } } }
  if(!ok){ if(r->w){ IMFSinkWriter_Release(r->w); r->w=0; } DeleteFileW(r->path); gRecOn=0; r->ok=0; if(r->cc){IAudioCaptureClient_Release(r->cc); r->cc=0;} if(r->ac){IAudioClient_Release(r->ac); r->ac=0;} MFShutdown(); CoUninitialize(); InterlockedExchange(&r->done,1); PostMessageW(gW,WM_RECDONE,0,(LPARAM)r); return 0; }
  LARGE_INTEGER q; QueryPerformanceCounter(&q); gRecStartQ=q.QuadPart; gRecPausedTotal=0;
  HANDLE vt=CreateThread(0,0,video_thread,r,0,0);
  if(r->hasAudio) IAudioClient_Start(r->ac);
  UINT64 written=0; short* buf=malloc(r->sr*4*2+16);
  while(gRecOn){
    Sleep(10);
    if(!r->hasAudio) continue;
    UINT32 pk=0; int n=0; int maxn=r->sr;
    while(SUCCEEDED(IAudioCaptureClient_GetNextPacketSize(r->cc,&pk))&&pk>0){
      BYTE* d; UINT32 nf; DWORD fl;
      if(FAILED(IAudioCaptureClient_GetBuffer(r->cc,&d,&nf,&fl,NULL,NULL))) break;
      if(!gRecPaused){ for(UINT32 i=0;i<nf&&n<maxn;i++,n++){ for(int c=0;c<2;c++){ int ch=c<r->ach?c:0; float v;
            if(fl&AUDCLNT_BUFFERFLAGS_SILENT) v=0; else if(r->afloat) v=((float*)d)[i*r->ach+ch]; else v=((short*)d)[i*r->ach+ch]/32768.0f;
            if(v>1)v=1; if(v<-1)v=-1; buf[n*2+c]=(short)(v*32767); } } }
      IAudioCaptureClient_ReleaseBuffer(r->cc,nf);
    }
    if(gRecPaused) continue;
    UINT64 expect=(UINT64)(rec_time()*(double)r->sr/10000000.0);
    if(expect>written+n+r->sr/20){ int g=(int)(expect-written-n-r->sr/50); if(g>maxn) g=maxn; short* z=calloc(g,4); LONGLONG zt=(LONGLONG)(written*10000000.0/r->sr), zd=(LONGLONG)(g*10000000.0/r->sr); write_sample(r,r->as,(BYTE*)z,g*4,zt,zd); free(z); written+=g; }
    if(n>0){ LONGLONG t=(LONGLONG)(written*10000000.0/r->sr), dur=(LONGLONG)(n*10000000.0/r->sr); write_sample(r,r->as,(BYTE*)buf,n*4,t,dur); written+=n; }
  }
  if(vt){ WaitForSingleObject(vt,INFINITE); CloseHandle(vt); }
  if(r->hasAudio) IAudioClient_Stop(r->ac);
  free(buf);
  EnterCriticalSection(&r->cs); r->ok=r->vframes>0&&SUCCEEDED(IMFSinkWriter_Finalize(r->w)); LeaveCriticalSection(&r->cs);
  IMFSinkWriter_Release(r->w); r->w=0;
  if(!r->vframes) DeleteFileW(r->path);
  if(r->cc) IAudioCaptureClient_Release(r->cc); if(r->ac) IAudioClient_Release(r->ac);
  MFShutdown(); CoUninitialize();
  InterlockedExchange(&r->done,1);
  PostMessageW(gW,WM_RECDONE,0,(LPARAM)r); return 0;
}
static void rec_start(void){
  if(gRecOn||gRecBusy) return;
  rec_dir();
  Rec* r=calloc(1,sizeof *r); InitializeCriticalSection(&r->cs);
  MONITORINFO mi={sizeof mi}; POINT c={(LONG)(gMon.left+gMon.right)/2,(LONG)(gMon.top+gMon.bottom)/2}; GetMonitorInfoW(MonitorFromPoint(c,MONITOR_DEFAULTTOPRIMARY),&mi);
  r->src=mi.rcMonitor; int sw=r->src.right-r->src.left, sh=r->src.bottom-r->src.top;
  int th=RQ[gRecQ].h; if(!th||th>sh) th=sh;
  r->oh=th&~1; r->ow=((int)((double)sw*th/sh+0.5))&~3; if(r->ow>sw) r->ow=sw&~3; r->fps=RQ[gRecQ].fps;
  SYSTEMTIME st; GetLocalTime(&st);
  _snwprintf(r->path,MAX_PATH,L"%ls\\NotchVideo_%04d-%02d-%02d_%02d-%02d-%02d.mp4",gRecDir,st.wYear,st.wMonth,st.wDay,st.wHour,st.wMinute,st.wSecond);
  gRec=r; gRecOn=1; gRecPaused=0; gRecBusy=1;
  SetWindowDisplayAffinity(gW,optHideCap?0x11:0);
  ShutdownBlockReasonCreate(gW,UI(24));
  HANDLE h=CreateThread(0,0,rec_thread,r,0,0); if(h) CloseHandle(h);
  toast(UI(25),4);
}
static void rec_pause(void){
  if(!gRecOn) return; LARGE_INTEGER q; QueryPerformanceCounter(&q);
  if(gRecPaused){ gRecPausedTotal+=q.QuadPart-gRecPauseQ; gRecPaused=0; toast(UI(26),4); }
  else { gRecPauseQ=q.QuadPart; gRecPaused=1; toast(UI(27),4); }
}
static void rec_stop(void){ if(!gRecOn) return; if(gRecPaused){ LARGE_INTEGER q; QueryPerformanceCounter(&q); gRecPausedTotal+=q.QuadPart-gRecPauseQ; gRecPaused=0; } gRecOn=0; toast(UI(28),4); }
/* block until the current recording is finalized (exit / shutdown) so the MP4 is always playable */
static void rec_wait_saved(DWORD maxMs){
  DWORD t0=GetTickCount();
  while(gRecBusy&&!(gRec&&gRec->done)&&GetTickCount()-t0<maxMs){ MSG m2; while(PeekMessageW(&m2,0,WM_RECDONE,WM_RECDONE,PM_REMOVE)) DispatchMessageW(&m2); if(gRecBusy) Sleep(20); }
}
/* ---------- calculator ---------- */
static int c_isop(WCHAR c){ return c=='+'||c=='-'||c==0x2212||c==0xD7||c==0xF7||c=='*'||c=='/'; }
typedef struct {const WCHAR* p; int err; int pct;} CP;
static double c_expr(CP* c);
static void c_ws(CP* c){ while(*c->p==' ') c->p++; }
static double c_prim(CP* c){
  c_ws(c);
  if(*c->p=='('){ c->p++; double v=c_expr(c); c_ws(c); if(*c->p==')') c->p++; return v; }
  double v=0; int any=0;
  while(*c->p>='0'&&*c->p<='9'){ v=v*10+(*c->p-'0'); c->p++; any=1; }
  if(*c->p=='.'||*c->p==','){ c->p++; double f=0.1; while(*c->p>='0'&&*c->p<='9'){ v+=(*c->p-'0')*f; f/=10; c->p++; any=1; } }
  if(!any) c->err=1;
  return v;
}
static double c_fact(CP* c){
  c_ws(c);
  if(*c->p=='-'||*c->p==0x2212){ c->p++; return -c_fact(c); }
  if(*c->p=='+'){ c->p++; return c_fact(c); }
  double v=c_prim(c); c_ws(c);
  while(*c->p=='%'){ v/=100; c->p++; c_ws(c); c->pct=1; }
  return v;
}
static double c_term(CP* c){
  c->pct=0; double v=c_fact(c);
  for(;;){ c_ws(c); WCHAR o=*c->p; if(o==0xD7||o=='*'){ c->p++; c->pct=0; v*=c_fact(c); c->pct=0; } else if(o==0xF7||o=='/'){ c->p++; c->pct=0; double d=c_fact(c); c->pct=0; if(d==0) c->err=2; else v/=d; } else break; }
  return v;
}
static double c_expr(CP* c){
  double v=c_term(c);
  for(;;){ c_ws(c); WCHAR o=*c->p; if(o=='+'){ c->p++; double t=c_term(c); v+=c->pct?v*t:t; } else if(o=='-'||o==0x2212){ c->p++; double t=c_term(c); v-=c->pct?v*t:t; } else break; }
  return v;
}
static int calc_eval(const WCHAR* s,double* out){
  WCHAR tmp[128]; int n=wl(s); if(n>127) n=127; memcpy(tmp,s,n*2); tmp[n]=0;
  while(n>0&&(c_isop(tmp[n-1])||tmp[n-1]=='(')) tmp[--n]=0;
  if(!n) return 0;
  int open=0; for(int i=0;i<n;i++){ if(tmp[i]=='(') open++; else if(tmp[i]==')') open--; }
  while(open-->0&&n<126){ tmp[n++]=')'; tmp[n]=0; }
  CP c={tmp,0,0}; double v=c_expr(&c); c_ws(&c);
  if(c.err||*c.p) return c.err==2?-1:0;
  if(isnan(v)||isinf(v)) return -1;
  *out=v; return 1;
}
static void calc_fmt(double v,WCHAR* o,int n){
  if(fabs(v)<1e15&&fabs(v-(double)(long long)v)<1e-9){ long long iv=(long long)v; WCHAR raw[40]; _snwprintf(raw,40,L"%lld",iv<0?-iv:iv);
    int L=wl(raw),k=0; if(iv<0) o[k++]='-'; for(int i=0;i<L&&k<n-2;i++){ if(i&&(L-i)%3==0) o[k++]=0xA0; o[k++]=raw[i]; } o[k]=0; return; }
  WCHAR b[64]; _snwprintf(b,64,L"%.10g",v); for(WCHAR* p=b;*p;p++) if(*p=='.') *p=','; wcsncpy(o,b,n); o[n-1]=0;
}
static void calc_press(WCHAR k){
  int n=gCalcN;
  if(k=='C'){ gCalcN=0; gCalc[0]=0; gCalcJust=0; return; }
  if(k==8){ if(gCalcJust){ gCalcN=0; } else if(n) gCalcN--; gCalc[gCalcN]=0; gCalcJust=0; return; }
  if(k=='='){ double v; if(gCalcN&&calc_eval(gCalc,&v)==1){ WCHAR r[64]; calc_fmt(v,r,64);
      if(gNCalcHist==6){ memmove(gCalcHist[0],gCalcHist[1],5*128*2); gNCalcHist--; }
      _snwprintf(gCalcHist[gNCalcHist++],128,L"%ls = %ls",gCalc,r);
      int j=0; for(WCHAR* p=r;*p&&j<120;p++) if(*p!=0xA0) gCalc[j++]=*p; gCalc[j]=0; gCalcN=j; gCalcJust=1; } return; }
  if(k==0xB1){ int i=n; while(i>0&&((gCalc[i-1]>='0'&&gCalc[i-1]<='9')||gCalc[i-1]==','||gCalc[i-1]=='.')) i--;
    if(i>0&&(gCalc[i-1]=='-'||gCalc[i-1]==0x2212)&&(i==1||c_isop(gCalc[i-2])||gCalc[i-2]=='(')){ memmove(gCalc+i-1,gCalc+i,(n-i+1)*2); gCalcN--; }
    else if(n<120){ memmove(gCalc+i+1,gCalc+i,(n-i+1)*2); gCalc[i]='-'; gCalcN++; }
    gCalcJust=0; return; }
  if(k=='*') k=0xD7; if(k=='/') k=0xF7; if(k=='-') k=0x2212; if(k=='.') k=',';
  int isnum=(k>='0'&&k<='9')||k==','||k=='(';
  if(gCalcJust&&isnum){ gCalcN=0; n=0; }
  gCalcJust=0;
  if(c_isop(k)){ if(!n&&k!=0x2212) return; if(n&&c_isop(gCalc[n-1])){ gCalc[n-1]=k; return; } }
  if(k==','){ int i=n; while(i>0&&gCalc[i-1]>='0'&&gCalc[i-1]<='9') i--; if(i>0&&gCalc[i-1]==',') return; if(i==n){ if(n<120){gCalc[gCalcN++]='0';} } }
  if(gCalcN<120){ gCalc[gCalcN++]=k; gCalc[gCalcN]=0; }
}
/* ---------- geometry ---------- */
static int orient(void){ return gDragging?gDockPrev:gDock; }
static int live_music(void){ return gPlaying&&gTrack[0]; }
/* paused: player still open with a known track -> island stays compact, hover reveals controls */
static int paused_music(void){ return !gPlaying&&gTrack[0]&&(gSpot||gDemo||gMediaAvailable)&&!gRecOn; }
static void collapsed_dims(int d,float* w,float* h){
  float hv=spHover.x; int big=gRecOn||live_music();
  int mus=live_music()&&!gRecOn, pz=paused_music(); float ext=(mus||pz)?spHover.x:0;
  if(pz){ if(d==0){ *w=168+14*hv+270*ext; *h=36+4*hv+14*ext; } else { *w=38+4*hv+8*ext; *h=150+14*hv+210*ext; } }
  else if(d==0){ *w=(big?318:168)+14*hv+(mus?120*ext:0); *h=36+4*hv+(mus?14*ext:0); } else { *w=38+4*hv+(mus?8*ext:0); *h=(big?210:150)+14*hv+(mus?150*ext:0); }
  if(gToastOn&&!gOpen&&!gDragging){ if(d==0){ if(*w<420)*w=420; *h=50; } else { *w=330; *h=60; } }
}
static void shape_rect(int d,float w,float h,float* x,float* y){
  float off=gIslandMode?10.0f:8*spDrag.x; /* floating island keeps a gap from the edge */
  if(d==0){*x=(WW-w)/2;*y=off;} else if(d==1){*x=off;*y=(WH-h)/2;} else {*x=WW-w-off;*y=(WH-h)/2;}
}
static GpPath* notch_path(int d,float x,float y,float w,float h,float r,float e){
  if(gIslandMode) return rr_path(x,y,w,h,r);
  float L,D,a0; if(d==0){L=w;D=h;a0=x;} else {L=h;D=w;a0=y;}
  if(r>D/2)r=D/2; if(r>L/2)r=L/2; float a1=a0+L;
  GpPath* p; GdipCreatePath(FillModeAlternate,&p);
  GdipAddPathArc(p,a0-2*e,0,2*e,2*e,270,90);
  GdipAddPathLine(p,a0,e,a0,D-r);
  GdipAddPathArc(p,a0,D-2*r,2*r,2*r,180,-90);
  GdipAddPathLine(p,a0+r,D,a1-r,D);
  GdipAddPathArc(p,a1-2*r,D-2*r,2*r,2*r,90,-90);
  GdipAddPathLine(p,a1,D-r,a1,e);
  GdipAddPathArc(p,a1,0,2*e,2*e,180,90);
  GdipClosePathFigure(p);
  if(d){ GpMatrix* m; if(d==1) GdipCreateMatrix2(0,1,1,0,0,0,&m); else GdipCreateMatrix2(0,1,-1,0,WW,0,&m); GdipTransformPath(p,m); GdipDeleteMatrix(m); }
  return p;
}
static void dock_pos(int d,float along,int open,float* ox,float* oy){
  RECT m=gMon; float lim;
  if(d==0){ lim=open?PW/2.0f:170*S; float a=clampf(along,m.left+lim,m.right-lim); *ox=a-PW/2.0f; *oy=(float)m.top; }
  else { lim=open?PH/2.0f:150*S; float a=clampf(along,m.top+lim,m.bottom-lim); *oy=a-PH/2.0f; *ox=d==1?(float)m.left:(float)(m.right-PW); }
}
static void upd_win_target(void){ float x,y; dock_pos(gDock,gAlong,gOpen,&x,&y); spWX.t=x; spWY.t=y; }

/* ---------- collapsed / toast ---------- */
static void cover(float x,float y,float s,float r){
  if(gArt){ image_rr(gArt,x,y,s,s,r); return; }
  unsigned hsh=2166136261u; for(const WCHAR* p=gTrack;*p;p++){ hsh^=*p; hsh*=16777619u; }
  static const ARGB PAL[6][2]={{0xFFFF375F,0xFF7D2AE8},{0xFF0A84FF,0xFF5E5CE6},{0xFFFF9F0A,0xFFFF375F},{0xFF30D158,0xFF0A84FF},{0xFFBF5AF2,0xFFFF375F},{0xFF64D2FF,0xFF5E5CE6}};
  int k=gTrack[0]?(int)(hsh%6):-1;
  if(k<0){ fill_rr(x,y,s,s,r,C_CARD3); ic_note(x+s/2,y+s/2,s*0.5f,C_TXT2); return; }
  GpPath* pp=rr_path(x,y,s,s,r); GpPointF a={x,y},b2={x+s,y+s}; GpLineGradient* lg; GdipCreateLineBrush(&a,&b2,AC(PAL[k][0]),AC(PAL[k][1]),WrapModeTile,&lg); GdipFillPath(G,(GpBrush*)lg,pp); GdipDeleteBrush((GpBrush*)lg); GdipDeletePath(pp);
  ic_note(x+s/2,y+s/2,s*0.52f,0xEEFFFFFF);
}
static void rec_time_str(WCHAR* b){ DWORD s=rec_secs(); if(s>=3600) _snwprintf(b,16,L"%u:%02u:%02u",s/3600,(s/60)%60,s%60); else _snwprintf(b,16,L"%02u:%02u",s/60,s%60); }
static void draw_collapsed(int d,float x,float y,float w,float h){
  SYSTEMTIME st; GetLocalTime(&st); WCHAR b[64];
  float blink=(float)(0.55+0.45*sin(GetTickCount()/260.0));
  if(w>=h){
    if(w<120) return;
    float cy=y+h/2;
    if(gRecOn){
      circle(x+22,cy,5,gRecPaused?C_ORANGE:lerpc(0x60FF453A,C_RED,blink));
      rec_time_str(b); txt(b,x+34,y,90,h,13.5f,1,C_TXT,0,1,1);
      if(w>260){ txt(gRecPaused?UI(29):UI(3),x+110,y,90,h,12,0,C_TXT2,0,1,1);
        float bx=x+w-58; int h1=reg(ID_REC_PAUSE,bx-13,cy-13,26,26); circle(bx,cy,13,h1?C_CARD3:C_CARD2);
        if(gRecPaused) ic_play(bx+1,cy,9,C_TXT); else ic_pause(bx,cy,9,C_TXT);
        float sx=x+w-26; int h2=reg(ID_REC_STOP,sx-13,cy-13,26,26); circle(sx,cy,13,h2?0xFFFF6961:C_RED); ic_stop(sx,cy,8,C_TXT); }
    } else if(live_music()||paused_music()){
      float ex=c01(spHover.x); int pz=!live_music(); float cs=pz?20+10*ex:24+6*ex;
      { float a0=gA; if(pz) gA=a0*(0.82f+0.18f*ex); cover(x+10,y+(h-cs)/2,cs,5+3*ex); gA=a0; }
      if(pz&&!(ex>0.5f&&w>360)){
        float a0=gA; gA=a0*c01(1-ex*1.6f);
        _snwprintf(b,64,L"%02d:%02d",st.wHour,st.wMinute); txt(b,x,y,w,h,13.5f,1,C_TXT,1,1,1);
        fill_rr(x+w-25,cy-5.5f,3,11,1.5f,C_TXT2); fill_rr(x+w-19,cy-5.5f,3,11,1.5f,C_TXT2);
        gA=a0;
      } else if(ex>0.5f&&w>360){
        float bx=x+w-188; float a0=gA; gA=a0*c01((ex-0.5f)*2);
        int h0=reg(ID_M_PREV,bx-14,cy-14,28,28); if(h0) circle(bx,cy,14,C_CARD2); ic_skip(bx,cy,11,C_TXT,0);
        int h1=reg(ID_M_PLAY,bx+18,cy-15,30,30); circle(bx+33,cy,15,h1?0xFFE5E5EA:0xFFFFFFFF); if(gPlaying) ic_pause(bx+33,cy,10,0xFF000000); else ic_play(bx+34,cy,11,0xFF000000);
        int h2=reg(ID_M_NEXT,bx+52,cy-14,28,28); if(h2) circle(bx+66,cy,14,C_CARD2); ic_skip(bx+66,cy,11,C_TXT,1);
        int hm=reg(ID_VOL_MUTE,bx+86,cy-12,22,24); (void)hm; if(gMute) ic_speaker_mute(bx+96,cy,12,C_TXT2); else ic_speaker(bx+96,cy,12,C_TXT2);
        draw_slider(ID_VOL_ISL,bx+112,cy,52,gVol<0?0.5f:(gMute?0:gVol),0);
        txt(gTrack,x+18+cs,y,w-(18+cs)-196,h,12,1,C_TXT,0,1,1);
        gA=a0;
      } else {
        if(w>240) txt(gTrack,x+44,y,w-44-56,h,12,1,C_TXT2,0,1,1);
        eq_bars(x+w-28,cy,5,3,2.5f,15,lerpc(gAcc,0xFFFFFFFF,0.3f),0);
      }
    } else if(now()<gVolShowUntil){
      if(gMute) ic_speaker_mute(x+24,cy,13,C_TXT); else ic_speaker(x+24,cy,13,C_TXT);
      float v=gMute?0:(gVol<0?0:gVol); fill_rr(x+42,cy-2.5f,w-84,5,2.5f,0x40FFFFFF); fill_rr(x+42,cy-2.5f,(w-84)*v,5,2.5f,0xFFFFFFFF);
      _snwprintf(b,64,L"%d",(int)(v*100+0.5f)); txt(b,x+w-40,y,32,h,11.5f,1,C_TXT2,2,1,1);
    } else {
      _snwprintf(b,64,L"%02d:%02d",st.wHour,st.wMinute); txt(b,x,y,w,h,13.5f,1,C_TXT,1,1,1);
    }
  } else {
    if(h<110) return;
    float cx=x+w/2;
    if(gRecOn){
      circle(cx,y+20,5,gRecPaused?C_ORANGE:lerpc(0x60FF453A,C_RED,blink));
      DWORD s=rec_secs(); _snwprintf(b,64,L"%02u",s/60); txt(b,x,y+32,w,18,12.5f,1,C_TXT,1,1,1); _snwprintf(b,64,L"%02u",s%60); txt(b,x,y+49,w,18,12.5f,1,C_TXT,1,1,1);
      float by=y+h-60; int h1=reg(ID_REC_PAUSE,cx-13,by-13,26,26); circle(cx,by,13,h1?C_CARD3:C_CARD2); if(gRecPaused) ic_play(cx+1,by,9,C_TXT); else ic_pause(cx,by,9,C_TXT);
      float sy=y+h-28; int h2=reg(ID_REC_STOP,cx-13,sy-13,26,26); circle(cx,sy,13,h2?0xFFFF6961:C_RED); ic_stop(cx,sy,8,C_TXT);
    } else if(live_music()||paused_music()){
      float ex=c01(spHover.x); int pz=!live_music();
      { float a0=gA; if(pz) gA=a0*(0.82f+0.18f*ex); float cs=pz?20+8*ex:24+4*ex; cover(cx-cs/2,y+10,cs,5+3*ex); gA=a0; }
      if(pz&&!(ex>0.5f&&h>250)){
        float a0=gA; gA=a0*c01(1-ex*1.6f);
        _snwprintf(b,64,L"%02d",st.wHour); txt(b,x,y+h/2-12,w,18,13,1,C_TXT,1,1,1);
        _snwprintf(b,64,L"%02d",st.wMinute); txt(b,x,y+h/2+8,w,18,13,1,C_TXT2,1,1,1);
        fill_rr(cx-4.5f,y+h-24,3,11,1.5f,C_TXT2); fill_rr(cx+1.5f,y+h-24,3,11,1.5f,C_TXT2);
        gA=a0;
      } else if(ex>0.5f&&h>250){
        float a0=gA; gA=a0*c01((ex-0.5f)*2); float by=y+52;
        int h0=reg(ID_M_PREV,cx-14,by-14,28,28); if(h0) circle(cx,by,14,C_CARD2); ic_skip(cx,by,11,C_TXT,0);
        int h1=reg(ID_M_PLAY,cx-15,by+18,30,30); circle(cx,by+33,15,h1?0xFFE5E5EA:0xFFFFFFFF); if(gPlaying) ic_pause(cx,by+33,10,0xFF000000); else ic_play(cx+1,by+33,11,0xFF000000);
        int h2=reg(ID_M_NEXT,cx-14,by+52,28,28); if(h2) circle(cx,by+66,14,C_CARD2); ic_skip(cx,by+66,11,C_TXT,1);
        draw_slider(ID_VOL_ISL,cx,by+92,h-(by+92-y)-60,gVol<0?0.5f:(gMute?0:gVol),1);
        int hm=reg(ID_VOL_MUTE,cx-12,y+h-50,24,22); (void)hm; if(gMute) ic_speaker_mute(cx,y+h-39,12,C_TXT2); else ic_speaker(cx,y+h-39,12,C_TXT2);
        _snwprintf(b,64,L"%02d:%02d",st.wHour,st.wMinute); txt(b,x-4,y+h-26,w+8,16,11,1,C_TXT2,1,1,1);
        gA=a0;
      } else {
        eq_bars(cx,y+h/2+10,5,3,2.5f,16,lerpc(gAcc,0xFFFFFFFF,0.3f),1);
        _snwprintf(b,64,L"%02d",st.wHour); txt(b,x,y+h-46,w,16,12,1,C_TXT2,1,1,1); _snwprintf(b,64,L"%02d",st.wMinute); txt(b,x,y+h-30,w,16,12,1,C_TXT2,1,1,1);
      }
    } else {
      _snwprintf(b,64,L"%02d",st.wHour); txt(b,x,y+h/2-19,w,18,13,1,C_TXT,1,1,1);
      _snwprintf(b,64,L"%02d",st.wMinute); txt(b,x,y+h/2+1,w,18,13,1,C_TXT2,1,1,1);
    }
  }
}
static void face_glyph(float cx,float cy){
  float t=(float)(now()-gFaceT0)/1000.f; ARGB c=0xFFFFFFFF;
  if(t<0.9f){ float s=13*(1.0f+0.05f*sinf(t*13.f)), k=s*0.42f;
    line(cx-s,cy-s+k,cx-s,cy-s,c,2.2f); line(cx-s,cy-s,cx-s+k,cy-s,c,2.2f); line(cx+s-k,cy-s,cx+s,cy-s,c,2.2f); line(cx+s,cy-s,cx+s,cy-s+k,c,2.2f);
    line(cx-s,cy+s-k,cx-s,cy+s,c,2.2f); line(cx-s,cy+s,cx-s+k,cy+s,c,2.2f); line(cx+s-k,cy+s,cx+s,cy+s,c,2.2f); line(cx+s,cy+s-k,cx+s,cy+s,c,2.2f);
    line(cx-s*0.38f,cy-s*0.34f,cx-s*0.38f,cy-s*0.12f,c,2.2f); line(cx+s*0.38f,cy-s*0.34f,cx+s*0.38f,cy-s*0.12f,c,2.2f);
    line(cx+s*0.04f,cy-s*0.3f,cx+s*0.04f,cy+s*0.12f,c,2.0f); line(cx+s*0.04f,cy+s*0.12f,cx-s*0.1f,cy+s*0.12f,c,2.0f);
    { GpPen* p; GdipCreatePen1(AC(c),2.2f,UnitPixel,&p); GdipSetPenStartCap(p,LineCapRound); GdipSetPenEndCap(p,LineCapRound); GdipDrawArc(G,p,cx-s*0.42f,cy-s*0.15f,s*0.84f,s*0.55f,30,120); GdipDeletePen(p); }
    float sy=cy-s+fmodf(t*2.2f,1.f)*2*s; fill_rr(cx-s*0.85f,sy-1,s*1.7f,2,1,0x9930D158);
  } else { float u=c01((t-0.9f)/0.22f); u=1-(1-u)*(1-u); circle(cx,cy,15*(0.55f+0.45f*u),lerpc(0x0030D158,C_GREEN,u)); float sa=gA; gA*=u; ic_check(cx,cy,13,C_TXT); gA=sa; }
}
static void draw_toast_content(float x,float y,float w,float h){
  if(w<200||!gToastText) return;
  float cx=x+31,cy=y+h/2;
  if(gToastKind==1){ cover(cx-15,cy-15,30,8); }
  else if(gToastKind==3){ circle(cx,cy,15,C_RED); txt(L"!",cx-10,cy-11,20,22,15,1,C_TXT,1,1,1); }
  else if(gToastKind==4){ circle(cx,cy,15,C_CARD2); circle(cx,cy,6,gRecPaused?C_ORANGE:C_RED); }
  else if(gToastKind==5){ face_glyph(cx,cy); }
  else { circle(cx,cy,15,C_CARD2); ic_check(cx,cy,13,C_GREEN); }
  txt(gToastText,x+56,y,w-72,h,13,1,C_TXT,0,1,1);
}

/* ---------- panel ---------- */
static const WCHAR* WDAY[7]={L"Воскресенье",L"Понедельник",L"Вторник",L"Среда",L"Четверг",L"Пятница",L"Суббота"};
static const WCHAR* MON[12]={L"января",L"февраля",L"марта",L"апреля",L"мая",L"июня",L"июля",L"августа",L"сентября",L"октября",L"ноября",L"декабря"};
static void draw_header(void){
  SYSTEMTIME st; GetLocalTime(&st); WCHAR b[96];
  _snwprintf(b,96,L"%02d:%02d",st.wHour,st.wMinute); txt(b,24,10,160,40,32,1,C_TXT,0,1,1);
  ai_header_icons(24+txt_w(b,32,1)+14,17);
  _snwprintf(b,96,L"%ls, %d %ls",ui_lookup(WDAY[st.wDayOfWeek]),st.wDay,ui_lookup(MON[st.wMonth-1])); txt(b,25,47,170,18,12,0,C_TXT2,0,1,1);
  float mx=196,my=10,mw=500,mh=58;
  fill_rr(mx,my,mw,mh,18,C_CARD);
  if(gArt){ GraphicsState as; save_g(&as); GpPath* pp=rr_path(mx,my,mw,mh,18); GdipSetClipPath(G,pp,CombineModeIntersect); GdipDeletePath(pp);
    { GpImageAttributes* ia=0; ColorMatrix cm={{{1,0,0,0,0},{0,1,0,0,0},{0,0,1,0,0},{0,0,0,0.30f*gA,0},{0,0,0,0,1}}}; GdipCreateImageAttributes(&ia); if(ia) GdipSetImageAttributesColorMatrix(ia,ColorAdjustTypeDefault,TRUE,&cm,NULL,ColorMatrixFlagsDefault);
      GdipSetInterpolationMode(G,InterpolationModeBilinear); GdipDrawImageRectRect(G,(GpImage*)gArt,mx+mw*0.35f,my-mw*0.3f,mw*0.65f,mw*0.65f,0,0,300,300,UnitPixel,ia,NULL,NULL); if(ia) GdipDisposeImageAttributes(ia); }
    rest_g(as);
    fill_grad_rr(mx,my,mw,mh,18,0xF2141419,0x8C141419); }
  stroke_rr(mx+0.5f,my+0.5f,mw-1,mh-1,18,0x14FFFFFF,1);
  cover(mx+7,my+7,44,11);
  const WCHAR* t1=gTrack[0]?gTrack:UI(49);
  const WCHAR* t2=gArtist[0]?gArtist:(gSpot?L"Spotify":UI(50));
  txt(t1,mx+63,my+10,300,20,14,1,C_TXT,0,1,1);
  txt(t2,mx+63,my+30,300,18,12,0,C_TXT2,0,1,1);
  if(gSpot&&gTrack[0]&&!gPlaying) txt(UI(51),mx+63,my+30,300,18,12,0,C_TXT2,2,1,1);
  if(gMediaDurMs>0&&gMediaPosMs>=0){ double pos=gMediaPosMs+(gPlaying?(double)(now()-gMediaPosTick):0); float f=c01((float)(pos/gMediaDurMs)); if(gPlaying) gSysAnim=gSysAnim||0;
    fill_rr(mx+63,my+50,290,2.5f,1.25f,0x2EFFFFFF); fill_grad_rr(mx+63,my+50,290*f,2.5f,1.25f,gAcc,gAcc2); }
  float cy=my+mh/2;
  reg(ID_M_PREV,mx+374,cy-17,34,34); if(hv(ID_M_PREV)>0.01f) circle(mx+391,cy,17,(C_CARD3&0xFFFFFF)|((ARGB)(hv(ID_M_PREV)*255)<<24)); ic_skip(mx+391,cy,14,C_TXT,0);
  reg(ID_M_PLAY,mx+414,cy-19,38,38); { float t=hv(ID_M_PLAY); circle(mx+433,cy,19+t,lerpc(gAcc,0xFFFFFFFF,0.12f*t)); }
  if(gPlaying) ic_pause(mx+433,cy,13,acc_ink()); else ic_play(mx+435,cy,14,acc_ink());
  reg(ID_M_NEXT,mx+458,cy-17,34,34); if(hv(ID_M_NEXT)>0.01f) circle(mx+475,cy,17,(C_CARD3&0xFFFFFF)|((ARGB)(hv(ID_M_NEXT)*255)<<24)); ic_skip(mx+475,cy,14,C_TXT,1);
}
/* line icons for the tab bar, drawn live so they stay crisp at any DPI */
static void tab_glyph(int i,float cx,float cy,ARGB c){
  switch(i){
    case T_TR: ring(cx,cy,6.5f,c,1.5f); line(cx-6.5f,cy,cx+6.5f,cy,c,1.2f); { GpPen* p=0; GdipCreatePen1(AC(c),1.2f,UnitPixel,&p); if(p){ GdipDrawEllipse(G,p,cx-3,cy-6.5f,6,13); GdipDeletePen(p); } } break;
    case T_WIN: stroke_rr(cx-7,cy-6,6,5.5f,1.5f,c,1.4f); stroke_rr(cx+1,cy-6,6,5.5f,1.5f,c,1.4f); stroke_rr(cx-7,cy+0.5f,6,5.5f,1.5f,c,1.4f); stroke_rr(cx+1,cy+0.5f,6,5.5f,1.5f,c,1.4f); break;
    case T_CLIP: stroke_rr(cx-5.5f,cy-5.5f,11,13,2.5f,c,1.5f); fill_rr(cx-3,cy-7.5f,6,3.5f,1.5f,c); line(cx-2.5f,cy+0.5f,cx+2.5f,cy+0.5f,c,1.3f); line(cx-2.5f,cy+3.5f,cx+1.5f,cy+3.5f,c,1.3f); break;
    case T_REC: ring(cx,cy,6.5f,c,1.5f); circle(cx,cy,3.2f,0xFFFF453A); break;
    case T_CALC: stroke_rr(cx-5.5f,cy-7,11,14,2.5f,c,1.5f); fill_rr(cx-3.5f,cy-5,7,3,1,c); for(int k=0;k<2;k++) for(int m=0;m<2;m++) circle(cx-2+m*4,cy+1.2f+k*3.2f,0.9f,c); break;
    case T_NOTE: stroke_rr(cx-5.5f,cy-7,11,14,2.5f,c,1.5f); line(cx-2.5f,cy-3,cx+2.5f,cy-3,c,1.3f); line(cx-2.5f,cy,cx+2.5f,cy,c,1.3f); line(cx-2.5f,cy+3,cx+1,cy+3,c,1.3f); break;
    case T_SRCH: ic_search(cx,cy,15,c); break;
    case T_SYS: ring(cx,cy,2.6f,c,1.4f); for(int k=0;k<8;k++){ float an=k*0.785398f; line(cx+cosf(an)*4.8f,cy+sinf(an)*4.8f,cx+cosf(an)*7,cy+sinf(an)*7,c,2); } ring(cx,cy,5.2f,c,1.4f); break;
    case T_WALL: stroke_rr(cx-7,cy-5.5f,14,11,2.5f,c,1.5f); { GpPointF m[3]={{cx-5,cy+4},{cx-1,cy-1},{cx+3,cy+4}}; poly(m,3,c); } circle(cx+3.5f,cy-2,1.4f,c); break;
    case T_SET: line(cx-6.5f,cy-3.5f,cx+6.5f,cy-3.5f,c,1.4f); line(cx-6.5f,cy+3.5f,cx+6.5f,cy+3.5f,c,1.4f); circle(cx+2.5f,cy-3.5f,2.3f,c); circle(cx-2.5f,cy+3.5f,2.3f,c); break;
  }
}
static int gTabTip=-1; static float gTabTipX;
static void draw_tabs(void){
  fill_rr(20,76,680,44,22,C_CARD); stroke_rr(20.5f,76.5f,679,43,22,0x10FFFFFF,1);
  float wd[NT], tot=0, sel[NT]; const WCHAR* lb[NT];
  for(int i=0;i<NT;i++){ sel[i]=gAiOpen?0:c01(1-fabsf(spTabX.x-i)); lb[i]=ui_lookup(TABS[i]); float lw=txt_w(lb[i],12,1); if(lw>110) lw=110; wd[i]=48+(lw+12)*sel[i]; tot+=wd[i]+4; }
  float x=20+(680-tot+4)/2; gTabTip=-1;
  for(int i=0;i<NT;i++){ float w=wd[i]; reg(ID_TAB0+i,x,80,w,36); float t=hv(ID_TAB0+i), s=sel[i];
    if(s>0.02f){ ARGB a1=acc_a((BYTE)(0x5C*s)), a2=(gAcc2&0xFFFFFF)|((ARGB)(0x5C*s)<<24); fill_grad_rr(x,80,w,36,18,a1,a2); stroke_rr(x+0.5f,80.5f,w-1,35,18,acc_a((BYTE)(0x9C*s)),1); }
    else if(t>0.01f) fill_rr(x,80,w,36,18,(C_CARD2&0xFFFFFF)|((ARGB)(t*200)<<24));
    ARGB col=lerpc(lerpc(C_TXT3,C_TXT2,t),C_TXT,s);
    tab_glyph(i,x+24,98-1.5f*t*(1-s),col);
    if(s>0.05f){ float sa=gA; gA*=c01((s-0.3f)/0.7f); txt(lb[i],x+42,80,w-48,36,12,1,C_TXT,0,1,1); gA=sa; }
    if(t>0.5f&&s<0.5f){ gTabTip=i; gTabTipX=x+w/2; }
    x+=w+4; }
}
/* label bubble for the hovered tab (drawn above the tab content) */
static void tabs_tip(void){ if(gTabTip<0) return; const WCHAR* l=ui_lookup(TABS[gTabTip]); float w=txt_w(l,11.5f,1)+20, x=gTabTipX-w/2; if(x<24) x=24; if(x+w>696) x=696-w;
  float a=c01(hv(ID_TAB0+gTabTip)*2-1); float sa=gA; gA*=a; fill_rr(x,122,w,24,12,C_CARD3); stroke_rr(x+0.5f,122.5f,w-1,23,12,0x22FFFFFF,1); txt(l,x,122,w,24,11.5f,1,C_TXT,1,1,1); gA=sa; }
static void shimmer(float x,float y,float w){
  float t=(float)fmod(GetTickCount()/1000.0,1.0);
  for(int i=0;i<4;i++){ float lw=w*(i==3?0.55f:0.94f); float ly=y+i*24; fill_rr(x,ly,lw,11,5.5f,C_CARD2);
    GraphicsState st; save_g(&st); clip_rect(x,ly,lw,11); float sx=x-140+(w+280)*t;
    GpPointF a={sx,0},b2={sx+140,0}; GpLineGradient* lg; GdipCreateLineBrush(&a,&b2,AC(0x00FFFFFF),AC(0x00FFFFFF),WrapModeTile,&lg);
    ARGB cols[3]={AC(0x00FFFFFF),AC(0x22FFFFFF),AC(0x00FFFFFF)}; REAL pos[3]={0,0.5f,1}; GdipSetLinePresetBlend(lg,cols,pos,3);
    GdipFillRectangle(G,(GpBrush*)lg,sx,ly,140,11); GdipDeleteBrush((GpBrush*)lg); rest_g(st); }
}
static void tab_tr(void){
  /* quick row: the usual languages (+ the chosen one), the rest under "More" */
  { static const int FAV[8]={0,1,2,3,4,5,6,11}; float x=24; int inFav=0;
    for(int k=0;k<8;k++){ int i=FAV[k]; float w=i==0?54:44; chip(ID_LANG0+i,x,124,w,26,ui_lookup(LANGN[i]),gLang==i&&!gLangGrid); x+=w+4; if(i==gLang) inFav=1; }
    if(!inFav){ chip(ID_LANG0+gLang,x,124,44,26,LANGN[gLang],!gLangGrid); x+=48; }
    chip(ID_LANG_MORE,x,124,96,26,gLangGrid?WL("Close","Закрыть","关闭"):WL("More…","Ещё…","更多…"),gLangGrid); }
  if(gLangGrid){ /* the full list over the translator */
    fill_rr(24,158,672,268,18,C_CARD); stroke_rr(24.5f,158.5f,671,267,18,0x14FFFFFF,1);
    for(int i=1;i<NLANG;i++){ int k=i-1; float x=34+(k%6)*110.5f, y=168+(k/6)*36.5f, w=104, h=32; int id=ID_LANG0+i; reg(id,x,y,w,h); float t=hv(id); int sel=gLang==i;
      fill_rr(x,y,w,h,10,sel?lerpc(C_CARD2,gAcc,0.35f):lerpc(C_CARD,C_CARD2,t)); if(sel) stroke_rr(x+0.5f,y+0.5f,w-1,h-1,10,acc_a(0xC0),1);
      txt(LANGN[i],x+8,y,26,h,10.5f,1,sel?C_TXT:C_TXT3,0,1,1);
      int st=!wcscmp(LANGN[i],L"ZH")?5:!wcscmp(LANGN[i],L"JA")?6:!wcscmp(LANGN[i],L"KO")?7:0; txt(LANGNN[i],x+34,y,w-38,h,11.5f,st,C_TXT,0,1,1); }
    return; }
  if(gTrLang[0]&&gTrOut){ WCHAR b[48]; const char* tl=gLang?LANGC[gLang]:(cyr_ratio_pct(edTr.b?edTr.b:L"")>50?"en":"ru"); _snwprintf(b,48,L"%ls → %hs",gTrLang,tl); CharUpperW(b); txt(b,600,124,96,26,11.5f,1,C_TXT2,2,1,1); }
  int sug=gSpFix&&gSpN>0;
  ed_draw(&edTr,ID_TR_IN,24,158,330,214,UI(52),15);
  if(sug){
    float sy=158+214-44; int hot=reg(ID_TR_FIX,32,sy,314,36);
    fill_rr(32,sy,314,36,12,hot?C_CARD3:C_CARD2);
    circle(50,sy+18,9,C_GREEN); ic_check(50,sy+18,9,0xFF000000);
    WCHAR pv[200]; int k=0; for(const WCHAR* s=gSpFix;*s&&k<190;s++) pv[k++]=(*s=='\n')?' ':*s; pv[k]=0;
    WCHAR lb[48]; _snwprintf(lb,48,gSpN==1?UI(53):UI(54),gSpN);
    txt(lb,66,sy+2,272,17,11,1,C_GREEN,0,1,1);
    txt(pv,66,sy+17,272,17,11.5f,0,C_TXT,0,1,1);
  } else if(gSpLoading&&edTr.n){ spinner(338,360,5,C_TXT3); }
  else if(gSpChecked&&edTr.n){ circle(42,360,3,C_GREEN); txt(UI(55),50,352,120,16,11.5f,0,C_TXT3,0,1,1); }
  fill_rr(366,158,330,214,16,C_CARD);
  if(gTrLoading) shimmer(382,174,298);
  else if(gTrOut&&*gTrOut){ GraphicsState st; save_g(&st); clip_rect(380,168,302,196); txt(gTrOut,382,171,298,192,15,0,C_TXT,0,0,0); rest_g(st); }
  else txt(UI(0),382,171,298,192,15,0,C_TXT3,0,0,0);
  button(ID_TR_PASTE,24,382,100,34,UI(56),0);
  button(ID_TR_CLEAR,130,382,100,34,UI(57),0);
  button(ID_TR_SWAP,236,382,50,34,L"",0); line(250,394,272,394,C_TXT,1.6f); line(267,390,272,394,C_TXT,1.6f); line(267,398,272,394,C_TXT,1.6f); line(272,404,250,404,C_TXT,1.6f); line(255,400,250,404,C_TXT,1.6f); line(255,408,250,404,C_TXT,1.6f);
  txt(UI(58),296,382,264,34,11.5f,0,C_TXT3,0,1,0);
  button(ID_TR_COPY,566,382,130,34,UI(59),1);
}
static void tab_win(void){
  if(!gNWin){ txt(UI(60),24,124,672,296,14,0,C_TXT3,1,1,0); return; }
  int rows=(gNWin+3)/4;
  for(int i=0;i<gNWin;i++){
    int r=i/4-gScrollWin, c=i%4; if(r<0||r>3) continue;
    float x=24+c*170,y=124+r*76,w=162,h=68;
    int hot=reg(ID_WIN0+i,x,y,w,h)|(gHot==ID_WINX0+i);
    fill_rr(x,y,w,h,16,hot?C_CARD2:C_CARD);
    if(gWins[i].icon){ GdipSetInterpolationMode(G,InterpolationModeHighQualityBicubic); GdipDrawImageRect(G,(GpImage*)gWins[i].icon,x+12,y+19,30,30); }
    else { fill_rr(x+12,y+19,30,30,9,C_CARD3); WCHAR l[2]={gWins[i].title[0],0}; txt(l,x+12,y+19,30,30,14,1,C_TXT,1,1,1); }
    txt(gWins[i].title,x+50,y+8,w-50-(hot?28:12),h-16,12,0,C_TXT,0,1,0);
    if(hot){ int hx=reg(ID_WINX0+i,x+w-26,y+6,20,20); circle(x+w-16,y+16,10,hx?C_RED:C_CARD3); ic_x(x+w-16,y+16,6,C_TXT); }
  }
  if(rows>4){ float th=296.0f*4/rows; float ty=124+(296-th)*gScrollWin/(float)(rows-4); fill_rr(700,ty,3,th,1.5f,0x40FFFFFF); }
}
static const WCHAR* ru_plural(int n,const WCHAR* one,const WCHAR* few,const WCHAR* many){ int m=n%100, k=n%10; if(m>=11&&m<=14) return many; if(k==1) return one; if(k>=2&&k<=4) return few; return many; }
static void tab_clip(void){
  WCHAR b[128]; int ns=clip_nsel();
  if(ns){ /* selection mode: header turns into the action bar */
    int ni=0,nt=0; for(int k=0;k<gNClip;k++) if(gClip[k].sel){ if(gClip[k].img) ni++; else nt++; }
    _snwprintf(b,128,UI(61),ns); txt(b,26,124,200,28,15,1,C_TXT,0,1,1);
    if(ni&&nt) _snwprintf(b,128,UI(62),ni,nt,ru_plural(nt,UI(63),UI(64),UI(65)));
    else if(ni) _snwprintf(b,128,ni>1?UI(66):UI(67),ni);
    else _snwprintf(b,128,UI(68),nt,ru_plural(nt,UI(63),UI(64),UI(65)));
    txt(b,150,124,292,28,11.5f,0,C_TXT3,2,1,1);
    if(ns<gNClip) button(ID_CLIP_ALL,450,124,60,28,UI(69),0);
    button(ID_CLIP_DEL,516,124,86,28,UI(70),0);
    button(ID_CLIP_NONE,608,124,88,28,UI(71),0);
  } else {
    _snwprintf(b,128,UI(72),gNClip); txt(b,26,124,400,28,15,1,C_TXT,0,1,1);
    if(gNClip) button(ID_CLIP_CLEAR,606,124,90,28,UI(57),0);
  }
  if(!gNClip){ txt(UI(73),24,160,672,240,13.5f,0,C_TXT3,1,1,0); return; }
  if(!ns) txt(UI(74),200,124,400,28,11.5f,0,C_TXT3,2,1,1);
  for(int i=gScrollClip;i<gNClip&&i<gScrollClip+6;i++){
    float y=160+(i-gScrollClip)*44; ClipItem* it=&gClip[i];
    int hot=reg(ID_CLIP0+i,24,y,672,38)|(gHot==ID_CLIPX0+i)|(gHot==ID_CLIPS0+i);
    int hc=reg(ID_CLIPS0+i,24,y,42,38); /* pick circle: registered after the row so it wins the hit test */
    fill_rr(24,y,672,38,12,hot?C_CARD2:C_CARD);
    if(it->sel){ fill_rr(24,y,672,38,12,0x2E0A84FF); stroke_rr(24.5f,y+0.5f,671,37,12,0x8C0A84FF,1); }
    { float cx=45, cy=y+19;
      if(it->sel){ circle(cx,cy,10,C_BLUE); WCHAR nb[8]; _snwprintf(nb,8,L"%d",it->sel); txt(nb,cx-12,cy-10,24,20,it->sel>9?10:11,1,C_TXT,1,1,1); }
      else { if(hc) circle(cx,cy,10,0x24FFFFFF); ring(cx,cy,9,hc?0xD9FFFFFF:(hot||ns?0x8CFFFFFF:0x4DFFFFFF),1.5f); } }
    float tx=66;
    if(it->img){ if(it->thumb){ UINT tw=0,th=0; GdipGetImageWidth((GpImage*)it->thumb,&tw); GdipGetImageHeight((GpImage*)it->thumb,&th); float hh2=30, ww2=th?hh2*tw/th:hh2; if(ww2>60) ww2=60; image_rr(it->thumb,tx,y+4,ww2,hh2,6); txt(it->t,tx+ww2+12,y,400,38,13,0,C_TXT,0,1,1); } else txt(it->t,tx,y,400,38,13,0,C_TXT,0,1,1); }
    else { WCHAR pv[161]; int k=0; for(const WCHAR* s=it->t;*s&&k<160;s++){ WCHAR c=*s; if(c=='\r') continue; if(c=='\n'||c=='\t') c=' '; pv[k++]=c; } pv[k]=0;
      txt(pv,tx,y,(hot?542.0f:572.0f)-tx,38,13,0,C_TXT,0,1,1); }
    DWORD m=(now()-it->tick)/60000;
    if(m==0) _snwprintf(b,128,UI(75)); else if(m<60) _snwprintf(b,128,UI(76),m); else _snwprintf(b,128,UI(77),m/60);
    txt(b,24+672-(hot?146:116),y,100,38,11.5f,0,C_TXT3,2,1,1);
    if(hot){ int hx=reg(ID_CLIPX0+i,24+672-32,y+8,22,22); circle(24+672-21,y+19,10,hx?C_RED:C_CARD3); ic_x(24+672-21,y+19,6,C_TXT); }
  }
}
static int rq_mb(int i){ return (int)((RQ[i].br+192000)*60.0/8/1000000+0.5); }
static void tab_rec(void){
  WCHAR b[96];
  fill_rr(24,124,330,296,18,C_CARD);
  float cx=189,cy=218; int hot=reg(ID_REC_MAIN,cx-50,cy-50,100,100);
  ring(cx,cy,46,gRecOn?0x66FFFFFF:0xFFFFFFFF,3.5f);
  if(gRecOn) fill_rr(cx-15,cy-15,30,30,7,C_RED); else circle(cx,cy,hot?39:37,hot?0xFFFF6961:C_RED);
  if(gRecOn){ rec_time_str(b); txt(b,24,276,330,40,30,1,C_TXT,1,1,1);
    float bl=(float)(0.55+0.45*sin(GetTickCount()/260.0));
    if(gRecPaused) txt(UI(29),24,314,330,20,12.5f,1,C_ORANGE,1,1,1);
    else { circle(152,324,4,lerpc(0x60FF453A,C_RED,bl)); txt(UI(78),162,314,120,20,12.5f,1,C_TXT2,0,1,1); }
    button(ID_REC_PAUSE,104,350,170,36,gRecPaused?UI(79):UI(29),0); }
  else { txt(UI(80),24,280,330,24,15,1,C_TXT,1,1,1);
    _snwprintf(b,96,UI(81),ui_lookup(RQ[gRecQ].name),rq_mb(gRecQ)); txt(b,24,306,330,20,12,0,C_TXT2,1,1,1);
    button(ID_REC_FOLDER,104,350,170,36,UI(82),0); }
  txt(UI(83),24,392,330,20,11.5f,0,C_TXT3,1,1,1);
  txt(UI(84),368,124,200,22,13,1,C_TXT2,0,1,1);
  for(int i=0;i<4;i++){ float y=148+i*44; int sel=gRecQ==i; int h=reg(ID_REC_Q0+i,366,y,330,40);
    fill_rr(366,y,330,40,13,sel?C_CARD2:(h?0xFF242426:C_CARD));
    if(sel){ circle(386,y+20,8,0xFFFFFFFF); circle(386,y+20,3.5f,0xFF000000); } else ring(386,y+20,7.5f,0xFF636366,1.5f);
    txt(ui_lookup(RQ[i].name),404,y+3,200,18,13,1,C_TXT,0,1,1); txt(ui_lookup(RQ[i].sub),404,y+20,200,16,11.5f,0,C_TXT2,0,1,1);
    _snwprintf(b,96,UI(85),rq_mb(i)); txt(b,560,y,124,40,11.5f,0,i>=2?C_ORANGE:C_TXT2,2,1,1); }
  toggle(ID_REC_AUD,366,326,161,34,UI(86),spTog[3].x);
  toggle(ID_REC_CUR,535,326,161,34,UI(87),spTog[4].x);
  toggle(ID_REC_HIDE,366,365,330,34,UI(88),spTog[5].x);
  if(gRecLast[0]){ WCHAR* f=wcsrchr(gRecLast,L'\\'); _snwprintf(b,96,UI(89),f?f+1:gRecLast); }
  else _snwprintf(b,96,UI(90));
  txt(b,366,402,330,18,11.5f,0,C_TXT3,0,1,1);
}
static const WCHAR* CK[19]={L"AC",L"±",L"%",L"÷",L"7",L"8",L"9",L"×",L"4",L"5",L"6",L"−",L"1",L"2",L"3",L"+",L"0",L",",L"="};
static const WCHAR CKV[19]={'C',0xB1,'%',0xF7,'7','8','9',0xD7,'4','5','6',0x2212,'1','2','3','+','0',',','='};
static void tab_calc(void){
  fill_rr(24,124,364,296,18,C_CARD);
  for(int i=0;i<gNCalcHist&&i<5;i++){ int idx=gNCalcHist-1-i; float y=134+i*24; int h=reg(ID_CALCH0+idx,36,y,300,22);
    txt(gCalcHist[idx],36,y,340,22,12.5f,0,h?C_TXT:C_TXT3,2,1,1); }
  int hb=reg(ID_CALCH0+9,340,262,40,30); txt(L"⌫",340,262,40,30,16,2,hb?C_TXT:C_TXT2,1,1,1);
  double v; int ok=gCalcN?calc_eval(gCalc,&v):0; WCHAR pr[64]=L"";
  int hasop=0; for(int i=1;i<gCalcN;i++) if(c_isop(gCalc[i])||gCalc[i]=='%') hasop=1;
  if(ok==1&&hasop&&!gCalcJust){ WCHAR r[60]; calc_fmt(v,r,60); _snwprintf(pr,64,L"= %ls",r); } else if(ok==-1) wcscpy(pr,UI(91));
  txt(pr,36,262,300,30,17,0,ok==-1?C_RED:C_TXT2,2,1,1);
  const WCHAR* big=gCalcN?gCalc:L"0"; float fs=46; while(fs>20&&txt_w(big,fs,3)>336) fs-=4;
  txt(big,36,296,340,110,fs,3,C_TXT,2,1,1);
  for(int i=0;i<19;i++){
    int r=i/4,c=i%4; float x,w=68,y=124+r*59,h=52;
    if(i<16){ x=400+c*76; } else if(i==16){ x=400; w=144; } else { x=400+(i-15)*76; }
    int hot=reg(ID_CALC0+i,x,y,w,h);
    ARGB bg=i<3?0xFFA5A5A5:(((i+1)%4==0||i==18)?C_ORANGE:0xFF333333); if(i==15) bg=C_ORANGE;
    ARGB fg=i<3?0xFF000000:C_TXT;
    fill_rr(x,y,w,h,h/2,hot?lerpc(bg,0xFFFFFFFF,0.18f):bg);
    txt(CK[i],x,y,w,h,(i<3)?18:22,i<3?1:0,fg,1,1,1);
  }
}
static void tab_note(void){ ed_draw(&edNote,ID_NOTE,24,124,672,296,UI(92),15);
  if(edNote.n){ int a,b; ed_sel(&edNote,&a,&b); WCHAR s[64]; if(b>a) _snwprintf(s,64,UI(93),b-a); else _snwprintf(s,64,UI(94),edNote.n); txt(s,24,398,662,20,11.5f,0,C_TXT3,2,1,1); } }
/* ---------- System tab: own vector glyphs on gradient squircles (drawn live -> crisp at any DPI, no bitmaps) ---------- */
static GpPen* gpen(ARGB c,float w){ GpPen* p=0; GdipCreatePen1(AC(c),w,UnitWorld,&p); GdipSetPenStartCap(p,LineCapRound); GdipSetPenEndCap(p,LineCapRound); GdipSetPenLineJoin(p,LineJoinRound); return p; }
static void g_stroke(GpPath* p,ARGB c,float w){ GpPen* pen=gpen(c,w); if(pen){ GdipDrawPath(G,pen,p); GdipDeletePen(pen); } }
static ARGB amul(ARGB c,float k){ return ((ARGB)(BYTE)(((c>>24)&255)*k+0.5f)<<24)|(c&0xFFFFFF); }
static void g_add(GpPath* p,GpPath* q){ GdipAddPathPath(p,q,FALSE); GdipDeletePath(q); }
static float g_deg(float y,float x){ return atan2f(y,x)*57.2957795f; }
static float g_sweep_via(float a0,float a1,float av){ /* GDI+ sweep from a0 to a1 that passes through av */
  float s=fmodf(a1-a0+720.0f,360.0f), v=fmodf(av-a0+720.0f,360.0f); return v<=s?s:s-360.0f; }
/* crescent = disc A minus disc B, built as one closed two-arc outline */
static void g_crescent(GpPath* p,float ax,float ay,float R,float bx,float by,float r){
  float dx=bx-ax, dy=by-ay, d=sqrtf(dx*dx+dy*dy); if(d<1e-3f) return;
  float ex=dx/d, ey=dy/d, xa=(d*d+R*R-r*r)/(2*d), hh=R*R-xa*xa; if(hh<=0) return; float h=sqrtf(hh);
  float mx=ax+ex*xa, my=ay+ey*xa, p1x=mx-ey*h, p1y=my+ex*h, p2x=mx+ey*h, p2y=my-ex*h;
  float t1=g_deg(p1y-ay,p1x-ax), t2=g_deg(p2y-ay,p2x-ax), fa=g_deg(-ey,-ex);
  float u2=g_deg(p2y-by,p2x-bx), u1=g_deg(p1y-by,p1x-bx);
  GdipStartPathFigure(p);
  GdipAddPathArc(p,ax-R,ay-R,2*R,2*R,t1,g_sweep_via(t1,t2,fa));
  GdipAddPathArc(p,bx-r,by-r,2*r,2*r,u2,g_sweep_via(u2,u1,fa));
  GdipClosePathFigure(p);
}
static void g_sparkle(GpPath* p,float cx,float cy,float s){ /* four-point star with concave sides */
  float k=s*0.17f; GpPointF q[13]={{cx,cy-s},{cx+k,cy-k},{cx+k,cy-k},{cx+s,cy},{cx+k,cy+k},{cx+k,cy+k},{cx,cy+s},{cx-k,cy+k},{cx-k,cy+k},{cx-s,cy},{cx-k,cy-k},{cx-k,cy-k},{cx,cy-s}};
  GdipStartPathFigure(p); GdipAddPathBeziers(p,q,13); GdipClosePathFigure(p);
}
static void g_keyhole(GpPath* p,float cx,float cy,float R,float hw,float bot){ /* round head + slot as one outline (a hole in alternate fill) */
  float ph=acosf(hw/R)*57.2957795f;
  GdipStartPathFigure(p);
  GdipAddPathArc(p,cx-R,cy-R,2*R,2*R,180-ph,180+2*ph);
  GdipAddPathLine(p,cx+hw,cy+sqrtf(R*R-hw*hw),cx+hw,bot-hw);
  GdipAddPathArc(p,cx-hw,bot-2*hw,2*hw,2*hw,0,180);
  GdipClosePathFigure(p);
}
/* glyphs are designed on a 24-unit grid around (cx,cy); u = size of one unit in px */
static void sys_glyph(int i,float cx,float cy,float u,ARGB c){
  GpPath* p=0;
  switch(i){
  case 0: { /* screenshot: viewfinder corners + lens */
    float a=7.0f*u, l=3.5f*u, rc=2.3f*u, x0=cx-a, y0=cy-a, x1=cx+a, y1=cy+a; GdipCreatePath(FillModeWinding,&p);
    GdipStartPathFigure(p); GdipAddPathLine(p,x0,y0+l,x0,y0+rc); GdipAddPathArc(p,x0,y0,2*rc,2*rc,180,90); GdipAddPathLine(p,x0+rc,y0,x0+l,y0);
    GdipStartPathFigure(p); GdipAddPathLine(p,x1-l,y0,x1-rc,y0); GdipAddPathArc(p,x1-2*rc,y0,2*rc,2*rc,270,90); GdipAddPathLine(p,x1,y0+rc,x1,y0+l);
    GdipStartPathFigure(p); GdipAddPathLine(p,x1,y1-l,x1,y1-rc); GdipAddPathArc(p,x1-2*rc,y1-2*rc,2*rc,2*rc,0,90); GdipAddPathLine(p,x1-rc,y1,x1-l,y1);
    GdipStartPathFigure(p); GdipAddPathLine(p,x0+l,y1,x0+rc,y1); GdipAddPathArc(p,x0,y1-2*rc,2*rc,2*rc,90,90); GdipAddPathLine(p,x0,y1-rc,x0,y1-l);
    g_stroke(p,c,1.8f*u); GdipDeletePath(p);
    GdipCreatePath(FillModeWinding,&p); GdipAddPathEllipse(p,cx-2.7f*u,cy-2.7f*u,5.4f*u,5.4f*u); fill_path(p,c); break; }
  case 1: { /* lock: shackle + body with a keyhole cut out */
    float sr=3.8f*u, sy=cy-3.0f*u; GdipCreatePath(FillModeWinding,&p);
    GdipAddPathLine(p,cx-sr,cy-0.6f*u,cx-sr,sy); GdipAddPathArc(p,cx-sr,sy-sr,2*sr,2*sr,180,180); GdipAddPathLine(p,cx+sr,sy,cx+sr,cy-0.6f*u);
    g_stroke(p,c,2.0f*u); GdipDeletePath(p);
    GdipCreatePath(FillModeAlternate,&p); g_add(p,rr_path(cx-6.4f*u,cy-1.4f*u,12.8f*u,9.4f*u,2.5f*u));
    g_keyhole(p,cx,cy+2.4f*u,1.55f*u,0.62f*u,cy+5.5f*u); fill_path(p,c); break; }
  case 2: { /* display off: monitor + power symbol */
    GdipCreatePath(FillModeWinding,&p); g_add(p,rr_path(cx-7.6f*u,cy-6.8f*u,15.2f*u,10.9f*u,2.3f*u));
    GdipStartPathFigure(p); GdipAddPathLine(p,cx,cy+4.1f*u,cx,cy+6.9f*u);
    GdipStartPathFigure(p); GdipAddPathLine(p,cx-3.7f*u,cy+6.9f*u,cx+3.7f*u,cy+6.9f*u);
    g_stroke(p,c,1.7f*u); GdipDeletePath(p);
    { float pr=2.5f*u, py=cy-1.2f*u; GdipCreatePath(FillModeWinding,&p); GdipAddPathArc(p,cx-pr,py-pr,2*pr,2*pr,-50,280);
      GdipStartPathFigure(p); GdipAddPathLine(p,cx,py-pr-0.6f*u,cx,py-0.5f*u); g_stroke(p,c,1.5f*u); } break; }
  case 3: { /* minimise all: window + arrow down to the taskbar */
    GdipCreatePath(FillModeWinding,&p); g_add(p,rr_path(cx-7.2f*u,cy-7.4f*u,14.4f*u,10.4f*u,2.3f*u));
    GdipStartPathFigure(p); GdipAddPathLine(p,cx,cy-4.6f*u,cx,cy+0.2f*u);
    GdipStartPathFigure(p); GdipAddPathLine(p,cx-2.7f*u,cy-2.4f*u,cx,cy+0.3f*u); GdipAddPathLine(p,cx,cy+0.3f*u,cx+2.7f*u,cy-2.4f*u);
    g_stroke(p,c,1.7f*u); GdipDeletePath(p);
    GdipCreatePath(FillModeWinding,&p); g_add(p,rr_path(cx-7.2f*u,cy+5.0f*u,14.4f*u,2.5f*u,1.25f*u)); fill_path(p,c); break; }
  case 4: { /* task manager: activity pulse */
    GpPointF q[7]={{cx-7.7f*u,cy+0.6f*u},{cx-4.3f*u,cy+0.6f*u},{cx-2.0f*u,cy-5.8f*u},{cx+1.3f*u,cy+6.1f*u},{cx+3.6f*u,cy-1.7f*u},{cx+5.1f*u,cy+0.6f*u},{cx+7.7f*u,cy+0.6f*u}};
    GdipCreatePath(FillModeWinding,&p); GdipAddPathLine2(p,q,7); g_stroke(p,c,1.9f*u); break; }
  case 5: { /* explorer: folder, back flap dimmed */
    GdipCreatePath(FillModeWinding,&p); g_add(p,rr_path(cx-7.6f*u,cy-6.8f*u,6.8f*u,4.0f*u,1.5f*u)); g_add(p,rr_path(cx-7.6f*u,cy-5.2f*u,15.2f*u,11.8f*u,2.3f*u));
    fill_path(p,amul(c,0.58f)); GdipDeletePath(p);
    GdipCreatePath(FillModeWinding,&p); g_add(p,rr_path(cx-7.6f*u,cy-2.5f*u,15.2f*u,9.1f*u,2.3f*u)); fill_path(p,c); break; }
  case 6: { /* settings: gear, 8 teeth, centre hole */
    GpPointF q[48]; int n=0; float ro=7.6f*u, ri=5.7f*u, to=0.19f, ti=0.26f;
    for(int k=0;k<8;k++){ float a=k*0.7853982f-0.3926991f, b1=a+0.7853982f-ti;
      q[n].X=cx+ri*cosf(a-ti); q[n].Y=cy+ri*sinf(a-ti); n++; q[n].X=cx+ro*cosf(a-to); q[n].Y=cy+ro*sinf(a-to); n++;
      q[n].X=cx+ro*cosf(a+to); q[n].Y=cy+ro*sinf(a+to); n++; q[n].X=cx+ri*cosf(a+ti); q[n].Y=cy+ri*sinf(a+ti); n++;
      { float m1=(a+ti)*0.67f+b1*0.33f, m2=(a+ti)*0.33f+b1*0.67f; q[n].X=cx+ri*cosf(m1); q[n].Y=cy+ri*sinf(m1); n++; q[n].X=cx+ri*cosf(m2); q[n].Y=cy+ri*sinf(m2); n++; } }
    GdipCreatePath(FillModeAlternate,&p); GdipAddPathPolygon(p,q,n); GdipAddPathEllipse(p,cx-2.8f*u,cy-2.8f*u,5.6f*u,5.6f*u); fill_path(p,c); break; }
  case 7: { /* night light: crescent moon + two sparkles */
    GdipCreatePath(FillModeWinding,&p); g_crescent(p,cx-1.6f*u,cy+1.3f*u,6.5f*u,cx+1.9f*u,cy-1.8f*u,6.0f*u);
    g_sparkle(p,cx+4.6f*u,cy-5.3f*u,2.6f*u); g_sparkle(p,cx+6.9f*u,cy+0.5f*u,1.5f*u); fill_path(p,c); break; }
  case 8: { /* recycle bin: lid + handle + tapered body with three slots */
    GpPointF hq[4]={{cx-2.9f*u,cy-4.6f*u},{cx-2.4f*u,cy-7.1f*u},{cx+2.4f*u,cy-7.1f*u},{cx+2.9f*u,cy-4.6f*u}};
    GdipCreatePath(FillModeWinding,&p); GdipAddPathLine(p,cx-7.4f*u,cy-4.5f*u,cx+7.4f*u,cy-4.5f*u); GdipStartPathFigure(p); GdipAddPathLine2(p,hq,4);
    g_stroke(p,c,1.7f*u); GdipDeletePath(p);
    { float t=cy-2.6f*u, bt=cy+7.6f*u, xt=6.0f*u, xb=4.8f*u, rb=2.3f*u; GdipCreatePath(FillModeAlternate,&p); GdipStartPathFigure(p);
      GdipAddPathLine(p,cx-xt,t,cx+xt,t); GdipAddPathLine(p,cx+xt,t,cx+xb,bt-rb);
      GdipAddPathBezier(p,cx+xb,bt-rb,cx+xb,bt-0.45f*rb,cx+xb-0.45f*rb,bt,cx+xb-rb,bt);
      GdipAddPathLine(p,cx+xb-rb,bt,cx-xb+rb,bt);
      GdipAddPathBezier(p,cx-xb+rb,bt,cx-xb+0.45f*rb,bt,cx-xb,bt-0.45f*rb,cx-xb,bt-rb);
      GdipClosePathFigure(p);
      for(int k=-1;k<=1;k++) g_add(p,rr_path(cx+k*2.75f*u-0.65f*u,cy-0.3f*u,1.3f*u,5.7f*u,0.65f*u));
      fill_path(p,c); } break; }
  }
  if(p) GdipDeletePath(p);
}
/* squircle (superellipse, n~4.8) like modern app icons */
static GpPath* squircle_path(float x,float y,float s){
  GpPointF q[64]; float a=s*0.5f, cx=x+a, cy=y+a;
  for(int k=0;k<64;k++){ float t=k*(6.2831853f/64), c=cosf(t), sn=sinf(t);
    q[k].X=cx+a*copysignf(powf(fabsf(c),0.42f),c); q[k].Y=cy+a*copysignf(powf(fabsf(sn),0.42f),sn); }
  GpPath* p=0; GdipCreatePath(FillModeWinding,&p); GdipAddPathPolygon(p,q,64); return p;
}
static const ARGB SYS_C0[9]={0xFF56A8FF,0xFF8785F6,0xFFC384F7,0xFF52D5EA,0xFF55DE7B,0xFFFFCD4D,0xFFA9A9B2,0xFFFFA64D,0xFFFF7369};
static const ARGB SYS_C1[9]={0xFF0F6FE8,0xFF5452D8,0xFF9245DA,0xFF139FC1,0xFF1FAB48,0xFFF29A10,0xFF6D6D76,0xFFF26A14,0xFFDD3328};
static void sys_badge(int i,float x,float y,float s,float hv){
  float cx=x+s/2, cy=y+s/2; GraphicsState st; save_g(&st);
  if(hv>0.001f){ float k=1+0.06f*hv; GdipTranslateWorldTransform(G,cx,cy,MatrixOrderPrepend); GdipScaleWorldTransform(G,k,k,MatrixOrderPrepend); GdipTranslateWorldTransform(G,-cx,-cy,MatrixOrderPrepend); }
  GpPath* sq=squircle_path(x,y,s);
  { GpPointF a={0,y}, b={0,y+s}; GpLineGradient* lg=0; GdipCreateLineBrush(&a,&b,AC(SYS_C0[i]),AC(SYS_C1[i]),WrapModeTileFlipXY,&lg); if(lg){ GdipFillPath(G,(GpBrush*)lg,sq); GdipDeleteBrush((GpBrush*)lg); } }
  { GpPointF a={0,y}, b={0,y+s}; GpLineGradient* lg=0; GdipCreateLineBrush(&a,&b,AC(0x30FFFFFF),0x00FFFFFF,WrapModeTileFlipXY,&lg);
    if(lg){ ARGB bc[3]={AC(0x30FFFFFF),0x00FFFFFF,0x00FFFFFF}; REAL bp[3]={0,0.55f,1}; GdipSetLinePresetBlend(lg,bc,bp,3); GdipFillPath(G,(GpBrush*)lg,sq); GdipDeleteBrush((GpBrush*)lg); } }
  { GpPen* pen=0; GdipCreatePen1(AC(0x26FFFFFF),1,UnitPixel,&pen); if(pen){ GdipDrawPath(G,pen,sq); GdipDeletePen(pen); } }
  GdipDeletePath(sq);
  { float u=s/24.0f; if(hv>0.001f){ GpPath* hp=squircle_path(x,y,s); fill_path(hp,amul(0x1AFFFFFF,hv)); GdipDeletePath(hp); }
    sys_glyph(i,cx,cy+0.6f*u,u,0x2E000000); sys_glyph(i,cx,cy,u,0xFFFFFFFF); }
  rest_g(st);
}
#include "wall.inc"
#include "ai.inc"
#include "rgb.inc"
/* The desktop scene is opt-in and leaves the real Windows wallpaper intact. */
static void tab_wall(void){
  if(gRgbOpen){ tab_rgb(); return; }
  static float tcar,tlist; { float k=1-expf(-gUiDt*16), gc=gSt.carousel?1.f:0.f, gl=gSt.hideList?1.f:0.f; tcar+=(gc-tcar)*k; tlist+=(gl-tlist)*k; if(fabsf(gc-tcar)>0.003f||fabsf(gl-tlist)>0.003f) gSysAnim=1; else { tcar=gc; tlist=gl; } }
  /* left: scene + background */
  fill_rr(24,124,336,302,20,C_CARD); stroke_rr(24.5f,124.5f,335,301,20,0x0EFFFFFF,1);
  txt(WL("Live desktop","Живые обои","动态桌面"),42,138,300,26,17,1,C_TXT,0,1,1);
  circle(47,176,4,gWall.enabled?C_GREEN:C_TXT3);
  txt(gWall.enabled?WL("Running · look at your desktop","Работает · посмотрите на рабочий стол","运行中 · 请查看桌面"):WL("Off","Выключено","已关闭"),57,166,290,20,12,0,gWall.enabled?C_TXT2:C_TXT3,0,1,1);
  txt(WL("BACKGROUND","ФОН","背景"),42,194,300,18,10.5f,1,C_TXT3,0,1,1);
  fill_rr(40,214,304,36,18,C_CARD2);
  chip(ID_WALL_AUTO,43,217,98,30,WL("Music video","Клип","MV"),gWall.mode==2);
  chip(ID_WALL_ALBUM,143,217,98,30,WL("Cover","Обложка","封面"),gWall.mode==0);
  chip(ID_WALL_VIDEO,243,217,98,30,WL("Video file","Свой файл","视频文件"),gWall.mode==1);
  button(ID_WALL_FILE,40,260,304,34,WL("Choose video…","Выбрать видео…","选择视频…"),0);
  const WCHAR* status=gWall.mode==2?(gAutoState==1?WL("Looking for the official music video…","Ищу официальный клип…","正在查找官方 MV…"):gAutoState==2?WL("Music video playing · in sync with the track","Клип играет · синхронно с треком","MV 播放中 · 与歌曲同步"):gAutoState==3?WL("No official video for this track · showing the cover","У трека нет официального клипа · показываю обложку","该曲目没有官方 MV · 显示封面"):gAutoState==4?WL("WebView2 is missing (Edge WebView2 + WebView2Loader.dll)","Нет WebView2 (Edge WebView2 и WebView2Loader.dll)","缺少 WebView2"):WL("Waiting for a track to play","Жду, когда заиграет трек","等待播放曲目")):gWall.mode==1?(gWall.path[0]?PathFindFileNameW(gWall.path):WL("No file chosen","Файл не выбран","未选择文件")):WL("Blurred album cover, follows the music","Размытая обложка, меняется с музыкой","模糊专辑封面，随音乐变化");
  txt(status,42,300,300,18,11.5f,0,C_TXT2,0,1,1);
  txt(WL("The track’s official video plays muted behind the scene. Your Windows wallpaper is not changed.","Официальный клип трека играет без звука за сценой. Обои Windows не меняются.","歌曲官方 MV 静音播放于场景之后。不会更改 Windows 壁纸。"),42,322,300,44,10.5f,0,C_TXT3,0,0,0);
  button(ID_WALL_ON,40,374,304,40,gWall.enabled?WL("Turn off","Выключить","关闭"):WL("Enable on desktop","Включить на рабочем столе","在桌面启用"),!gWall.enabled);
  /* right: glow + scene options */
  fill_rr(372,124,324,302,20,C_CARD); stroke_rr(372.5f,124.5f,323,301,20,0x0EFFFFFF,1);
  txt(WL("Glow & scene","Подсветка и сцена","灯光与场景"),390,138,290,26,17,1,C_TXT,0,1,1);
  txt(WL("EDGE LIGHT","ПОДСВЕТКА КРАЁВ","边缘灯光"),390,170,290,18,10.5f,1,C_TXT3,0,1,1);
  fill_rr(388,190,292,36,18,C_CARD2);
  chip(ID_RGB_MUSIC,391,193,71,30,WL("Music","Музыка","音乐"),gEdgeMode==3);
  chip(ID_RGB_AUTO,463,193,71,30,L"RGB",gEdgeMode==1);
  chip(ID_RGB_FIXED,535,193,71,30,WL("Color","Цвет","颜色"),gEdgeMode==2);
  chip(ID_RGB_OFF,607,193,70,30,WL("Off","Выкл","关闭"),gEdgeMode==0);
  { WCHAR gw[48],bw[48]; static const WCHAR* SML[3]={L"S",L"M",L"L"}; _snwprintf(gw,48,L"%ls %ls",WL("Glow","Свечение","光晕"),SML[gEdgeWidth%3]); _snwprintf(bw,48,L"%ls %ls",WL("Bright","Яркость","亮度"),SML[gEdgePower%3]);
    button(ID_RGB_PICK,388,234,92,32,WL("Color…","Цвет…","颜色…"),0); button(ID_RGB_WIDTH,486,234,96,32,gw,0); button(ID_RGB_POWER,588,234,92,32,bw,0);
    if(gEdgeMode==2) circle(398,250,4,0xFF000000|gEdgeColor); }
  toggle(ID_ST_CAR,388,280,292,40,WL("Always show album covers","Всегда показывать обложки","始终显示专辑封面"),tcar);
  toggle(ID_ST_LIST,388,326,292,40,WL("Hide “Continue Playing”","Скрыть «Продолжить слушать»","隐藏“继续播放”"),tlist);
  txt(WL("On the desktop: point at the right side to see albums (wheel scrolls), double-click a track or album to play it.","На рабочем столе: наведите на правую часть — появятся обложки (колесо листает), двойной клик по треку или альбому — включить.","在桌面上：指向右侧显示专辑（滚轮翻页），双击曲目或专辑即可播放。"),390,374,290,44,10.5f,0,C_TXT3,0,0,0);
}
static void tab_set(void){
  txt(WL("INTERFACE LANGUAGE","ЯЗЫК ИНТЕРФЕЙСА","界面语言"),26,124,400,18,10.5f,1,C_TXT3,0,1,1);
  txt(L"NotchBar 3.13 · Ctrl+Alt+N",420,124,274,18,10.5f,0,C_TXT3,2,1,1);
  for(int i=0;i<NUI;i++){ float x=24+(i%4)*169,y=146+(i/4)*42,w=163,h=36; reg(ID_SET_LANG0+i,x,y,w,h); float t=hv(ID_SET_LANG0+i); int sel=gUiLang==i;
    fill_rr(x,y,w,h,12,sel?lerpc(C_CARD,gAcc,0.18f):lerpc(C_CARD,C_CARD2,t));
    if(sel) stroke_rr(x+0.75f,y+0.75f,w-1.5f,h-1.5f,12,acc_a(0xD0),1.5f); else stroke_rr(x+0.5f,y+0.5f,w-1,h-1,12,lerpc(0x10FFFFFF,0x24FFFFFF,t),1);
    int fs=i==2?4:i==13?6:i==14?7:1;
    txt(UI_LANG_NAME[i],x+12,y+1,w-40,20,13,fs,C_TXT,0,1,1); txt(UI_LANG_EN[i],x+12,y+18,w-40,15,10,0,C_TXT3,0,1,1);
    float cx=x+w-18,cy=y+h/2; if(sel){ circle(cx,cy,8,gAcc); ic_check(cx,cy,7,acc_ink()); } else ring(cx,cy,7,lerpc(0x30FFFFFF,0x70FFFFFF,t),1.3f); }
  txt(WL("ISLAND DISPLAY","ВИД ОСТРОВКА","灵动岛样式"),26,316,400,18,10.5f,1,C_TXT3,0,1,1);
  for(int i=0;i<2;i++){ float x=24+i*340,y=336,w=332,h=90; reg(ID_SET_ISL0+i,x,y,w,h); float t=hv(ID_SET_ISL0+i); int sel=gIslandMode==i;
    fill_rr(x,y,w,h,18,sel?lerpc(C_CARD,gAcc,0.12f):lerpc(C_CARD,C_CARD2,t));
    if(sel) stroke_rr(x+0.75f,y+0.75f,w-1.5f,h-1.5f,18,acc_a(0xD0),1.5f); else stroke_rr(x+0.5f,y+0.5f,w-1,h-1,18,lerpc(0x10FFFFFF,0x24FFFFFF,t),1);
    float px=x+12,py=y+12,pw=118,ph=66; fill_grad_rr(px,py,pw,ph,12,lerpc(0xFF1B1B26,gAcc,0.30f),0xFF0E0E13); stroke_rr(px+0.5f,py+0.5f,pw-1,ph-1,12,0x18FFFFFF,1);
    int live=sel||t>0.01f; float e=live?0.5f+0.5f*sinf(now()*0.0028f+i*1.3f):0.15f; if(live) gSysAnim=1;
    float pwid=40+44*e, phh=12+14*e, rr2=phh/2<8?phh/2:8+(phh-14)*0.3f;
    GraphicsState gs; save_g(&gs); clip_rect(px,py,pw,ph);
    if(i==0){ fill_rr(px+pw/2-pwid/2,py-10,pwid,phh+10,8,0xFF000000); }
    else { fill_rr(px+pw/2-pwid/2,py+7,pwid,phh,rr2,0xFF000000); stroke_rr(px+pw/2-pwid/2+0.5f,py+7.5f,pwid-1,phh-1,rr2,0x22FFFFFF,1); }
    rest_g(gs);
    txt(i?WL("Island always","Островок всегда","始终灵动岛"):WL("As now","Как сейчас","保持现状"),x+142,y+12,w-180,22,14,1,C_TXT,0,1,1);
    txt(i?WL("Floating capsule with a gap from the edge — collapsed and open","Плавающая капсула с отступом от края — и свёрнутая, и раскрытая","与屏幕边缘保持间距的悬浮胶囊，收起和展开时均如此"):WL("Attached to the screen edge and unfolds from it","Прилегает к краю экрана и раскрывается из него","贴合屏幕边缘并从中展开"),x+142,y+36,w-154,44,11,0,C_TXT2,0,0,0);
    float cx=x+w-22,cy=y+23; if(sel){ circle(cx,cy,9,gAcc); ic_check(cx,cy,8,acc_ink()); } else ring(cx,cy,8,lerpc(0x40FFFFFF,0x80FFFFFF,t),1.5f); }
}
static void tab_sys(void){
  static const WCHAR* T[9]={L"Скриншот",L"Блокировка",L"Выключить экран",L"Свернуть всё",L"Диспетчер задач",L"Проводник",L"Параметры",L"Ночной свет",L"Корзина"};
  static const WCHAR* SB[9]={L"Win+Shift+S",L"Win+L",L"Монитор в сон",L"Рабочий стол",L"Процессы",L"Файлы",L"Windows",L"Настройки экрана",L"Очистить"};
  static float hv[9]; float sa0=gA, fe=c01(spFade.x), ka=1-expf(-gUiDt*22);
  for(int i=0;i<9;i++){ float x=24+(i%3)*227,y=124+(i/3)*62,w=218,h=54; int hot=reg(ID_SYS0+i,x,y,w,h);
    { float tg=hot?1.f:0.f; hv[i]+=(tg-hv[i])*ka; if(fabsf(tg-hv[i])>0.004f) gSysAnim=1; else hv[i]=tg; }
    { float st=c01((fe-(i%3+i/3)*0.09f)/0.64f); st=1-(1-st)*(1-st)*(1-st); if(st<1) gSysAnim=1; gA=sa0*st; y+=(1-st)*14; }
    /* hover blends between the two card colours as they appear on screen (glass maps them to translucent whites) */
    fill_rr(x,y,w,h,16,lerpc(glass_map(C_CARD),glass_map(C_CARD2),hv[i]));
    sys_badge(i,x+12,y+10,34,hv[i]);
    txt(ui_lookup(T[i]),x+58,y+8,w-64,20,13,1,C_TXT,0,1,1); txt(ui_lookup(SB[i]),x+58,y+27,w-64,18,12,0,C_TXT2,0,1,1); }
  gA=sa0;
  /* volume slider */
  fill_rr(24,310,330,40,14,C_CARD);
  { int hm=reg(ID_VOL_MUTE,30,314,32,32); if(hm) circle(46,330,14,C_CARD2); if(gMute) ic_speaker_mute(46,330,14,C_TXT); else ic_speaker(46,330,14,C_TXT2);
    float v=gVol<0?0.5f:(gMute?0:gVol); draw_slider(ID_VOL_SYS,72,330,224,v,0); WCHAR pb[16]; _snwprintf(pb,16,L"%d%%",(int)(v*100+0.5f)); txt(pb,300,310,46,40,12,1,C_TXT2,2,1,1); }
  /* glass picker */
  fill_rr(366,310,330,40,14,C_CARD); txt(UI(109),378,310,60,40,12.5f,1,C_TXT,0,1,1);
  { static const WCHAR* GN[4]={L"Нет",L"Лёгкое",L"Среднее",L"Сильное"}; for(int i=0;i<4;i++) chip(ID_GLASS0+i,434+i*65,316,63,28,ui_lookup(GN[i]),gGlass==i); }
  toggle(ID_TOG0,24,358,150,40,UI(114),spTog[0].x);
  toggle(ID_TOG0+1,178,358,186,40,UI(115),spTog[1].x);
  toggle(ID_TOG0+2,368,358,166,40,UI(116),spTog[2].x);
  { static const WCHAR* TN[4]={L"Тон: чёрный",L"Тон: синий",L"Тон: тёплый",L"Тон: графит"}; static const ARGB TC[4]={0xFF000000,0xFF2A3A66,0xFF6A4424,0xFF4A4A4E};
    int ht=reg(ID_GLASST,538,358,158,40); fill_rr(538,358,158,40,12,ht?C_CARD2:C_CARD); circle(560,378,9,TC[gGlassTint]); ring(560,378,9,0x55FFFFFF,1); txt(ui_lookup(TN[gGlassTint]),577,358,115,40,12.5f,1,C_TXT,0,1,1); }
  if(gHasCam>0){ toggle(ID_FACE,24,403,330,32,UI(121),spTog[6].x);
    int hh=reg(ID_HELLO,366,403,330,32); fill_rr(366,403,330,32,12,hh?C_CARD2:C_CARD); txt(UI(122),380,403,302,32,12.5f,0,C_TXT,0,1,1); }
  else txt(UI(123),24,402,672,18,12,0,C_TXT3,1,1,1);
}
/* ---------- search tab (in-app results) ---------- */
static void tab_search(void){
  /* search field */
  int foc=gFocus==&edSrch; int hot=reg(ID_SRCH_IN,24,124,428,40);
  fill_rr(24,124,428,40,20,C_CARD); if(foc) stroke_rr(24.5f,124.5f,427,39,20,0x40FFFFFF,1); else if(hot) stroke_rr(24.5f,124.5f,427,39,20,0x1CFFFFFF,1);
  ic_search(46,144,16,C_TXT2);
  { float ix=64, iw=367; GraphicsState st; save_g(&st); clip_rect(ix,124,iw+8,40);
    if(!edSrch.n) txt(gSearchMusic?WL("Track or artist", "Трек или исполнитель", "歌曲或歌手"):UI(124),ix,124,iw,40,14,0,C_TXT3,0,1,1);
    else { int a,b; ed_sel(&edSrch,&a,&b); float tw=ed_measure(&edSrch,0,edSrch.n,14); float off=tw>iw-6?tw-(iw-6):0;
      if(b>a){ float x1=ix-off+ed_measure(&edSrch,0,a,14), x2=ix-off+ed_measure(&edSrch,0,b,14); fill_rr(x1,132,x2-x1,24,3,0x553A74C6); }
      txt(edSrch.b,ix-off,124,tw+40,40,14,0,C_TXT,0,1,1);
      if(foc&&gBlink){ float cx=ix-off+ed_measure(&edSrch,0,ed_caret(&edSrch),14); fill_rr(cx,134,1.7f,20,0.8f,0xFFFFFFFF); } }
    if(!edSrch.n&&foc&&gBlink) fill_rr(ix,134,1.7f,20,0.8f,0xFFFFFFFF);
    rest_g(st);
    gLayEd=&edSrch; gLayNL=1; gLayStart[0]=0; gLayIx=ix-(edSrch.n?((ed_measure(&edSrch,0,edSrch.n,14)>iw-6)?ed_measure(&edSrch,0,edSrch.n,14)-(iw-6):0):0); gLayIy=132; gLayIw=iw; gLayFs=14; gLayLineH=24; gLayScroll=0; gLayOX=gOX; gLayOY=gOY; }
  button(ID_SRCH_GO,460,124,80,40,UI(125),1);
  chip(ID_SRCH_MODE_WEB,546,124,66,40,WL("Web","Веб","网页"),!gSearchMusic);
  chip(ID_SRCH_MODE_MUSIC,615,124,81,40,WL("Music","Музыка","音乐"),gSearchMusic);
  float y0=174;
  if(gSrchLoading){ shimmer(32,y0+10,640); txt(UI(126),24,y0+100,672,30,12,0,C_TXT3,1,1,1); return; }
  if(gNRes){
    WCHAR hb[300]; _snwprintf(hb,300,gSearchMusic?WL("Tracks: %ls","Треки: %ls","曲目：%ls"):UI(127),gResQuery); txt(hb,26,y0,450,22,12,1,C_TXT2,0,1,1);
    if(!gSearchMusic) button(ID_SRCH_WEB,520,y0-2,100,24,UI(128),0); button(ID_SRCH_BACK,626,y0-2,70,24,UI(129),0);
    for(int ii=0;ii<4&&gScrollRes+ii<gNRes;ii++){ int i=gScrollRes+ii; float y=y0+28+ii*56; int h=reg(ID_SRES0+i,24,y,672,52);
      fill_rr(24,y,672,52,12,h?C_CARD2:C_CARD);
      txt(gRes[i].title,38,y+5,gSearchMusic?500:640,20,13,1,0xFF8AB4F8,0,1,1);
      if(gSearchMusic){ txt(gRes[i].snip,38,y+25,500,22,11.5f,0,C_TXT2,0,1,1); button(ID_MUSIC_YT0+i,566,y+8,119,34,L"YouTube Music",0); continue; }
      WCHAR host[120]=L""; if(gRes[i].url){ const WCHAR* u=gRes[i].url; const WCHAR* p=wcsstr(u,L"://"); p=p?p+3:u; int k=0; while(*p&&*p!='/'&&k<118) host[k++]=*p++; host[k]=0; }
      WCHAR ln[400]; _snwprintf(ln,400,L"%ls — %ls",host,gRes[i].snip?gRes[i].snip:L""); for(WCHAR* q=ln;*q;q++) if(*q=='\n') *q=' ';
      txt(ln,38,y+25,640,22,11.5f,0,C_TXT2,0,1,1); }
    if(gSearchMusic){ WCHAR hint[160]; _snwprintf(hint,160,WL("Click a track to open it in %ls · the button searches YouTube Music","Клик — открыть трек в %ls · кнопка — поиск в YouTube Music","点击曲目在 %ls 中打开 · 按钮搜索 YouTube Music"),platform_name(gPlatform)); hint[159]=0; txt(hint,24,426,672,14,10,0,C_TXT3,1,1,1); }
    if(gNRes>4){ float th=224.0f*4/gNRes; float ty=y0+28+(224-th)*gScrollRes/(float)(gNRes-4); fill_rr(700,ty,3,th,1.5f,0x40FFFFFF); }
    return;
  }
  if(gSearchMusic){
    const WCHAR* msg=gMusicState==2?WL("Search failed. Check network or try again.","Ошибка поиска. Проверьте сеть и повторите.","搜索失败。请检查网络并重试。"):
      gMusicState==1?WL("No tracks found. Try another query.","Треки не найдены. Измените запрос.","未找到歌曲，请更换关键词。"):
      WL("Find any track. Click a result to open it in your player (the service follows what is playing).","Найдите любой трек. Клик по результату откроет его в вашем плеере (сервис подстраивается под то, что играет).","查找任意曲目，点击结果即可在播放器中打开。");
    txt(msg,36,y0+24,648,100,13,0,C_TXT3,1,1,0); return;
  }
  if(gNSug){
    for(int i=0;i<gNSug&&i<6;i++){ float y=y0+i*40; int h=reg(ID_SSUG0+i,24,y,672,36);
      fill_rr(24,y,672,36,12,h?C_CARD2:C_CARD); ic_search(44,y+18,12,C_TXT3); txt(gSug[i],60,y,620,36,13,0,C_TXT,0,1,1); }
    return;
  }
  txt(UI(130),24,y0+30,672,60,12.5f,0,C_TXT3,1,1,0);
}
/* ---------- render ---------- */
static int gBWp,gBHp;
static void present(void){
  POINT dst={(LONG)lroundf(spWX.x)+gBXp,(LONG)lroundf(spWY.x)+gBYp}; SIZE sz={gBWp,gBHp}; POINT src={gBXp,gBYp};
  BLENDFUNCTION bf={AC_SRC_OVER,0,255,AC_SRC_ALPHA}; HDC sdc=GetDC(NULL);
  UpdateLayeredWindow(gW,sdc,&dst,&sz,gMemDC,&src,0,&bf,ULW_ALPHA); ReleaseDC(NULL,sdc);
}
/* glass cache: the fully open panel (glass texture x shape coverage + edge line) is pre-composed by the glass worker,
   so a resting frame is a plain memcpy; a new snapshot cross-fades in over 280 ms instead of popping */
typedef struct { BYTE* cov; BYTE* sc; } GlassMask; /* 8-bit coverage of the open shape / of its 1 px edge, device pixels */
static GlassMask gMask[3];
static BYTE *gGcCache, *gGcOld; static int gGcD=-1; static DWORD gGcFadeT0;
static void open_geom(int d,float* x,float* y){ float g=gIslandMode?10.0f:0; if(d==0){ *x=(WW-EXW)/2.0f; *y=g; } else if(d==1){ *x=g; *y=(WH-EXH)/2.0f; } else { *x=(float)(WW-EXW)-g; *y=(WH-EXH)/2.0f; } }
/* built once per dock side with the exact same GDI+ calls the frame uses, then reused by every snapshot */
static GlassMask* glass_mask(int d){
  if(d<0||d>2) return 0; GlassMask* m=&gMask[d]; if(m->cov) return m;
  size_t n=(size_t)PW*PH; BYTE* cov=malloc(n); BYTE* sc=malloc(n); BYTE* tmp=calloc(n,4); GpBitmap* bm=0; GpGraphics* g=0;
  if(cov&&sc&&tmp&&GdipCreateBitmapFromScan0(PW,PH,PW*4,PixelFormat32bppPARGB,tmp,&bm)==Ok&&bm&&GdipGetImageGraphicsContext((GpImage*)bm,&g)==Ok&&g){
    GdipSetSmoothingMode(g,SmoothingModeAntiAlias); GdipSetPixelOffsetMode(g,PixelOffsetModeHalf); GdipScaleWorldTransform(g,S,S,MatrixOrderPrepend);
    float x,y; open_geom(d,&x,&y); GpPath* p=notch_path(d,x,y,EXW,EXH,30,11);
    GpGraphics* sv=G; float sa=gA; G=g; gA=1;
    fill_path(p,0xFFFFFFFF); GdipFlush(g,FlushIntentionSync); for(size_t i=0;i<n;i++) cov[i]=tmp[i*4+3];
    GdipGraphicsClear(g,0); stroke_rr(x+0.5f,y+0.5f,EXW-1,EXH-1,30,0xFFFFFFFF,1); GdipFlush(g,FlushIntentionSync); for(size_t i=0;i<n;i++) sc[i]=tmp[i*4+3];
    G=sv; gA=sa; GdipDeletePath(p);
    m->cov=cov; m->sc=sc; cov=sc=0;
  }
  if(g) GdipDeleteGraphics(g); if(bm) GdipDisposeImage((GpImage*)bm); free(tmp); free(cov); free(sc);
  return m->cov?m:0;
}
/* a + (b-a)*t/256 on premultiplied BGRA, two channels per multiply */
static void blend_px(DWORD* dst,const DWORD* a,const DWORD* b,int n,unsigned t){ unsigned it=256-t;
  for(int i=0;i<n;i++){ DWORD x=a[i], y=b[i];
    dst[i]=((((x&0x00FF00FFu)*it+(y&0x00FF00FFu)*t)>>8)&0x00FF00FFu)|((((x>>8)&0x00FF00FFu)*it+((y>>8)&0x00FF00FFu)*t)&0xFF00FF00u); } }
static int glass_cache_blit(int d){
  if(!gGcCache||gGcD!=d) return 0;
  GdipFlush(G,FlushIntentionSync);
  unsigned t=256; if(gGcOld){ float f=(now()-gGcFadeT0)/280.0f; if(f>=1){ free(gGcOld); gGcOld=0; } else { f=c01(f); f=f*f*(3-2*f); t=(unsigned)(f*256); gSysAnim=1; } }
  for(int yy=gBYp; yy<gBYp+gBHp; yy++){ size_t o=((size_t)yy*PW+gBXp)*4;
    if(gGcOld) blend_px((DWORD*)((BYTE*)gBits+o),(const DWORD*)(gGcOld+o),(const DWORD*)(gGcCache+o),gBWp,t);
    else memcpy((BYTE*)gBits+o,gGcCache+o,(size_t)gBWp*4); }
  return 1;
}
static void render(void){
  LARGE_INTEGER rq0; QueryPerformanceCounter(&rq0);
  { float dd=gUiLastQ?(float)((double)(rq0.QuadPart-gUiLastQ)/(double)gQpf.QuadPart):0; gUiLastQ=rq0.QuadPart; if(!(dd>0)||dd>0.05f) dd=1.0f/(float)(gFrameHz>0?gFrameHz:60); if(dd<0.001f) dd=0.001f; gUiDt=dd; }
  int d=orient(); float w=clampf(spW.x,24,WW-6), h=clampf(spH.x,24,WH-6), x,y; shape_rect(d,w,h,&x,&y);
  /* dirty bounds = shape + margin (ears, shadow, overshoot) */
  float m=16, bx=x-m, by=y-m, bx2=x+w+m, by2=y+h+m;
  if(bx<0)bx=0; if(by<0)by=0; if(bx2>WW)bx2=WW; if(by2>WH)by2=WH;
  int nbx=(int)floorf(bx*S), nby=(int)floorf(by*S), nbx2=(int)ceilf(bx2*S), nby2=(int)ceilf(by2*S);
  if(nbx2>PW)nbx2=PW; if(nby2>PH)nby2=PH;
  /* clear union of old and new bounds region */
  GdipResetClip(G); GdipResetWorldTransform(G);
  int ux=min(nbx,gBXp), uy=min(nby,gBYp), ux2=max(nbx2,gBXp+gBWp), uy2=max(nby2,gBYp+gBHp);
  GdipSetClipRectI(G,ux,uy,ux2-ux,uy2-uy,CombineModeReplace); GdipGraphicsClear(G,0);
  GdipSetClipRectI(G,nbx,nby,nbx2-nbx,nby2-nby,CombineModeReplace);
  gBXp=nbx; gBYp=nby; gBWp=nbx2-nbx; gBHp=nby2-nby;
  GdipScaleWorldTransform(G,S,S,MatrixOrderPrepend);
  gNH=0; gA=1; gOX=gOY=0;
  { ARGB tg=0xFF000000|wall_cover_color(); static float ar=-1,ag,ab; if(ar<0){ ar=(float)((tg>>16)&255); ag=(float)((tg>>8)&255); ab=(float)(tg&255); }
    float k=1-expf(-gUiDt*5), dr2=((tg>>16)&255)-ar, dg2=((tg>>8)&255)-ag, db2=(tg&255)-ab; ar+=dr2*k; ag+=dg2*k; ab+=db2*k; if(fabsf(dr2)+fabsf(dg2)+fabsf(db2)>3) gSysAnim=1;
    gAcc=0xFF000000|((ARGB)(int)ar<<16)|((ARGB)(int)ag<<8)|(ARGB)(int)ab; gAcc2=lerpc(gAcc,0xFF8A5CFF,0.45f); }
  float o=c01(spOpen.x), dr=c01(spDrag.x), r=gIslandMode?fminf(w,h)/2*(1-o)+30*o:16+14*o;
  GpPath* p;
  if(dr>0.02f){ for(int k=3;k>=1;k--){ GpPath* s=rr_path(x-k*3,y-k*3+4,w+k*6,h+k*6,r+k*3); fill_path(s,((ARGB)(0x16*dr))<<24); GdipDeletePath(s);} p=rr_path(x,y,w,h,r); }
  else { if(gIslandMode){ for(int k=3;k>=1;k--){ GpPath* s=rr_path(x-k*2.5f,y-k*2.5f+3,w+k*5,h+k*5,r+k*2.5f); fill_path(s,0x12000000); GdipDeletePath(s); } } p=notch_path(d,x,y,w,h,r,11); }
  int glassOn=gGlass&&gGlassBrush&&spOpen.x>0.02f;
  float ga=glassOn?c01(spOpen.x*1.6f)*c01((now()-gGlassT0)/160.0f):0;
  GdipSetTextRenderingHint(G,glassOn?TextRenderingHintAntiAliasGridFit:TextRenderingHintClearTypeGridFit);
  if(glassOn&&gOpen&&ga<0.99f) gSysAnim=1; /* keep frames coming until the glass has faded in */
  if(gGcOld&&now()-gGcFadeT0>=280){ free(gGcOld); gGcOld=0; }
  int atRest=o>=1.0f&&dr<=0.0f&&w==EXW&&h==EXH; /* springs fully settled: the pre-composed panel is valid */
  int gcached=glassOn&&ga>=0.99f&&atRest&&glass_cache_blit(d);
  if(!gcached&&(!glassOn||ga<0.99f)){ fill_path(p,C_BG);
    if(o>0.02f&&!glassOn){ /* open panel surface: soft vertical gradient and an accent glow from the top */
      GraphicsState sg; save_g(&sg); GdipSetClipPath(G,p,CombineModeIntersect); float sa=gA; gA=o;
      { GpPointF a={0,y},b={0,y+h}; GpLineGradient* lg=0; if(GdipCreateLineBrush(&a,&b,AC(0xFF16161D),AC(0xFF0A0A0D),WrapModeTileFlipXY,&lg)==Ok){ GdipFillRectangle(G,(GpBrush*)lg,x,y,w,h); GdipDeleteBrush((GpBrush*)lg); } }
      { GpPath* el=0; GdipCreatePath(FillModeAlternate,&el); GdipAddPathEllipse(el,x-w*0.15f,y-h*0.55f,w*0.75f,h*1.0f); GpPathGradient* pg=0;
        if(GdipCreatePathGradientFromPath(el,&pg)==Ok){ ARGB c=AC(acc_a(0x30)),z=0; INT one=1; GdipSetPathGradientCenterColor(pg,c); GdipSetPathGradientSurroundColorsWithCount(pg,&z,&one); GdipFillPath(G,(GpBrush*)pg,el); GdipDeleteBrush((GpBrush*)pg); } GdipDeletePath(el); }
      gA=sa; rest_g(sg); } }
  if(!gcached&&glassOn&&ga>0.01f){ /* pre-baked blur+tint+highlight texture, 1:1 device pixels -> a single fill */
    GdipSetInterpolationMode(G,InterpolationModeNearestNeighbor); /* texture maps 1:1 to device pixels: no resampling cost */
    GdipFillPath(G,(GpBrush*)gGlassBrush,p); GdipSetInterpolationMode(G,InterpolationModeBilinear);
    if(ga<0.99f) fill_path(p,((ARGB)(BYTE)((1-ga)*255+0.5f))<<24);
    stroke_rr(x+0.5f,y+0.5f,w-1,h-1,r,0x30FFFFFF,1); }
  wall_island_streaks(G,p);
  GraphicsState st0; save_g(&st0);
  if(o>0.995f&&dr<0.01f&&fabsf(w-EXW)<0.5f&&fabsf(h-EXH)<0.5f) GdipSetClipRect(G,x,y,w,h,CombineModeIntersect); /* cheap rect clip when fully open */
  else GdipSetClipPath(G,p,CombineModeIntersect);
  reg(gOpen?ID_BG:ID_PILL,x,y,w,h);
  float ca=1-c01(o*2.5f), ta=c01(spToast.x);
  if(ca>0.01f){
    if(ta<0.99f){ gA=ca*(1-ta); draw_collapsed(d,x,y,w,h); }
    if(ta>0.01f){ gA=ca*ta; draw_toast_content(x,y,w,h); }
  }
  if(o>0.3f){
    float al=c01((o-0.35f)/0.5f);
    float ox,oy; if(d==0){ox=x+(w-EXW)/2;oy=y;} else if(d==1){ox=x;oy=y+(h-EXH)/2;} else {ox=x+w-EXW;oy=y+(h-EXH)/2;}
    oy+=(1-al)*(d==0?-12:0); ox+=(1-al)*(d==1?-12:(d==2?12:0));
    GraphicsState st; save_g(&st); GdipTranslateWorldTransform(G,ox,oy,MatrixOrderPrepend); gOX=ox; gOY=oy; gA=al; ai_origin(ox,oy);
    gGlassActive=glassOn; draw_header(); draw_tabs();
    float f=c01(spFade.x); GraphicsState st2; save_g(&st2); GdipTranslateWorldTransform(G,0,(1-f)*10,MatrixOrderPrepend); gOY=oy+(1-f)*10; gA=al*f;
    if(gAiOpen) ai_bar(); else
    switch(gTab){ case T_TR: tab_tr(); break; case T_WIN: tab_win(); break; case T_CLIP: tab_clip(); break; case T_REC: tab_rec(); break; case T_CALC: tab_calc(); break; case T_NOTE: tab_note(); break; case T_SRCH: tab_search(); break; case T_SYS: tab_sys(); break; case T_WALL: tab_wall(); break; case T_SET: tab_set(); break; }
    rest_g(st2); gOY=oy; gA=al;
    tabs_tip();
    if(spToast.x>0.02f){ float t=c01(spToast.x); gA=al*t; float tw=360; float ty=EXH-48+(1-t)*14; fill_rr((EXW-tw)/2,ty,tw,34,17,C_CARD3); if(gToastText) txt(gToastText,(EXW-tw)/2+14,ty,tw-28,34,12.5f,1,C_TXT,1,1,1); }
    rest_g(st); gOX=gOY=0; gA=1; gGlassActive=0;
  }
  ai_sync();
  DWORD rt=now()-gRipT; if(gRipT&&rt<450){ float t=rt/450.0f; gA=1; circle(gRipX,gRipY,8+60*t,((ARGB)((1-t)*40))<<24|0xFFFFFF); }
  if(gShowFps){ static LONGLONG t0; static int fc; static float fps; LARGE_INTEGER q; QueryPerformanceCounter(&q); fc++; if(!t0) t0=q.QuadPart;
    if(q.QuadPart-t0>=gQpf.QuadPart/2){ fps=fc*(float)gQpf.QuadPart/(float)(q.QuadPart-t0); fc=0; t0=q.QuadPart; }
    WCHAR fb[64]; _snwprintf(fb,64,L"%.0f fps · %.1f ms · %d Hz",fps,gRenderMs,gFrameHz); gA=1; fill_rr(x+w/2-75,y+h-20,150,16,8,0xC0000000); txt(fb,x+w/2-75,y+h-20,150,16,10,1,0xFF30D158,1,1,1); }
  rest_g(st0);
  { GpPen* pen; GdipCreatePen1(((ARGB)(0x14+(int)(0x12*o))<<24)|0xFFFFFF,1,UnitPixel,&pen); GdipDrawPath(G,pen,p); GdipDeletePen(pen); }
  GdipDeletePath(p);
  GdipFlush(G,FlushIntentionSync);
  present();
  if(gDev){ static WCHAR dir[MAX_PATH]; static int init,n; static DWORD last; static CLSID png; /* test harness: --panel-dump "dir" */
    if(!init){ init=1; WCHAR* v=wcsstr(GetCommandLineW(),L"--panel-dump \""); if(v){ v+=14; WCHAR* e=wcschr(v,L'"'); if(e&&e-v<MAX_PATH-1){ memcpy(dir,v,(e-v)*sizeof(WCHAR)); dir[e-v]=0; } } if(!png_clsid(&png)) dir[0]=0; }
    if(dir[0]&&now()-last>=400&&n<600){ last=now(); WCHAR f[MAX_PATH+32]; _snwprintf(f,MAX_PATH+32,L"%ls\\p%04d.png",dir,n++); GdipSaveImageToFile((GpImage*)gBmp,f,&png,NULL); } }
  { LARGE_INTEGER q2; QueryPerformanceCounter(&q2); gRenderMs=gRenderMs*0.8f+0.2f*(float)((q2.QuadPart-rq0.QuadPart)*1000.0/gQpf.QuadPart); }
  if(gMX>=0) gHot=hit_at(gMX,gMY);
}
static void redraw(void){ if(!gAnimOn){ gSysAnim=0; render(); if(gSysAnim&&gOpen) kick(); } } /* a hover that starts an animation keeps it running */
/* ms==10: fast mode -> frames come from the message loop (high-res waitable timer, vsync-locked);
   timer 1 stays as a 16 ms backup for modal loops (menus, drag&drop). Other values: slow periodic redraw. */
static void set_anim(int ms){ if(gAnimMs==ms) return; if(ms==10&&!gHiRes){ timeBeginPeriod(1); gHiRes=1; } if(ms!=10&&gHiRes){ timeEndPeriod(1); gHiRes=0; } gAnimMs=ms; gFast=(ms==10);
  if(ms) SetTimer(gW,1,ms==10?16:ms,0); else KillTimer(gW,1); }
static void kick(void){ if(!gAnimOn){ QueryPerformanceCounter(&gLastQ); gAnimOn=1; gFrameNext=gLastQ.QuadPart; } set_anim(10); }
static void frame_hz_update(void){
  int hz=0; HMONITOR mon=MonitorFromRect(&gMon,MONITOR_DEFAULTTOPRIMARY); MONITORINFOEXW mi; ZeroMemory(&mi,sizeof mi); mi.cbSize=sizeof mi;
  if(GetMonitorInfoW(mon,(MONITORINFO*)&mi)){ DEVMODEW dm; ZeroMemory(&dm,sizeof dm); dm.dmSize=sizeof dm; if(EnumDisplaySettingsW(mi.szDevice,ENUM_CURRENT_SETTINGS,&dm)) hz=(int)dm.dmDisplayFrequency; }
  if(hz<=1) hz=60;
  int t=hz<60?60:hz; if(t>240) t=240;
  gFrameHz=t; gFramePer=gQpf.QuadPart/t; gVsync=(t==hz);
}
/* next frame time: phase-locked right after the compositor's vblank when the display runs at our rate */
static LONGLONG frame_next(LONGLONG t){
  LONGLONG per=gFramePer;
  if(gVsync){ DWM_TIMING_INFO ti; ZeroMemory(&ti,sizeof ti); ti.cbSize=sizeof ti;
    if(DwmGetCompositionTimingInfo(NULL,&ti)==S_OK&&ti.qpcRefreshPeriod>0&&ti.qpcVBlank>0){
      LONGLONG rp=(LONGLONG)ti.qpcRefreshPeriod;
      if(rp>per*9/10&&rp<per*11/10){ LONGLONG nt=(LONGLONG)ti.qpcVBlank+gQpf.QuadPart/2000; if(nt<=t+per/2){ LONGLONG k=(t+per/2-nt)/rp+1; nt+=k*rp; } return nt; } } }
  return t+per;
}

static void tick(void){
  LARGE_INTEGER q; QueryPerformanceCounter(&q); float dt=(float)(q.QuadPart-gLastQ.QuadPart)/gQpf.QuadPart; gLastQ=q; if(dt>0.05f)dt=0.05f; if(dt<0.001f)dt=0.001f;
  DWORD n=now(); if(gToastOn&&n>gToastUntil) gToastOn=0;
  float tw,th; if(gOpen){tw=EXW;th=EXH;} else collapsed_dims(orient(),&tw,&th);
  spW.t=tw; spH.t=th; spOpen.t=gOpen?1.0f:0.0f; spHover.t=(gInside&&!gOpen&&!gDragging)?1.0f:0.0f; spToast.t=gToastOn?1.0f:0.0f; spDrag.t=gDragging?1.0f:0.0f; spTabX.t=(float)gTab; spFade.t=1;
  spTog[0].t=(float)optAuto; spTog[1].t=(float)optHideFS; spTog[2].t=(float)optClipToast; spTog[3].t=(float)optRecAudio; spTog[4].t=(float)optRecCursor; spTog[5].t=(float)optHideCap; spTog[6].t=(float)optFaceId;
  int mv=0;
  mv|=sp_step(&spOpen,dt,200,20,0.002f);
  mv|=sp_step(&spW,dt,250,24,0.3f); mv|=sp_step(&spH,dt,250,24,0.3f);
  mv|=sp_step(&spHover,dt,320,28,0.003f); mv|=sp_step(&spToast,dt,260,28,0.003f); mv|=sp_step(&spDrag,dt,300,30,0.003f);
  mv|=sp_step(&spTabX,dt,360,30,0.002f); mv|=sp_step(&spFade,dt,220,28,0.003f);
  for(int i=0;i<7;i++) mv|=sp_step(&spTog[i],dt,420,34,0.003f);
  if(!gDragging){ mv|=sp_step(&spWX,dt,170,23,0.4f); mv|=sp_step(&spWY,dt,170,23,0.4f); }
  gSysAnim=0; render();
  int fast=mv||(gSysAnim&&gOpen)||gTrLoading||gSrchLoading||(gRipT&&n-gRipT<450)||gDragging||gVolDrag;
  int slow=!gHidden&&(n<gVolShowUntil+300||gPlaying||(gRecOn&&!gOpen)||gToastOn||(gOpen&&gTab==T_REC&&gRecOn)||(gSpLoading&&gOpen));
  if(fast) set_anim(10);
  else if(gToastOn&&gToastKind==5) set_anim(16);
  else if(slow) set_anim((gToastOn&&gToastKind==1)||gPlaying?66:250);
  else { set_anim(0); gAnimOn=0; }
}

/* ---------- state ---------- */
static void set_focus_for_tab(void){ gFocus=gTab==T_TR?&edTr:(gTab==T_NOTE?&edNote:(gTab==T_SRCH?&edSrch:0)); }
static void set_tab(int t){ if(t<0||t>=NT) return; if(t!=gTab) gRgbOpen=0; gAiOpen=0; if(t!=gTab){ gTab=t; spFade.x=0; spFade.v=0; } if(t==T_WIN) refresh_wins(); set_focus_for_tab(); kick(); }
/* frosted glass, all heavy work off the UI thread.
   worker: capture what is behind the panel (our window excluded from capture) -> box-downscale x8 -> blur -> saturation
   -> hash (unchanged background = nothing to do) -> bake tint + highlight into a device-size texture -> pre-compose the resting panel.
   UI thread: only swaps pointers; a changed background cross-fades in. Live refresh runs only when the windows behind
   changed (or every few seconds while idle), without CAPTUREBLT (no cursor flicker). */
typedef struct { int id, live, bakeonly, level, tint, dock, d, dw, dh, pw, ph, skip; float s; RECT src; BYTE* px; unsigned hash, prev; GlassMask* mask; BYTE* tex; BYTE* cache; } GlassJob;
static unsigned gGlassHash, gBehindSig; static int gGlassBusy, gGlassCapId; static DWORD gGlassBusyT, gGlassLastCap;
static BYTE* gGlassSmall; static int gGlassSmallW, gGlassSmallH; static BYTE* gGlassTexPx;
static void glass_blur(BYTE* px,int dw,int dh,int level){
  BYTE* tmp=malloc((size_t)dw*dh*4); if(!tmp) return;
  int np=(level==1?2:(level==2?3:4)); for(int pass=0;pass<np;pass++){
    for(int y=0;y<dh;y++) for(int x=0;x<dw;x++){ int s0=0,s1=0,s2=0,c=0; for(int k=-2;k<=2;k++){ int xx=x+k; if(xx<0)xx=0; if(xx>=dw)xx=dw-1; BYTE* q=px+(y*dw+xx)*4; s0+=q[0]; s1+=q[1]; s2+=q[2]; c++; } BYTE* d=tmp+(y*dw+x)*4; d[0]=s0/c; d[1]=s1/c; d[2]=s2/c; d[3]=255; }
    for(int y=0;y<dh;y++) for(int x=0;x<dw;x++){ int s0=0,s1=0,s2=0,c=0; for(int k=-2;k<=2;k++){ int yy=y+k; if(yy<0)yy=0; if(yy>=dh)yy=dh-1; BYTE* q=tmp+(yy*dw+x)*4; s0+=q[0]; s1+=q[1]; s2+=q[2]; c++; } BYTE* d=px+(y*dw+x)*4; d[0]=s0/c; d[1]=s1/c; d[2]=s2/c; d[3]=255; }
  }
  free(tmp);
}
/* bilinear upscale of the blurred snapshot to the device-size canvas (slightly zoomed like before: -4..+4 px margin),
   then tint + 6% white + top highlight band; all of it is one affine step per row */
static void glass_bake_px(const BYTE* src,int dw,int dh,BYTE* out,int pw,int ph,float s,int level,int tint,int dock){
  static const BYTE TA[4]={255,0x40,0x5C,0x7A}; static const ARGB TT[4]={0x000000,0x0A1430,0x2A1808,0x1C1C1E};
  float ta=TA[level&3]/255.0f, wa=16/255.0f; ARGB tc=TT[tint&3]; float tcc[3]={(float)(tc&255),(float)((tc>>8)&255),(float)((tc>>16)&255)};
  int* xi=malloc(sizeof(int)*pw); int* xf=malloc(sizeof(int)*pw); int* row=malloc(sizeof(int)*dw*3);
  if(!xi||!xf||!row){ free(xi); free(xf); free(row); memset(out,0,(size_t)pw*ph*4); return; }
  float kx=dw/(pw+8*s), ky=dh/(ph+8*s);
  for(int X=0;X<pw;X++){ float u=(X+0.5f+4*s)*kx-0.5f; if(u<0) u=0; int i0=(int)u; float f=u-i0; if(i0>=dw-1){ i0=dw-1; f=0; } xi[X]=i0; xf[X]=(int)(f*256+0.5f); }
  float py=(dock==0?0:(WH-EXH)/2.0f)*s, band=120*s;
  for(int Y=0;Y<ph;Y++){
    float v=(Y+0.5f+4*s)*ky-0.5f; if(v<0) v=0; int j0=(int)v; float fy=v-j0; if(j0>=dh-1){ j0=dh-1; fy=0; } int j1=j0+1<dh?j0+1:j0, wy=(int)(fy*256+0.5f);
    const BYTE* r0=src+(size_t)j0*dw*4; const BYTE* r1=src+(size_t)j1*dw*4;
    for(int x=0;x<dw;x++) for(int c=0;c<3;c++) row[x*3+c]=r0[x*4+c]*(256-wy)+r1[x*4+c]*wy;
    float yc=Y+0.5f, sa=(yc>=py&&yc<py+band)?(0x1C/255.0f)*(1-(yc-py)/band):0;
    int M=(int)((1-ta)*(1-wa)*(1-sa)*65536+0.5f), A[3];
    for(int c=0;c<3;c++) A[c]=(int)((((tcc[c]*ta)*(1-wa)+255*wa)*(1-sa)+255*sa)*65536+0.5f);
    BYTE* o=out+(size_t)Y*pw*4;
    for(int X=0;X<pw;X++){ int i0=xi[X], i1=i0+1<dw?i0+1:i0, fx=xf[X]; const int* a=row+i0*3; const int* b=row+i1*3;
      for(int c=0;c<3;c++){ int cv=(a[c]*(256-fx)+b[c]*fx+32768)>>16; int ov=(cv*M+A[c]+32768)>>16; o[X*4+c]=(BYTE)(ov>255?255:ov); }
      o[X*4+3]=255; } }
  free(xi); free(xf); free(row);
}
/* resting panel = texture x shape coverage, then the 0x30 white edge line on top (premultiplied) */
static void glass_compose(const BYTE* tex,const GlassMask* m,BYTE* out,size_t n){
  for(size_t i=0;i<n;i++){ unsigned c=m->cov[i], s=m->sc[i]; BYTE* o=out+i*4;
    if(!(c|s)){ o[0]=o[1]=o[2]=o[3]=0; continue; }
    const BYTE* t=tex+i*4; unsigned as=(s*0x30+127)/255, ia=255-as;
    for(int k=0;k<3;k++){ unsigned b=(t[k]*c+127)/255; o[k]=(BYTE)(as+(b*ia+127)/255); }
    o[3]=(BYTE)(as+(c*ia+127)/255); }
}
static DWORD WINAPI glass_thread(void* p){
  GlassJob* j=p;
  if(!j->bakeonly){
    DwmFlush();
    int sw=j->src.right-j->src.left, sh=j->src.bottom-j->src.top, dw=j->dw, dh=j->dh;
    HDC sdc=GetDC(0); HDC m1=CreateCompatibleDC(sdc);
    BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=sw; bi.bmiHeader.biHeight=-sh; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32;
    void* bits=0; HBITMAP hb=CreateDIBSection(m1,&bi,DIB_RGB_COLORS,&bits,0,0);
    if(hb&&bits){ HGDIOBJ o1=SelectObject(m1,hb); BitBlt(m1,0,0,sw,sh,sdc,j->src.left,j->src.top,SRCCOPY); GdiFlush(); SelectObject(m1,o1); }
    PostMessageW(gW,WM_GLASSCAP,(WPARAM)j->id,0); /* pixels are in: the panel may appear in screen captures again right away */
    BYTE* px=(hb&&bits)?malloc((size_t)dw*dh*4):0;
    if(px){ BYTE* sp=bits;
      for(int y=0;y<dh;y++){ int y0=y*sh/dh, y1=(y+1)*sh/dh; if(y1<=y0) y1=y0+1;
        for(int x=0;x<dw;x++){ int x0=x*sw/dw, x1=(x+1)*sw/dw; if(x1<=x0) x1=x0+1; unsigned s0=0,s1=0,s2=0,c=0;
          for(int yy=y0;yy<y1;yy+=2){ const BYTE* r=sp+((size_t)yy*sw+x0)*4; for(int xx=x0;xx<x1;xx+=2,r+=8){ s0+=r[0]; s1+=r[1]; s2+=r[2]; c++; } }
          BYTE* d=px+((size_t)y*dw+x)*4; d[0]=(BYTE)(s0/c); d[1]=(BYTE)(s1/c); d[2]=(BYTE)(s2/c); d[3]=255; } }
      glass_blur(px,dw,dh,j->level);
      for(int i=0;i<dw*dh;i++){ BYTE* q=px+i*4; float l=0.114f*q[0]+0.587f*q[1]+0.299f*q[2]; for(int c=0;c<3;c++){ float v=l+(q[c]-l)*1.8f; q[c]=(BYTE)(v<0?0:(v>255?255:v)); } q[3]=255; }
      { unsigned hh=2166136261u; for(int i=0;i<dw*dh*4;i+=4){ hh=(hh^(px[i]>>2))*16777619u; hh=(hh^(px[i+1]>>2))*16777619u; hh=(hh^(px[i+2]>>2))*16777619u; } j->hash=hh; }
      j->px=px; }
    if(hb) DeleteObject(hb); DeleteDC(m1); ReleaseDC(0,sdc);
    if(j->px&&j->live==1&&j->hash==j->prev) j->skip=1; /* background did not change: keep what is on screen */
  }
  if(j->px&&!j->skip){ size_t n=(size_t)j->pw*j->ph; j->tex=malloc(n*4);
    if(j->tex){ glass_bake_px(j->px,j->dw,j->dh,j->tex,j->pw,j->ph,j->s,j->level,j->tint,j->dock);
      if(j->mask){ j->cache=malloc(n*4); if(j->cache) glass_compose(j->tex,j->mask,j->cache,n); } } }
  if(!PostMessageW(gW,WM_GLASSDONE,0,(LPARAM)j)){ free(j->px); free(j->tex); free(j->cache); free(j); }
  return 0;
}
/* texture for the animated (non-resting) frames: a GDI+ texture brush over the worker's pixels */
static void glass_set_tex(BYTE* px){
  if(gGlassBrush){ GdipDeleteBrush((GpBrush*)gGlassBrush); gGlassBrush=0; }
  if(gGlassTex){ GdipDisposeImage((GpImage*)gGlassTex); gGlassTex=0; }
  free(gGlassTexPx); gGlassTexPx=0; if(!px) return; gGlassTexPx=px;
  if(GdipCreateBitmapFromScan0(PW,PH,PW*4,PixelFormat32bppPARGB,px,&gGlassTex)==Ok&&gGlassTex){
    if(GdipCreateTexture((GpImage*)gGlassTex,WrapModeClamp,&gGlassBrush)==Ok&&gGlassBrush) GdipScaleTextureTransform(gGlassBrush,1.0f/S,1.0f/S,MatrixOrderPrepend); else gGlassBrush=0; }
}
static void glass_drop_shown(void){ glass_set_tex(0); free(gGcCache); gGcCache=0; free(gGcOld); gGcOld=0; gGcD=-1; }
static void glass_free_all(void){ glass_drop_shown(); free(gGlassSmall); gGlassSmall=0; gGlassHash=0; gGlassJobId++; gGlassBusy=0; }
static int glass_resting(void){ return gOpen&&spOpen.x>=1.0f&&spDrag.x<=0.0f&&spW.x==EXW&&spH.x==EXH; }
static void glass_done(GlassJob* j){
  if(j->id==gGlassCapId&&!optHideCap) SetWindowDisplayAffinity(gW,0);
  if(j->id==gGlassJobId){ gGlassBusy=0;
    if(gGlass&&j->tex&&!j->skip){
      if(!j->bakeonly&&j->px){ free(gGlassSmall); gGlassSmall=j->px; gGlassSmallW=j->dw; gGlassSmallH=j->dh; gGlassHash=j->hash; j->px=0; }
      int shown=j->live&&j->cache&&gGcCache&&gGcD==j->d&&glass_resting()&&now()-gGlassT0>=160;
      glass_set_tex(j->tex); j->tex=0;
      if(shown){ free(gGcOld); gGcOld=gGcCache; gGcFadeT0=now(); } else { free(gGcCache); free(gGcOld); gGcOld=0; }
      gGcCache=j->cache; gGcD=j->cache?j->d:-1; j->cache=0;
      if(!j->live) gGlassT0=now();
      kick(); }
  }
  free(j->px); free(j->tex); free(j->cache); free(j);
}
static void glass_run(GlassJob* j){
  gGlassBusy=1; gGlassBusyT=now();
  HANDLE h=CreateThread(0,0,glass_thread,j,0,0); if(h){ CloseHandle(h); return; }
  if(j->id==gGlassCapId&&!optHideCap) SetWindowDisplayAffinity(gW,0); gGlassBusy=0; free(j->px); free(j);
}
/* cheap signature of the windows behind the open panel: z-order, position, title (InternalGetWindowText sends no messages) */
typedef struct { RECT r; unsigned h; int n; } BehindCtx;
static BOOL CALLBACK behind_cb(HWND w,LPARAM lp){
  BehindCtx* c=(BehindCtx*)lp; if(w==gW||!IsWindowVisible(w)||IsIconic(w)) return TRUE;
  DWORD cl=0; if(DwmGetWindowAttribute(w,14 /* DWMWA_CLOAKED */,&cl,sizeof cl)==S_OK&&cl) return TRUE;
  RECT wr,ir; if(!GetWindowRect(w,&wr)||!IntersectRect(&ir,&wr,&c->r)) return TRUE;
  unsigned h=c->h; h=(h^(unsigned)(UINT_PTR)w)*16777619u; h=(h^(unsigned)wr.left)*16777619u; h=(h^(unsigned)wr.top)*16777619u; h=(h^(unsigned)wr.right)*16777619u; h=(h^(unsigned)wr.bottom)*16777619u;
  WCHAR t[96]; int n=InternalGetWindowText(w,t,96); for(int i=0;i<n;i++) h=(h^t[i])*16777619u;
  c->h=h; if(++c->n>=24) return FALSE;
  if(EqualRect(&ir,&c->r)&&!(GetWindowLongW(w,GWL_EXSTYLE)&(WS_EX_LAYERED|WS_EX_TRANSPARENT))) return FALSE; /* covers everything below */
  return TRUE;
}
static unsigned behind_sig(void){
  float wx,wy; dock_pos(gDock,gAlong,1,&wx,&wy); BehindCtx c; c.r.left=(LONG)wx; c.r.top=(LONG)wy; c.r.right=c.r.left+PW; c.r.bottom=c.r.top+PH; c.h=2166136261u; c.n=0;
  EnumWindows(behind_cb,(LPARAM)&c); return c.h;
}
static void glass_capture_x(int live); /* live: 0 = panel opening, 1 = background refresh, 2 = forced (glass level changed) */
static void glass_capture(void){ glass_capture_x(0); }
static void glass_capture_x(int live){
  if(!gGlass||!gW) return;
  float wx,wy; dock_pos(gDock,gAlong,1,&wx,&wy);
  GlassJob* j=calloc(1,sizeof *j); if(!j) return;
  j->id=++gGlassJobId; j->live=live; j->level=gGlass; j->tint=gGlassTint; j->dock=gDock; j->d=gDock; j->pw=PW; j->ph=PH; j->s=S; j->prev=gGlassHash;
  j->src.left=(LONG)wx; j->src.top=(LONG)wy; j->src.right=j->src.left+PW; j->src.bottom=j->src.top+PH;
  j->dw=PW/8; j->dh=PH/8; if(j->dw<8||j->dh<8){ free(j); return; }
  j->mask=glass_mask(j->d);
  if(!live) glass_drop_shown(); /* never show a stale snapshot on open */
  gBehindSig=behind_sig(); gGlassLastCap=now();
  gGlassCapId=j->id; if(!optHideCap) SetWindowDisplayAffinity(gW,0x11);
  glass_run(j);
}
static void glass_rebake(void){ /* tint changed: re-bake the last snapshot, no new capture */
  if(!gGlass) return; if(!gGlassSmall){ glass_capture_x(gOpen?2:0); return; }
  GlassJob* j=calloc(1,sizeof *j); if(!j) return; size_t n=(size_t)gGlassSmallW*gGlassSmallH*4; j->px=malloc(n); if(!j->px){ free(j); return; } memcpy(j->px,gGlassSmall,n);
  j->id=++gGlassJobId; j->live=2; j->bakeonly=1; j->level=gGlass; j->tint=gGlassTint; j->dock=gDock; j->d=gDock; j->pw=PW; j->ph=PH; j->s=S; j->dw=gGlassSmallW; j->dh=gGlassSmallH; j->mask=glass_mask(j->d);
  glass_run(j);
}
static void island_set(int m){ if(m==gIslandMode) return; gIslandMode=m; save_settings(); for(int i=0;i<3;i++){ free(gMask[i].cov); free(gMask[i].sc); gMask[i].cov=gMask[i].sc=0; } glass_drop_shown(); if(gGlass&&gOpen) glass_capture(); upd_win_target(); kick(); }
static void vol_from_mouse(int id,float mx,float my){ Hit* h=hit_find(id); if(!h) return; float v; if(h->h>h->w) v=1-(my-(h->y+6))/(h->h-12); else v=(mx-(h->x+6))/(h->w-12); vol_set(c01(v)); }
static void set_open(int o){
  if(o==gOpen) return; gOpen=o; gAway=0;
  if(o){ if(gHidden){ ShowWindow(gW,SW_SHOWNOACTIVATE); gHidden=0; } glass_capture(); SetTimer(gW,20,700,0); if(gTab==T_WIN) refresh_wins(); set_focus_for_tab(); gBlink=1; SetTimer(gW,3,530,0); KillTimer(gW,9); }
  else { gAiOpen=0; notes_save(); KillTimer(gW,20); KillTimer(gW,3); gFocus=0; SetTimer(gW,9,3000,0); }
  upd_win_target(); kick();
}
static void apply_capture_hide(void){ if(gW) SetWindowDisplayAffinity(gW,optHideCap?0x11:0); }
static void srch_submit(void){ if(!edSrch.n) return; WCHAR q[256]; int n=edSrch.n<255?edSrch.n:255; memcpy(q,edSrch.b,n*2); q[n]=0; KillTimer(gW,12); srch_clear_sug(); start_results(q); }
static void on_click(int id){
  if(id==ID_PILL){ set_open(1); return; }
  if(id==ID_WALL_ON){
    if(gWall.enabled){ gWall.restore=0; wall_save(); wall_disable(); }
    else if(!wall_enable()) wall_report_error();
    else { gWall.restore=1; wall_save(); if(!optAuto){ autostart_set(1); optAuto=autostart_get(); if(!optAuto) toast(WL("Could not enable Windows startup","Не удалось включить автозапуск","无法启用开机启动"),3); } }
    kick(); return;
  }
  if(id==ID_WALL_ALBUM){ wall_cancel_search(); wall_stop_decoder(); if(gAutoPath[0]){DeleteFileW(gAutoPath);gAutoPath[0]=0;} gWall.mode=0; wall_save(); kick(); return; }
  if(id==ID_WALL_VIDEO){ wall_cancel_search(); if(!gWall.path[0]) wall_choose(); else { gWall.mode=1; wall_save(); if(gWall.enabled) wall_start_decoder(); } kick(); return; }
  if(id==ID_WALL_FILE){ wall_choose(); kick(); return; }
  if(id==ID_WALL_AUTO){ wall_cancel_search(); wall_stop_decoder(); if(gAutoPath[0]){DeleteFileW(gAutoPath);gAutoPath[0]=0;} gWall.mode=2; wall_save(); wall_search_tick(); kick(); return; }
  if(id==ID_RGB_AUTO||id==ID_RGB_FIXED||id==ID_RGB_OFF||id==ID_RGB_MUSIC){ gEdgeMode=id==ID_RGB_AUTO?1:id==ID_RGB_FIXED?2:id==ID_RGB_MUSIC?3:0; wall_save(); kick(); return; }
  if(id==ID_RGB_PICK){ rgb_open(); return; }
  if(id==ID_RGB_DONE){ gRgbOpen=0; wall_save(); kick(); return; }
  if(id>=ID_RGB_PRE0&&id<ID_RGB_PRE0+16){ DWORD c=RGB_PRESETS[id-ID_RGB_PRE0]; rgb_hsv(c); rgb_apply(c); wall_save(); return; }
  if(id==ID_RGB_WIDTH){ gEdgeWidth=(gEdgeWidth+1)%3; wall_save(); kick(); return; }
  if(id==ID_RGB_POWER){ gEdgePower=(gEdgePower+1)%3; wall_save(); kick(); return; }

  if(id==ID_ST_CAR){ gSt.carousel=!gSt.carousel; wall_save(); kick(); return; }
  if(id==ID_ST_LIST){ gSt.hideList=!gSt.hideList; wall_save(); kick(); return; }
  if(id>=ID_SET_LANG0&&id<ID_SET_LANG0+NUI){ gUiLang=id-ID_SET_LANG0; save_settings(); kick(); return; }
  if(id>=ID_SET_ISL0&&id<ID_SET_ISL0+2){ island_set(id-ID_SET_ISL0); return; }
  if(id==ID_AI_IC0||id==ID_AI_IC0+1){ ai_toggle(id-ID_AI_IC0); return; }
  if(id==ID_AI_CLOSE){ gAiOpen=0; kick(); return; }
  if(id==ID_AI_NEW){ ai_new_chat(); return; } if(id==ID_AI_RELOAD){ ai_reload(); return; } if(id==ID_AI_EXT){ ai_external(); return; }
  if(id>=ID_UILANG0&&id<ID_UILANG0+3){ gUiLang=id-ID_UILANG0; save_settings(); kick(); return; }
  if(id>=ID_TAB0&&id<ID_TAB0+NT){ set_tab(id-ID_TAB0); return; }
  if(id>=ID_M_PREV&&id<=ID_M_NEXT){ music_cmd(id-ID_M_PREV); return; }
  if(id==ID_TR_IN){ gFocus=&edTr; }
  else if(id==ID_NOTE){ gFocus=&edNote; }
  else if(id==ID_SRCH_MODE_WEB||id==ID_SRCH_MODE_MUSIC){
    int mode=id==ID_SRCH_MODE_MUSIC; if(mode!=gSearchMusic){ gSearchMusic=mode; ++gResId; ++gSugId; KillTimer(gW,12); gSrchLoading=0; gMusicState=0; srch_clear_res(); srch_clear_sug(); gResQuery[0]=0; gScrollRes=0; gFocus=&edSrch; } }
  else if(id==ID_SRCH_IN){ gFocus=&edSrch; }
  else if(id==ID_SRCH_GO){ srch_submit(); }
  else if(id==ID_SRCH_WEB){ if(gResQuery[0]) srch_open_browser(gResQuery); else if(edSrch.n) srch_open_browser(edSrch.b); }
  else if(id==ID_SRCH_BACK){ ++gResId; gSrchLoading=0; gMusicState=0; srch_clear_res(); gResQuery[0]=0; gFocus=&edSrch; }
  else if(id>=ID_MUSIC_YT0&&id<ID_MUSIC_YT0+8){ int i=id-ID_MUSIC_YT0; if(gSearchMusic&&i<gNRes) music_open_youtube(gRes[i].title,gRes[i].snip); }
  else if(id>=ID_SSUG0&&id<ID_SSUG0+8){ int i=id-ID_SSUG0; if(i<gNSug){ ed_set(&edSrch,gSug[i]); srch_submit(); } }
  else if(id>=ID_SRES0&&id<ID_SRES0+8&&gSearchMusic){ int i=id-ID_SRES0; if(i<gNRes) st_open_search(gRes[i].title,gRes[i].snip); }
  else if(id>=ID_SRES0&&id<ID_SRES0+8){ int i=id-ID_SRES0; if(i<gNRes&&gRes[i].url){ WCHAR* u=gRes[i].url; if((gSearchMusic?music_safe_url(u):(!wcsncmp(u,L"https://",8)||!wcsncmp(u,L"http://",7))) && (INT_PTR)ShellExecuteW(0,L"open",u,0,0,SW_SHOW)<=32) toast(WL("Could not open browser","Не удалось открыть браузер","无法打开浏览器"),3); } }
  else if(id==ID_REC_HIDE){ optHideCap=!optHideCap; save_settings(); apply_capture_hide(); toast(optHideCap?UI(131):UI(132),0); }
  else if(id>=ID_GLASS0&&id<ID_GLASS0+4){ int was=gGlass; gGlass=id-ID_GLASS0; save_settings(); if(gGlass==was){} else if(!gGlass) glass_free_all(); else if(was&&gGlassSmall) glass_capture_x(2); else glass_capture(); }
  else if(id==ID_GLASST){ gGlassTint=(gGlassTint+1)%4; save_settings(); glass_rebake(); }
  else if(id==ID_VOL_MUTE){ vol_mute_toggle(); }
  else if(id==ID_TR_PASTE){ WCHAR* c=clip_get(); if(c){ ed_set(&edTr,c); free(c); start_translate(); } gFocus=&edTr; }
  else if(id==ID_TR_CLEAR){ ed_set(&edTr,L""); free(gTrOut); gTrOut=0; gTrLang[0]=0; gTrId++; gSpId++; gTrLoading=0; gSpLoading=0; free(gSpFix); gSpFix=0; gSpChecked=0; gFocus=&edTr; }
  else if(id==ID_TR_SWAP){ if(gTrOut&&*gTrOut){ WCHAR* o=wd(gTrOut); int nl=0; for(int i=1;i<NLANG;i++){ char lc[8]; _snprintf(lc,8,"%ls",gTrLang); lc[7]=0; if(!_stricmp(lc,LANGC[i])) nl=i; } ed_set(&edTr,o); free(o); gLang=nl; start_translate(); } }
  else if(id==ID_TR_COPY){ if(gTrOut&&*gTrOut){ clip_set(gTrOut); toast(UI(133),0); } }
  else if(id==ID_TR_FIX){ if(gSpFix){ WCHAR* f=wd(gSpFix); ed_set(&edTr,f); free(f); toast(UI(134),0); start_translate(); gSpChecked=1; } }
  else if(id==ID_LANG_MORE){ gLangGrid=!gLangGrid; kick(); }
  else if(id>=ID_LANG0&&id<ID_LANG0+NLANG){ gLang=id-ID_LANG0; gLangGrid=0; save_settings(); start_translate(); }
  else if(id>=ID_WIN0&&id<ID_WIN0+64){ int i=id-ID_WIN0; if(i<gNWin){ HWND h=gWins[i].h; set_open(0); if(IsIconic(h)) ShowWindow(h,SW_RESTORE); SetForegroundWindow(h); } }
  else if(id>=ID_WINX0&&id<ID_WINX0+64){ int i=id-ID_WINX0; if(i<gNWin){ PostMessageW(gWins[i].h,WM_CLOSE,0,0); SetTimer(gW,8,400,0); } }
  else if(id>=ID_CLIPS0&&id<ID_CLIPS0+30){ int i=id-ID_CLIPS0; if(i<gNClip){ if((GetKeyState(VK_SHIFT)&0x8000)&&!gClip[i].sel) clip_sel_range(i); else clip_sel_toggle(i); } }
  else if(id>=ID_CLIP0&&id<ID_CLIP0+30){ int i=id-ID_CLIP0; if(i<gNClip){ int sh=(GetKeyState(VK_SHIFT)&0x8000)!=0, ct=(GetKeyState(VK_CONTROL)&0x8000)!=0;
      if(sh&&!gClip[i].sel) clip_sel_range(i); else if(sh||ct||clip_nsel()) clip_sel_toggle(i); /* picking mode: a click picks / unpicks */
      else { gIgnoreUntil=now()+700; if(gClip[i].img) set_clip_image(&gClip[i]); else { WCHAR* t=wd(gClip[i].t); clip_set(t); free(t); } toast(gClip[i].img?UI(135):UI(136),0); } } }
  else if(id==ID_CLIP_ALL){ clip_sel_all(); }
  else if(id==ID_CLIP_NONE){ clip_sel_none(); }
  else if(id==ID_CLIP_DEL){ int n=clip_nsel(); clip_del_sel(); if(n){ WCHAR t[48]; _snwprintf(t,48,UI(137),n); toast(t,0); } }
  else if(id>=ID_CLIPX0&&id<ID_CLIPX0+30){ clip_hist_del(id-ID_CLIPX0); if(gScrollClip>0&&gScrollClip>gNClip-6) gScrollClip--; }
  else if(id==ID_CLIP_CLEAR){ while(gNClip) clip_hist_del(0); gScrollClip=0; }
  else if(id==ID_REC_MAIN){ if(gRecOn) rec_stop(); else if(!gRecBusy){ set_open(0); SetTimer(gW,10,450,0); } }
  else if(id==ID_REC_PAUSE) rec_pause();
  else if(id==ID_REC_STOP) rec_stop();
  else if(id==ID_REC_FOLDER){ rec_dir(); ShellExecuteW(0,L"open",gRecDir,0,0,SW_SHOW); set_open(0); }
  else if(id>=ID_REC_Q0&&id<ID_REC_Q0+4){ if(!gRecOn){ gRecQ=id-ID_REC_Q0; save_settings(); } }
  else if(id==ID_REC_AUD){ if(!gRecOn){ optRecAudio=!optRecAudio; save_settings(); } }
  else if(id==ID_REC_CUR){ optRecCursor=!optRecCursor; save_settings(); }
  else if(id>=ID_CALC0&&id<ID_CALC0+19){ calc_press(CKV[id-ID_CALC0]); }
  else if(id==ID_CALCH0+9){ calc_press(8); }
  else if(id>=ID_CALCH0&&id<ID_CALCH0+6){ WCHAR* e=wcsstr(gCalcHist[id-ID_CALCH0],L" = "); if(e){ int j=0; for(WCHAR* p=e+3;*p&&j<120;p++) if(*p!=0xA0) gCalc[j++]=*p; gCalc[j]=0; gCalcN=j; gCalcJust=1; } }
  else if(id>=ID_SYS0&&id<ID_SYS0+9){ int i=id-ID_SYS0; if(i==0||i==2||i==3){ gPendingSys=i; set_open(0); SetTimer(gW,5,i==2?700:400,0); } else { if(i!=8) set_open(0); sys_action(i); } }
  else if(id==ID_VOLD) vol_nudge(-0.06f); else if(id==ID_VOLM) vol_mute_toggle(); else if(id==ID_VOLU) vol_nudge(0.06f);
  else if(id==ID_TOG0){ optAuto=!optAuto; autostart_set(optAuto); }
  else if(id==ID_TOG0+1){ optHideFS=!optHideFS; save_settings(); }
  else if(id==ID_TOG0+2){ optClipToast=!optClipToast; save_settings(); }
  else if(id==ID_FACE){ optFaceId=!optFaceId; save_settings(); if(optFaceId) face_anim(); }
  else if(id==ID_HELLO){ set_open(0); ShellExecuteW(0,L"open",L"ms-settings:signinoptions",0,0,SW_SHOWNORMAL); }
  kick();
}
static void srch_submit(void);
static void ed_changed(void){ if(gFocus) gFocus->multi=0; if(gFocus==&edSrch){ ++gResId; ++gSugId; gSrchLoading=0; gMusicState=0; srch_clear_res(); srch_clear_sug(); gResQuery[0]=0; } if(gFocus==&edTr){ SetTimer(gW,4,600,0); free(gSpFix); gSpFix=0; gSpChecked=0; } if(gFocus==&edNote) gNotesDirty=1; if(gFocus==&edSrch&&!gSearchMusic){ SetTimer(gW,12,220,0); } gBlink=1; }
/* caret navigation (arrows/home/end/delete) */
static int ed_key(Ed* e,WPARAM vk){
  if(!e) return 0; int sh=(GetKeyState(VK_SHIFT)&0x8000)!=0, ct=(GetKeyState(VK_CONTROL)&0x8000)!=0; int a,b; ed_sel(e,&a,&b);
  if(e->all){ e->all=0; e->anc=0; e->cur=e->n; }
  int c=e->cur; int moved=1;
  if(vk==VK_LEFT){ if(!sh&&b>a) c=a; else if(c>0){ c--; if(ct){ while(c>0&&e->b[c-1]==' ') c--; while(c>0&&e->b[c-1]!=' '&&e->b[c-1]!='\n') c--; } } }
  else if(vk==VK_RIGHT){ if(!sh&&b>a) c=b; else if(c<e->n){ c++; if(ct){ while(c<e->n&&e->b[c]!=' '&&e->b[c]!='\n') c++; while(c<e->n&&e->b[c]==' ') c++; } } }
  else if(vk==VK_HOME){ if(ct) c=0; else { int l=ed_line_of(c); if(gLayEd==e) c=gLayStart[l]; else { while(c>0&&e->b[c-1]!='\n') c--; } } }
  else if(vk==VK_END){ if(ct) c=e->n; else { if(gLayEd==e){ int l=ed_line_of(c); int le=(l+1<gLayNL)?gLayStart[l+1]:e->n; if(le>gLayStart[l]&&le<=e->n&&le>0&&(e->b[le-1]=='\n'||(l+1<gLayNL&&e->b[le-1]==' '))) le--; c=le; } else { while(c<e->n&&e->b[c]!='\n') c++; } } }
  else if(vk==VK_UP||vk==VK_DOWN){ if(gLayEd==e){ int l=ed_line_of(c); int nl2=l+(vk==VK_UP?-1:1); if(nl2<0) c=0; else if(nl2>=gLayNL) c=e->n; else { float cx=gLayIx+ed_measure(e,gLayStart[l],c,gLayFs); float cy=gLayIy-gLayScroll+nl2*gLayLineH+gLayLineH/2; c=ed_hit(cx,cy); } } }
  else if(vk==VK_DELETE){ if(!ed_del_sel(e)){ if(c<e->n) ed_del_range(e,c,c+1); } ed_changed(); redraw(); return 1; }
  else moved=0;
  if(!moved) return 0;
  e->cur=c; if(!sh) e->anc=c; e->multi=0; gBlink=1; redraw(); return 1;
}
static void on_char(WCHAR c){
  if(gOpen&&gTab==T_CALC){
    if(c==3){ double v; if(gCalcN&&calc_eval(gCalc,&v)==1){ WCHAR r[64]; calc_fmt(v,r,64); clip_set(r); toast(UI(138),0);} return; }
    if(c==0x16){ WCHAR* s=clip_get(); if(s){ for(WCHAR* p=s;*p;p++) if((*p>='0'&&*p<='9')||*p==','||*p=='.'||c_isop(*p)||*p=='('||*p==')'||*p=='%') calc_press(*p); free(s);} redraw(); return; }
    if(c==13||c=='=') calc_press('='); else if(c==8) calc_press(8);
    else if((c>='0'&&c<='9')||c=='+'||c=='-'||c=='*'||c=='/'||c=='.'||c==','||c=='%'||c=='('||c==')') calc_press(c);
    else if(c=='c'||c=='C'||c==0x441||c==0x421) calc_press('C');
    redraw(); return;
  }
  Ed* e=gFocus; if(!e) return;
  if(c==1){ e->all=0; e->anc=0; e->cur=e->n; }
  else if(c==3){ int a,b; ed_sel(e,&a,&b); if(e->n){ ed_copy_sel(e); toast(b>a?UI(139):UI(140),0);} }
  else if(c==0x18){ int a,b; ed_sel(e,&a,&b); if(b>a){ ed_copy_sel(e); ed_del_sel(e); ed_changed(); toast(UI(141),0); } else if(e->n){ clip_set(e->b); ed_set(e,L""); ed_changed(); } }
  else if(c==0x16){ WCHAR* s=clip_get(); if(s){ ed_ins(e,s,wl(s)); free(s); ed_changed(); if(e==&edTr){ KillTimer(gW,4); start_translate(); } } }
  else if(c==8){ if(!ed_del_sel(e)){ if(e->cur>0){ ed_del_range(e,e->cur-1,e->cur); } } ed_changed(); }
  else if(c==0x7F){ if(!ed_del_sel(e)){ int k=e->cur; while(k>0&&e->b[k-1]==' ') k--; while(k>0&&e->b[k-1]!=' '&&e->b[k-1]!='\n') k--; ed_del_range(e,k,e->cur); } ed_changed(); }
  else if(c==13){ if(e==&edSrch){ srch_submit(); } else if(e==&edTr&&!(GetKeyState(VK_SHIFT)&0x8000)){ KillTimer(gW,4); start_translate(); } else { WCHAR nl='\n'; ed_ins(e,&nl,1); ed_changed(); } }
  else if(c==27){ }
  else if(c>=32||c=='\t'){ if(e==&edSrch&&c=='\t') return; ed_ins(e,&c,1); ed_changed(); }
  redraw();
}
static int is_fullscreen_fg(void){
  HWND f=GetForegroundWindow(); if(!f||f==gW) return 0; WCHAR c[64]; GetClassNameW(f,c,64);
  if(!wcscmp(c,L"Progman")||!wcscmp(c,L"WorkerW")||!wcscmp(c,L"Shell_TrayWnd")) return 0;
  RECT r; GetWindowRect(f,&r); MONITORINFO mi={sizeof mi}; GetMonitorInfoW(MonitorFromWindow(f,MONITOR_DEFAULTTONEAREST),&mi);
  return r.left<=mi.rcMonitor.left&&r.top<=mi.rcMonitor.top&&r.right>=mi.rcMonitor.right&&r.bottom>=mi.rcMonitor.bottom;
}
/* ---------- window proc ---------- */
#include <psapi.h>
#include "media_bridge.inc"
static void tray_menu(void){
  HMENU m=CreatePopupMenu();
  AppendMenuW(m,MF_STRING,1,UI(142));
  AppendMenuW(m,MF_STRING,6,gRecOn?UI(143):UI(144));
  AppendMenuW(m,MF_STRING,7,UI(145));
  AppendMenuW(m,MF_SEPARATOR,0,0);
  AppendMenuW(m,MF_STRING|(optAuto?MF_CHECKED:0),2,UI(146));
  AppendMenuW(m,MF_STRING|(optHideFS?MF_CHECKED:0),3,UI(147));
  AppendMenuW(m,MF_STRING|(optClipToast?MF_CHECKED:0),4,UI(148));
  AppendMenuW(m,MF_STRING|(optHideCap?MF_CHECKED:0),8,UI(149));
  AppendMenuW(m,MF_STRING,5,UI(150));
  AppendMenuW(m,MF_SEPARATOR,0,0);
  AppendMenuW(m,MF_STRING,9,UI(151));
  POINT p; GetCursorPos(&p); SetForegroundWindow(gW);
  int c=TrackPopupMenu(m,TPM_RETURNCMD|TPM_RIGHTBUTTON,p.x,p.y,0,gW,0); DestroyMenu(m);
  if(c==1){ set_open(1); force_fg(); }
  else if(c==2){ optAuto=!optAuto; autostart_set(optAuto); }
  else if(c==3){ optHideFS=!optHideFS; save_settings(); }
  else if(c==4){ optClipToast=!optClipToast; save_settings(); }
  else if(c==5){ MONITORINFO mi={sizeof mi}; GetMonitorInfoW(MonitorFromPoint((POINT){0,0},MONITOR_DEFAULTTOPRIMARY),&mi); gMon=mi.rcMonitor; gDock=0; gAlong=(gMon.left+gMon.right)/2.0f; save_settings(); upd_win_target(); }
  else if(c==6){ if(gRecOn) rec_stop(); else rec_start(); }
  else if(c==7){ rec_dir(); ShellExecuteW(0,L"open",gRecDir,0,0,SW_SHOW); }
  else if(c==8){ optHideCap=!optHideCap; save_settings(); apply_capture_hide(); }
  else if(c==9){ if(gRecOn){ rec_stop(); SetTimer(gW,11,300,0); } else DestroyWindow(gW); }
  kick();
}
static void add_tray(void){
  memset(&gNid,0,sizeof gNid); gNid.cbSize=sizeof gNid; gNid.hWnd=gW; gNid.uID=1; gNid.uFlags=NIF_ICON|NIF_MESSAGE|NIF_TIP; gNid.uCallbackMessage=WM_TRAY;
  gNid.hIcon=(HICON)LoadImageW(gInst,MAKEINTRESOURCEW(1),IMAGE_ICON,GetSystemMetrics(SM_CXSMICON),GetSystemMetrics(SM_CYSMICON),0);
  wcscpy(gNid.szTip,L"NotchBar — Ctrl+Alt+N"); Shell_NotifyIconW(NIM_ADD,&gNid);
}
static void drag_update(void){
  POINT pt; GetCursorPos(&pt);
  MONITORINFO mi={sizeof mi}; GetMonitorInfoW(MonitorFromPoint(pt,MONITOR_DEFAULTTONEAREST),&mi); gMon=mi.rcMonitor;
  float edge=150*S;
  gDockPrev = pt.x<gMon.left+edge?1:(pt.x>gMon.right-edge?2:0);
  float w=spW.x,h=spH.x,cx,cy,off=8;
  if(gDockPrev==0){cx=WW/2.0f;cy=off+h/2;} else if(gDockPrev==1){cx=off+w/2;cy=WH/2.0f;} else {cx=WW-off-w/2;cy=WH/2.0f;}
  sp_set(&spWX,pt.x-cx*S); sp_set(&spWY,pt.y-cy*S);
}
static void CALLBACK fg_hook(HWINEVENTHOOK hk,DWORD ev,HWND h,LONG o,LONG c,DWORD th,DWORD t){
  if(!gW||h==gW) return;
  if(optHideFS&&!gOpen){ int fs=is_fullscreen_fg(); if(fs&&!gHidden){ ShowWindow(gW,SW_HIDE); gHidden=1; return; } if(!fs&&gHidden){ ShowWindow(gW,SW_SHOWNOACTIVATE); gHidden=0; kick(); } }
  if(!gHidden&&!gDragging) SetWindowPos(gW,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER);
  if(gAi.shown) SetWindowPos(gAi.wnd,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE); /* the chat stays above the panel */
}
static LRESULT CALLBACK wndproc(HWND h,UINT m,WPARAM wp,LPARAM lp){
  if(m==gTaskbarMsg&&gTaskbarMsg){ add_tray(); if(gWall.restore){ wall_disable(); SetTimer(gW,22,3000,0); } return 0; }
  switch(m){
  case WM_TIMER:
    if(wp==1){ if(!gFast) tick(); else { LARGE_INTEGER q; QueryPerformanceCounter(&q); if(q.QuadPart-gLastQ.QuadPart>gFramePer*2) tick(); } }
    else if(wp==2){
      int ch=(gMediaAvailable||gDemo)?0:upd_spotify(); wall_history_tick(); wall_search_tick();
      { static DWORD vt; if(!gHidden&&(gOpen||live_music()||gVol<0)&&now()-vt>900){ vt=now(); float ov=gVol; int om=gMute; vol_sync(); if(ov!=gVol||om!=gMute) ch=1; } }
      if(live_music()&&!gArt&&gArtTries>=4&&now()>gArtRetryAt){ gArtTries=2; gArtRetryAt=now()+30000; request_art_now(); }
      SYSTEMTIME st; GetLocalTime(&st);
      if(!optHideFS&&gHidden){ ShowWindow(gW,SW_SHOWNOACTIVATE); gHidden=0; }
      ai_sync();
      if(gOpen&&!gOleDrag&&!gDemo&&GetForegroundWindow()!=gW&&!ai_owns_fg()){ POINT p; GetCursorPos(&p); RECT r; GetWindowRect(gW,&r); if(!PtInRect(&r,p)){ if(++gAway>=2) set_open(0);} else gAway=0; }
      if(ch) kick(); else if(st.wMinute!=gLastMin&&!gAnimOn) render();
      gLastMin=st.wMinute;
    }
    else if(wp==23){ if(!gWall.enabled) wall_peak(); if(gEdgeMode&&!gHidden&&!gAnimOn&&(gWallPeak>0.005f||gEdgeMode==1)) render(); }
    else if(wp==3){ gBlink=!gBlink; if(gFocus) redraw(); }
    else if(wp==4){ KillTimer(h,4); start_translate(); }
    else if(wp==5){ KillTimer(h,5); if(gPendingSys>=0) sys_action(gPendingSys); gPendingSys=-1; }
    else if(wp==20){ if(gGlassBusy&&now()-gGlassBusyT>4000) gGlassBusy=0; /* never stay blocked */
      if(gOpen&&gGlass&&!gDragging&&!gOleDrag&&!gGlassBusy&&spOpen.x>=1.0f){ DWORD age=now()-gGlassLastCap; unsigned sg=behind_sig();
        if((sg!=gBehindSig&&age>=3000)||age>=10000) glass_capture_x(1); } }
    else if(wp==21){ KillTimer(h,21); drop_paste_tick(); }
    else if(wp==22){ static int tries; if(!gWall.restore){ KillTimer(h,22); tries=0; } else if(wall_enable()){ KillTimer(h,22); tries=0; kick(); } else if(++tries>=5){ KillTimer(h,22); tries=0; toast(WL("Desktop layer could not start","Не удалось включить оформление рабочего стола","无法启动桌面图层"),3); } }
    else if(wp==6||wp==7){ KillTimer(h,wp); if(!gMediaAvailable&&upd_spotify()) kick(); }
    else if(wp==8){ KillTimer(h,8); refresh_wins(); redraw(); }
    else if(wp==9){ KillTimer(h,9); if(!gOpen){ glass_drop_shown(); SetProcessWorkingSetSize(GetCurrentProcess(),(SIZE_T)-1,(SIZE_T)-1); } }
    else if(wp==10){ KillTimer(h,10); rec_start(); }
    else if(wp==11){ if(!gRecBusy){ KillTimer(h,11); DestroyWindow(gW); } }
    else if(wp==12){ KillTimer(h,12); if(gTab==T_SRCH&&!gNRes) start_suggest(); }
    else if(wp==13){ KillTimer(h,13); if(gTrack[0]) request_art_now(); }
    else if(wp==14){ KillTimer(h,14); rec_stop(); }
    else if(wp==16){ static int st=0; st++; /* --stress (demo only): cycle open/close, tabs, toasts; log handles+memory */
      if(st%5==0) set_open(!gOpen); else if(gOpen) set_tab((gTab+1)%NT); else gInside=!gInside;
      if(st%7==0) toast(UI(152),0);
      if(st%10==0){ FILE* lf=_wfopen(L"C:\\nb_stress.log",L"a"); if(lf){ PROCESS_MEMORY_COUNTERS_EX pm; memset(&pm,0,sizeof pm); pm.cb=sizeof pm; K32GetProcessMemoryInfo(GetCurrentProcess(),(PROCESS_MEMORY_COUNTERS*)&pm,sizeof pm);
          fprintf(lf,"%d gdi=%lu user=%lu priv=%lluKB ms=%.1f\n",st,GetGuiResources(GetCurrentProcess(),0),GetGuiResources(GetCurrentProcess(),1),(unsigned long long)pm.PrivateUsage/1024,gRenderMs); fclose(lf);} } }
    else if(wp==15){ KillTimer(h,15); if(gRecOn){ rec_stop(); SetTimer(gW,11,300,0); } else DestroyWindow(gW); }
    return 0;
  case WM_HOTKEY:
    switch(wp){
      case 1: if(gOpen) set_open(0); else { set_open(1); force_fg(); } break;
      case 2: run_inplace(OP_TR); break;
      case 4: run_inplace(OP_SPELL); break;
      case 5: set_tab(T_CLIP); set_open(1); force_fg(); break;
      case 6: set_tab(T_WIN); set_open(1); force_fg(); break;
      case 7: if(gRecOn) rec_stop(); else rec_start(); break;
      case 8: rec_pause(); break;
      case 9: set_tab(T_SRCH); set_open(1); force_fg(); break;
    }
    return 0;
  case WM_CLIPBOARDUPDATE:
    if(now()<gIgnoreUntil) return 0;
    { WCHAR* s=IsClipboardFormatAvailable(CF_UNICODETEXT)?clip_get():0; if(s&&*s){ int was=gNClip&&!gClip[0].img&&!wcscmp(gClip[0].t,s); clip_hist_add(s);
        if(!was&&optClipToast&&!gOpen&&!gRecOn){ WCHAR b[64]; _snwprintf(b,64,UI(153),wl(s)); toast(b,0); } else redraw(); }
      else if(clipboard_has_image()){ int before=gNClip; DWORD tk=gNClip?gClip[0].tick:0; capture_clip_image(); if(gNClip&&gClip[0].img&&(gNClip!=before||gClip[0].tick!=tk)){ if(optClipToast&&!gOpen&&!gRecOn){ WCHAR b[64]; _snwprintf(b,64,UI(154),gClip[0].iw,gClip[0].ih); toast(b,0); } else redraw(); } }
      free(s); }
    return 0;
  case WM_ACTIVATE:
    if(LOWORD(wp)==WA_INACTIVE&&gOpen&&!gDragging&&!gDemo&&!ai_is((HWND)lp)) set_open(0);
    return 0;
  case WM_MOUSEMOVE: {
    float x=(GET_X_LPARAM(lp)+gBXp)/S,y=(GET_Y_LPARAM(lp)+gBYp)/S; gMX=x; gMY=y;
    if(!gInside){ TRACKMOUSEEVENT t={sizeof t,TME_LEAVE,h,0}; TrackMouseEvent(&t); gInside=1; kick(); }
    if(gPressed&&!gDragging&&(gPressId==ID_PILL||gPressId==ID_BG)){
      POINT p; GetCursorPos(&p); if(abs(p.x-gPressPt.x)+abs(p.y-gPressPt.y)>6*S){ gDragging=1; gDockPrev=gDock; if(gOpen) set_open(0); kick(); } }
    if(gDragging){ drag_update(); kick(); return 0; }
    if(gVolDrag){ vol_from_mouse(gVolDrag,x,y); kick(); return 0; }
    if(gRgbDrag){ rgb_from_mouse(gRgbDrag,x,y); return 0; }
    if(gSelDrag&&gFocus&&gLayEd==gFocus){ int k=ed_hit(x-gLayOX,y-gLayOY); if(k!=gFocus->cur){ gFocus->cur=k; gBlink=1; redraw(); } return 0; }
    if(gPressed&&((gPressId>=ID_CLIP0&&gPressId<ID_CLIP0+30)||(gPressId>=ID_CLIPS0&&gPressId<ID_CLIPS0+30))){ POINT p; GetCursorPos(&p); if(abs(p.x-gPressPt.x)+abs(p.y-gPressPt.y)>8*S){ int i=gPressId>=ID_CLIPS0?gPressId-ID_CLIPS0:gPressId-ID_CLIP0; gPressed=0; gPressId=0; ReleaseCapture(); gOleDrag=1; drag_clip_item(i,p.x,p.y); gOleDrag=0; gHot=0; kick(); return 0; } }
    int hh=hit_at(x,y); if(hh!=gHot){ gHot=hh; redraw(); }
    return 0; }
  case WM_MOUSELEAVE: if(!gDragging){ gInside=0; gMX=gMY=-1; gHot=0; kick(); } return 0;
  case WM_LBUTTONDBLCLK: { float x=(GET_X_LPARAM(lp)+gBXp)/S,y=(GET_Y_LPARAM(lp)+gBYp)/S; int id=hit_at(x,y); Ed* e=id==ID_NOTE?&edNote:(id==ID_TR_IN?&edTr:(id==ID_SRCH_IN?&edSrch:0));
      if(e&&gLayEd==e&&e->n){ int k=ed_hit(x-gLayOX,y-gLayOY); int a=k,b=k; while(a>0&&e->b[a-1]!=' '&&e->b[a-1]!='\n') a--; while(b<e->n&&e->b[b]!=' '&&e->b[b]!='\n') b++; e->all=0; e->anc=a; e->cur=b; gFocus=e; gBlink=1; redraw(); return 0; } }
    /* fall through: fast clicks on buttons count as normal presses */
  case WM_LBUTTONDOWN: { float x=(GET_X_LPARAM(lp)+gBXp)/S,y=(GET_Y_LPARAM(lp)+gBYp)/S; gPressId=hit_at(x,y); gPressed=1; GetCursorPos(&gPressPt); SetCapture(h);
    if(gPressId>=ID_RGB_SV&&gPressId<=ID_RGB_B){ gRgbDrag=gPressId; rgb_from_mouse(gPressId,x,y); return 0; }
    if(gPressId==ID_VOL_SYS||gPressId==ID_VOL_ISL){ gVolDrag=gPressId; vol_from_mouse(gPressId,x,y); kick(); return 0; }
    { Ed* e=gPressId==ID_NOTE?&edNote:(gPressId==ID_TR_IN?&edTr:(gPressId==ID_SRCH_IN?&edSrch:0));
      if(e){ gFocus=e; e->multi=0; if(gLayEd==e){ int k=ed_hit(x-gLayOX,y-gLayOY); if(e->all){ e->all=0; } if(GetKeyState(VK_SHIFT)&0x8000) e->cur=k; else e->cur=e->anc=k; gSelDrag=1; gBlink=1; redraw(); } } }
    return 0; }
  case WM_LBUTTONUP: {
    float x=(GET_X_LPARAM(lp)+gBXp)/S,y=(GET_Y_LPARAM(lp)+gBYp)/S;
    if(gDragging){ POINT p; GetCursorPos(&p); gDragging=0; gDock=gDockPrev; gAlong=(float)(gDock==0?p.x:p.y); save_settings(); upd_win_target(); frame_hz_update(); kick(); }
    else if(gPressed){ int id=hit_at(x,y); if(id&&id==gPressId){ if(id>=10){ gRipX=x; gRipY=y; gRipT=now(); } on_click(id); } }
    if(gVolDrag){ gVolDrag=0; kick(); }
    if(gRgbDrag){ gRgbDrag=0; wall_save(); kick(); }
    gSelDrag=0; gPressed=0; ReleaseCapture(); return 0; }
  case WM_CAPTURECHANGED: if(gDragging&&(HWND)lp!=h){ gDragging=0; gDock=gDockPrev; upd_win_target(); kick(); } return 0;
  case WM_RBUTTONUP: { Ed* e=gHot==ID_NOTE?&edNote:(gHot==ID_TR_IN?&edTr:(gHot==ID_SRCH_IN?&edSrch:0));
    if(gOpen&&e){ gFocus=e; int a,b; ed_sel(e,&a,&b); HMENU m=CreatePopupMenu();
      AppendMenuW(m,MF_STRING|(b>a?0:MF_GRAYED),1,UI(155)); AppendMenuW(m,MF_STRING|(b>a?0:MF_GRAYED),2,UI(156));
      AppendMenuW(m,MF_STRING|(IsClipboardFormatAvailable(CF_UNICODETEXT)?0:MF_GRAYED),3,UI(157)); AppendMenuW(m,MF_SEPARATOR,0,0);
      AppendMenuW(m,MF_STRING|(e->n?0:MF_GRAYED),4,UI(158)); AppendMenuW(m,MF_STRING|(e->n?0:MF_GRAYED),5,UI(159));
      POINT p; GetCursorPos(&p); int c=TrackPopupMenu(m,TPM_RETURNCMD|TPM_RIGHTBUTTON,p.x,p.y,0,gW,0); DestroyMenu(m);
      if(c==1) on_char(3); else if(c==2) on_char(0x18); else if(c==3) on_char(0x16); else if(c==4) on_char(1); else if(c==5){ clip_set(e->b); toast(UI(160),0); }
      redraw(); return 0; }
    tray_menu(); return 0; }
  case WM_MOUSEWHEEL: {
    int d=GET_WHEEL_DELTA_WPARAM(wp)>0?-1:1;
    if(!gOpen){ vol_nudge(d<0?0.04f:-0.04f); kick(); return 0; }
    { POINT pt={GET_X_LPARAM(lp),GET_Y_LPARAM(lp)}; ScreenToClient(h,&pt); float mx=(pt.x+gBXp)/S,my=(pt.y+gBYp)/S; int hid=hit_at(mx,my); if(hid==ID_VOL_SYS||hid==ID_VOL_MUTE){ vol_nudge(d<0?0.04f:-0.04f); kick(); return 0; } }
    if(gTab==T_NOTE&&gLayEd==&edNote){ edNote.multi=1; edNote.scroll+=d*gLayLineH*3; if(edNote.scroll<0) edNote.scroll=0; redraw(); return 0; }
    if(gTab==T_SRCH&&gNRes>4){ gScrollRes=(int)clampf((float)(gScrollRes+d),0,(float)(gNRes-4)); redraw(); return 0; }
    if(gTab==T_WIN){ int rows=(gNWin+3)/4; gScrollWin=(int)clampf((float)(gScrollWin+d),0,(float)(rows>4?rows-4:0)); }
    else if(gTab==T_CLIP){ gScrollClip=(int)clampf((float)(gScrollClip+d),0,(float)(gNClip>6?gNClip-6:0)); }
    redraw(); return 0; }
  case WM_SETCURSOR:
    if(LOWORD(lp)==HTCLIENT){ LPCWSTR c=IDC_ARROW;
      if(gDragging) c=IDC_SIZEALL; else if(gHot==ID_TR_IN||gHot==ID_NOTE||gHot==ID_SRCH_IN) c=IDC_IBEAM; else if(gHot>=10||gHot==ID_PILL) c=IDC_HAND;
      SetCursor(LoadCursorW(0,c)); return TRUE; }
    break;
  case WM_KEYDOWN:
    if(wp==VK_ESCAPE){ if(gTab==T_CALC&&gOpen&&gCalcN){ calc_press('C'); redraw(); } else if(gFocus&&(gFocus->all||gFocus->cur!=gFocus->anc)){ gFocus->all=0; gFocus->anc=gFocus->cur; redraw(); } else if(gTab==T_SRCH&&(gNRes||gNSug)){ ++gResId; ++gSugId; gSrchLoading=0; gMusicState=0; srch_clear_res(); srch_clear_sug(); gResQuery[0]=0; redraw(); } else if(gTab==T_CLIP&&gOpen&&clip_nsel()){ clip_sel_none(); redraw(); } else set_open(0); return 0; }
    if(gFocus&&gTab!=T_CALC&&ed_key(gFocus,wp)) return 0;
    if(wp==VK_DELETE&&gTab==T_CALC){ calc_press('C'); redraw(); return 0; }
    if(wp==VK_DELETE&&gTab==T_CLIP&&gOpen&&clip_nsel()){ on_click(ID_CLIP_DEL); return 0; }
    if(GetKeyState(VK_CONTROL)&0x8000){
      if(wp==VK_TAB){ set_tab((gTab+((GetKeyState(VK_SHIFT)&0x8000)?NT-1:1))%NT); return 0; }
      if(wp>='1'&&wp<='8'){ set_tab((int)wp-'1'); return 0; }
      if(wp=='A'&&gTab==T_CLIP&&gOpen&&gNClip){ clip_sel_all(); redraw(); return 0; }
    }
    return 0;
  case WM_CHAR: on_char((WCHAR)wp); return 0;
  case WM_TRAY:
    if(LOWORD(lp)==WM_RBUTTONUP||LOWORD(lp)==WM_CONTEXTMENU) tray_menu();
    else if(LOWORD(lp)==WM_LBUTTONUP){ if(gOpen) set_open(0); else { set_open(1); force_fg(); } }
    return 0;
  case WM_TOGGLE: if(gOpen) set_open(0); else { set_open(1); force_fg(); } return 0;
  case WM_TRDONE: { TrJob* j=(TrJob*)lp;
    if(j->id==gTrId){ gTrLoading=0; if(j->out){ free(gTrOut); gTrOut=j->out; j->out=0; memcpy(gTrLang,j->lang,sizeof gTrLang); } else { free(gTrOut); gTrOut=wd(j->nf==429?WL("Google Translate is refusing requests from your network right now (error 429, “unusual traffic”). It usually helps to wait or switch VPN off/on.","Google Переводчик сейчас отклоняет запросы с вашей сети (ошибка 429, «необычный трафик»). Обычно помогает подождать или выключить/сменить VPN.","Google 翻译暂时拒绝来自您网络的请求（429）。请稍后重试或切换 VPN。"):UI(161)); gTrLang[0]=0; } kick(); }
    free(j->out); free(j->text); free(j); return 0; }
  case WM_SPDONE: { TrJob* j=(TrJob*)lp;
    if(j->id==gSpId){ gSpLoading=0; if(j->out){ gSpChecked=1; if(j->nf>0&&edTr.b&&wcscmp(j->out,edTr.b)){ free(gSpFix); gSpFix=j->out; j->out=0; gSpN=j->nf; } } kick(); }
    free(j->out); free(j->text); free(j); return 0; }
  case WM_MEDIASESSION: { MediaMsg* j=(MediaMsg*)lp;
    if(j->valid==3){ gSessN=j->nsess; for(int i=0;i<gSessN;i++){ wcscpy(gSessId[i],j->sessId[i]); wcscpy(gSessName[i],j->sessName[i]); } wcscpy(gSessCur,j->cur);
      for(int i=0;i<gSessN;i++) if(!wcscmp(gSessId[i],gSessCur)) platform_auto(gSessCur,gSessName[i]);
      { WCHAR all[600]=L""; for(int i=0;i<gSessN;i++){ wcsncat(all,gSessName[i],100); wcsncat(all,L"; ",4); } st_log("sessions n=%d cur=%ls names=%ls platform=%d",gSessN,gSessCur,all,gPlatform); }
      free(j); kick(); return 0; }
    if(j->valid==1){ gShuffle=j->shuffle; gRepeat=j->repeat; }
    static WCHAR lastSource[256]; gMediaAvailable=1; gSpot=0;
    int changed=(j->valid==2 ? gTrack[0]!=0 : wcscmp(gTrack,j->title)||wcscmp(gArtist,j->artist)||wcscmp(lastSource,j->source));
    if(j->valid==1){wcsncpy(lastSource,j->source,255);lastSource[255]=0;}else lastSource[0]=0;
    int play=(j->valid==1&&j->playing);
    int update=changed || gPlaying!=play;
    if(changed){ ++gArtId; KillTimer(gW,13); gArtKey[0]=0; gArtTries=0; gArtRetryAt=0; if(gArt){GdipDisposeImage((GpImage*)gArt);gArt=0;}
      if(j->valid==1){wcsncpy(gTrack,j->title,255);gTrack[255]=0;wcsncpy(gArtist,j->artist,255);gArtist[255]=0;}else{gTrack[0]=gArtist[0]=0;}
    }
    if(changed&&wall_current_history()&&gWallHistory[0].art){GdipDisposeImage((GpImage*)gWallHistory[0].art);gWallHistory[0].art=NULL;gWallHistoryRev++;}
    if(j->valid==1){ wcsncpy(gAlbum,j->album,255); gAlbum[255]=0; if(j->dur>0&&j->pos>=0){ double cur=gMediaPosMs+(gPlaying?(double)(now()-gMediaPosTick):0); if(changed||gMediaDurMs!=j->dur||gPlaying!=play||fabs(cur-j->pos)>900){ gMediaPosMs=j->pos; gMediaPosTick=now(); } gMediaDurMs=j->dur; } else { gMediaDurMs=0; gMediaPosMs=-1; } } else { gAlbum[0]=0; gMediaDurMs=0; gMediaPosMs=-1; }
    gPlaying=play; int artUpdated=0;
    if(j->art && j->artlen && (!nb_media_is_browser(j->source)||nb_contains_ci(j->source,L"cinhimbnkk"))){GpBitmap* b=media_art(j->art,j->artlen);if(b){if(gArt)GdipDisposeImage((GpImage*)gArt);gArt=b;gWallResolvedArtId=gArtId;update=1;artUpdated=1;}}
    if(changed)wall_history_tick(); if(artUpdated&&!changed)wall_history_cover(); else if(changed&&!gArt&&gTrack[0])request_art();
    free(j->art);free(j);if(update)kick(); return 0; }
  case WM_ARTDONE: { ArtJob* j=(ArtJob*)lp;
    if(j->id==gArtId){ if(j->bmp){ if(gArt) GdipDisposeImage((GpImage*)gArt); gArt=j->bmp; j->bmp=0; gArtTries=0; wall_history_cover(); }
      else { gArtTries++; if(gArtTries<4) SetTimer(gW,13,1200*gArtTries,0); else { gArtRetryAt=now()+30000; if(gArt){ GdipDisposeImage((GpImage*)gArt); gArt=0; } } } }
    if(j->bmp) GdipDisposeImage((GpImage*)j->bmp); free(j); kick(); return 0; }
  case WM_SUGDONE: { SrchJob* j=(SrchJob*)lp; if(j->id==gSugId&&!gNRes&&!gSearchMusic&&!gSrchLoading){ srch_clear_sug(); for(int i=0;i<j->nsug;i++){ gSug[gNSug++]=j->sug[i]; j->sug[i]=0; } }
    for(int i=0;i<j->nsug;i++) free(j->sug[i]); free(j); redraw(); return 0; }
  case WM_SRCHDONE: { SrchJob* j=(SrchJob*)lp; if(j->id==gResId){ gSrchLoading=0; if(j->kind) gMusicState=j->error?2:1; srch_clear_res(); gScrollRes=0; for(int i=0;i<j->nres;i++){ gRes[gNRes++]=j->res[i]; j->res[i].title=j->res[i].url=j->res[i].snip=0; }
      if(!gNRes&&!j->kind){ toast(UI(162),3); } }
    for(int i=0;i<j->nres;i++){ free(j->res[i].title); free(j->res[i].url); free(j->res[i].snip); } free(j); kick(); return 0; }
  case WM_GLASSDONE: glass_done((GlassJob*)lp); return 0;
  case WM_GLASSCAP: if((int)wp==gGlassCapId&&!optHideCap) SetWindowDisplayAffinity(gW,0); return 0; /* snapshot taken: visible to captures again */
  case WM_RECDONE: { Rec* r=(Rec*)lp; gRecBusy=0; gRecOn=0; apply_capture_hide(); ShutdownBlockReasonDestroy(gW);
    if(r->ok){ wcscpy(gRecLast,r->path); toast(UI(163),0); }
    else toast(UI(164),3);
    DeleteCriticalSection(&r->cs); free(r); gRec=0; kick(); return 0; }
  case 0x02B1: if((wp==8||wp==5)&&optFaceId) face_anim(); return 0; /* WM_WTSSESSION_CHANGE: unlock/logon */
  case WM_TOASTM: { WCHAR* s=(WCHAR*)lp; toast(s,(int)wp); free(s); return 0; }
  case WM_SHOWTR: { WCHAR* s=(WCHAR*)lp; ed_set(&edTr,s); free(s); set_tab(T_TR); set_open(1); force_fg(); start_translate(); return 0; }
  case WM_DISPLAYCHANGE: { MONITORINFO mi={sizeof mi}; POINT c={(LONG)(spWX.x+PW/2),(LONG)(spWY.x+PH/2)}; GetMonitorInfoW(MonitorFromPoint(c,MONITOR_DEFAULTTOPRIMARY),&mi); gMon=mi.rcMonitor; frame_hz_update(); upd_win_target(); kick(); if(gWall.enabled&&!gSt.preview){ wall_disable(); SetTimer(gW,22,1500,0); } return 0; }
  case WM_QUERYENDSESSION: notes_save(); save_settings(); if(gRecOn||gRecBusy){ rec_stop(); rec_wait_saved(20000); } return TRUE;
  case WM_ENDSESSION: if(wp){ notes_save(); save_settings(); if(gRecOn||gRecBusy){ rec_stop(); rec_wait_saved(20000); } } return 0;
  case WM_WALLDATA: wall_data((StRes*)lp); return 0;
  case WM_WSIN: { int k=(int)(wp&0xFF); int d=(int)(short)(WORD)(wp>>8); ws_in(k==1?L"down":k==2?L"up":L"wheel",(short)LOWORD(lp),(short)HIWORD(lp),d); return 0; }
  case WM_WSFAIL: st_log("web scene failed, using the GDI scene"); gWs.failed=1; if(gWall.enabled){ wall_disable(); wall_enable(); } return 0;
  case WM_WALLCLICK: wall_click(wp,lp); kick(); return 0;
  case WM_MEASUREITEM: platform_menu_measure((MEASUREITEMSTRUCT*)lp,h); return TRUE;
  case WM_DRAWITEM: platform_menu_draw((DRAWITEMSTRUCT*)lp,h); return TRUE;
  case WM_WALLERROR: if(gWall.mode==2){gAutoState=3;gAutoWhy=3;} else {gWall.mode=0;wall_save();} toast(WL("Video could not be played; using album art","Не удалось воспроизвести видео; показана обложка","无法播放视频，已切换为专辑封面"),3); kick(); return 0;
  case WM_DESTROY: ai_destroy(); wall_cleanup(); notes_save(); save_settings(); while(gNClip) clip_hist_del(0); Shell_NotifyIconW(NIM_DELETE,&gNid); RemoveClipboardFormatListener(h); PostQuitMessage(0); return 0;
  }
  return DefWindowProcW(h,m,wp,lp);
}

int WINAPI WinMain(HINSTANCE inst,HINSTANCE prev,LPSTR cmd,int show){
  gInst=inst;
  OleInitialize(0);
  gDev=wcsstr(GetCommandLineW(),L"--dev")!=0;
  HANDLE mx=CreateMutexW(0,TRUE,gDev?L"NotchBar_Dev_Mutex":L"NotchBar_SingleInstance_Mutex");
  if(GetLastError()==ERROR_ALREADY_EXISTS){ HWND o=FindWindowW(gDev?L"NotchBarDevWnd":L"NotchBarWnd",0); if(o) PostMessageW(o,WM_TOGGLE,0,0); return 0; }
  typedef BOOL (WINAPI *SPDAC)(HANDLE); SPDAC f=(SPDAC)GetProcAddress(GetModuleHandleW(L"user32.dll"),"SetProcessDpiAwarenessContext");
  if(!f||!f((HANDLE)-4)) SetProcessDPIAware();
  HDC sdc=GetDC(0); S=GetDeviceCaps(sdc,LOGPIXELSX)/96.0f; ReleaseDC(0,sdc); if(S<1)S=1;
  PW=(int)ceilf(WW*S); PH=(int)ceilf(WH*S);
  QueryPerformanceFrequency(&gQpf); gFramePer=gQpf.QuadPart/144;
  GdiplusStartupInput si={1,0,0,0}; ULONG_PTR tok; GdiplusStartup(&tok,&si,0);
  BITMAPINFO bi={0}; bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER); bi.bmiHeader.biWidth=PW; bi.bmiHeader.biHeight=-PH; bi.bmiHeader.biPlanes=1; bi.bmiHeader.biBitCount=32; bi.bmiHeader.biCompression=BI_RGB;
  gMemDC=CreateCompatibleDC(0); gDib=CreateDIBSection(gMemDC,&bi,DIB_RGB_COLORS,&gBits,0,0); SelectObject(gMemDC,gDib);
  GdipCreateBitmapFromScan0(PW,PH,PW*4,PixelFormat32bppPARGB,(BYTE*)gBits,&gBmp);
  GdipGetImageGraphicsContext((GpImage*)gBmp,&G);
  GdipSetSmoothingMode(G,SmoothingModeAntiAlias); GdipSetTextRenderingHint(G,TextRenderingHintAntiAliasGridFit); GdipSetPixelOffsetMode(G,PixelOffsetModeHalf);
  GdipSetCompositingQuality(G,CompositingQualityHighSpeed);
  if(GdipCreateFontFamilyFromName(L"Segoe UI",0,&famUI)!=Ok) GdipGetGenericFontFamilySansSerif(&famUI);
  if(GdipCreateFontFamilyFromName(L"Segoe UI Semibold",0,&famSemi)!=Ok) famSemi=famUI;
  if(GdipCreateFontFamilyFromName(L"Segoe UI Light",0,&famLight)!=Ok) famLight=famUI;
  if(GdipCreateFontFamilyFromName(L"Segoe UI Symbol",0,&famSym)!=Ok) famSym=famUI;
  if(GdipCreateFontFamilyFromName(L"Microsoft YaHei UI",0,&famCn)!=Ok) famCn=famUI;
  if(GdipCreateFontFamilyFromName(L"Yu Gothic UI",0,&famJa)!=Ok&&GdipCreateFontFamilyFromName(L"Meiryo UI",0,&famJa)!=Ok) famJa=famCn;
  if(GdipCreateFontFamilyFromName(L"Malgun Gothic",0,&famKo)!=Ok) famKo=famUI;
  { GpStringFormat* gt; GdipStringFormatGetGenericTypographic(&gt); GdipCloneStringFormat(gt,&gFmt); GdipSetStringFormatTrimming(gFmt,StringTrimmingEllipsisCharacter); }

  load_settings(); optAuto=autostart_get(); wall_load();
  ed_set(&edTr,L""); ed_set(&edSrch,L""); notes_load(); { WCHAR cd[MAX_PATH],pat[MAX_PATH+8]; clip_dir(cd); _snwprintf(pat,MAX_PATH+8,L"%ls\\*.png",cd); WIN32_FIND_DATAW fd; HANDLE fh=FindFirstFileW(pat,&fd); if(fh!=INVALID_HANDLE_VALUE){ do{ WCHAR f[MAX_PATH*2]; _snwprintf(f,MAX_PATH*2,L"%ls\\%ls",cd,fd.cFileName); DeleteFileW(f); }while(FindNextFileW(fh,&fd)); FindClose(fh); } }
  MONITORINFO mi={sizeof mi}; POINT ap={(LONG)gAlong,0};
  if(gAlong<-90000){ GetMonitorInfoW(MonitorFromPoint((POINT){0,0},MONITOR_DEFAULTTOPRIMARY),&mi); gMon=mi.rcMonitor; gAlong=(gMon.left+gMon.right)/2.0f; gDock=0; }
  else { if(gDock){ ap.x=gDock==2?0x7FFF:0; ap.y=(LONG)gAlong; } GetMonitorInfoW(MonitorFromPoint(ap,MONITOR_DEFAULTTOPRIMARY),&mi); gMon=mi.rcMonitor; }
  int demoTab=-1, demo=0; { LPWSTR cl=GetCommandLineW(); WCHAR* t=wcsstr(cl,L"--tab "); if(t) demoTab=_wtoi(t+6); if(wcsstr(cl,L"--demo")) demo=1; if(wcsstr(cl,L"--hover")) gInside=1; if(wcsstr(cl,L"--rgb")) rgb_open(); if(wcsstr(cl,L"--langs")) gLangGrid=1; if(wcsstr(cl,L"--spa-cid ")) spa_connect(); { WCHAR* dk=wcsstr(cl,L"--dock "); if(dk){ gDock=_wtoi(dk+7)%3; gAlong=gDock?500.0f:800.0f; } } }
  gDemo=demo; if(demo){ wcscpy(gTrack,L"Blinding Lights"); wcscpy(gArtist,L"The Weeknd"); gPlaying=1; gSpot=0; }
  { LPWSTR cl=GetCommandLineW(); if(wcsstr(cl,L"--fps")) gShowFps=1; if(demo&&wcsstr(cl,L"--paused")) gPlaying=0; }
  frame_hz_update();
  float cw,ch; collapsed_dims(gDock,&cw,&ch); sp_set(&spW,cw); sp_set(&spH,ch);
  sp_set(&spTabX,0); sp_set(&spFade,1); sp_set(&spTog[0],(float)optAuto); sp_set(&spTog[1],(float)optHideFS); sp_set(&spTog[2],(float)optClipToast); sp_set(&spTog[3],(float)optRecAudio); sp_set(&spTog[4],(float)optRecCursor); sp_set(&spTog[5],(float)optHideCap); sp_set(&spTog[6],(float)optFaceId);
  float wx,wy; dock_pos(gDock,gAlong,0,&wx,&wy); sp_set(&spWX,wx); sp_set(&spWY,wy-60*S); spWY.t=wy;
  gBXp=0; gBYp=0; gBWp=PW; gBHp=PH;
  if(gGlass) glass_mask(gDock); /* built up front so the first open does not pay for it */

  WNDCLASSEXW wc={sizeof wc}; wc.style=CS_DBLCLKS; wc.lpfnWndProc=wndproc; wc.hInstance=inst; wc.lpszClassName=gDev?L"NotchBarDevWnd":L"NotchBarWnd";
  wc.hIcon=LoadIconW(inst,MAKEINTRESOURCEW(1)); wc.hCursor=LoadCursorW(0,IDC_ARROW); RegisterClassExW(&wc);
  gW=CreateWindowExW(WS_EX_LAYERED|WS_EX_TOPMOST|WS_EX_TOOLWINDOW,wc.lpszClassName,L"NotchBar",WS_POPUP,(int)wx,(int)wy,PW,PH,0,0,inst,0);
  gTaskbarMsg=RegisterWindowMessageW(L"TaskbarCreated");
  apply_capture_hide(); vol_sync();
  render(); ShowWindow(gW,SW_SHOWNOACTIVATE);
  add_tray();
  AddClipboardFormatListener(gW);
  SetWinEventHook(EVENT_SYSTEM_FOREGROUND,EVENT_SYSTEM_FOREGROUND,NULL,fg_hook,0,0,WINEVENT_OUTOFCONTEXT|WINEVENT_SKIPOWNPROCESS);
  UINT MOD=MOD_CONTROL|MOD_ALT|0x4000;
  RegisterHotKey(gW,1,MOD,'N'); RegisterHotKey(gW,2,MOD,'T'); RegisterHotKey(gW,4,MOD,'S'); RegisterHotKey(gW,5,MOD,'V'); RegisterHotKey(gW,6,MOD,'W'); RegisterHotKey(gW,7,MOD,'R'); RegisterHotKey(gW,8,MOD,'P'); RegisterHotKey(gW,9,MOD,'F');
  if(!demo) { upd_spotify(); media_start(); } else request_art();
  rec_dir();
  SetTimer(gW,2,1000,0); SetTimer(gW,23,33,0); if(gWall.restore&&!demo) SetTimer(gW,22,3000,0);
  { LPWSTR cl=GetCommandLineW(); if(wcsstr(cl,L"--stage-window")){ /* test harness: the desktop scene in an ordinary window */
      WCHAR* v=wcsstr(cl,L"--stage-video \""); if(v){ v+=15; WCHAR* e=wcschr(v,L'"'); if(e&&e-v<MAX_PATH){ memcpy(gWall.path,v,(e-v)*sizeof(WCHAR)); gWall.path[e-v]=0; gWall.mode=1; } } else gWall.mode=wcsstr(cl,L"--stage-clip")?2:0;
      gSt.carousel=wcsstr(cl,L"--stage-carousel")!=0; gEdgeMode=3; if(!wall_enable()) wall_report_error(); } }
  if(demo&&wcsstr(GetCommandLineW(),L"--stress")) SetTimer(gW,16,350,0);
  if(demo&&wcsstr(GetCommandLineW(),L"--rectest")){ int t2=wcsstr(GetCommandLineW(),L"--rectest2")!=0; SetTimer(gW,10,1000,0); SetTimer(gW,t2?15:14,t2?4000:5000,0); }
  if(demoTab>=0){ gTab=demoTab; sp_set(&spTabX,(float)demoTab); set_open(1); if(demoTab==T_TR){ ed_set(&edTr,L"Превет, как дила? Я хочу перевести этот текст."); start_translate(); } if(demoTab==T_CALC){ for(const WCHAR* p=L"128*4=";*p;p++) calc_press(*p); for(const WCHAR* p=L"1250+15%";*p;p++) calc_press(*p);} if(demoTab==T_CLIP){ clip_hist_add(L"https://example.com/notchbar"); clip_hist_add(L"Привет! Это пример текста в буфере обмена."); { GpBitmap* b=0; GdipCreateBitmapFromScan0(320,200,0,PixelFormat32bppARGB,0,&b); if(b){ GpGraphics* g; GdipGetImageGraphicsContext((GpImage*)b,&g); GpPointF a={0,0},c={320,200}; GpLineGradient* lg; GdipCreateLineBrush(&a,&c,0xFFFF375F,0xFF5E5CE6,WrapModeTile,&lg); GdipFillRectangleI(g,(GpBrush*)lg,0,0,320,200); GdipDeleteBrush((GpBrush*)lg); GdipDeleteGraphics(g); clip_hist_add_img(b); GdipDisposeImage((GpImage*)b);} } }
    if(demoTab==T_NOTE){ ed_set(&edNote,L"Список дел на завтра:\n— купить молоко\n— позвонить Ване насчёт поездки в субботу, уточнить время и место встречи\n— доделать отчёт"); edNote.anc=24; edNote.cur=58; }
    if(demoTab==T_SRCH){ ed_set(&edSrch,L"погода в москве"); srch_submit(); } }
  else if(optFaceId&&wcsstr(GetCommandLineW(),L"--autostart")) face_anim();
  else toast(UI(165),0);
  WTSRegisterSessionNotification(gW,NOTIFY_FOR_THIS_SESSION); gHasCam=detect_cam(); if(demo) gHasCam=1; /* preview must not change existing autostart target */
  gFrameTmr=CreateWaitableTimerExW(NULL,NULL,CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,TIMER_ALL_ACCESS);
  if(!gFrameTmr) gFrameTmr=CreateWaitableTimerW(NULL,FALSE,NULL);
  MSG msg;
  for(;;){
    int quit=0;
    while(PeekMessageW(&msg,0,0,0,PM_REMOVE)){ if(msg.message==WM_QUIT){ quit=1; break; } TranslateMessage(&msg); DispatchMessageW(&msg); }
    if(quit) break;
    if(gFast&&gAnimOn){
      LARGE_INTEGER q; QueryPerformanceCounter(&q);
      if(q.QuadPart>=gFrameNext){ tick(); gFrameNext=frame_next(q.QuadPart); continue; }
      LONGLONG rem=gFrameNext-q.QuadPart; LARGE_INTEGER due; due.QuadPart=-(LONGLONG)((double)rem*10000000.0/gQpf.QuadPart); if(due.QuadPart>-1) due.QuadPart=-1;
      if(gFrameTmr&&SetWaitableTimer(gFrameTmr,&due,0,NULL,NULL,FALSE)) MsgWaitForMultipleObjectsEx(1,&gFrameTmr,INFINITE,QS_ALLINPUT,MWMO_INPUTAVAILABLE);
      else MsgWaitForMultipleObjectsEx(0,NULL,(DWORD)(rem*1000/gQpf.QuadPart),QS_ALLINPUT,MWMO_INPUTAVAILABLE);
    } else MsgWaitForMultipleObjectsEx(0,NULL,INFINITE,QS_ALLINPUT,MWMO_INPUTAVAILABLE);
  }
  if(gRec){ gRecOn=0; rec_wait_saved(60000); }
  if(gEpv) IAudioEndpointVolume_Release(gEpv);
  GdiplusShutdown(tok); OleUninitialize(); if(mx) CloseHandle(mx);
  return 0;
}
