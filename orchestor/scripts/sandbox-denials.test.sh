#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DENIALS_SCRIPT="${SCRIPT_DIR}/sandbox-denials.sh"

if [[ ! -x "$DENIALS_SCRIPT" ]]; then
  echo "Error: no se encontró ejecutable $DENIALS_SCRIPT" >&2
  exit 1
fi

FIXTURE="/tmp/sandbox-denials-test-fixture-$$.log"
trap 'rm -f "$FIXTURE"' EXIT

cat << 'FIXTURE_EOF' > "$FIXTURE"
2026-10-21 08:18:30.091 E kernel[0:164ed96] (Sandbox) Sandbox: codex(72640) deny(1) network-outbound
2026-10-21 08:18:30.296 E kernel[0:164ed92] (Sandbox) 1 duplicate report for Sandbox: codex(72640) deny(1) network-outbound
2026-10-21 08:18:31.000 E kernel[0:164ed8c] (Sandbox) Sandbox: codex(72640) deny(1) file-write-data /private/var/folders/z6/abc/C/mds/mds.lock
2026-10-21 09:20:00.000 E kernel[0:1] (Sandbox) Sandbox: agy-fa85a90abded17bc(1234) deny(1) file-read-metadata /Users/osariii/.claude/skills/media-use
2026-10-21 09:20:01.000 E kernel[0:1] (Sandbox) 9 duplicate reports for Sandbox: git(55) deny(1) file-write-data /dev/dtracehelper
FIXTURE_EOF

echo "=== Ejecutando pruebas de sandbox-denials.sh ==="

# 1. Agrupación y conteo (incluyendo duplicate reports)
echo -n "Test 1: agrupa y cuenta bien (incluyendo duplicate reports)... "
OUT_ALL="$("$DENIALS_SCRIPT" --from-file "$FIXTURE")"

# git debe tener 9 repeticiones
echo "$OUT_ALL" | grep -E '^9 +git +file-write-data +/dev/dtracehelper' > /dev/null || {
  echo "FALLÓ: no se encontró git con 9 repeticiones" >&2
  echo "$OUT_ALL" >&2
  exit 1
}

# codex network-outbound debe tener 2 repeticiones (1 original + 1 duplicate report)
echo "$OUT_ALL" | grep -E '^2 +codex +network-outbound' > /dev/null || {
  echo "FALLÓ: no se encontró codex network-outbound con 2 repeticiones" >&2
  echo "$OUT_ALL" >&2
  exit 1
}

# codex file-write-data debe tener 1 repetición
echo "$OUT_ALL" | grep -E '^1 +codex +file-write-data +<var-folders>' > /dev/null || {
  echo "FALLÓ: no se encontró codex file-write-data con 1 repetición" >&2
  echo "$OUT_ALL" >&2
  exit 1
}

# agy debe tener 1 repetición
echo "$OUT_ALL" | grep -E '^1 +agy-fa85a90abded17bc +file-read-metadata +~/\.claude/skills/media-use' > /dev/null || {
  echo "FALLÓ: no se encontró agy con 1 repetición y ruta anonimizada" >&2
  echo "$OUT_ALL" >&2
  exit 1
}
echo "OK"

# 2. Filtrado por proceso
echo -n "Test 2: filtra por proceso (--process codex)... "
OUT_CODEX="$("$DENIALS_SCRIPT" --from-file "$FIXTURE" --process codex)"

echo "$OUT_CODEX" | grep -E '^2 +codex +network-outbound' > /dev/null || {
  echo "FALLÓ: falta codex network-outbound en salida filtrada" >&2
  exit 1
}
echo "$OUT_CODEX" | grep -E '^1 +codex +file-write-data +<var-folders>' > /dev/null || {
  echo "FALLÓ: falta codex file-write-data en salida filtrada" >&2
  exit 1
}
if echo "$OUT_CODEX" | grep -E '(git|agy-)' > /dev/null; then
  echo "FALLÓ: el filtro por proceso incluyó procesos ajenos a codex" >&2
  echo "$OUT_CODEX" >&2
  exit 1
fi
echo "OK"

# 3. Anonimización de rutas de usuario y carpetas temporales
echo -n "Test 3: anonimiza rutas de usuario y carpetas temporales... "
if echo "$OUT_ALL" | grep -F "/Users/osariii" > /dev/null; then
  echo "FALLÓ: la salida contiene /Users/osariii sin anonimizar" >&2
  exit 1
fi
if echo "$OUT_ALL" | grep -F "/private/var/folders" > /dev/null; then
  echo "FALLÓ: la salida contiene /private/var/folders sin anonimizar" >&2
  exit 1
fi
echo "$OUT_ALL" | grep -F "~/.claude/skills/media-use" > /dev/null || {
  echo "FALLÓ: no se encontró la ruta sustituida por ~" >&2
  exit 1
}
echo "$OUT_ALL" | grep -F "<var-folders>" > /dev/null || {
  echo "FALLÓ: no se encontró <var-folders>" >&2
  exit 1
}
echo "OK"

# 4. Validación de argumentos (sale con código 2 y muestra ayuda)
echo -n "Test 4: sale con código 2 y muestra ayuda sin argumentos... "
set +e
ERR_NO_ARGS="$("$DENIALS_SCRIPT" 2>&1)"
CODE_NO_ARGS=$?
set -e

if [[ $CODE_NO_ARGS -ne 2 ]]; then
  echo "FALLÓ: código de salida esperado 2, obtenido $CODE_NO_ARGS" >&2
  exit 1
fi
echo "$ERR_NO_ARGS" | grep -Fi "Uso:" > /dev/null || {
  echo "FALLÓ: no mostró mensaje de uso al llamarse sin argumentos" >&2
  exit 1
}

# También verificar fechas inválidas
set +e
ERR_BAD_DATE="$("$DENIALS_SCRIPT" --start "fecha-invalida" --end "2026-10-21 08:18:58" 2>&1)"
CODE_BAD_DATE=$?
set -e

if [[ $CODE_BAD_DATE -ne 2 ]]; then
  echo "FALLÓ: código esperado 2 para fechas inválidas, obtenido $CODE_BAD_DATE" >&2
  exit 1
fi
echo "$ERR_BAD_DATE" | grep -Fi "Uso:" > /dev/null || {
  echo "FALLÓ: no mostró mensaje de uso con fecha inválida" >&2
  exit 1
}
echo "OK"

echo "=== Todas las pruebas de sandbox-denials pasaron exitosamente (4/4) ==="
