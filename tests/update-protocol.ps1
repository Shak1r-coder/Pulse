# Offline simulation of the parent/child handshake with both streams redirected.
$ErrorActionPreference='Stop'
$dir = Join-Path ([IO.Path]::GetTempPath()) ('Pulse mock '+[guid]::NewGuid().ToString('N'))
$pkg = Join-Path $dir 'package'
$root = Join-Path $dir 'installed'
[void][IO.Directory]::CreateDirectory((Join-Path $pkg 'runtime'))
[void][IO.Directory]::CreateDirectory((Join-Path $root 'runtime'))
$archive = Join-Path $dir 'fixture.zip'
foreach ($file in 'pulse.exe','runtime/PresentMon.exe','runtime/PawnIO_setup.exe','runtime/LibreHardwareMonitorLib.dll') {
    [IO.File]::WriteAllText((Join-Path $pkg $file),'MZ-new')
    [IO.File]::WriteAllText((Join-Path $root $file),'MZ-old')
}
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($pkg,$archive)
$mock = @'
function Invoke-RestMethod {
    $obj = @{
        name='Pulse-Win64.zip'
        digest='sha256:'+(Get-FileHash -LiteralPath $env:FIXTURE).Hash
        size=(Get-Item -LiteralPath $env:FIXTURE).Length
        browser_download_url='https://github.com/Shak1r-coder/Pulse/releases/download/v0.4.0/Pulse-Win64.zip'
    }
    return @{tag_name='v0.4.0';assets=@($obj);prerelease=$false;draft=$false}
}
function Invoke-WebRequest {
    param([switch]$UseBasicParsing,$Uri,$OutFile,$TimeoutSec)
    [IO.File]::Copy($env:FIXTURE,$OutFile)
}
function Start-Process {
    param($FilePath,$WorkingDirectory,$ErrorAction)
    if ((Get-Content -LiteralPath $FilePath) -ne 'MZ-new') { throw 'Bad launch target' }
    [IO.File]::WriteAllText((Join-Path $WorkingDirectory 'launched'),'ok')
}
'@
$script = $mock + [Environment]::NewLine + [IO.File]::ReadAllText("$PSScriptRoot/../src/update.ps1") + [Environment]::NewLine + [IO.File]::ReadAllText("$PSScriptRoot/../src/update-run.ps1")
$shell = (Get-Process -Id $PID).Path
$dummy = Start-Process -FilePath $shell -ArgumentList '-NoProfile -Command Start-Sleep -Seconds 25' -PassThru
try {
    foreach ($target in '','v0.4.0') {
        $p=New-Object Diagnostics.Process
        $config=$p.StartInfo
        $config.FileName=$shell
        $config.UseShellExecute=$false
        $config.CreateNoWindow=$true
        $config.RedirectStandardInput=$true
        $config.RedirectStandardOutput=$true
        $config.Arguments='-NoProfile -NonInteractive -Command "'+$script+'"'
        $config.EnvironmentVariables['PULSE_PARENT']=$dummy.Id.ToString()
        $config.EnvironmentVariables['PULSE_ROOT']=$root
        $config.EnvironmentVariables['PULSE_CURRENT']='0.3.0'
        $config.EnvironmentVariables['PULSE_TARGET']=$target
        $config.EnvironmentVariables['FIXTURE']=$archive
        [void]$p.Start()
        $line=$p.StandardOutput.ReadLineAsync()
        if (!$line.Wait(15000)) { $p.Kill();throw 'Helper timed out' }
        if ($target) {
            if ($line.Result -notmatch '^READY:([0-9a-f]{32})$') {throw ('Not ready '+$line.Result)}
            if ((Get-Content -LiteralPath "$root/pulse.exe") -ne 'MZ-old') {throw 'Changed before approval'}
            [IO.File]::WriteAllText((Join-Path $root ('.pulse-stage-'+$line.Result.Substring(6)+'/install.ready')),'')
            $p.StandardInput.Close()
            $dummy.Kill()
        } elseif ($line.Result -ne 'v0.4.0') {throw 'Invalid version response'}
        if (!$p.WaitForExit(15000)) { $p.Kill();throw 'Helper did not exit' }
        if ($p.ExitCode -ne 0) {throw ('Update failed for '+$target)}
    }
    if (!(Test-Path -LiteralPath "$root/launched")) {throw 'Restart missing'}
    Write-Output 'PASS | check, stage, parent exit, swap and restart request'
} finally {
    if (!$dummy.HasExited) { $dummy.Kill() }
    [IO.Directory]::Delete($dir,$true)
}
