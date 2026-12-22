@echo off
title GeoNexus 2026
cd /d "D:\giochi\geonexus-2026"
set "PATH=D:\giochi\geonexus-2026\_runtime\node;%PATH%"
set "ELECTRON_CACHE=D:\giochi\geonexus-2026\_cache\electron"
set "TEMP=D:\giochi\geonexus-2026\_cache\tmp"
set "TMP=D:\giochi\geonexus-2026\_cache\tmp"
if not exist "D:\giochi\geonexus-2026\_cache\tmp" mkdir "D:\giochi\geonexus-2026\_cache\tmp"

echo Avvio di GeoNexus 2026 in corso...
start "" "D:\giochi\geonexus-2026\node_modules\electron\dist\electron.exe" "D:\giochi\geonexus-2026"
