param([int]$TargetPid)
Add-Type @"
using System; using System.Text; using System.Runtime.InteropServices; using System.Collections.Generic;
public class W {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc p, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr parent, EnumProc p, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetParent(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr h, uint c);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32.dll")] public static extern IntPtr FindWindowEx(IntPtr p, IntPtr a, string c, string t);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  public static string Cls(IntPtr h) { var s = new StringBuilder(64); GetClassName(h, s, 64); return s.ToString(); }
}
"@
$list = New-Object System.Collections.Generic.List[IntPtr]
$cb = [W+EnumProc]{ param($h, $l) $list.Add($h); [W]::EnumChildWindows($h, [W+EnumProc]{ param($c, $x) $list.Add($c); $true }, [IntPtr]::Zero) | Out-Null; $true }
[W]::EnumWindows($cb, [IntPtr]::Zero) | Out-Null
foreach ($h in $list) { $p = 0; [W]::GetWindowThreadProcessId($h, [ref]$p) | Out-Null; if ($p -ne $TargetPid) { continue }
  $r = New-Object W+RECT; [W]::GetWindowRect($h, [ref]$r) | Out-Null; $par = [W]::GetParent($h)
  "{0} {1,-28} vis={2} parent={3} ({4}) rect={5},{6} {7}x{8}" -f $h, [W]::Cls($h), [W]::IsWindowVisible($h), $par, $(if ($par -ne [IntPtr]::Zero) { [W]::Cls($par) } else { '-' }), $r.L, $r.T, ($r.R - $r.L), ($r.B - $r.T) }
$pm = [W]::FindWindow('Progman', $null); "Progman=$pm vis=$([W]::IsWindowVisible($pm))"
$c = [W]::GetWindow($pm, 5); while ($c -ne [IntPtr]::Zero) { $p = 0; [W]::GetWindowThreadProcessId($c, [ref]$p) | Out-Null; "  child of Progman (top->bottom): $c $([W]::Cls($c)) vis=$([W]::IsWindowVisible($c)) pid=$p"; $c = [W]::GetWindow($c, 2) }
