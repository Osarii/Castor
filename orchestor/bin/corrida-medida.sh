#!/bin/bash
# Una corrida medida del diseño nuevo: Fiber consulta a Castor cuando fallan las pruebas; los agentes no tienen MCP de Castor.
# Basado en bin/run-con-castor.sh. Modo experimento: el motor replica el candidato que ya pasó en la misión 006
# (commit 7a4fe1b, run 79e410c6), aplica una mutación de experiments/mutaciones-006/ y corre el ciclo real de reparación.
#
#   bin/corrida-medida.sh <mutación> --con-castor    Fiber -> Castor encendido (ORCHESTOR_FIBER_CASTOR=1)
#   bin/corrida-medida.sh <mutación> --sin-castor    la misma corrida sin Castor (línea base)
#   agregar --seco: verifica y arma el circuito sin lanzar la misión (ningún proveedor se invoca)
#
# Siempre de a una: un candado impide dos corridas a la vez. En los dos modos se apagan los MCP de Castor en agy
# mientras dura la corrida y ORCHESTOR_CASTOR_MCP queda en 0, para que la única diferencia sea Fiber -> Castor.
set -euo pipefail

MUT=""; MODO=""; SECO=0
for a in "$@"; do case "$a" in --con-castor) MODO=con;; --sin-castor) MODO=sin;; --seco) SECO=1;; -*) echo "opción desconocida: $a" >&2; exit 2;; *) MUT="$a";; esac; done
[ -n "$MUT" ] && [ -n "$MODO" ] || { echo "uso: $0 <mutación> --con-castor|--sin-castor [--seco]" >&2; exit 2; }
AQUI="$(cd "$(dirname "$0")/.." && pwd)"                      # .../orchestor
PC="${CASTOR_PC:-192.168.1.145}"
RERANKER="${CASTOR_RERANKER:-http://$PC:11435/v1/rerank}"
BUSCADOR="${CASTOR_BUSCADOR:-http://127.0.0.1:8080}"
PORT="${ORCHESTOR_API_PORT:-4327}"
API="http://127.0.0.1:$PORT"
MANIFEST="${ORCHESTOR_MISSION_MANIFEST:-$AQUI/../evidence-mvp-real/E2E_MANIFEST_006.json}"
REPLAY="${ORCHESTOR_EXPERIMENT_REPLAY:-7a4fe1b3bdc968f9ee61c372677f1b4026081483}"
MUTACION="$AQUI/experiments/mutaciones-006/$MUT.json"
CODEX_HOME_RUN="${ORCHESTOR_MISSION_CODEX_HOME:-$HOME/Library/Application Support/ORCHESTOR/mvp-real-001/codex-home}"
EVIDENCIA="$AQUI/../evidence"
AGY="$HOME/.local/bin/agy"
AGY_MCP="$HOME/.gemini/config/mcp_config.json"
ESPERA_MIN="${CASTOR_ESPERA_MIN:-40}"
BASE_DIR="$HOME/Library/Application Support/ORCHESTOR/corridas-medidas"
RUN_DIR="$BASE_DIR/$(date +%Y%m%d-%H%M%S)-$MUT-$MODO-castor$([ $SECO = 1 ] && echo -seco || true)"
CANDADO="$BASE_DIR/.candado"
mkdir -p "$BASE_DIR"

ok()   { echo "  ✔ $*"; }
mal()  { echo "  ✘ $*" >&2; }
para() { mal "$*"; echo "Corrida detenida. Carpeta: $RUN_DIR" >&2; exit 1; }
json() { python3 -I -c "import json,sys; d=json.load(sys.stdin); print(eval(sys.argv[1], {}, {'d': d}))" "$1"; }

mkdir "$CANDADO" 2>/dev/null || { echo "Ya hay una corrida medida en marcha ($CANDADO). Van de a una." >&2; exit 1; }
mkdir -p "$RUN_DIR"
PIDS=(); AGY_RESPALDO=""
limpiar() {
  for p in "${PIDS[@]:-}"; do [ -n "$p" ] && kill "$p" 2>/dev/null || true; done
  if [ -n "$AGY_RESPALDO" ]; then cp "$AGY_RESPALDO" "$AGY_MCP" && echo "mcp_config.json de agy restaurado."; fi
  rmdir "$CANDADO" 2>/dev/null || true
}
trap limpiar EXIT

