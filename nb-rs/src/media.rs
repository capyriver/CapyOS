//! Windows media sessions, read natively through WinRT.
//! Replaces media-session.ps1 from 3.13: no PowerShell process, no pipes, the cover comes straight from the session.

use windows::core::{Result, HSTRING};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Media::MediaPlaybackAutoRepeatMode;
use windows::Storage::Streams::DataReader;

/// One media app known to Windows (Spotify, YouTube Music, a browser tab...).
#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub id: String,
    pub name: String,
}

/// What is playing right now.
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub app: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    pub pos_ms: i64,
    pub dur_ms: i64,
    pub shuffle: Option<bool>,
    /// 0 none, 1 track, 2 list; -1 unknown
    pub repeat: i32,
}

impl Track {
    /// Same song in the same app: the cover only needs reading when this changes.
    pub fn key(&self) -> String {
        format!("{}\n{}\n{}\n{}", self.app, self.title, self.artist, self.album)
    }
}

pub enum Cmd {
    PlayPause,
    Play,
    Pause,
    Next,
    Prev,
    Seek(i64),
    Shuffle(bool),
    Repeat(i32),
}

/// NotchBar's own WebView2 scene must never count as "the player".
fn is_own(id: &str) -> bool {
    id.to_ascii_lowercase().contains("msedgewebview2")
}

/// Friendly app name from an AppUserModelID.
pub fn app_name(id: &str) -> String {
    let l = id.to_ascii_lowercase();
    if l.contains("spotify") {
        "Spotify".into()
    } else if l.contains("cinhimbnkk") {
        "YouTube Music".into()
    } else if l.contains("applemusic") || l.contains("appleinc") {
        "Apple Music".into()
    } else if l.contains("amazon") {
        "Amazon Music".into()
    } else if l.contains("chrome") {
        "Chrome".into()
    } else if l.contains("msedge") {
        "Edge".into()
    } else if l.contains("firefox") {
        "Firefox".into()
    } else {
        let base = id.rsplit(['\\', '!']).next().unwrap_or(id);
        base.trim_end_matches(".exe").to_string()
    }
}

pub struct Media {
    mgr: Manager,
}

impl Media {
    /// Must be called on a thread with an initialized (multithreaded) WinRT apartment.
    pub fn new() -> Result<Self> {
        Ok(Media { mgr: Manager::RequestAsync()?.get()? })
    }

    pub fn apps(&self) -> Result<Vec<App>> {
        let mut out = Vec::new();
        for s in self.mgr.GetSessions()? {
            let id = s.SourceAppUserModelId()?.to_string();
            if is_own(&id) {
                continue;
            }
            out.push(App { name: app_name(&id), id });
        }
        Ok(out)
    }

    /// The session to follow: the picked app if it is running, otherwise Windows' current one,
    /// otherwise whichever session is playing.
    fn session(&self, pick: &str) -> Result<Option<Session>> {
        let all = self.mgr.GetSessions()?;
        if !pick.is_empty() {
            for s in &all {
                if s.SourceAppUserModelId()?.to_string() == pick {
                    return Ok(Some(s));
                }
            }
        }
        if let Ok(s) = self.mgr.GetCurrentSession() {
            if !is_own(&s.SourceAppUserModelId()?.to_string()) {
                return Ok(Some(s));
            }
        }
        let mut found = None;
        for s in &all {
            if is_own(&s.SourceAppUserModelId()?.to_string()) {
                continue;
            }
            let playing = s.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing;
            if found.is_none() || playing {
                found = Some(s);
            }
        }
        Ok(found)
    }

