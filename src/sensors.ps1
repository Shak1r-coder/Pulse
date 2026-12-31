$ErrorActionPreference='Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
[Threading.Thread]::CurrentThread.CurrentCulture='en-US'
[void][Reflection.Assembly]::LoadFrom((Join-Path $env:PULSE_LIB 'LibreHardwareMonitorLib.dll'))
$pc = New-Object LibreHardwareMonitor.Hardware.Computer
$pc.IsCpuEnabled=$true
$pc.IsGpuEnabled=$true
function readMetric($device,$kind,$patterns){
 foreach($pat in $patterns){
   $best=$null
   foreach($s in $device.Sensors){
     if($s.SensorType.ToString() -eq $kind -and $s.Name -like $pat -and $null -ne $s.Value){
       if($null -eq $best -or $s.Value -gt $best){$best=$s.Value}
     }
   }
   if($null -ne $best){return [math]::Round($best)}
 }
 return '-'
}
try{
 $pc.Open()
 $pawn = [int](Test-Path -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Services\PawnIO')
 while($true){
  $cpu=$null
  $gpu=$null
  $load=-1
  foreach($h in $pc.Hardware){
   try{$h.Update()}catch{continue}
   if($h.HardwareType.ToString() -eq 'Cpu'){$cpu=$h}
   if($h.HardwareType.ToString() -like 'Gpu*'){
    $u=readMetric $h Load @('GPU Core','D3D 3D*','GPU 3D*')
    if(!$gpu -or ($u -ne '-' -and [double]$u -gt $load)){
      $gpu=$h
      $gl=$u
      if($u -ne '-'){$load=$u}
    }
   }
  }
  if(!$gpu){$gl='-'}
  $data=@(
   (readMetric $gpu Temperature @('GPU Core','GPU Temperature'))
   $gl
   (readMetric $cpu Temperature @('CPU Package','Core (Tctl/Tdie)','Core (Tdie)','CPU (Tctl/Tdie)','Core (Tctl)','CPU Die (average)','CPU CCD*','Core Max','CPU Core*','Core #*'))
   (readMetric $cpu Load 'CPU Total')
   (readMetric $gpu Power @('GPU Package','GPU Power','GPU PPT','GPU Core'))
   (readMetric $cpu Power @('CPU Package','Package','CPU Cores'))
   (readMetric $gpu SmallData @('GPU Memory Used','D3D Dedicated Memory Used'))
   (readMetric $gpu SmallData @('GPU Memory Total','D3D Dedicated Memory Total'))
   (readMetric $gpu Clock 'GPU Core')
   (readMetric $cpu Clock @('Core #*','CPU Core*','Core *'))
   $gpu.Name
   $cpu.Name
   $pawn
  )
  [Console]::WriteLine('PULSE|'+($data -join '|'))
  Start-Sleep -Milliseconds 950
 }
}finally{$pc.Close()}
