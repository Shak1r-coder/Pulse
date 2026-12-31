# Build the portable release in a fresh directory. No installers are executed.
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
cargo test --locked
if ($LASTEXITCODE) { throw 'Tests failed' }
cargo build --release --locked
if ($LASTEXITCODE) { throw 'Build failed' }
$dest = Join-Path $PSScriptRoot ('dist/Pulse-' + [Guid]::NewGuid().ToString('N'))
$rt = Join-Path $dest 'runtime'
New-Item -ItemType Directory -Path $rt -Force | Out-Null
Copy-Item target/release/pulse.exe,README.md,README.ar.md,LICENSE $dest
Copy-Item docs $dest -Recurse
Copy-Item runtime/*.txt,runtime/*-source.zip $rt
function Get-VerifiedAsset($uri, $output, $sha) {
  Invoke-WebRequest -Uri $uri -UseBasicParsing -OutFile $output
  if ((Get-FileHash $output -Algorithm SHA256).Hash -ne $sha) { throw "Invalid SHA-256 for $uri" }
}
Get-VerifiedAsset 'https://github.com/GameTechDev/PresentMon/releases/download/v2.6.1/PresentMon-2.6.1-x64.exe' "$rt/PresentMon.exe" '809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a'
Get-VerifiedAsset 'https://github.com/namazso/PawnIO.Setup/releases/download/2.2.0/PawnIO_setup.exe' "$rt/PawnIO_setup.exe" '1f519a22e47187f70a1379a48ca604981c4fcf694f4e65b734aaa74a9fba3032'
Get-VerifiedAsset 'https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases/download/v0.9.6/LibreHardwareMonitor.zip' "$dest.zip" '086d9f1b5a99e643edc2cfaaac16051685b551e4c5ac0b32a57c58c0e529c001'
Expand-Archive -LiteralPath "$dest.zip" -DestinationPath "$dest-lhm"
Get-ChildItem "$dest-lhm" -Filter '*.dll' | Where-Object { $_.Name -notmatch '^(Aga|Oxy)|TaskScheduler' } | Copy-Item -Destination $rt
Compress-Archive -Path "$dest/*" -DestinationPath 'dist/Pulse-Win64.zip' -Force
Write-Host "Ready at $dest"