    pub fn track(&self, pick: &str) -> Result<Option<Track>> {
        let Some(s) = self.session(pick)? else { return Ok(None) };
        let p = s.TryGetMediaPropertiesAsync()?.get()?;
        let info = s.GetPlaybackInfo()?;
        let mut t = Track {
            app: s.SourceAppUserModelId()?.to_string(),
            title: p.Title()?.to_string(),
            artist: p.Artist()?.to_string(),
            album: p.AlbumTitle()?.to_string(),
            playing: info.PlaybackStatus()? == Status::Playing,
            pos_ms: -1,
            dur_ms: 0,
            shuffle: info.IsShuffleActive().ok().and_then(|v| v.Value().ok()),
            repeat: info
                .AutoRepeatMode()
                .ok()
                .and_then(|v| v.Value().ok())
                .map(|m| match m {
                    MediaPlaybackAutoRepeatMode::Track => 1,
                    MediaPlaybackAutoRepeatMode::List => 2,
                    _ => 0,
                })
                .unwrap_or(-1),
        };
        if let Ok(tl) = s.GetTimelineProperties() {
            let ticks = |ts: windows::Foundation::TimeSpan| ts.Duration / 10_000;
            let dur = ticks(tl.EndTime()?) - ticks(tl.StartTime()?);
            if dur > 0 {
                let mut pos = ticks(tl.Position()?);
                if t.playing {
                    // the position is a snapshot taken at LastUpdatedTime: move it forward to now
                    let upd = tl.LastUpdatedTime()?.UniversalTime / 10_000;
                    let now = filetime_now_ms();
                    if now > upd {
                        pos += now - upd;
                    }
                }
                t.pos_ms = pos.clamp(0, dur);
                t.dur_ms = dur;
            }
        }
        Ok(Some(t))
    }

    /// The cover image bytes (JPEG/PNG) of the followed session.
    pub fn cover(&self, pick: &str) -> Result<Option<Vec<u8>>> {
        let Some(s) = self.session(pick)? else { return Ok(None) };
        let p = s.TryGetMediaPropertiesAsync()?.get()?;
        let Ok(r) = p.Thumbnail() else { return Ok(None) };
        let st = r.OpenReadAsync()?.get()?;
        let size = st.Size()?;
        if size == 0 || size > 4 * 1024 * 1024 {
            return Ok(None);
        }
        let rd = DataReader::CreateDataReader(&st.GetInputStreamAt(0)?)?;
        let n = rd.LoadAsync(size as u32)?.get()?;
        let mut buf = vec![0u8; n as usize];
        rd.ReadBytes(&mut buf)?;
        Ok(Some(buf))
    }

    pub fn send(&self, pick: &str, cmd: Cmd) -> Result<bool> {
        let Some(s) = self.session(pick)? else { return Ok(false) };
        let ok = match cmd {
            Cmd::PlayPause => s.TryTogglePlayPauseAsync()?.get()?,
            Cmd::Play => s.TryPlayAsync()?.get()?,
            Cmd::Pause => s.TryPauseAsync()?.get()?,
            Cmd::Next => s.TrySkipNextAsync()?.get()?,
            Cmd::Prev => s.TrySkipPreviousAsync()?.get()?,
            Cmd::Seek(ms) => s.TryChangePlaybackPositionAsync(ms * 10_000)?.get()?,
            Cmd::Shuffle(on) => s.TryChangeShuffleActiveAsync(on)?.get()?,
            Cmd::Repeat(m) => s
                .TryChangeAutoRepeatModeAsync(match m {
                    1 => MediaPlaybackAutoRepeatMode::Track,
                    2 => MediaPlaybackAutoRepeatMode::List,
                    _ => MediaPlaybackAutoRepeatMode::None,
                })?
                .get()?,
        };
        Ok(ok)
    }
}

/// Current UTC time in milliseconds since 1601 (the WinRT DateTime epoch).
fn filetime_now_ms() -> i64 {
    let ft = unsafe { windows::Win32::System::SystemInformation::GetSystemTimePreciseAsFileTime() };
    (((ft.dwHighDateTime as i64) << 32) | ft.dwLowDateTime as i64) / 10_000
}

#[allow(dead_code)]
pub fn hs(s: &str) -> HSTRING {
    HSTRING::from(s)
}
