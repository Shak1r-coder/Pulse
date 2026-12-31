$stage=$null
$committed=$false
try {
    $release = Get-StableRelease
    $tag = $release.tag_name
    if (!$env:PULSE_TARGET) {
        [Console]::WriteLine($tag)
        exit 0
    }
    if ($tag -cne $env:PULSE_TARGET -or [version]$tag.Substring(1) -le [version]$env:PULSE_CURRENT) { throw 'Release changed' }
    $asset = @($release.assets | Where-Object { $_.name -ceq 'Pulse-Win64.zip' })
    if ($asset.Count -ne 1 -or $asset[0].size -le 0 -or $asset[0].size -gt 64MB) { throw 'Missing package' }
    $url = 'https://github.com/Shak1r-coder/Pulse/releases/download/'+$tag+'/Pulse-Win64.zip'
    if ($asset[0].browser_download_url -cne $url) { throw 'Unexpected package URL' }
    $parent = Get-Process -Id ([int]$env:PULSE_PARENT)
    $null = $parent.Handle
    $root = $env:PULSE_ROOT
    $id = [guid]::NewGuid().ToString('N')
    $stage = Join-Path $root ('.pulse-stage-'+$id)
    $backup = Join-Path $root ('Pulse-backup-'+$env:PULSE_CURRENT+'-'+$id.Substring(0,8))
    [void][IO.Directory]::CreateDirectory((Join-Path $stage 'runtime'))
    $archive = Join-Path $stage 'pulse.zip'
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $archive -TimeoutSec 120
    if ((Get-Item -LiteralPath $archive).Length -ne $asset[0].size) { throw 'Incomplete download' }
    Expand-Pulse $archive $stage $asset[0].digest
    [void][IO.Directory]::CreateDirectory($backup)
    # The app sends GO only when the user accepted and the window is ready to close.
    [Console]::WriteLine('READY:'+$id)
    [Console]::Out.Flush()
    $signal = Join-Path $stage 'install.ready'
    $wait = [Diagnostics.Stopwatch]::StartNew()
    while (![IO.File]::Exists($signal)) {
        if ($wait.Elapsed.TotalSeconds -gt 120) { throw 'Timed out' }
        if ($parent.HasExited -and ![IO.File]::Exists($signal)) { throw 'Cancelled' }
        Start-Sleep -Milliseconds 75
    }
    $script:pulseStep = 'wait-exit'
    $committed = $true
    if (!$parent.WaitForExit(60000)) { throw 'Pulse is still running' }
    $launch = { param($path) Start-Process -FilePath $path -WorkingDirectory $root -ErrorAction Stop }
    Install-Pulse $root $stage $backup $launch
} catch {
    $failure = $_.Exception.GetBaseException()
    [Console]::Error.WriteLine($failure.Message)
    if ($committed) {
        Add-Type -AssemblyName System.Windows.Forms
        $detail = 'Pulse ' + $env:PULSE_CURRENT + ' -> ' + $env:PULSE_TARGET + ' | ' + $script:pulseStep + ' | 0x' + $failure.HResult.ToString('X8')
        [void][Windows.Forms.MessageBox]::Show(($env:PULSE_FAILURE + [Environment]::NewLine + $detail + [Environment]::NewLine + $failure.Message),'Pulse')
    }
    exit 1
} finally {
    if ($stage -and [IO.Directory]::Exists($stage)) {
        try { [IO.Directory]::Delete($stage,$true) } catch {}
    }
    if ($backup -and [IO.Directory]::Exists($backup)) {
        try { [IO.Directory]::Delete($backup,$false) } catch {}
    }
}
exit 0
