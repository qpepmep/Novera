# Сборка dist\Tishora.exe (Windows 10/11 x64, Python 3.10+)
# Использование:  .\build.ps1   (или  .\build.ps1 -SkipInstall )
param(
    [switch]$SkipInstall
)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot

if (-not $SkipInstall) {
    python -m pip install -r requirements-build.txt
    if ($LASTEXITCODE -ne 0) { throw 'Не удалось установить зависимости' }
}

python -m PyInstaller Tishora.spec --noconfirm --clean
if ($LASTEXITCODE -ne 0) { throw 'PyInstaller завершился с ошибкой' }

$exe = Join-Path $PSScriptRoot 'dist\Tishora.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "Не найден $exe" }
$mb = [math]::Round((Get-Item -LiteralPath $exe).Length / 1MB, 2)
Write-Host "Готово: $exe ($mb MB)"
