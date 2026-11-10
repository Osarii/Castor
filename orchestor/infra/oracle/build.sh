#!/usr/bin/env bash
# ==============================================================================
# Weir · Script de compilación y empaquetado para Linux ARM64 (Oracle Cloud)
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ORCHESTOR_DIR="$(cd "${SCRIPT_DIR}/../.." && pwd)"
OUTPUT_DIR="${ORCHESTOR_DIR}/target/oracle-release"

echo "================================================================="
echo "  Weir · Compilación para Linux ARM64 (Oracle Cloud Always Free)"
echo "================================================================="
echo "Directorio base: ${ORCHESTOR_DIR}"
echo "Destino artefactos: ${OUTPUT_DIR}"
echo ""

# Decisión de compilación:
# Se compila de forma nativa directamente en la máquina virtual ARM de Oracle Cloud
# (Ampere A1: 4 núcleos OCPU, 24 GB de memoria RAM, Ubuntu aarch64).
# Ventajas:
#   - Sin problemas de bibliotecas de enlace cruzado ni CGO (Castor usa SQLite FTS5).
#   - Tiempos de compilación de ~2 minutos aprovechando los 4 núcleos ARM y 24 GB RAM.
#   - Misma arquitectura que el entorno de ejecución objetivo (aarch64-unknown-linux-gnu).

mkdir -p "${OUTPUT_DIR}"

# 1. Comprobación y preparación de herramientas
echo "[1/4] Verificando herramientas de compilación..."
if ! command -v cargo >/dev/null 2>&1; then
  echo "Instalando Rust (rustup)..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
  # shellcheck source=/dev/null
  source "${HOME}/.cargo/env"
fi

if ! command -v go >/dev/null 2>&1; then
  echo "Aviso: 'go' no está instalado en el PATH. Si se compila Castor desde código, instale Go con: sudo apt install -y golang-go"
fi

if ! command -v bun >/dev/null 2>&1; then
  if [ -x "${HOME}/.bun/bin/bun" ]; then
    export PATH="${HOME}/.bun/bin:${PATH}"
  else
    echo "Instalando Bun..."
    curl -fsSL https://bun.sh/install | bash
    export PATH="${HOME}/.bun/bin:${PATH}"
  fi
fi

echo "Rust: $(cargo --version 2>/dev/null || echo 'no disponible')"
echo "Go:   $(go version 2>/dev/null || echo 'no disponible')"
echo "Bun:  $(bun --version 2>/dev/null || echo 'no disponible')"
echo ""

# 2. Compilación de Fiber y Weir Server (Rust)
echo "[2/4] Compilando motor Fiber y servidor HTTP (Rust release)..."
cd "${ORCHESTOR_DIR}"
cargo build --release --bin weir-server --bin fiber
cp "${ORCHESTOR_DIR}/target/release/weir-server" "${OUTPUT_DIR}/weir-server"
cp "${ORCHESTOR_DIR}/target/release/fiber" "${OUTPUT_DIR}/fiber"
chmod +x "${OUTPUT_DIR}/weir-server" "${OUTPUT_DIR}/fiber"
echo "  -> Generado: ${OUTPUT_DIR}/weir-server"
echo "  -> Generado: ${OUTPUT_DIR}/fiber"
echo ""

# 3. Compilación o localización de Castor (Go)
echo "[3/4] Preparando binario de Castor (Go)..."
CASTOR_BIN=""
if [ -x "${HOME}/castor-buscador/bin/servidor" ]; then
  CASTOR_BIN="${HOME}/castor-buscador/bin/servidor"
elif [ -d "${ORCHESTOR_DIR}/buscador" ] && command -v go >/dev/null 2>&1; then
  echo "Compilando Castor desde ${ORCHESTOR_DIR}/buscador..."
  (cd "${ORCHESTOR_DIR}/buscador" && CGO_ENABLED=1 go build -tags sqlite_fts5 -trimpath -o "${OUTPUT_DIR}/castor-servidor" ./cmd/servidor)
  CASTOR_BIN="${OUTPUT_DIR}/castor-servidor"
elif [ -d "${HOME}/Documents/ORCHESTOR_BUSCADOR_INT/buscador" ] && command -v go >/dev/null 2>&1; then
  echo "Compilando Castor desde ${HOME}/Documents/ORCHESTOR_BUSCADOR_INT/buscador..."
  (cd "${HOME}/Documents/ORCHESTOR_BUSCADOR_INT/buscador" && CGO_ENABLED=1 go build -tags sqlite_fts5 -trimpath -o "${OUTPUT_DIR}/castor-servidor" ./cmd/servidor)
  CASTOR_BIN="${OUTPUT_DIR}/castor-servidor"
fi

if [ -n "${CASTOR_BIN}" ] && [ -f "${CASTOR_BIN}" ]; then
  if [ "${CASTOR_BIN}" != "${OUTPUT_DIR}/castor-servidor" ]; then
    cp "${CASTOR_BIN}" "${OUTPUT_DIR}/castor-servidor"
  fi
  chmod +x "${OUTPUT_DIR}/castor-servidor"
  echo "  -> Generado: ${OUTPUT_DIR}/castor-servidor"
else
  echo "Aviso: No se encontró código o binario de Castor. Puede copiar el binario precompilado 'servidor' a ${OUTPUT_DIR}/castor-servidor manualmente."
fi
echo ""

# 4. Compilación de la interfaz de usuario web (Svelte + Bun)
echo "[4/4] Compilando interfaz web (desktop/ui)..."
if [ -d "${ORCHESTOR_DIR}/desktop/ui" ]; then
  cd "${ORCHESTOR_DIR}/desktop/ui"
  if command -v bun >/dev/null 2>&1; then
    bun install || true
    bun run build || true
  fi
  if [ -d "${ORCHESTOR_DIR}/desktop/ui/dist" ]; then
    rm -rf "${OUTPUT_DIR}/dist"
    cp -r "${ORCHESTOR_DIR}/desktop/ui/dist" "${OUTPUT_DIR}/dist"
    echo "  -> Copiado: ${OUTPUT_DIR}/dist"
  else
    echo "Aviso: No se encontró desktop/ui/dist compilado. Si la rama de UI se compila por separado, copie el directorio dist/ a ${OUTPUT_DIR}/dist antes de desplegar."
  fi
fi

echo ""
echo "================================================================="
echo "  Compilación finalizada exitosamente."
echo "  Artefactos disponibles en: ${OUTPUT_DIR}"
ls -la "${OUTPUT_DIR}"
echo "================================================================="
