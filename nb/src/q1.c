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
