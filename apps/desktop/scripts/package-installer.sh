#!/usr/bin/env bash
# Genera el instalador NSIS con asistente (wizard).
# Uso: ./scripts/package-installer.sh
set -euo pipefail
cd "$(dirname "$0")/.."

export PATH="${HOME}/.cargo/bin:${PATH}"

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo no está en el PATH. Instala Rust (winget install Rustlang.Rustup)." >&2
  exit 1
fi

if ! command -v cargo-packager >/dev/null 2>&1; then
  echo "Instalando cargo-packager..."
  cargo install cargo-packager --locked
fi

if [[ ! -f "/c/Program Files (x86)/NSIS/makensis.exe" && ! -f "/c/Program Files/NSIS/makensis.exe" ]]; then
  echo "NSIS no encontrado. Intentando instalar con winget..."
  winget install --id NSIS.NSIS -e --accept-package-agreements --accept-source-agreements
fi

echo "Empaquetando instalador..."
cargo installer
echo "Listo. Busca el .exe en dist/"
