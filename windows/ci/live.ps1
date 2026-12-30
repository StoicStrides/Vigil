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
# Waits a little, so that something this long doesn't end just as the minute's changing.
function Ends-Quietly($seconds) { while (((Get-Date).Second + $seconds) % 60 -notin 25..45) { Start-Sleep 1 } }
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
Ends-Quietly 150; Run 'resting' 150 @() { Start-Sleep 20; "In front: $(In-Front)"; Look-At 'resting' }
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

# Nobody's waiting from now on.
[Windows.UI.Notifications.ToastNotificationManager]::History.Clear('{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe')

# Hands: a mouse and two pretend fingers.
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Threading;
public static class Hands {
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p); [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr w, System.Text.StringBuilder s, int n);
  public static string Under(int x, int y) { var s = new System.Text.StringBuilder(200); GetClassNameW(WindowFromPoint(new Point { x = x, y = y }), s, 200); return s.ToString(); }
  [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, int d, IntPtr e);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);
  [DllImport("user32.dll", SetLastError = true)] static extern bool InitializeTouchInjection(uint n, uint how);
  [StructLayout(LayoutKind.Sequential)] public struct Point { public int x, y; }
  [StructLayout(LayoutKind.Sequential)] public struct Rect { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential)] public struct Info { public uint kind, id, frame, flags; public IntPtr device, window; public Point at, him, raw, rawHim; public uint time, history; public int data; public uint keys; public ulong count; public int button; }
  [StructLayout(LayoutKind.Sequential)] public struct Touch { public Info p; public uint flags, mask; public Rect area, rawArea; public uint turn, press; }
  [DllImport("user32.dll", SetLastError = true)] static extern bool InjectTouchInput(uint n, [In] Touch[] all);
  static Touch One(uint id, int x, int y, uint flags) { var t = new Touch(); t.p.kind = 2; t.p.id = id; t.p.flags = flags; t.p.at.x = x; t.p.at.y = y; t.mask = 7; t.area.l = x - 3; t.area.r = x + 3; t.area.t = y - 3; t.area.b = y + 3; t.turn = 90; t.press = 32000; return t; }
  const uint DOWN = 0x10006, MOVE = 0x20006, UP = 0x40000;
  static bool Put(uint how, params int[] at) { var a = new Touch[at.Length / 2]; for (int i = 0; i < a.Length; i++) a[i] = One((uint)i, at[i * 2], at[i * 2 + 1], how); return InjectTouchInput((uint)a.Length, a); }
  public static string Ready() { return InitializeTouchInjection(4, 3) ? "ready" : "no touch here: " + Marshal.GetLastWin32Error(); }
  public static void Hold(int x, int y, int ms) { SetCursorPos(x, y); Thread.Sleep(50); mouse_event(2, 0, 0, 0, IntPtr.Zero); Thread.Sleep(ms); mouse_event(4, 0, 0, 0, IntPtr.Zero); }
  static void To(int x, int y) { mouse_event(0x8001, (int)Math.Ceiling(x * 65536.0 / GetSystemMetrics(0)), (int)Math.Ceiling(y * 65536.0 / GetSystemMetrics(1)), 0, IntPtr.Zero); }
  public static void Drag(int x, int y, int dx, int dy) { To(x, y); Thread.Sleep(50); mouse_event(2, 0, 0, 0, IntPtr.Zero); for (int i = 1; i <= 20; i++) { To(x + dx * i / 20, y + dy * i / 20); Thread.Sleep(15); } Thread.Sleep(50); mouse_event(4, 0, 0, 0, IntPtr.Zero); }
  public static void Wheel(int by) { mouse_event(0x800, 0, 0, by, IntPtr.Zero); }
  public static bool Finger(int x, int y, int ms) { bool ok = Put(DOWN, x, y); for (int i = 0; i < ms / 20; i++) { Thread.Sleep(20); Put(MOVE, x, y); } Put(UP, x, y); return ok; }
  public static bool Pinch(int x, int y, int from, int to) { bool ok = Put(DOWN, x - from, y, x + from, y); for (int i = 1; i <= 25; i++) { int d = from + (to - from) * i / 25; Thread.Sleep(16); ok &= Put(MOVE, x - d, y, x + d, y); } Put(UP, x - to, y, x + to, y); return ok; }
  /// Over before it's begun: down, one move, and up.
  public static bool Flick(int x, int y, int dx) { bool ok = Put(DOWN, x, y); Thread.Sleep(16); ok &= Put(MOVE, x + dx, y); Put(UP, x + dx, y); return ok; }
}
'@
$W = [Hands]::GetSystemMetrics(0); $H = [Hands]::GetSystemMetrics(1); $mid = [int]($W / 2); $high = [int]($H * 0.45)
"The screen is $W x $H, and touch is $([Hands]::Ready())"
function Kept($what) { Start-Sleep 2; $t = Get-Content (Join-Path $env:VIGIL_HOME 'Vigil\settings.txt') -Raw; ([regex]::Match($t, "(?m)^$what=(.*?)\s*$")).Groups[1].Value }

