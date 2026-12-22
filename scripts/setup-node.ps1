$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$runtimeDir = Join-Path $projectRoot '_runtime'
$nodeDir = Join-Path $runtimeDir 'node'
$cacheDir = Join-Path $projectRoot '_cache'

New-Item -ItemType Directory -Force -Path $runtimeDir, $cacheDir | Out-Null

if (Test-Path (Join-Path $nodeDir 'node.exe')) {
    Write-Output "Portable Node.js already installed at $nodeDir"
    & (Join-Path $nodeDir 'node.exe') -v
    exit 0
}

Write-Output "Fetching Node.js v22 LTS release list..."
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$releases = Invoke-RestMethod -Uri 'https://nodejs.org/dist/index.json'
$target = $releases | Where-Object { $_.version -like 'v22.*' -and $_.lts -ne $false -and ($_.files -contains 'win-x64-zip') } | Select-Object -First 1

if (-not $target) {
    $target = $releases | Where-Object { $_.lts -ne $false -and ($_.files -contains 'win-x64-zip') } | Select-Object -First 1
}

$version = $target.version
$zipName = "node-$version-win-x64.zip"
$url = "https://nodejs.org/dist/$version/$zipName"
$zipPath = Join-Path $cacheDir $zipName

Write-Output "Downloading $url to $zipPath ..."
Invoke-WebRequest -Uri $url -OutFile $zipPath -UseBasicParsing

Write-Output "Extracting to $runtimeDir ..."
$extractTmp = Join-Path $cacheDir 'node-extract'
if (Test-Path $extractTmp) { Remove-Item -Recurse -Force $extractTmp }
Expand-Archive -Path $zipPath -DestinationPath $extractTmp -Force

$innerDir = Get-ChildItem -Path $extractTmp -Directory | Select-Object -First 1
if (Test-Path $nodeDir) { Remove-Item -Recurse -Force $nodeDir }
Move-Item -Path $innerDir.FullName -Destination $nodeDir
Remove-Item -Recurse -Force $extractTmp
Remove-Item -Force $zipPath

Write-Output "Installed portable Node.js $version to $nodeDir"
& (Join-Path $nodeDir 'node.exe') -v
& (Join-Path $nodeDir 'npm.cmd') -v
