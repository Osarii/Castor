#!/bin/bash
# Un run completo de ORCHESTOR con el MCP de Castor disponible para los implementadores, medido.
#
#   bin/run-con-castor.sh          verifica todo y lanza la misión (manifiesto 006: codex + antigravity)
#   bin/run-con-castor.sh --seco   verifica y arma el circuito sin la PC y sin lanzar la misión (ningún proveedor se invoca)
#   bin/run-con-castor.sh --sin-castor   la misma misión sin el MCP de Castor (la línea base de la comparación; no usa la PC)
#   (--seco y --sin-castor se combinan)
#
# En los dos modos se apaga castor-supabase en agy mientras dura el run, para que la única diferencia sea el MCP castor.
#
# Checklist que hace antes de lanzar (si algo falla, se detiene sin tocar nada):
#   1. PC accesible: Ollama responde y tiene bge-m3.
#   2. Buscador de Castor: /health con semántico (bge-m3) y reranker disponibles; si no corre, lo arranca.
#   3. castor-mcp compilado (lo recompila si main.go es más nuevo) y responde por stdio.
#   4. CODEX_HOME aislado, manifiesto, agy y el puerto de la API libres.
#   5. Registra castor en agy (respaldo de mcp_config.json, se restaura al salir) y arranca la API con ORCHESTOR_CASTOR_MCP=1.
#   6. Lanza la misión, espera la evidencia y resume la bitácora (llamadas.jsonl).
set -euo pipefail

SECO=0; SIN=0
for a in "$@"; do case "$a" in --seco) SECO=1;; --sin-castor) SIN=1;; *) echo "opción desconocida: $a" >&2; exit 2;; esac; done
AQUI="$(cd "$(dirname "$0")/.." && pwd)"                      # .../orchestor
PC="${CASTOR_PC:-192.168.1.145}"
OLLAMA="${CASTOR_OLLAMA:-http://$PC:11434}"
RERANKER="${CASTOR_RERANKER:-http://$PC:11435/v1/rerank}"
BUSCADOR="${CASTOR_BUSCADOR:-http://127.0.0.1:8080}"
BUSCADOR_DIR="${CASTOR_BUSCADOR_DIR:-$HOME/castor-buscador}"
MCP_SRC="${CASTOR_MCP_SRC:-/Users/osariii/Documents/ORCHESTOR_F7_MCP/mcp}"
MCP_BIN="$MCP_SRC/castor-mcp"
PORT="${ORCHESTOR_API_PORT:-4327}"
API="http://127.0.0.1:$PORT"
MANIFEST="${ORCHESTOR_MISSION_MANIFEST:-$AQUI/../evidence-mvp-real/E2E_MANIFEST_006.json}"
CODEX_HOME_RUN="${ORCHESTOR_MISSION_CODEX_HOME:-$HOME/Library/Application Support/ORCHESTOR/mvp-real-001/codex-home}"
EVIDENCIA="$AQUI/../evidence"
AGY="$HOME/.local/bin/agy"
AGY_MCP="$HOME/.gemini/config/mcp_config.json"
ESPERA_MIN="${CASTOR_ESPERA_MIN:-90}"
SUFIJO=""; [ $SIN = 1 ] && SUFIJO="-sin-castor"; [ $SECO = 1 ] && SUFIJO="$SUFIJO-seco"   # sin $(… && …): con set -e, un falso mata el script
RUN_DIR="$HOME/Library/Application Support/ORCHESTOR/castor-runs/$(date +%Y%m%d-%H%M%S)$SUFIJO"
mkdir -p "$RUN_DIR"

ok()   { echo "  ✔ $*"; }
mal()  { echo "  ✘ $*" >&2; }
para() { mal "$*"; echo "Run detenido. Carpeta: $RUN_DIR" >&2; exit 1; }
# En seco, lo que depende de la PC solo avisa.
pc()   { if [ $SECO = 1 ]; then mal "$* (seguimos: corrida en seco)"; else para "$*"; fi; }
json() { python3 -I -c "import json,sys; d=json.load(sys.stdin); print(eval(sys.argv[1], {}, {'d': d}))" "$1"; }

