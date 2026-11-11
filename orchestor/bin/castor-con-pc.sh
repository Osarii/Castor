#!/usr/bin/env bash
set -euo pipefail

BASE_DIR="$(cd "$(dirname "$0")/.." && pwd)"
URL="$(cd "$BASE_DIR" && cargo run --quiet -p fiber --bin castor-ollama-url)"
if [[ -z "$URL" ]]; then
  echo 'No hay una URL de Ollama válida en el entorno ni en config.json.' >&2
  exit 1
fi

export CASTOR_OLLAMA="$URL"
exec "${CASTOR_BIN:-castor-servidor}" "$@"
