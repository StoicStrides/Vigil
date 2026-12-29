# Installs it the way a person would, over the last version if that's here, double-clicks a set-up, and takes it all away.
# Each part is a step of its own with its own limit, so that if this computer stops answering, the last one that began says
# where. Nothing in here waits for ever.
#
# GitHub's ARM64 computers sometimes stop altogether in here, so completely that not even a step's own limit ends it. It has
# only ever happened when Vigil starts drawing within moments of its file being written, on a computer that has no graphics
# card. Drawing from a copy that had been there for a while, starting it many times with nothing being installed, starting it
# without drawing, and other programs that draw, never did it. Running that job again is all there is to do.
param([string]$Part, [string]$Msi, [string]$Old, [string]$Setup)
$ErrorActionPreference = 'Stop'; $bad = @(); $began = Get-Date
$exe = "$env:LOCALAPPDATA\Programs\Vigil\Vigil.exe"; $home_ = "$env:LOCALAPPDATA\Vigil"; $file = "$home_\settings.txt"; $run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$there = "$PWD\From the phone.vigil"; $folder = "$PWD\Copies"

# Every step is said as it starts, with how the computer's doing.
function Say($what) {
  $m = "$([int]((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1024)) MB free"
  $v = Get-Process Vigil -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($v) { $m += ", Vigil has $([int]($v.WorkingSet64 / 1MB)) MB and has used $([int]$v.CPU) s, answering $($v.Responding)" }
  "$([int]((Get-Date) - $began).TotalSeconds) s  $what  [$m]"
}
function Check($ok, $what) { if ($ok) { "ok  $what, after $([int]((Get-Date) - $began).TotalSeconds) s" } else { "NOT $what"; $script:bad += $what; if (Test-Path $file) { Get-Content $file | ForEach-Object { "    $_" } } } }
function Until($p, $seconds, $what) {
  $null = $p.Handle
  if (-not $p.WaitForExit($seconds * 1000)) { $script:bad += "$what never finished"; Say "$what never finished"; Get-Process | Where-Object MainWindowTitle | Format-Table Id, ProcessName, Responding, MainWindowTitle | Out-String; $p | Stop-Process -Force }
}
function Vigil($name, $seconds) { Say "running it for $seconds s"; Until (Start-Process $exe -ArgumentList '--check', "$PWD\$name.txt", $seconds -PassThru) ($seconds + 30) "Vigil, for $name," }
function Installer($how, $what) { Say "msiexec $how $(Split-Path $what -Leaf)"; $p = Start-Process msiexec -ArgumentList "$how `"$what`" /qn /l*v install.log" -PassThru; Until $p 90 "msiexec $how"; if ($p.ExitCode) { Get-Content install.log -Tail 40; throw "$how failed: $($p.ExitCode)" } }
function Kept($what) { ([regex]::Match((Get-Content $file -Raw), "(?m)^$what=(.*?)\s*$")).Groups[1].Value }
function Backups { @(Get-ChildItem "$home_\backups\*.vigil" -ErrorAction SilentlyContinue) }
# Everything that was put in the last version's settings.
function As-It-Was { (Kept 'scene') -eq 'koi' -and (Kept 'own:koi') -eq 'serif,tide,57,-99,400,120' -and (Kept 'colours:koi') -eq 'ff0000,00ff00' -and (Kept 'nightLevel') -eq '33' -and (Kept 'screen') -eq '65' -and (Kept 'look') -match '^Dusk\t22\t' -and (Get-Content $file -Raw) -match '(?m)^who=a\|Alex\tAlex\t.*\twhale' }

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Threading;
public static class Keys {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowW(string c, string n);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr w, uint m, IntPtr a, IntPtr b);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr w);
  static IntPtr Clock() { return FindWindowW("StoicStrides.Vigil", null); }
  public static bool There() { var w = Clock(); return w != IntPtr.Zero && IsWindowVisible(w); }
  /// Straight to the clock, so that it doesn't matter if something else is in front of it.
  public static void Press(params int[] all) { foreach (var k in all) { PostMessageW(Clock(), 0x100, (IntPtr)k, IntPtr.Zero); Thread.Sleep(250); } }
  public static void Close() { PostMessageW(Clock(), 0x10, IntPtr.Zero, IntPtr.Zero); }
  /// Whether one of Windows' own windows, with this title, has opened. If so, it's closed again if [shut].
  public static bool Opens(string title, bool shut) { for (int i = 0; i < 60; i++) { Thread.Sleep(250); var w = FindWindowW("#32770", title); if (w != IntPtr.Zero) { if (shut) { Thread.Sleep(1000); PostMessageW(w, 0x10, IntPtr.Zero, IntPtr.Zero); } return true; } } return false; }
}
'@
$TAB = 9; $ENTER = 13; $ESC = 27; $S = 0x53
function Waits($for, $seconds = 20) { for ($i = 0; $i -lt $seconds * 4; $i++) { if (& $for) { return $true }; Start-Sleep -Milliseconds 250 }; $false }
# On the set-up page, this many steps of the Tab key and then Enter.
function Choose($tabs) { [Keys]::Press(@($TAB) * $tabs + $ENTER) }

Say "beginning: $Part"
switch ($Part) {
  'upgrade' {
    # This server's copy of Windows starts with notifications kept from every app, and then the page has one button more.
    $k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userNotificationListener'
    New-Item $k -Force | Out-Null; Set-ItemProperty $k Value Allow
    New-Item $home_ -ItemType Directory -Force | Out-Null
    if ($Old -and (Test-Path $Old)) {
      # The last version, with things changed in it.
      Installer '/i' $Old; $was = (Get-Item $exe).VersionInfo.ProductVersion
      [IO.File]::WriteAllText($file, "scene=koi`nown:koi=serif,tide,57,-99,400,120`ncolours:koi=ff0000,00ff00`nnightLevel=33`nscreen=65`nidle=5`nlook=Dusk`t22`tscene=gale;own:gale=dots,off,0,0,200,100`nwho=a|Alex`tAlex`tshown`t`t1`t0`t0`twhale`t`t`t`t`t`n")
      Vigil 'old' 6
      Installer '/i' $Msi; $now = (Get-Item $exe).VersionInfo.ProductVersion; "Upgraded from $was to $now"
      Check ($was -ne $now) 'the new version took the place of the old one'
      Say 'asking Windows how many there are'
      $i = New-Object -ComObject WindowsInstaller.Installer; $all = @($i.GetType().InvokeMember('RelatedProducts', 'GetProperty', $null, $i, @('{7A3E0C52-9D0B-4C5E-8E0F-1B6A54D2C9F4}')))
      Check ($all.Count -eq 1) "there is only one Vigil installed ($($all -join ', '))"
      Vigil 'new' 6; Get-Content new.txt
      Check (As-It-Was) 'every setting was kept'
    } else { "NOTE: the last version isn't here to upgrade from"; Installer '/i' $Msi; [IO.File]::WriteAllText($file, "scene=koi`nnightLevel=33`nscreen=65`nidle=5`n"); Vigil 'new' 6 }
    Check ((Get-ItemProperty $run -ErrorAction SilentlyContinue).Vigil) 'it starts with Windows when it waits to be needed'
    Check (Test-Path "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Vigil.lnk") "it's in the Start menu"
    (Get-Item $exe).VersionInfo | Format-List ProductName, ProductVersion, FileDescription
  }
  'open' {
    # From the phone, double-clicked with nothing running. It has to ask, so nothing changes yet.
    Copy-Item $Setup $there; Set-Content $file ((Get-Content $file -Raw) -replace '(?m)^idle=.*$', 'idle=0') -NoNewline
    Say 'double-clicking the one from the phone'; Invoke-Item $there; Check (Waits { [Keys]::There() }) 'a double-click opens it'; Start-Sleep 4
    Check ((Kept 'scene') -eq 'koi' -and (Backups).Count -eq 0) 'nothing changes before it has been agreed to'
    Say 'agreeing to it'; Choose 1; Start-Sleep 3
    Check ((Kept 'scene') -eq 'gale' -and (Kept 'textSize') -eq '130') "the phone's set-up is used"
    Check ((Kept 'screen') -eq '65') "what's about this computer stays"
    Check (@(Backups | Where-Object Name -match '^\d+ Before a new set-up\.vigil$').Count -eq 1) 'a copy of what was here was kept first'
  }
  'again' {
    # Another one while it's running is handed to it, rather than opening a second. This one's its own backup, so it can put back everything.
    Copy-Item (Backups)[0].FullName "$PWD\Mine.vigil"; Say 'double-clicking a backup'; Invoke-Item "$PWD\Mine.vigil"; Start-Sleep 5
    Check (@(Get-Process Vigil).Count -eq 1) "there's only ever one running"
    Say 'putting back everything'; Choose 3; Start-Sleep 3
    Check ((Kept 'scene') -eq 'koi' -and (Kept 'nightLevel') -eq '33') 'a backup puts back what there was'
    if (Test-Path old.txt) { Check (As-It-Was) 'exactly as it was' }
    # Something that isn't one changes nothing.
    Set-Content "$PWD\Not one.vigil" 'hello'; Say "double-clicking something that isn't one"; Invoke-Item "$PWD\Not one.vigil"; Start-Sleep 5; Choose 1; [Keys]::Press($ESC); Start-Sleep 2
    Check ((Kept 'scene') -eq 'koi') "a file that isn't a set-up changes nothing"
    Say 'closing it'; [Keys]::Close(); Check (Waits { -not (Get-Process Vigil -ErrorAction SilentlyContinue) }) 'it closes when it is asked to'
  }
  'pages' {
    # Sent from its own page, and backed up to a folder as well, which is chosen through the settings.
    New-Item $folder -ItemType Directory -Force | Out-Null; Set-Content "$folder\Theirs.vigil" 'theirs'; [IO.File]::AppendAllText($file, "folder=$folder`n")
    Say 'opening it'; $check = Start-Process $exe -ArgumentList '--check', "$PWD\pages.txt", 60 -PassThru; [void](Waits { [Keys]::There() }); Start-Sleep 5
    Say 'sending it'; [Keys]::Press($S); Choose 5; Choose 1; Start-Sleep 5
    $sent = "$((New-Object -ComObject Shell.Application).NameSpace('shell:Downloads').Self.Path)\Vigil set-up.vigil"
    Check (Test-Path $sent) 'the set-up goes to Downloads'
    if (Test-Path $sent) { $o = Get-Content $sent -Raw -Encoding UTF8 | ConvertFrom-Json; Check ($o.vigil -eq 1 -and $o.device -eq 'laptop' -and $o.settings.scene -eq 'koi' -and -not $o.settings.laptopScreen -and $o.own.laptopScreen -eq 65) 'and any Vigil can read it'; Remove-Item $sent }
    Say 'backing it up'; [Keys]::Press($ESC); Choose 8; Start-Sleep 3
    Check (Test-Path "$folder\Vigil backup $(Get-Date -Format yyyy-MM-dd).vigil") 'a backup goes to the folder too'
    Check (@(Get-ChildItem $folder).Count -eq 2 -and (Get-Content "$folder\Theirs.vigil") -eq 'theirs') 'nothing else in the folder is touched'
    Check (@(Backups | Where-Object Name -match 'Saved by you').Count -eq 1) 'and one stays with Vigil'
    # Windows' own windows can't be worked from here, so this only makes sure that they open, and that the clock carries on
    # while one's left open: it still has to write down how it went, and stop.
    if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { "NOTE: this computer has a page of its own over everything, so Windows' windows for choosing a file and a folder aren't tried" } else {
      Say 'choosing a file'; [Keys]::Press($ESC); Choose 6; Check ([Keys]::Opens('Open a set-up', $true)) 'it asks which file'; Start-Sleep 2
      Say 'choosing a folder'; [Keys]::Press($ESC, $S); Choose 9; Check ([Keys]::Opens('Where should backups go as well?', $false)) 'it asks which folder'
    }
    Until $check 80 'Vigil, for its pages,'
    Check (Test-Path pages.txt) 'the clock carries on whatever is open'
    if (Test-Path pages.txt) { Get-Content pages.txt | Where-Object { $_ -match 'set-up page|scene|drawn' } }
    Check ((Kept 'folder') -eq $folder) "the folder's the same unless another is chosen"
    "Backups: $((Backups).Name -join ', ')"
  }
  'away' {
    Installer '/x' $Msi
    Check (-not (Test-Path $exe)) 'the program is gone'
    Check (-not (Get-ItemProperty $run -ErrorAction SilentlyContinue).Vigil) "it doesn't start with Windows any more"
    Check (-not (Test-Path $home_)) 'its settings and its own backups are gone'
    Check (-not (Test-Path 'HKCU:\Software\Classes\.vigil') -and -not (Test-Path 'HKCU:\Software\Classes\StoicStrides.Vigil.SetUp')) 'set-up files open with nothing again'
    Check ((Test-Path "$folder\Theirs.vigil") -and @(Get-ChildItem $folder).Count -eq 2) 'what went to the folder is still there'
  }
  default { throw "There's no part called $Part" }
}
Say "finished: $Part"
if ($bad) { $bad | ForEach-Object { "::error::$_" }; exit 1 }
"All of it worked: $Part"
