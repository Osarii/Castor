#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"
PUERTO="${1:-5300}"

echo "Sirviendo Castor (PWA empresario) en http://localhost:${PUERTO}"
echo "Pulsa Ctrl+C para detener."
exec python3 -m http.server "${PUERTO}" --bind 127.0.0.1
