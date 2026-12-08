param([int]$Secs=18,[string]$Out="ai.png",[string]$Extra="",[int]$ClickX=0,[int]$ClickY=0)
$W=Split-Path -Parent $PSScriptRoot
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;using System.Collections.Generic;
public class AW{[StructLayout(LayoutKind.Sequential)]public struct R{public int l,t,r,b;}
public delegate bool P(IntPtr h,IntPtr l);[DllImport("user32.dll")]static extern bool EnumWindows(P p,IntPtr l);
[DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder s,int n);
[DllImport("user32.dll")]public static extern bool GetWindowRect(IntPtr h,out R r);[DllImport("user32.dll")]public static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();[DllImport("user32.dll")]public static extern bool SetCursorPos(int x,int y);[DllImport("user32.dll")]public static extern void mouse_event(uint f,int x,int y,uint d,IntPtr e);
public static List<string> L(uint pid){var r=new List<string>();EnumWindows((h,l)=>{uint p;GetWindowThreadProcessId(h,out p);if(p!=pid)return true;var c=new StringBuilder(64);GetClassName(h,c,64);R q;GetWindowRect(h,out q);r.Add(c+"|"+IsWindowVisible(h)+"|"+q.l+","+q.t+","+q.r+","+q.b);return true;},IntPtr.Zero);return r;}}
'@
[AW]::SetProcessDPIAware()|Out-Null
$k='HKCU:\Software\CapyOSDev'; New-Item -Path $k -Force | Out-Null; Set-ItemProperty $k Glass 0 -Type DWord
$p=Start-Process -FilePath "$W\dev\CapyOS.exe" -ArgumentList "--dev --demo --tab 9 $Extra" -PassThru
if($ClickX){ Start-Sleep -Seconds 9; [AW]::SetCursorPos($ClickX,$ClickY)|Out-Null; Start-Sleep -Milliseconds 300; [AW]::mouse_event(2,0,0,0,[IntPtr]::Zero); Start-Sleep -Milliseconds 60; [AW]::mouse_event(4,0,0,0,[IntPtr]::Zero) }
Start-Sleep -Seconds $Secs
$ws=[AW]::L($p.Id); $ws | ? { $_ -like '*True*' }
$ai=$ws | ? { $_ -like 'CapyOSAI|True|*' } | Select -First 1
if($ai){ $c=($ai -split '\|')[2] -split ','; $l=[int]$c[0];$t=[int]$c[1];$r=[int]$c[2];$b=[int]$c[3]; $x=[Math]::Max(0,$l-60); $w=$r-$l+120; $h=$b+20
  $bmp=New-Object System.Drawing.Bitmap $w,$h; $g=[System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($x,0,0,0,$bmp.Size); $bmp.Save("C:\Users\heatsin\AppData\Local\Temp\claude\aa7698c757acfbc1\4d453fec-f258-4747-9878-ca328ddc7132\scratchpad\$Out",[System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose(); "saved $Out" }
Stop-Process -Id $p.Id -Force
