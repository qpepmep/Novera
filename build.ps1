# Сборка dist\Tishora.exe (Windows 10/11 x64, нативное приложение на Rust)
# Использование:  .\build.ps1   (или  .\build.ps1 -SkipBuild — только скопировать готовый exe)
param(
    [switch]$SkipBuild
)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User')

if (-not $SkipBuild) {
    cargo build --release --manifest-path (Join-Path $PSScriptRoot 'rust\Cargo.toml')
    if ($LASTEXITCODE -ne 0) { throw 'cargo build завершился с ошибкой' }
}

$src = Join-Path $PSScriptRoot 'rust\target\release\Tishora.exe'
if (-not (Test-Path -LiteralPath $src)) { throw "Не найден $src — сначала соберите приложение" }
$dir = Join-Path $PSScriptRoot 'dist'
if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir | Out-Null }
$exe = Join-Path $dir 'Tishora.exe'
Copy-Item -LiteralPath $src -Destination $exe -Force
$mb = [math]::Round((Get-Item -LiteralPath $exe).Length / 1MB, 2)
Write-Host "Готово: $exe ($mb MB)"
