# What an ordinary program, with no package, may do with other apps' notifications.
$ErrorActionPreference = 'Continue'
"OS: " + (Get-CimInstance Win32_OperatingSystem).Caption + " " + [Environment]::OSVersion.Version + " " + $env:PROCESSOR_ARCHITECTURE
Get-CimInstance Win32_VideoController | Format-List Name, CurrentHorizontalResolution, CurrentVerticalResolution
"Session: " + (Get-Process -Id $PID).SessionId
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTask = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
function Wait-For($op, $type) { $t = $asTask.MakeGenericMethod($type).Invoke($null, @($op)); if ($t.Wait(20000)) { $t.Result } else { "TIMED OUT" } }
# What the switches in Settings > Privacy & security > Notifications do: first for apps in general, then for desktop apps.
$k = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userNotificationListener'
"Before: " + (Get-ItemProperty $k -ErrorAction SilentlyContinue).Value + " / desktop apps: " + (Get-ItemProperty "$k\NonPackaged" -ErrorAction SilentlyContinue).Value
if ($env:VIGIL_ALLOW) { New-Item $k -Force | Out-Null; Set-ItemProperty $k Value Allow; if ($env:VIGIL_ALLOW -eq '2') { New-Item "$k\NonPackaged" -Force | Out-Null; Set-ItemProperty "$k\NonPackaged" Value Allow } }
[void][Windows.UI.Notifications.Management.UserNotificationListener, Windows.UI.Notifications.Management, ContentType = WindowsRuntime]
[void][Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime]
[void][Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom, ContentType = WindowsRuntime]
$l = [Windows.UI.Notifications.Management.UserNotificationListener]::Current
"Access before: " + $l.GetAccessStatus()
try { "Asked: " + (Wait-For ($l.RequestAccessAsync()) ([Windows.UI.Notifications.Management.UserNotificationListenerAccessStatus])) } catch { "Asked, and it failed: $_" }
$x = New-Object Windows.Data.Xml.Dom.XmlDocument
$x.LoadXml('<toast><visual><binding template="ToastGeneric"><text>Alex</text><text>Are you still up for Thursday?</text></binding></visual></toast>')
$app = '{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe'
try { [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($app).Show((New-Object Windows.UI.Notifications.ToastNotification $x)); "Sent one" } catch { "Couldn't send: $_" }
Start-Sleep 4
$listType = [System.Collections.Generic.IReadOnlyList[Windows.UI.Notifications.UserNotification]]
try {
  $all = Wait-For ($l.GetNotificationsAsync([Windows.UI.Notifications.NotificationKinds]::Toast)) $listType
  "Can see: " + $all.Count
  foreach ($n in $all) { "  id " + $n.Id + " from " + $n.AppInfo.DisplayInfo.DisplayName + " / " + $n.AppInfo.AppUserModelId; $b = $n.Notification.Visual.GetBinding('ToastGeneric'); foreach ($t in $b.GetTextElements()) { "     " + $t.Text } }
  foreach ($n in $all) { $l.RemoveNotification($n.Id) }
  Start-Sleep 1; "After clearing: " + (Wait-For ($l.GetNotificationsAsync([Windows.UI.Notifications.NotificationKinds]::Toast)) $listType).Count
} catch { "Reading failed: $_ $($_.Exception.InnerException)" }
"Light sensor: " + ([Windows.Devices.Sensors.LightSensor, Windows.Devices.Sensors, ContentType = WindowsRuntime]::GetDefault())
Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userNotificationListener' -ErrorAction SilentlyContinue | Format-List
Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userNotificationListener' -ErrorAction SilentlyContinue | Format-List
try { $h = [Windows.Foundation.TypedEventHandler[Windows.UI.Notifications.Management.UserNotificationListener, Windows.UI.Notifications.UserNotificationChangedEventArgs]] { }; $l.add_NotificationChanged($h); "The change event can be used" } catch { "The change event can't be used: $_" }
Get-ChildItem $k -Recurse -ErrorAction SilentlyContinue | ForEach-Object { $_.Name + " = " + $_.GetValue('Value') }
