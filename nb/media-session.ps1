# NotchBar local Windows media-session bridge.
# stdout -> NotchBar: metadata, playback position, shuffle/repeat state, cover, list of media apps.
# stdin  <- NotchBar: PLAY | PAUSE | NEXT | PREV | SHUF | REP | SEEK <ms> | PICK <base64 app id> | AUTO
# Everything stays on this computer; nothing is sent anywhere.
$ErrorActionPreference='Stop'
try {
 Add-Type -AssemblyName System.Runtime.WindowsRuntime
 $mt=[Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager,Windows.Media.Control,ContentType=WindowsRuntime]
 $pt=[Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties,Windows.Media.Control,ContentType=WindowsRuntime]
 $st=[Windows.Storage.Streams.IRandomAccessStreamWithContentType,Windows.Storage.Streams,ContentType=WindowsRuntime]
 $rt=[Windows.Storage.Streams.DataReader,Windows.Storage.Streams,ContentType=WindowsRuntime]
 $random=[Windows.Storage.Streams.IRandomAccessStream,Windows.Storage.Streams,ContentType=WindowsRuntime]
 $m=@([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.IsGenericMethodDefinition -and $_.GetGenericArguments().Count -eq 1 -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
 function Await($op,[Type]$type) { $t=$m.MakeGenericMethod($type).Invoke($null,@($op)); if(!$t.Wait(5000)){throw 'timeout'}; return $t.Result }
 function Enc([string]$s) { [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($s)) }
 function Dec([string]$s) { [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($s)) }
 $appInfo=$null; try { $appInfo=[Windows.ApplicationModel.AppInfo,Windows.ApplicationModel,ContentType=WindowsRuntime] } catch {}
 $names=@{}
 function AppName([string]$id) {
  if($names.ContainsKey($id)) { return $names[$id] }
  $n=''
  if($id.ToLower() -like '*cinhimbnkk*') { $names[$id]='YouTube Music'; return 'YouTube Music' }  # the YouTube Music web app (installed from Chrome/Edge)
  try { if($appInfo) { $n=[string]$appInfo::GetFromAppUserModelId($id).DisplayInfo.DisplayName } } catch {}
  if(!$n) {
   $l=$id.ToLower()
   if($l -like '*spotify*') { $n='Spotify' }
   elseif($l -like '*cinhimbnkk*') { $n='YouTube Music' }
   elseif($l -like '*msedge*') { $n='Microsoft Edge' }
   elseif($l -like '*chrome*') { $n='Google Chrome' }
   elseif($l -like '*firefox*') { $n='Firefox' }
   elseif($l -like '*opera*') { $n='Opera' }
   elseif($l -like '*yandex*') { $n='Yandex' }
   else { $n=($id -split '[\\!]')[-1] -replace '\.exe$','' }
  }
  $names[$id]=$n; return $n
 }
 $manager=Await ($mt::RequestAsync()) $mt
 $old=''; $pick=''; $lastSess=''; $next=[DateTime]::MinValue; $artTries=0; $lastArt=''; $prevArt=''; $sameArt=''
 # stdin is read with Stream.ReadAsync: TextReader.ReadLineAsync blocks in Windows PowerShell 5.1
 $stdin=[Console]::OpenStandardInput(); $ib=New-Object byte[] 4096; $rd=$stdin.ReadAsync($ib,0,4096); $acc=''; $lines=New-Object System.Collections.Generic.Queue[string]
 while($true) {
  # commands from NotchBar
  $acted=$false
  if($rd.IsCompleted) {
   $n=0; try { $n=$rd.Result } catch {}
   if($n -le 0) { exit 0 }  # NotchBar closed the pipe
   $acc+=[Text.Encoding]::UTF8.GetString($ib,0,$n); $rd=$stdin.ReadAsync($ib,0,4096)
   while(($ix=$acc.IndexOf([char]10)) -ge 0) { $lines.Enqueue($acc.Substring(0,$ix).TrimEnd([char]13)); $acc=$acc.Substring($ix+1) }
  }
  while($lines.Count -gt 0) {
   $line=$lines.Dequeue()
   $parts=$line.Split(' ',2); $cmd=$parts[0]
   try {
    if($cmd -eq 'PICK' -and $parts.Count -gt 1) { $pick=Dec $parts[1]; $old='' ; $acted=$true; continue }
    if($cmd -eq 'AUTO') { $pick=''; $old=''; $acted=$true; continue }
    $s=$null; if($pick) { foreach($x in $manager.GetSessions()) { if($x.SourceAppUserModelId -eq $pick) { $s=$x } } }
    if(!$s) { $s=$manager.GetCurrentSession(); if($s -and ([string]$s.SourceAppUserModelId) -like '*msedgewebview2*') { $s=$null; foreach($x in $manager.GetSessions()) { if(([string]$x.SourceAppUserModelId) -notlike '*msedgewebview2*' -and (!$s -or [string]$x.GetPlaybackInfo().PlaybackStatus -eq 'Playing')) { $s=$x } } } }
    if($s) {
     if($cmd -eq 'PLAY') { [void](Await ($s.TryTogglePlayPauseAsync()) ([bool])) }
     elseif($cmd -eq 'PAUSE') { [void](Await ($s.TryPauseAsync()) ([bool])) }
     elseif($cmd -eq 'NEXT') { [void](Await ($s.TrySkipNextAsync()) ([bool])) }
     elseif($cmd -eq 'PREV') { [void](Await ($s.TrySkipPreviousAsync()) ([bool])) }
     elseif($cmd -eq 'SHUF') { $pi=$s.GetPlaybackInfo(); $cur=$false; if($pi.IsShuffleActive -ne $null) { $cur=[bool]$pi.IsShuffleActive }; [void](Await ($s.TryChangeShuffleActiveAsync(!$cur)) ([bool])) }
     elseif($cmd -eq 'REP') { $pi=$s.GetPlaybackInfo(); $r=0; if($pi.AutoRepeatMode -ne $null) { $r=[int]$pi.AutoRepeatMode }; $nr=@(2,0,1)[$r]; [void](Await ($s.TryChangeAutoRepeatModeAsync([Windows.Media.MediaPlaybackAutoRepeatMode]$nr)) ([bool])) }
     elseif($cmd -eq 'SEEK' -and $parts.Count -gt 1) { [void](Await ($s.TryChangePlaybackPositionAsync([int64]$parts[1]*10000)) ([bool])) }
    }
   } catch {}
   $acted=$true
  }
  if($acted) { $next=[DateTime]::UtcNow.AddMilliseconds(250) }
  if([DateTime]::UtcNow -lt $next) { Start-Sleep -Milliseconds 60; continue }
  $next=[DateTime]::UtcNow.AddMilliseconds($(if($artTries -gt 0){400}else{1000}))
  try {
   # list of media apps
   $all=@($manager.GetSessions() | Where-Object { $_.SourceAppUserModelId -notlike '*msedgewebview2*' }); $sl=''
   foreach($x in $all) { $id=[string]$x.SourceAppUserModelId; $sl+="`t"+(Enc $id)+'|'+(Enc (AppName $id)) }
   $s=$null; if($pick) { foreach($x in $all) { if($x.SourceAppUserModelId -eq $pick) { $s=$x } } }
   if(!$s) { $s=$manager.GetCurrentSession(); if($s -and ([string]$s.SourceAppUserModelId) -like '*msedgewebview2*') { $s=$null; foreach($x in $all) { if(!$s -or [string]$x.GetPlaybackInfo().PlaybackStatus -eq 'Playing') { $s=$x } } } }
   $curId=''; if($s) { $curId=[string]$s.SourceAppUserModelId }
   $sess='SESS'+"`t"+(Enc $curId)+"`t"+(Enc $pick)+$sl
   if($sess -ne $lastSess) { [Console]::WriteLine($sess); $lastSess=$sess }
   if(!$s) { [Console]::WriteLine('NONE'); $old='' }
   else {
    $p=Await ($s.TryGetMediaPropertiesAsync()) $pt
    $pi=$s.GetPlaybackInfo(); $status=[string]$pi.PlaybackStatus
    $shuf=-1; if($pi.IsShuffleActive -ne $null) { $shuf=[int][bool]$pi.IsShuffleActive }
    $rep=-1; if($pi.AutoRepeatMode -ne $null) { $rep=[int]$pi.AutoRepeatMode }
    $key=([string]$s.SourceAppUserModelId)+"`n"+$p.Title+"`n"+$p.Artist+"`n"+$p.AlbumTitle
    $art=''
    if($key -ne $old) { $artTries=12; $prevArt=$lastArt; $sameArt='' }
    if($artTries -gt 0 -and $p.Thumbnail) { $artTries--;
     try { $stream=Await ($p.Thumbnail.OpenReadAsync()) $st
      try { $size=[int64]$random.GetProperty('Size').GetValue($stream)
       if($size -gt 0 -and $size -le 524288){$r=$rt::new($random.GetMethod('GetInputStreamAt').Invoke($stream,@([uint64]0))); try { $n=Await ($r.LoadAsync([uint32]$size)) ([uint32]); $bytes=New-Object byte[] $n; $r.ReadBytes($bytes); $b64=[Convert]::ToBase64String($bytes); if($b64 -ne $lastArt -and $b64 -ne $prevArt) { $art=$b64; $lastArt=$b64; $artTries=0; $sameArt='' } else { $sameArt=$b64 } } finally {$r.Dispose()} }
      } finally {[void][System.Runtime.InteropServices.Marshal]::ReleaseComObject($stream)}
     } catch {}
    }
    if($artTries -eq 0 -and !$art -and $sameArt) { $art=$sameArt; $lastArt=$sameArt; $sameArt='' }
    $old=$key
    $pos=-1; $dur=0
    try { $tl=$s.GetTimelineProperties(); $dur=[int64]($tl.EndTime.TotalMilliseconds - $tl.StartTime.TotalMilliseconds)
     if($dur -gt 0) { $pos=[double]$tl.Position.TotalMilliseconds; if($status -eq 'Playing') { $pos += ([DateTimeOffset]::UtcNow - $tl.LastUpdatedTime).TotalMilliseconds }; if($pos -lt 0){$pos=0}; if($pos -gt $dur){$pos=$dur}; $pos=[int64]$pos } else { $dur=0 }
    } catch { $pos=-1; $dur=0 }
    [Console]::WriteLine(('DATA' + "`t" + (Enc $p.Title) + "`t" + (Enc $p.Artist) + "`t" + $status + "`t" + $art + "`t" + (Enc $s.SourceAppUserModelId) + "`t" + $pos + "`t" + $dur + "`t" + (Enc $p.AlbumTitle) + "`t" + $shuf + "`t" + $rep))
   }
  } catch { [Console]::WriteLine('ERR') }
 }
} catch { [Console]::WriteLine('FATAL') }