PIDS=(); AGY_RESPALDO=""
limpiar() {
  for p in "${PIDS[@]:-}"; do [ -n "$p" ] && kill "$p" 2>/dev/null || true; done
  if [ -n "$AGY_RESPALDO" ]; then cp "$AGY_RESPALDO" "$AGY_MCP" && echo "mcp_config.json de agy restaurado."; fi
}
trap limpiar EXIT

echo "Carpeta del run: $RUN_DIR ($([ $SIN = 1 ] && echo 'SIN Castor' || echo 'con Castor'))"
if [ $SIN = 0 ]; then
echo "1. PC ($OLLAMA)"
if modelos=$(curl -sf -m 4 "$OLLAMA/api/tags"); then
  echo "$modelos" | grep -q '"bge-m3' && ok "Ollama responde y tiene bge-m3" || pc "Ollama responde pero no tiene bge-m3"
else pc "la PC no responde en $OLLAMA (¿encendida? ¿firewall?)"; fi

echo "2. Buscador ($BUSCADOR)"
if ! curl -s -m 3 "$BUSCADOR/health" >/dev/null; then
  echo "  … no corre; lo arranco (log en la carpeta del run)"
  ( cd "$BUSCADOR_DIR" && CASTOR_DB="$BUSCADOR_DIR/datos/castor-busqueda.db" CASTOR_OLLAMA="$OLLAMA" CASTOR_RERANKER="$RERANKER" \
      exec ./bin/servidor >"$RUN_DIR/buscador.log" 2>&1 ) & PIDS+=($!)
  for _ in $(seq 1 30); do curl -s -m 2 "$BUSCADOR/health" >/dev/null && break; sleep 1; done
fi
salud=$(curl -s -m 10 "$BUSCADOR/health" || true)
[ -n "$salud" ] || para "el buscador no responde en $BUSCADOR"
echo "$salud" > "$RUN_DIR/health.json"
[ "$(echo "$salud" | json 'd["estado"]')" != "error" ] && ok "buscador: estado $(echo "$salud" | json 'd["estado"]'), base $(echo "$salud" | json 'd["base"]["cobertura"]')" || para "el buscador está en estado error"
[ "$(echo "$salud" | json 'd["ollama"]["disponible"] and d["ollama"]["modelo_descargado"]')" = "True" ] && ok "semántico disponible ($(echo "$salud" | json 'd["base"].get("modelo")'))" || pc "el canal semántico no está disponible"
[ "$(echo "$salud" | json 'bool((d.get("reranker") or {}).get("disponible"))')" = "True" ] && ok "reranker disponible" || pc "el reranker no está disponible"

echo "3. castor-mcp ($MCP_BIN)"
if [ ! -x "$MCP_BIN" ] || [ "$MCP_SRC/main.go" -nt "$MCP_BIN" ]; then (cd "$MCP_SRC" && go build -o castor-mcp .) || para "no compila castor-mcp"; fi
ok "compilado"
# Saludo MCP por stdio + una búsqueda real: tiene que dejar una línea en la bitácora de prueba.
PRUEBA="$RUN_DIR/prueba-mcp"; mkdir -p "$PRUEBA"
node -e '
const { spawn } = require("node:child_process"); const [bin, buscador, dir] = process.argv.slice(1);
const c = spawn(bin, ["-buscador", buscador, "-pendientes", dir + "/pendientes.jsonl", "-log", dir + "/llamadas.jsonl", "-agente", "prueba"]);
const send = m => c.stdin.write(JSON.stringify({ jsonrpc: "2.0", ...m }) + "\n"); let out = "";
c.stdout.on("data", d => { out += d; process.stdout.write(d); if (out.includes("\"id\":1,") && !out.includes("\"id\":2")) { if (!send.done) { send.done = 1; send({ method: "notifications/initialized" }); send({ id: 2, method: "tools/call", params: { name: "buscar_error", arguments: { texto: "Error: Cannot find module express", k: 3 } } }); } } if (out.includes("\"id\":2")) c.kill(); });
send({ id: 1, method: "initialize", params: { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "run-con-castor", version: "1" } } });
setTimeout(() => c.kill(), 30000);' "$MCP_BIN" "$BUSCADOR" "$PRUEBA" > "$PRUEBA/salida.jsonl" 2>&1 || true
[ -s "$PRUEBA/llamadas.jsonl" ] && ok "responde por stdio y registra: $(tail -1 "$PRUEBA/llamadas.jsonl" | json '"%s resultados, %s ms%s" % (d["resultados"], d["latencia_ms"], (", error: " + d["error"]) if d.get("error") else "")')" \
  || para "castor-mcp no dejó la línea en la bitácora (ver $PRUEBA/salida.jsonl)"