# Held with the mouse, the clock can be changed: dragged along, and made bigger with the wheel.
Settings "scene=deep`ndim=never`n"
Run 'changing' 22 @('--top') { Start-Sleep 7; $script:under = [Hands]::Under($mid, $high); "Under the finger: $script:under"; [Hands]::Hold($mid, $high, 900); Start-Sleep 1; Look-At 'changing'; [Hands]::Drag($mid, $high, [int]($W * 0.1), 0); $script:moved = Kept 'own:deep'; [Hands]::Wheel(360); $script:bigger = Kept 'own:deep'; Look-At 'changed' }
"Moved: $moved. Bigger: $bigger"
if ($under -ne 'StoicStrides.Vigil') { "NOTE: something else is in the way of the mouse here ($under), so the parts about hands say nothing" }
else {
if ($moved -notmatch '^glass,off,[1-9]\d+,') { $bad += "it can't be dragged: $moved" }
if ($bigger -notmatch ',1[1-9]\d$') { $bad += "the wheel doesn't change its size: $bigger" }

# The controls slide over the heaviest scene there is, which holds still behind them so that they can keep up.
Settings "scene=hole`ndim=never`n"
Run 'sliding' 30 @('--top') { Start-Sleep 7; [Hands]::Hold($mid, $high, 900); Start-Sleep 1; [Hands]::Drag([int]($W * 0.48), [int]($H * 0.79), [int]($W * 0.07), 0); Start-Sleep 1; Look-At 'pulled'; [Hands]::Hold([int]($W * 0.794), [int]($H * 0.96), 60); Start-Sleep 1; for ($i = 0; $i -lt 160; $i++) { [Hands]::Wheel($(if ($i % 40 -lt 20) { 30 } else { -30 })); Start-Sleep -Milliseconds 25 }; Look-At 'sliding' }

# The same with fingers, which is what this laptop's really for.
Settings "scene=deep`ndim=never`n"
Run 'touching' 24 @('--top') { Start-Sleep 7; $script:touch = [Hands]::Finger($mid, $high, 1000); Start-Sleep 1; [void][Hands]::Pinch($mid, $high, 100, 160); $script:pinched = Kept 'own:deep'; Look-At 'touching' }
"Pinched: $pinched"
if (-not $touch) { "NOTE: pretend fingers don't work here, so this part says nothing" } elseif ($pinched -notmatch ',1[1-9]\d$') { $bad += "two fingers don't change its size: $pinched" }

# Flicking across the dark goes on to the next scene, even when the flick's over before it has begun.
Settings "scene=deep`ndim=never`n"
Run 'flicked' 18 @('--top') { Start-Sleep 7; $script:touch = [Hands]::Flick([int]($W * 0.8), [int]($H * 0.85), -[int]($W * 0.5)); $script:next = Kept 'scene' }
"Flicked to: $next"
if ($touch -and $next -eq 'deep') { $bad += "a flick did nothing" }
}

# Every clock and battery is only pictures to look at, but resting matters for each of the new scenes too.
foreach ($s in 'great', 'koi', 'clouds') {
  Settings "scene=$s`ndim=never`nawake=always`n"; Ends-Quietly 70; Run "rests-$s" 70 @()
  if ((Get-Content (Join-Path $Out "rests-$s.txt") -Raw) -notmatch 'and now 0 times a second') { $bad += "$s never rests" }
}

foreach ($s in 'orbit', 'hole', 'forest', 'moths', 'great', 'koi', 'marks', 'clouds', 'gale') { Settings "scene=$s`ndim=never`n"; Run "live-$s" 14 @('--demo') { Start-Sleep 9; Look-At "live-$s" } }
if ($bad) { $bad | ForEach-Object { "::error::$_" }; exit 1 }
"It all worked"
