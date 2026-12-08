#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
bun scripts/banco/entorno.ts >&2
salida=$(mktemp)
trap 'rm -f "$salida"' EXIT
for n in ${BANCO_TAMANOS:-5 10 20}; do
  for escenario in ${BANCO_ESCENARIOS:-disjunto solapado mixto}; do
    if ! BANCO_FASES=$n BANCO_ESCENARIO=$escenario cargo test --manifest-path fiber-rs/Cargo.toml --offline --lib banco_escala::medir_escala -- --ignored --exact --nocapture >"$salida" 2>&1; then
      cat "$salida" >&2
      exit 1
    fi
    sed -n 's/^BANCO_ESCALA //p' "$salida"
  done
done
