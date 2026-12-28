# Uses the finished program the way a person would, on a real Windows desktop: opens it, sends a notification to it from
# another app, and sees what it does when it's left alone.
param([string]$Exe, [string]$Out)
$ErrorActionPreference = 'Stop'
New-Item $Out -ItemType Directory -Force | Out-Null
$Out = (Resolve-Path $Out).Path; $env:VIGIL_HOME = Join-Path $Out 'home'
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$bad = @()

function Look-At($name) {
  $b = [System.Windows.Forms.SystemInformation]::VirtualScreen
  $p = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  [System.Drawing.Graphics]::FromImage($p).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
  $p.Save((Join-Path $Out "$name.png"))
}
function Settings($text) { New-Item (Join-Path $env:VIGIL_HOME 'Vigil') -ItemType Directory -Force | Out-Null; [IO.File]::WriteAllText((Join-Path $env:VIGIL_HOME 'Vigil\settings.txt'), $text) }
function Run($name, $seconds, $more, $during) {
  $f = Join-Path $Out "$name.txt"
  $p = Start-Process $Exe -ArgumentList (@('--check', "`"$f`"", $seconds) + $more) -PassThru
  if ($during) { & $during }
  if (-not $p.WaitForExit(($seconds + 40) * 1000)) { $p | Stop-Process; $script:bad += "$name never finished" }
  if (Test-Path $f) { "--- $name"; Get-Content $f } else { $script:bad += "$name wrote nothing, and ended with $($p.ExitCode)" }
}
function Toast($who, $what) {
  $x = New-Object Windows.Data.Xml.Dom.XmlDocument
  $x.LoadXml("<toast><visual><binding template=`"ToastGeneric`"><text>$who</text><text>$what</text></binding></visual></toast>")
  [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe').Show((New-Object Windows.UI.Notifications.ToastNotification $x))
}
[void][Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime]
[void][Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom, ContentType = WindowsRuntime]

[void][Windows.UI.Notifications.Management.UserNotificationListener, Windows.UI.Notifications.Management, ContentType = WindowsRuntime]
# This computer has something of its own to say, so that's cleared first.
[void][Windows.UI.Notifications.KnownNotificationBindings, Windows.UI.Notifications, ContentType = WindowsRuntime]
Add-Type -AssemblyName System.Runtime.WindowsRuntime
try {
  $l = [Windows.UI.Notifications.Management.UserNotificationListener]::Current
  $as = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
  $t = $as.MakeGenericMethod([System.Collections.Generic.IReadOnlyList[Windows.UI.Notifications.UserNotification]]).Invoke($null, @($l.GetNotificationsAsync([Windows.UI.Notifications.NotificationKinds]::Toast)))
  [void]$t.Wait(20000); foreach ($n in $t.Result) { $l.RemoveNotification($n.Id) }; "Cleared $($t.Result.Count)"
} catch { "Nothing to clear: $_" }
Add-Type -Namespace Vigil -Name Win -MemberDefinition '[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow(); [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassNameW(IntPtr w, System.Text.StringBuilder s, int n);'
function In-Front { $s = New-Object System.Text.StringBuilder 200; [void][Vigil.Win]::GetClassNameW([Vigil.Win]::GetForegroundWindow(), $s, 200); $s.ToString() }

# With only the clock on, for a little over two minutes.
Settings "scene=ocean`ndim=never`nawake=always`n"
Run 'resting' 150 @() { Start-Sleep 20; "In front: $(In-Front)"; Look-At 'resting' }
$t = Get-Content (Join-Path $Out 'resting.txt') -Raw
if ($t -notmatch 'and now 0 times a second') { $bad += "it never rests" }
if ($t -notmatch 'in front true, keeping the screen on true') { $bad += "it thinks that it's behind something" }

# This server's copy of Windows starts with notifications kept from every app. On anybody's own computer it's the switch in Settings.
$k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userNotificationListener'
if ((Get-CimInstance Win32_OperatingSystem).Caption -match 'Server') { New-Item $k -Force | Out-Null; Set-ItemProperty $k Value Allow }
Run 'arriving' 40 @() { Start-Sleep 12; "Sent after $([math]::Round(((Get-Date) - $p.StartTime).TotalSeconds, 1)) s"; Toast 'Alex' 'Are you still up for Thursday?'; Start-Sleep 9; Look-At 'arriving' }
$t = Get-Content (Join-Path $Out 'arriving.txt') -Raw
if ($t -notmatch 'allowed true, waiting [1-9]') { $bad += "it didn't hear about a notification" }

# Another app opens on the same screen, so this one should hold still and let the screen go.
Settings "scene=deep`ndim=never`nawake=always`n"
Run 'behind' 25 @('--demo') { Start-Sleep 12; Start-Process charmap; Start-Sleep 6; $script:front = In-Front; "In front: $script:front"; Look-At 'behind' }
Get-Process charmap -ErrorAction SilentlyContinue | Stop-Process -Force
$t = Get-Content (Join-Path $Out 'behind.txt') -Raw
if ($front -ne '#32770') { "NOTE: Windows didn't put the other app in front, so this part says nothing" } elseif ($t -match 'in front true') { $bad += "it didn't notice another app" } elseif ($t -notmatch 'now 0 times a second' -or $t -notmatch 'screen on false') { $bad += "it carries on behind another app" }

# The screen changes shape while it's open, as it does when a laptop's turned on its side.
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class Shape {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] public struct Mode {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string name; public ushort spec, driver, size, extra; public uint fields; public int x, y; public uint turned, fixedOut; public short colour, duplex, yres, tt, collate;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string form; public ushort log; public uint bits, wide, high, flags, hertz, a, b, c, d, e, f, g, h; }
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool EnumDisplaySettingsW(string n, int i, ref Mode m);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int ChangeDisplaySettingsW(ref Mode m, uint how);
  public static string Change() {
    var now = new Mode(); now.size = (ushort)Marshal.SizeOf(now); EnumDisplaySettingsW(null, -1, ref now);
    for (int i = 0; ; i++) { var m = new Mode(); m.size = now.size; if (!EnumDisplaySettingsW(null, i, ref m)) return "";
      if (m.wide != now.wide && m.wide >= 1100 && m.high >= 700 && ChangeDisplaySettingsW(ref m, 0) == 0) return m.wide + " x " + m.high; } } }
'@
Settings "scene=hole`ndim=never`n"
Run 'turned' 24 @('--demo') { Start-Sleep 8; $script:to = [Shape]::Change(); "Changed to: $script:to"; Start-Sleep 8; Look-At 'turned' }
$t = Get-Content (Join-Path $Out 'turned.txt') -Raw
if (-not $to) { "NOTE: this computer's screen can't change size, so this part says nothing" } elseif ($t -notmatch "size $to,") { $bad += "it didn't fit the new screen" }

foreach ($s in 'orbit', 'hole', 'forest') { Settings "scene=$s`ndim=never`n"; Run "live-$s" 14 @('--demo') { Start-Sleep 9; Look-At "live-$s" } }
if ($bad) { $bad | ForEach-Object { "::error::$_" }; exit 1 }
"It all worked"
