# Embedded in Pulse. No downloaded scripts are evaluated.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$api = 'https://api.github.com/repos/Shak1r-coder/Pulse/releases/latest'
$headers = @{ 'User-Agent' = 'Pulse-Windows-Updater'; Accept = 'application/vnd.github+json' }

function Get-StableRelease {
    $r = Invoke-RestMethod -Uri $api -Headers $headers -TimeoutSec 20
    if ($r.draft -or $r.prerelease -or $r.tag_name -cnotmatch '^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$') {
        throw 'Not a stable release'
    }
    return $r
}

function Expand-Pulse($archive,$dest,$digest) {
    if ($digest -notmatch '^sha256:[0-9a-f]{64}$' -or ('sha256:' + (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash) -ine $digest) {
        throw 'Digest mismatch'
    }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [IO.Compression.ZipFile]::OpenRead($archive)
    try {
        $bytes = 0L
        if ($zip.Entries.Count -gt 512) { throw 'Too many files' }
        foreach ($entry in $zip.Entries) {
            $name = $entry.FullName.Replace('\','/')
            if ($name -notmatch '^(pulse\.exe|runtime/[a-z0-9_-][a-z0-9._-]*\.(dll|exe|txt|zip))$') {
                if ($name -match '^(docs/|README(\.ar)?\.md$|LICENSE$|runtime/$)') { continue }
                throw 'Unexpected path'
            }
            $bytes += $entry.Length
            if ($bytes -gt 256MB) { throw 'Package too large' }
            $file = Join-Path $dest $name
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$file,$false)
        }
    } finally { $zip.Dispose() }
    foreach ($name in 'pulse.exe','runtime/PresentMon.exe','runtime/LibreHardwareMonitorLib.dll','runtime/PawnIO_setup.exe') {
        $f = [IO.File]::OpenRead((Join-Path $dest $name))
        try { if ($f.ReadByte() -ne 77 -or $f.ReadByte() -ne 90) { throw 'Invalid binary' } }
        finally { $f.Dispose() }
    }
}

# Windows can keep image or DLL handles briefly after the process exits.
# Only retry denied access, sharing and lock violations. Never overwrite a target.
function Invoke-PulseMove($step, [scriptblock]$move) {
    $script:pulseStep = $step
    for ($attempt=0; ; $attempt++) {
        try { & $move; return }
        catch {
            $code = $_.Exception.GetBaseException().HResult -band 65535
            if ($code -notin 5,32,33 -or $attempt -ge 24) { throw }
            Start-Sleep -Milliseconds 250
        }
    }
}

function Install-Pulse($root,$stage,$backup,$launch) {
    $exe = Join-Path $root 'pulse.exe'
    $runtime = Join-Path $root 'runtime'
    $oldExe = Join-Path $backup 'pulse.exe'
    $oldRuntime = Join-Path $backup 'runtime'
    $newExe = Join-Path $stage 'pulse.exe'
    $newRuntime = Join-Path $stage 'runtime'
    $movedExe=$movedRuntime=$installedExe=$installedRuntime=$false
    try {
        Invoke-PulseMove 'backup-runtime' { [IO.Directory]::Move($runtime,$oldRuntime) }
        $movedRuntime=$true
        Invoke-PulseMove 'backup-exe' { [IO.File]::Move($exe,$oldExe) }
        $movedExe=$true
        Invoke-PulseMove 'install-runtime' { [IO.Directory]::Move($newRuntime,$runtime) }
        $installedRuntime=$true
        Invoke-PulseMove 'install-exe' { [IO.File]::Move($newExe,$exe) }
        $installedExe=$true
        $script:pulseStep='restart'
        & $launch $exe
    } catch {
        $failedStep = $script:pulseStep
        if ($installedExe) { Invoke-PulseMove 'undo-exe' { [IO.File]::Move($exe,$newExe) } }
        if ($installedRuntime) { Invoke-PulseMove 'undo-runtime' { [IO.Directory]::Move($runtime,$newRuntime) } }
        if ($movedRuntime) { Invoke-PulseMove 'restore-runtime' { [IO.Directory]::Move($oldRuntime,$runtime) } }
        if ($movedExe) { Invoke-PulseMove 'restore-exe' { [IO.File]::Move($oldExe,$exe) } }
        $script:pulseStep = $failedStep
        throw
    }
}