else
echo "1–3. Sin Castor: no se usan la PC, el buscador ni castor-mcp"
fi

echo "4. ORCHESTOR"
[ -d "$CODEX_HOME_RUN" ] && ok "CODEX_HOME aislado" || para "falta CODEX_HOME aislado: $CODEX_HOME_RUN"
[ -f "$MANIFEST" ] && ok "manifiesto $(basename "$MANIFEST")" || para "falta el manifiesto $MANIFEST"
[ -x "$AGY" ] && ok "agy" || para "falta agy en $AGY"
command -v codex >/dev/null && ok "codex $(codex --version 2>/dev/null | tail -1)" || para "falta codex en el PATH"
# El supervisor y el auditor son claude: sin sesión iniciada la misión se cae a mitad de camino.
command -v claude >/dev/null || para "falta claude en el PATH"
[ "$(claude auth status 2>/dev/null | json 'd.get("loggedIn")' 2>/dev/null)" = "True" ] && ok "claude con sesión iniciada" || para "claude no tiene sesión iniciada (correr: claude auth login)"
curl -s -m 2 "$API/api/health" >/dev/null && para "ya hay algo escuchando en $API (detené la API anterior)"
ok "puerto $PORT libre"
# Codex recibe castor por -c: confirmo que lo acepta igual que en la misión.
if [ $SIN = 0 ]; then
CODEX_HOME="$CODEX_HOME_RUN" codex mcp list -c "mcp_servers.castor.command=\"$MCP_BIN\"" -c 'mcp_servers.castor.args=[]' 2>&1 | grep -q '^castor' \
  && ok "codex acepta el MCP castor por -c" || para "codex no acepta mcp_servers.castor por -c"
else
CODEX_HOME="$CODEX_HOME_RUN" codex mcp list 2>&1 | grep -qi castor && para "el CODEX_HOME aislado tiene un MCP castor: la línea base no sería limpia"
ok "codex sin ningún MCP castor"
fi

echo "5. Circuito"
cp "$AGY_MCP" "$RUN_DIR/agy-mcp_config.respaldo.json"; AGY_RESPALDO="$RUN_DIR/agy-mcp_config.respaldo.json"
python3 -I -c 'import json,sys; p=sys.argv[1]; d=json.load(open(p)); s=d.get("mcpServers",{})
for k in [k for k in s if "castor" in k.lower()]:
    if isinstance(s[k], dict): s[k]["disabled"]=True
    print("apagado en agy:", k)
json.dump(d, open(p,"w"), indent=2)' "$AGY_MCP" | sed 's/^/  ✔ /'
if [ $SIN = 0 ]; then
"$AGY" mcp add castor -- "$MCP_BIN" -buscador "$BUSCADOR" -pendientes "$RUN_DIR/pendientes.jsonl" -log "$RUN_DIR/llamadas.jsonl" -agente antigravity >/dev/null \
  && ok "castor registrado en agy (se quita al salir)" || para "agy mcp add falló"