echo "Corrida: $MUT, $([ $MODO = con ] && echo 'CON' || echo 'SIN') Castor. Carpeta: $RUN_DIR"
echo "1. Mutación"
[ -f "$MUTACION" ] && ok "$(basename "$MUTACION") ($(python3 -I -c 'import json,sys; m=json.load(open(sys.argv[1])); print(m["file"], "·", m["expect"])' "$MUTACION"))" || para "no existe la mutación $MUTACION"
cp "$MUTACION" "$RUN_DIR/mutacion.json"

echo "2. Castor"
if [ $MODO = con ]; then
  salud=$(curl -s -m 10 "$BUSCADOR/health" || true)
  [ -n "$salud" ] || para "el buscador no responde en $BUSCADOR (arrancalo: ver ~/castor-buscador/README.md)"
  echo "$salud" > "$RUN_DIR/health.json"
  [ "$(echo "$salud" | json 'd["estado"]')" = "ok" ] && ok "buscador ok, base $(echo "$salud" | json 'd["base"]["cobertura"]')" || para "el buscador no está en estado ok"
  [ "$(echo "$salud" | json 'bool((d.get("reranker") or {}).get("disponible"))')" = "True" ] && ok "reranker disponible en el buscador" || para "el reranker no está disponible"
  curl -sf -m 10 -X POST "$RERANKER" -H 'content-type: application/json' -d '{"query":"x","documents":["x"]}' >/dev/null && ok "reranker responde a Fiber ($RERANKER)" || para "el reranker no responde en $RERANKER"
else
  ok "sin Castor: Fiber no consulta (ORCHESTOR_FIBER_CASTOR sin definir)"
fi

echo "3. ORCHESTOR"
[ -d "$CODEX_HOME_RUN" ] && ok "CODEX_HOME aislado" || para "falta CODEX_HOME aislado: $CODEX_HOME_RUN"
CODEX_HOME="$CODEX_HOME_RUN" codex mcp list 2>&1 | grep -qi castor && para "el CODEX_HOME aislado tiene un MCP castor: los agentes no deben tener Castor"
ok "codex sin MCP castor"
[ -f "$MANIFEST" ] && ok "manifiesto $(basename "$MANIFEST")" || para "falta el manifiesto $MANIFEST"
[ -x "$AGY" ] && ok "agy" || para "falta agy en $AGY"
command -v codex >/dev/null && ok "codex $(codex --version 2>/dev/null | tail -1)" || para "falta codex en el PATH"
command -v claude >/dev/null || para "falta claude en el PATH"
[ "$(claude auth status 2>/dev/null | json 'd.get("loggedIn")' 2>/dev/null)" = "True" ] && ok "claude con sesión iniciada" || para "claude no tiene sesión iniciada (correr: claude auth login)"
curl -s -m 2 "$API/api/health" >/dev/null && para "ya hay algo escuchando en $API (detené la API anterior)"
ok "puerto $PORT libre"
(cd "$AQUI" && node bin/mutaciones-check.mjs --json > "$RUN_DIR/mutaciones-check.json") && ok "mutaciones verificadas sobre ${REPLAY:0:7} sin proveedores" || para "mutaciones-check falló (ver $RUN_DIR/mutaciones-check.json)"

echo "4. Circuito"
cp "$AGY_MCP" "$RUN_DIR/agy-mcp_config.respaldo.json"; AGY_RESPALDO="$RUN_DIR/agy-mcp_config.respaldo.json"
python3 -I -c 'import json,sys; p=sys.argv[1]; d=json.load(open(p)); s=d.get("mcpServers",{})
for k in [k for k in s if "castor" in k.lower()]:
    if isinstance(s[k], dict): s[k]["disabled"]=True
    print("apagado en agy:", k)
