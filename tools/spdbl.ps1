param([int]$CX=520,[int]$CY=335)
$W=Split-Path -Parent $PSScriptRoot
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;using System.Collections.Generic;
public class SD{[StructLayout(LayoutKind.Sequential)]public struct PT{public int x,y;}
public delegate bool P(IntPtr h,IntPtr l);[DllImport("user32.dll")]static extern bool EnumWindows(P p,IntPtr l);
[DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);[DllImport("user32.dll")]public static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll")]public static extern bool ClientToScreen(IntPtr h,ref PT p);[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")]public static extern bool SetCursorPos(int x,int y);[DllImport("user32.dll")]public static extern void mouse_event(uint f,int x,int y,uint d,IntPtr e);
[DllImport("user32.dll")]public static extern IntPtr GetForegroundWindow();[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern int GetWindowText(IntPtr h,StringBuilder s,int n);
[DllImport("user32.dll")]public static extern bool IsIconic(IntPtr h);[DllImport("user32.dll")]public static extern bool ShowWindow(IntPtr h,int c);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder s,int n);
public static string FG(){var s=new StringBuilder(200);GetWindowText(GetForegroundWindow(),s,200);return s.ToString();}
public static IntPtr Skin(uint pid){IntPtr r=IntPtr.Zero;EnumWindows((h,l)=>{uint p;GetWindowThreadProcessId(h,out p);var c=new StringBuilder(64);GetClassName(h,c,64);if(p==pid&&IsWindowVisible(h)&&c.ToString().Contains("DesktopSkin")){r=h;return false;}return true;},IntPtr.Zero);return r;}}
'@
[SD]::SetProcessDPIAware()|Out-Null
$sp=Get-Process Spotify -EA SilentlyContinue | ? MainWindowHandle -ne 0 | Select -First 1; if($sp){ [SD]::ShowWindow($sp.MainWindowHandle,6)|Out-Null }
$p=Start-Process -FilePath "$W\dev\CapyOS.exe" -ArgumentList "--dev --demo --stage-window --stage-size 1600x900 --stage-svc spotify" -PassThru
Start-Sleep 12; $h=[SD]::Skin($p.Id); $pt=New-Object SD+PT; $pt.x=$CX; $pt.y=$CY; [SD]::ClientToScreen($h,[ref]$pt)|Out-Null
"fg before: '" + [SD]::FG() + "'"
[SD]::SetCursorPos($pt.x,$pt.y)|Out-Null; Start-Sleep -m 500
for($k=0;$k -lt 2;$k++){ [SD]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -m 40; [SD]::mouse_event(4,0,0,0,[IntPtr]::Zero); Start-Sleep -m 90 }
$seen=@{}; $t0=Get-Date; $spVis=0
for($i=0;$i -lt 450;$i++){ Start-Sleep -m 20; $f=[SD]::FG(); if(-not $seen[$f]){ $seen[$f]=1; "{0,5}ms fg='{1}'" -f [int]((Get-Date)-$t0).TotalMilliseconds,$f }; if($sp -and -not [SD]::IsIconic($sp.MainWindowHandle)){ $spVis++ } }
"spotify window not minimized for ~{0} ms in total" -f ($spVis*20)
Stop-Process -Id $p.Id -Force
