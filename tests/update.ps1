# Exercise the embedded helper against a local zip. No network or driver calls.
$ErrorActionPreference = 'Stop'
$dir = Join-Path ([IO.Path]::GetTempPath()) ('Pulse test '+[guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($dir)
. "$PSScriptRoot/../src/update.ps1"
function Assert-True($ok,$label) {
    if (!$ok) { throw $label }
}
try {
    $script:attempts=0
    Invoke-PulseMove 'temporary-lock' {
        $script:attempts++
        if ($script:attempts -lt 3) { throw [IO.IOException]::new('File in use', -2147024864) }
    }
    Assert-True ($script:attempts -eq 3) 'Sharing violation was not retried'
    $script:attempts=0
    try { Invoke-PulseMove 'missing-file' { $script:attempts++; throw [IO.FileNotFoundException]::new() } }
    catch { if ($_.Exception -isnot [IO.FileNotFoundException]) { throw } }
    Assert-True ($script:attempts -eq 1) 'Permanent failure was retried'
    $pkg = Join-Path $dir 'pkg'
    $root = Join-Path $dir 'installed'
    $archive = Join-Path $dir 'test.zip'
    foreach ($path in $pkg,$root) {
        [void][IO.Directory]::CreateDirectory((Join-Path $path 'runtime'))
    }
    foreach ($file in 'pulse.exe','runtime/PresentMon.exe','runtime/PawnIO_setup.exe','runtime/LibreHardwareMonitorLib.dll') {
        [IO.File]::WriteAllText((Join-Path $pkg $file),'MZ-new')
        [IO.File]::WriteAllText((Join-Path $root $file),'MZ-old')
    }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [IO.Compression.ZipFile]::CreateFromDirectory($pkg,$archive)
    $digest = 'sha256:'+(Get-FileHash -LiteralPath $archive).Hash
    $stage = Join-Path $dir 'stage'
    $backup = Join-Path $dir 'backup'
    [void][IO.Directory]::CreateDirectory((Join-Path $stage 'runtime'))
    [void][IO.Directory]::CreateDirectory($backup)
    $rejected=$false
    try { Expand-Pulse $archive $stage ('sha256:'+('0'*64)) } catch { $rejected = $_.Exception.Message -eq 'Digest mismatch' }
    Assert-True $rejected 'Digest rejection failed'
    Expand-Pulse $archive $stage $digest
    $failed=$false
    try { Install-Pulse $root $stage $backup { throw 'Simulated launch failure' } } catch { $failed=$_.Exception.Message -eq 'Simulated launch failure' }
    Assert-True $failed 'Expected launch failure'
    Assert-True ($script:pulseStep -eq 'restart') 'Rollback hid the failed step'
    Assert-True ((Get-Content -LiteralPath "$root/pulse.exe") -eq 'MZ-old') 'Rollback lost old EXE'
    Assert-True ((Get-Content -LiteralPath "$root/runtime/PresentMon.exe") -eq 'MZ-old') 'Rollback lost old runtime'
    Install-Pulse $root $stage $backup { param($exe) Assert-True ((Get-Content -LiteralPath $exe) -eq 'MZ-new') 'New EXE missing' }
    Assert-True ((Get-Content -LiteralPath "$backup/pulse.exe") -eq 'MZ-old') 'Backup missing'
    Assert-True ((Get-Content -LiteralPath "$root/runtime/PresentMon.exe") -eq 'MZ-new') 'Runtime not updated'
    $bad=Join-Path $dir 'bad.zip'
    $zip=[IO.Compression.ZipFile]::Open($bad,[IO.Compression.ZipArchiveMode]::Create)
    [void]$zip.CreateEntry('runtime/../../outside.exe')
    $zip.Dispose()
    $rejected=$false
    try { Expand-Pulse $bad $stage ('sha256:'+(Get-FileHash -LiteralPath $bad).Hash) } catch { $rejected=$_.Exception.Message -eq 'Unexpected path' }
    Assert-True $rejected 'Invalid archive path accepted'
    Write-Output 'PASS | digest, safe extraction, rollback, install, backup'
} finally {
    [IO.Directory]::Delete($dir,$true)
}
