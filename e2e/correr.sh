#!/usr/bin/env bash
set -euo pipefail

raiz=$(cd "$(dirname "$0")/.." && pwd)
buscador=${BUSCADOR:-$HOME/Documents/castor-fases/f2-api/buscador}
bot=${BOT:-$HOME/Documents/ORCHESTOR_COLA/f3-bot}
temporal=$(mktemp -d)
servidor_pid=
limpiar() {
  if [[ -n "$servidor_pid" ]]; then
    kill "$servidor_pid" 2>/dev/null || true
    wait "$servidor_pid" 2>/dev/null || true
  fi
  rm -rf "$temporal"
}
trap limpiar EXIT

echo 'Compilando servidor y castor-cuentas…'
(cd "$buscador" && GOPROXY=off GOSUMDB=off go build -tags sqlite_fts5 -o "$temporal/servidor" ./cmd/servidor && GOPROXY=off GOSUMDB=off go build -tags sqlite_fts5 -o "$temporal/castor-cuentas" ./cmd/castor-cuentas)

python3 - "$buscador/internal/db/db.go" "$temporal/busqueda.db" <<'PY'
import pathlib, re, sqlite3, sys
fuente = pathlib.Path(sys.argv[1]).read_text()
esquema = fuente.split('const schema = `', 1)[1].split('`', 1)[0]
# La búsqueda semántica está desactivada: sqlite-vec no hace falta en esta base vacía.
esquema = re.sub(r'CREATE VIRTUAL TABLE casos_vec\w* USING vec0\([^;]+;\n', '', esquema)
with sqlite3.connect(sys.argv[2]) as db:
    db.executescript(esquema)
PY

"$temporal/castor-cuentas" --db "$temporal/cuentas.db" crear cuenta-a > "$temporal/cuenta-a.txt"
"$temporal/castor-cuentas" --db "$temporal/cuentas.db" crear cuenta-b > "$temporal/cuenta-b.txt"
token_a=$(awk '/^Token:/{print $2}' "$temporal/cuenta-a.txt")
token_b=$(awk '/^Token:/{print $2}' "$temporal/cuenta-b.txt")
[[ -n "$token_a" && -n "$token_b" ]]
printf '%s' "$token_a" > "$temporal/token-a.txt"

puerto=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1]); s.close()')
url="http://127.0.0.1:$puerto"
"$temporal/servidor" -db "$temporal/busqueda.db" -cuentas-db "$temporal/cuentas.db" -escuchar "127.0.0.1:$puerto" -ollama http://127.0.0.1:1 -vision-modelo '' -sin-semantica > "$temporal/servidor.log" 2>&1 &
servidor_pid=$!
listo=0
for _ in {1..50}; do
  if curl --silent --output /dev/null "$url/health"; then listo=1; break; fi
  if ! kill -0 "$servidor_pid" 2>/dev/null; then break; fi
  sleep 0.1
done
if [[ "$listo" != 1 ]]; then cat "$temporal/servidor.log"; echo 'FALLA: servidor no inició' >&2; exit 1; fi

peticion() {
  local metodo=$1 token=$2 ruta=$3 salida=$4 cuerpo=${5:-} codigo
  if [[ -n "$cuerpo" ]]; then
    codigo=$(curl --silent --show-error --output "$salida" --write-out '%{http_code}' --request "$metodo" --header "Authorization: Bearer $token" --header 'Content-Type: application/json' --data "$cuerpo" "$url$ruta")
  else
    codigo=$(curl --silent --show-error --output "$salida" --write-out '%{http_code}' --request "$metodo" --header "Authorization: Bearer $token" "$url$ruta")
  fi
  [[ "$codigo" == 200 ]] || { echo "FALLA: $metodo $ruta devolvió $codigo" >&2; cat "$salida" >&2; return 1; }
}

for nombre in demo ferreteria; do
  cp -R "$bot/sesiones/$nombre" "$temporal/$nombre"
  python3 "$bot/bot-reuniones/reuniones.py" enviar --sesion "$temporal/$nombre" --cliente "$nombre" --dispositivo-nombre 'Equipo de prueba' --dispositivo-archivo "$temporal/dispositivo.json" --castor-url "$url" --token-archivo "$temporal/token-a.txt"
done
id_demo=$(cat "$temporal/demo/sesion_id.txt")
id_ferreteria=$(cat "$temporal/ferreteria/sesion_id.txt")
peticion GET "$token_a" '/sesiones?estado=pendiente' "$temporal/pendientes.json"
python3 - "$temporal/pendientes.json" "$id_demo" "$id_ferreteria" <<'PY'
import json, sys
sesiones = json.load(open(sys.argv[1]))['sesiones']
assert len(sesiones) == 2 and {s['id'] for s in sesiones} == set(sys.argv[2:]), sesiones
assert all(s['estado'] == 'pendiente' for s in sesiones)
print('OK: dos sesiones pendientes')
PY

