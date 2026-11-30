# Genera el instalador NSIS con asistente (wizard).
# Uso: pwsh ./scripts/package-installer.ps1

$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)

function Ensure-Command($Name, $Hint) {
    if (-not (Get-Command $Name -ErrorAction SilentlyContinue)) {
        Write-Error "$Name no está en el PATH. $Hint"
    }
}

Ensure-Command "cargo" "Instala Rust: winget install Rustlang.Rustup"

if (-not (Get-Command "cargo-packager" -ErrorAction SilentlyContinue)) {
    Write-Host "Instalando cargo-packager..."
    cargo install cargo-packager --locked
}

$makensis = @(
    "${env:ProgramFiles(x86)}\NSIS\makensis.exe",
    "$env:ProgramFiles\NSIS\makensis.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1

if (-not $makensis) {
    Write-Host "NSIS no encontrado. Intentando instalar con winget..."
    winget install --id NSIS.NSIS -e --accept-package-agreements --accept-source-agreements
}

Write-Host "Empaquetando instalador..."
cargo installer
Write-Host "Listo. Busca el .exe en dist\"
