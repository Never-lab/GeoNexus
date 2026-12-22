$ErrorActionPreference = 'Stop'
$projectRoot = 'D:\giochi\geonexus-2026'
$nodeDir = Join-Path $projectRoot '_runtime\node'
$cacheDir = Join-Path $projectRoot '_cache'
$npmCache = Join-Path $cacheDir 'npm'
$electronCache = Join-Path $cacheDir 'electron'
$tmpDir = Join-Path $cacheDir 'tmp'

New-Item -ItemType Directory -Force -Path $npmCache, $electronCache, $tmpDir | Out-Null

$env:PATH = "$nodeDir;$env:PATH"
$env:npm_config_cache = $npmCache
$env:ELECTRON_CACHE = $electronCache
$env:ELECTRON_BUILDER_CACHE = Join-Path $cacheDir 'electron-builder'
$env:TEMP = $tmpDir
$env:TMP = $tmpDir

Set-Location $projectRoot
Write-Output "Running npm install with all caches routed to D:\giochi\geonexus-2026\_cache ..."
& (Join-Path $nodeDir 'npm.cmd') install --no-audit --no-fund
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Output "Dependencies installed successfully on D:!"
