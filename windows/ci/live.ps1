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
try { [Windows.UI.Notifications.Management.UserNotificationListener]::Current.ClearNotifications() } catch { "Nothing to clear: $_" }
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
if ($front -eq 'StoicStrides.Vigil') { "NOTE: Windows left Vigil in front of the other app, so this part says nothing" } elseif ($t -match 'in front true') { $bad += "it didn't notice another app" } elseif ($t -notmatch 'now 0 times a second' -or $t -notmatch 'screen on false') { $bad += "it carries on behind another app" }

foreach ($s in 'orbit', 'hole', 'forest') { Settings "scene=$s`ndim=never`n"; Run "live-$s" 14 @('--demo') { Start-Sleep 9; Look-At "live-$s" } }
if ($bad) { $bad | ForEach-Object { "::error::$_" }; exit 1 }
"It all worked"