# El mismo envío de la sesión conserva su identificador; el servidor debe responder 200.
python3 "$bot/bot-reuniones/reuniones.py" enviar --sesion "$temporal/ferreteria" --cliente ferreteria --dispositivo-nombre 'Equipo de prueba' --dispositivo-archivo "$temporal/dispositivo.json" --castor-url "$url" --token-archivo "$temporal/token-a.txt" | tee "$temporal/reenvio.txt"
python3 - "$temporal/reenvio.txt" <<'PY'
import pathlib, sys
assert '(200)' in pathlib.Path(sys.argv[1]).read_text()
print('OK: reenvío 200')
PY
peticion GET "$token_a" '/sesiones?estado=pendiente' "$temporal/pendientes.json"
python3 - "$temporal/pendientes.json" <<'PY'
import json, sys
assert len(json.load(open(sys.argv[1]))['sesiones']) == 2
print('OK: reenvío sin duplicados')
PY

peticion GET "$token_a" "/sesiones/$id_demo" "$temporal/demo.json"
peticion GET "$token_a" "/sesiones/$id_ferreteria" "$temporal/ferreteria.json"
for nombre in demo ferreteria; do
  python3 - "$bot/sesiones/$nombre/requisitos.json" "$temporal/$nombre.json" <<'PY'
import json, sys
original = json.load(open(sys.argv[1]))['items']
recibidos = json.load(open(sys.argv[2]))['sesion']['requisitos']['items']
assert len(recibidos) == len(original)
assert sum(i['tipo'] == 'contradiccion' for i in recibidos) == sum(i['tipo'] == 'contradiccion' for i in original)
print(f'OK: {len(original)} hallazgos y {sum(i["tipo"] == "contradiccion" for i in original)} contradicciones')
PY
done

peticion GET "$token_b" /sesiones "$temporal/cuenta-b.json"
python3 - "$temporal/cuenta-b.json" <<'PY'
import json, sys
assert json.load(open(sys.argv[1]))['sesiones'] == []
print('OK: cuenta B sin sesiones')
PY

codigo=$(curl --silent --show-error --output "$temporal/cuenta-b-ferreteria.txt" --write-out '%{http_code}' --request GET --header "Authorization: Bearer $token_b" "$url/sesiones/$id_ferreteria")
[[ "$codigo" == 404 ]] || { echo "FALLA: GET /sesiones/$id_ferreteria con cuenta B devolvió $codigo (se esperaba 404)" >&2; cat "$temporal/cuenta-b-ferreteria.txt" >&2; exit 1; }
echo 'OK: GET /sesiones/<id_ferreteria> con cuenta B da 404'
peticion POST "$token_a" "/sesiones/$id_ferreteria/aceptar" "$temporal/aceptada.json"
peticion GET "$token_a" /proyectos "$temporal/proyectos.json"
python3 - "$temporal/proyectos.json" "$id_ferreteria" <<'PY'
import json, sys
proyectos = json.load(open(sys.argv[1]))['proyectos']
assert len(proyectos) == 1 and proyectos[0]['sesion_id'] == sys.argv[2], proyectos
print('OK: un proyecto al aceptar ferreteria')
PY

dispositivo=$(python3 - "$temporal/dispositivo.json" <<'PY'
import pathlib, sys
print(pathlib.Path(sys.argv[1]).read_text().strip())
PY
)
peticion POST "$token_a" /dispositivos/latido "$temporal/latido.json" "$dispositivo"
peticion GET "$token_a" /dispositivos "$temporal/dispositivos.json"
python3 - "$temporal/dispositivos.json" <<'PY'
import json, sys
dispositivos = json.load(open(sys.argv[1]))['dispositivos']
assert len(dispositivos) == 1 and dispositivos[0]['en_linea'] is True, dispositivos
print('OK: dispositivo en línea')
PY
peticion POST "$token_a" /search "$temporal/busqueda.json" '{"texto":"TS2307","k":3}'
python3 - "$temporal/busqueda.json" <<'PY'
import json, sys
respuesta = json.load(open(sys.argv[1]))
assert respuesta['hay_caso'] is False and 'similitud_top1' in respuesta
assert all('similitud' in caso for caso in respuesta['casos'])
print('OK: búsqueda sin Ollama, hay_caso=false y similitud disponible')
PY

for nombre in pendientes demo ferreteria cuenta-b aceptada proyectos latido dispositivos busqueda; do
  cp "$temporal/$nombre.json" "$raiz/e2e/capturas/$nombre.json"
done
echo 'OK: capturas reales guardadas en e2e/capturas/'
