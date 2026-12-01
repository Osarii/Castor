#!/usr/bin/env bash
# Sección 6, sin descargas ni instalaciones en esta entrega nocturna.
set -uo pipefail
cd "$(dirname "$0")/../prototipo" || exit 1
fallos=0
comprobar() {
    printf '\nComprobando: %s\n' "$*"
    if "$@"; then
        printf 'Correcto\n'
    else
        fallos=$((fallos + 1))
        printf 'Falló: %s\n' "$*" >&2
    fi
}
# El encargo prohíbe instalar: comprobar el lockfile y la caché sin mutarlos.
comprobar bun install --frozen-lockfile --offline --ignore-scripts --dry-run
comprobar bun test src
comprobar bun run check
comprobar bun run build
comprobar cargo test --offline --manifest-path fiber-rs/Cargo.toml
comprobar cargo test --offline --manifest-path src-tauri/Cargo.toml
printf '\nComprobaciones fallidas: %s\n' "$fallos"
test "$fallos" -eq 0