json.dump(d, open(p,"w"), indent=2)' "$AGY_MCP" | sed 's/^/  ✔ /'
cd "$AQUI"
FIBER=(); [ $MODO = con ] && FIBER=(ORCHESTOR_FIBER_CASTOR=1 ORCHESTOR_FIBER_CASTOR_URL="$BUSCADOR" ORCHESTOR_FIBER_CASTOR_RERANKER="$RERANKER")
env -u ORCHESTOR_FIBER_CASTOR -u CASTOR_RERANKER ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1 ORCHESTOR_API_PORT="$PORT" ORCHESTOR_DATA_DIR="$AQUI/.data" \
  ORCHESTOR_MISSION_ENABLED=1 ORCHESTOR_MISSION_IMPLEMENTERS=codex,antigravity \
  ORCHESTOR_MISSION_CODEX_HOME="$CODEX_HOME_RUN" ORCHESTOR_MISSION_MANIFEST="$MANIFEST" \
  ORCHESTOR_AGY_KEYCHAIN_CLI="${ORCHESTOR_AGY_KEYCHAIN_CLI:-1}" ORCHESTOR_CASTOR_MCP=0 \
  ORCHESTOR_EXPERIMENT_REPLAY="$REPLAY" ORCHESTOR_EXPERIMENT_MUTATION="$MUTACION" ${FIBER[@]+"${FIBER[@]}"} \
  node bin/orchestor-api.mjs >"$RUN_DIR/api.log" 2>&1 & PIDS+=($!)
for _ in $(seq 1 30); do curl -s -m 2 "$API/api/health" >/dev/null && break; sleep 1; done
curl -s -m 2 "$API/api/health" >/dev/null || para "la API no arrancó (ver $RUN_DIR/api.log)"
ok "API arriba en $API"
JAR="$RUN_DIR/cookies.txt"
CSRF=$(curl -s -c "$JAR" -b "$JAR" "$API/api/bootstrap" | json 'd["csrf"]')
listo=$(curl -s -b "$JAR" "$API/api/mission/readiness")
echo "$listo" > "$RUN_DIR/readiness.json"
[ "$(echo "$listo" | json 'd.get("enabled")')" = "True" ] && ok "misión habilitada" || para "la API no habilitó la misión (ver $RUN_DIR/readiness.json)"

if [ $SECO = 1 ]; then echo "Corrida en seco completa: el circuito arma. No se lanzó ninguna misión."; exit 0; fi

echo "5. Misión"
post() { curl -s -b "$JAR" -H "Origin: $API" -H "x-orchestor-csrf: $CSRF" -H 'Content-Type: application/json' -X POST "$API$1" -d "$2"; }
SESION=$(post /api/sessions/open '{}' | json 'd["session"]["id"] if "session" in d else d["id"]')
CUERPO=$(python3 -I -c 'import json,sys; m=json.load(open(sys.argv[1])); print(json.dumps({"text": m["objective"], "project_id": m["project"]["id"], "mode": "mission"}))' "$MANIFEST")
inicio=$(post "/api/sessions/$SESION/runs" "$CUERPO")
echo "$inicio" > "$RUN_DIR/inicio.json"
RUN_ID=$(echo "$inicio" | json 'd.get("run_id", "")')
[ -n "$RUN_ID" ] || para "la misión no arrancó: $inicio"
ok "run $RUN_ID en marcha. Espero hasta $ESPERA_MIN min la evidencia."
for _ in $(seq 1 $((ESPERA_MIN * 6))); do [ -f "$EVIDENCIA/$RUN_ID.json" ] && break; sleep 10; done
[ -f "$EVIDENCIA/$RUN_ID.json" ] || para "no apareció la evidencia en $ESPERA_MIN min"
sleep 3; cp "$EVIDENCIA/$RUN_ID.json" "$RUN_DIR/evidencia.json"
node bin/resumen-corrida.mjs "$RUN_DIR/evidencia.json" | tee "$RUN_DIR/resumen.md"
node bin/resumen-corrida.mjs --json "$RUN_DIR/evidencia.json" > "$RUN_DIR/resumen.json"
echo "$RUN_DIR/resumen.json" >> "$BASE_DIR/corridas.txt"
