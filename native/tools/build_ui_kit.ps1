# Cooks assets/ui/*.svg into the PNG files embedded by src/skin.rs. Needs MaterialCraft.
Set-Location (Join-Path $PSScriptRoot '..')
Remove-Item assets/ui/*.png -ErrorAction SilentlyContinue
& "$env:ProgramFiles\MaterialCraft\materialcraft-cli.exe" batch assets/ui/recipe.json | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'MaterialCraft stopped: run the batch by hand to read the error.' }
Get-ChildItem assets/ui/*.png | Select-Object Name, Length
