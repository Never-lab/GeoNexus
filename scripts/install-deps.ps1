$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$nodeDir = Join-Path $projectRoot '_runtime\node'
$cacheDir = Join-Path $projectRoot '_cache'
$npmCache = Join-Path $cacheDir 'npm'
$electronCache = Join-Path $cacheDir 'electron'
$tmpDir = Join-Path $cacheDir 'tmp'
$portableNpm = Join-Path $nodeDir 'npm.cmd'

New-Item -ItemType Directory -Force -Path $npmCache, $electronCache, $tmpDir | Out-Null

if (Test-Path (Join-Path $nodeDir 'node.exe')) {
    $env:PATH = "$nodeDir;$env:PATH"
}
$env:npm_config_cache = $npmCache
$env:ELECTRON_CACHE = $electronCache
$env:ELECTRON_BUILDER_CACHE = Join-Path $cacheDir 'electron-builder'
$env:TEMP = $tmpDir
$env:TMP = $tmpDir

Set-Location $projectRoot
Write-Output "Running npm install with caches routed to $cacheDir ..."
if (Test-Path $portableNpm) {
    & $portableNpm install --no-audit --no-fund
} else {
    & npm install --no-audit --no-fund
}
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Output "Dependencies installed successfully."