fi
cd "$AQUI"
ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1 ORCHESTOR_API_PORT="$PORT" ORCHESTOR_DATA_DIR="$AQUI/.data" \
ORCHESTOR_MISSION_ENABLED=1 ORCHESTOR_MISSION_IMPLEMENTERS=codex,antigravity \
ORCHESTOR_MISSION_CODEX_HOME="$CODEX_HOME_RUN" ORCHESTOR_MISSION_MANIFEST="$MANIFEST" \
ORCHESTOR_AGY_KEYCHAIN_CLI="${ORCHESTOR_AGY_KEYCHAIN_CLI:-1}" \
ORCHESTOR_CASTOR_MCP=$([ $SIN = 1 ] && echo 0 || echo 1) ORCHESTOR_CASTOR_MCP_BIN="$MCP_BIN" ORCHESTOR_CASTOR_BUSCADOR="$BUSCADOR" ORCHESTOR_CASTOR_RUN_DIR="$RUN_DIR" \
  node bin/orchestor-api.mjs >"$RUN_DIR/api.log" 2>&1 & PIDS+=($!)
for _ in $(seq 1 30); do curl -s -m 2 "$API/api/health" >/dev/null && break; sleep 1; done
curl -s -m 2 "$API/api/health" >/dev/null || para "la API no arrancó (ver $RUN_DIR/api.log)"
ok "API arriba en $API"
JAR="$RUN_DIR/cookies.txt"
CSRF=$(curl -s -c "$JAR" -b "$JAR" "$API/api/bootstrap" | json 'd["csrf"]')
listo=$(curl -s -b "$JAR" "$API/api/mission/readiness")
echo "$listo" > "$RUN_DIR/readiness.json"
[ "$(echo "$listo" | json 'd.get("enabled")')" = "True" ] && ok "misión habilitada, preflight: $(echo "$listo" | json 'd.get("preflight", {}).get("status") if isinstance(d.get("preflight"), dict) else d.get("preflight")')" \
  || para "la API no habilitó la misión (ver $RUN_DIR/readiness.json)"

if [ $SECO = 1 ]; then
  echo "Corrida en seco completa: el circuito arma. No se lanzó ninguna misión."
  [ $SIN = 0 ] && node bin/castor-resumen.mjs "$PRUEBA"
  exit 0
fi

echo "6. Misión"
post() { curl -s -b "$JAR" -H "Origin: $API" -H "x-orchestor-csrf: $CSRF" -H 'Content-Type: application/json' -X POST "$API$1" -d "$2"; }
SESION=$(post /api/sessions/open '{}' | json 'd["session"]["id"] if "session" in d else d["id"]')
CUERPO=$(python3 -I -c 'import json,sys; m=json.load(open(sys.argv[1])); print(json.dumps({"text": m["objective"], "project_id": m["project"]["id"], "mode": "mission"}))' "$MANIFEST")
inicio=$(post "/api/sessions/$SESION/runs" "$CUERPO")
echo "$inicio" > "$RUN_DIR/inicio.json"
RUN_ID=$(echo "$inicio" | json 'd.get("run_id", "")')
[ -n "$RUN_ID" ] || para "la misión no arrancó: $inicio"
ok "run $RUN_ID en marcha (Mission Control: $API/workspace). Espero hasta $ESPERA_MIN min la evidencia."
for _ in $(seq 1 $((ESPERA_MIN * 6))); do [ -f "$EVIDENCIA/$RUN_ID.json" ] && break; sleep 10; done
[ -f "$EVIDENCIA/$RUN_ID.json" ] || para "no apareció la evidencia en $ESPERA_MIN min"
sleep 3; cp "$EVIDENCIA/$RUN_ID.json" "$RUN_DIR/evidencia.json"
echo "Resultado: $(json '(d.get("result") or {}).get("mission_status")' < "$RUN_DIR/evidencia.json") — evidencia en $EVIDENCIA/$RUN_ID.json"
if [ $SIN = 0 ]; then
node bin/castor-resumen.mjs "$RUN_DIR" | tee "$RUN_DIR/resumen.txt"
node bin/castor-resumen.mjs "$RUN_DIR" --json > "$RUN_DIR/resumen.json"
fi
