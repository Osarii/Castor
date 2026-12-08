#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
bun scripts/banco/entorno.ts >&2
salida=$(mktemp)
trap 'rm -f "$salida"' EXIT
if ! cargo test --manifest-path fiber-rs/Cargo.toml --offline --lib banco_caidas::recuperar_cinco_momentos -- --ignored --exact --nocapture >"$salida" 2>&1; then
  cat "$salida" >&2
  exit 1
fi
sed -n 's/^BANCO_CAIDA //p' "$salida"
