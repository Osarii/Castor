#!/bin/zsh
# Arranca Fiber (solo loopback, sin código de operador) y el puente Quimera. Ctrl+C detiene ambos.
# No activa ORCHESTOR_AGY_KEYCHAIN_CLI: eso se agrega a mano solo en una corrida autorizada.
FIBER="$HOME/Documents/ORCHESTOR_MVP_REAL_001/orchestor"
AQUI="${0:A:h}/.."
cd "$FIBER" || exit 1
ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1 ORCHESTOR_API_PORT=4327 ORCHESTOR_DATA_DIR="$PWD/.data" \
ORCHESTOR_MISSION_ENABLED=1 ORCHESTOR_MISSION_IMPLEMENTERS=codex,antigravity \
ORCHESTOR_MISSION_CODEX_HOME="$HOME/Library/Application Support/ORCHESTOR/mvp-real-001/codex-home" \
ORCHESTOR_MISSION_MANIFEST="$PWD/../evidence-mvp-real/E2E_MANIFEST_006.json" \
node bin/orchestor-api.mjs &
FIBER_PID=$!
trap 'kill $FIBER_PID 2>/dev/null' EXIT INT TERM
for i in {1..20}; do curl -s -m 1 http://127.0.0.1:4327/api/health >/dev/null && break; sleep 1; done
cd "$AQUI" && bun run puente
