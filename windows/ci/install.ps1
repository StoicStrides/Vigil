# Installs it the way a person would, over the last version if that's here, double-clicks a set-up, and takes it all away.
param([string]$Msi, [string]$Old, [string]$Setup)
$ErrorActionPreference = 'Stop'; $bad = @()
$exe = "$env:LOCALAPPDATA\Programs\Vigil\Vigil.exe"; $home_ = "$env:LOCALAPPDATA\Vigil"; $file = "$home_\settings.txt"; $run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$began = Get-Date
function Say($what) { "$([int]((Get-Date) - $began).TotalSeconds) s  $what" }
# Nothing's waited for for ever. If something hangs, this says what, and what else was open at the time.
function Until($p, $seconds, $what) {
  $null = $p.Handle
  if (-not $p.WaitForExit($seconds * 1000)) { $script:bad += "$what never finished"; Say "$what never finished"; Get-Process | Where-Object MainWindowTitle | Format-Table Id, ProcessName, Responding, MainWindowTitle | Out-String; $p | Stop-Process -Force }
}
function Vigil($name, $seconds) { Say "running for $seconds s"; Until (Start-Process $exe -ArgumentList '--check', "$PWD\$name.txt", $seconds -PassThru) ($seconds + 40) "Vigil, for $name," }
function Installer($how, $what) { Say "msiexec $how"; $p = Start-Process msiexec -ArgumentList "$how `"$what`" /qn /l*v install.log" -PassThru; Until $p 150 "msiexec $how"; if ($p.ExitCode) { Get-Content install.log -Tail 40; throw "$how failed: $($p.ExitCode)" } }
function Check($ok, $what) { if ($ok) { "ok  $what, after $([int]((Get-Date) - $began).TotalSeconds) s" } else { "NOT $what"; $script:bad += $what; if (Test-Path $file) { Get-Content $file | ForEach-Object { "    $_" } } } }
function Kept($what) { ([regex]::Match((Get-Content $file -Raw), "(?m)^$what=(.*?)\s*$")).Groups[1].Value }
function Backups { @(Get-ChildItem "$home_\backups\*.vigil" -ErrorAction SilentlyContinue) }

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Threading;
public static class Keys {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowW(string c, string n);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr w, uint m, IntPtr a, IntPtr b);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr w);
  public static bool There() { var w = FindWindowW("StoicStrides.Vigil", null); return w != IntPtr.Zero && IsWindowVisible(w); }
  /// Straight to the clock, so that it doesn't matter if something else is in front of it.
  public static void Press(params int[] all) { foreach (var k in all) { PostMessageW(FindWindowW("StoicStrides.Vigil", null), 0x100, (IntPtr)k, IntPtr.Zero); Thread.Sleep(250); } }
  [DllImport("user32.dll")] static extern IntPtr GetDlgItem(IntPtr w, int id);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageW(IntPtr w, uint m, IntPtr a, string b);
  /// Types a name into one of Windows' own windows for choosing a file or a folder, and presses its button.
  public static bool Choose(string title, bool folder, string name) {
    IntPtr w = IntPtr.Zero; for (int i = 0; i < 60 && w == IntPtr.Zero; i++) { Thread.Sleep(250); w = FindWindowW("#32770", title); } if (w == IntPtr.Zero) return false; Thread.Sleep(1500);
    var box = GetDlgItem(w, folder ? 1152 : 1148); if (box == IntPtr.Zero) { PostMessageW(w, 0x10, IntPtr.Zero, IntPtr.Zero); return false; }
    SendMessageW(box, 0x0C, IntPtr.Zero, name); Thread.Sleep(500); PostMessageW(w, 0x111, (IntPtr)1, IntPtr.Zero); Thread.Sleep(2500); return FindWindowW("#32770", title) == IntPtr.Zero; }
  public static void Close() { PostMessageW(FindWindowW("StoicStrides.Vigil", null), 0x10, IntPtr.Zero, IntPtr.Zero); }
}
'@
$TAB = 9; $ENTER = 13; $ESC = 27; $S = 0x53
function Waits($for, $seconds = 20) { for ($i = 0; $i -lt $seconds * 4; $i++) { if (& $for) { return $true }; Start-Sleep -Milliseconds 250 }; $false }
function Closed { [Keys]::Close(); [void](Waits { -not (Get-Process Vigil -ErrorAction SilentlyContinue) }) }
# This server's copy of Windows starts with notifications kept from every app, and then the page has one button more.
$k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userNotificationListener'
New-Item $k -Force | Out-Null; Set-ItemProperty $k Value Allow

# The last version, with things changed in it.
New-Item $home_ -ItemType Directory -Force | Out-Null
if ($Old -and (Test-Path $Old)) {
  Installer '/i' $Old; $was = (Get-Item $exe).VersionInfo.ProductVersion
  [IO.File]::WriteAllText($file, "scene=koi`nown:koi=serif,tide,57,-99,400,120`ncolours:koi=ff0000,00ff00`nnightLevel=33`nscreen=65`nidle=5`nlook=Dusk`t22`tscene=gale;own:gale=dots,off,0,0,200,100`nwho=a|Alex`tAlex`tshown`t`t1`t0`t0`twhale`t`t`t`t`t`n")
  Vigil 'old' 6
  Installer '/i' $Msi; $now = (Get-Item $exe).VersionInfo.ProductVersion; "Upgraded from $was to $now"
  Check ($was -ne $now) 'the new version took the place of the old one'
  $i = New-Object -ComObject WindowsInstaller.Installer; $all = @($i.GetType().InvokeMember('RelatedProducts', 'GetProperty', $null, $i, @('{7A3E0C52-9D0B-4C5E-8E0F-1B6A54D2C9F4}'))); "Windows has: $($all -join ', ')"
  Check ($all.Count -eq 1) 'there is only one Vigil installed'
  Vigil 'new' 6; Get-Content new.txt
  Check ((Kept 'scene') -eq 'koi' -and (Kept 'own:koi') -eq 'serif,tide,57,-99,400,120' -and (Kept 'colours:koi') -eq 'ff0000,00ff00' -and (Kept 'nightLevel') -eq '33' -and (Kept 'screen') -eq '65' -and (Kept 'look') -match '^Dusk\t22\t' -and (Get-Content $file -Raw) -match '(?m)^who=a\|Alex\tAlex\t.*\twhale') 'every setting was kept'
} else { "NOTE: the last version isn't here to upgrade from"; Installer '/i' $Msi; [IO.File]::WriteAllText($file, "scene=koi`nnightLevel=33`nscreen=65`nidle=5`n") }
Check ((Get-ItemProperty $run -ErrorAction SilentlyContinue).Vigil) 'it starts with Windows when it waits to be needed' ; Vigil 'x' 4
Check (Test-Path "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Vigil.lnk") "it's in the Start menu"
(Get-Item $exe).VersionInfo | Format-List ProductName, ProductVersion, FileDescription

# From the phone, double-clicked with nothing running. It has to ask, so nothing changes yet.
$there = "$PWD\From the phone.vigil"; Copy-Item $Setup $there
Set-Content $file ((Get-Content $file -Raw) -replace '(?m)^idle=.*$', 'idle=0') -NoNewline
Invoke-Item $there; Check (Waits { [Keys]::There() }) 'a double-click opens it'; Start-Sleep 3
Check ((Kept 'scene') -eq 'koi' -and (Backups).Count -eq 0) 'nothing changes before it has been agreed to'
[Keys]::Press($TAB, $ENTER); Start-Sleep 3
Check ((Kept 'scene') -eq 'gale' -and (Kept 'textSize') -eq '130') "the phone's set-up is used"
Check ((Kept 'screen') -eq '65') "what's about this computer stays"
Check (@(Backups | Where-Object Name -match '^\d+ Before a new set-up\.vigil$').Count -eq 1) 'a copy of what was here was kept first'

# Another one while it's running is handed to it, rather than opening a second. This one's its own backup, so it can put back everything.
$b = (Backups)[0].FullName; Copy-Item $b "$PWD\Mine.vigil"; Invoke-Item "$PWD\Mine.vigil"; Start-Sleep 4
Check (@(Get-Process Vigil).Count -eq 1) "there's only ever one running"
[Keys]::Press($TAB, $TAB, $TAB, $ENTER); Start-Sleep 3
Check ((Kept 'scene') -eq 'koi' -and (Kept 'nightLevel') -eq '33') 'a backup puts back what there was'
if ($was) { Check ((Kept 'own:koi') -eq 'serif,tide,57,-99,400,120' -and (Kept 'colours:koi') -eq 'ff0000,00ff00' -and (Kept 'look') -match '^Dusk\t22\t' -and (Get-Content $file -Raw) -match '(?m)^who=a\|Alex\tAlex\t.*\twhale') 'exactly as it was' }

# Something that isn't one changes nothing.
Set-Content "$PWD\Not one.vigil" 'hello'; Invoke-Item "$PWD\Not one.vigil"; Start-Sleep 4; [Keys]::Press($TAB, $ENTER, $ESC); Start-Sleep 2
Check ((Kept 'scene') -eq 'koi') "a file that isn't a set-up changes nothing"
Closed

# Sent from its own page, and backed up to a folder as well.
$folder = "$PWD\Copies"; New-Item $folder -ItemType Directory -Force | Out-Null; Set-Content "$folder\Theirs.vigil" 'x'
[IO.File]::AppendAllText($file, "folder=$folder`n")
$check = Start-Process $exe -ArgumentList '--check', "$PWD\pages.txt", 75 -PassThru; [void](Waits { [Keys]::There() }); Start-Sleep 5
[Keys]::Press($S, $TAB, $TAB, $TAB, $TAB, $TAB, $ENTER, $TAB, $ENTER); Start-Sleep 5
$sent = "$((New-Object -ComObject Shell.Application).NameSpace('shell:Downloads').Self.Path)\Vigil set-up.vigil"
Check (Test-Path $sent) 'the set-up goes to Downloads'
if (Test-Path $sent) { $o = Get-Content $sent -Raw -Encoding UTF8 | ConvertFrom-Json; Check ($o.vigil -eq 1 -and $o.device -eq 'laptop' -and $o.settings.scene -eq 'koi' -and -not $o.settings.laptopScreen -and $o.own.laptopScreen -eq 65) 'and any Vigil can read it' ; Remove-Item $sent }
[Keys]::Press($ESC, $TAB, $TAB, $TAB, $TAB, $TAB, $TAB, $TAB, $TAB, $ENTER); Start-Sleep 3
Check (Test-Path "$folder\Vigil backup $(Get-Date -Format yyyy-MM-dd).vigil") 'a backup goes to the folder too'
Check (@(Backups | Where-Object Name -match 'Saved by you').Count -eq 1) 'and one stays with Vigil'
[Keys]::Press($ESC, $TAB, $TAB, $TAB, $TAB, $TAB, $TAB, $ENTER)
Check ([Keys]::Choose('Open a set-up', $false, $there)) 'a set-up can be chosen from its own page'
Check ((Kept 'scene') -eq 'koi') 'and that asks first as well'; [Keys]::Press($TAB, $ENTER); Start-Sleep 3
Check ((Kept 'scene') -eq 'gale') 'and then uses it'
$other = "$PWD\Another place"; New-Item $other -ItemType Directory -Force | Out-Null
[Keys]::Press($S, $TAB, $TAB, $TAB, $TAB, $TAB, $TAB, $TAB, $TAB, $TAB, $ENTER)
Check ([Keys]::Choose('Where should backups go as well?', $true, $other)) 'a folder can be chosen'; Start-Sleep 3
Check ((Kept 'folder') -eq $other -and (Test-Path "$other\Vigil backup $(Get-Date -Format yyyy-MM-dd).vigil")) 'and a backup goes there straight away'
Until $check 90 'Vigil, for its pages,'; Get-Content pages.txt | Where-Object { $_ -match 'set-up page|scene' }
"Backups: $((Backups).Name -join ', ')"

Installer '/x' $Msi
Check (-not (Test-Path $exe)) 'the program is gone'
Check (-not (Get-ItemProperty $run -ErrorAction SilentlyContinue).Vigil) "it doesn't start with Windows any more"
Check (-not (Test-Path $home_)) 'its settings and its own backups are gone'
Check (-not (Test-Path 'HKCU:\Software\Classes\.vigil') -and -not (Test-Path 'HKCU:\Software\Classes\StoicStrides.Vigil.SetUp')) 'set-up files open with nothing again'
Check ((Test-Path "$folder\Theirs.vigil") -and @(Get-ChildItem $folder).Count -eq 2) 'what went to the folder is still there'
if ($bad) { $bad | ForEach-Object { "::error::$_" }; exit 1 }
'Installed, upgraded, opened, and taken away again without a trace'
