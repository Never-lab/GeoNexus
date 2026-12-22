Set WshShell = CreateObject("WScript.Shell")
WshShell.CurrentDirectory = "D:\giochi\geonexus-2026"
Set env = WshShell.Environment("Process")
env("ELECTRON_CACHE") = "D:\giochi\geonexus-2026\_cache\electron"
env("TEMP") = "D:\giochi\geonexus-2026\_cache\tmp"
env("TMP") = "D:\giochi\geonexus-2026\_cache\tmp"
WshShell.Run """D:\giochi\geonexus-2026\node_modules\electron\dist\electron.exe"" ""D:\giochi\geonexus-2026""", 0, False
