#!/bin/zsh
# Corre las 5 etapas de Gravity (agy) para pasar Weir a Rust, sin interacción.
# Orden: (1 -> 2 -> 3) en paralelo con 4; al terminar todas, 5.
# Uso: nohup caffeinate -is zsh correr-noche.sh > logs/nohup.out 2>&1 &
# Ver avance: cat logs/estado.txt ; tail -f logs/etapa-1.jsonl
set -u

AQUI="${0:A:h}"                                   # .../orchestor/docs/roadmap/prompts-gravity-rust
RAIZ="$(git -C "$AQUI" rev-parse --show-toplevel)" # raíz del worktree (cwd de agy)
LOGS="$AQUI/logs"
AGY="$HOME/.local/bin/agy"
MODELO="${MODELO:-gemini-4-argon-high}"
REGLAS="$AQUI/00-reglas-comunes.md"
export PATH="$HOME/.bun/bin:$HOME/.cargo/bin:/opt/local/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin:$HOME/.local/bin"

mkdir -p "$LOGS" "$AQUI/informes"
echo $$ > "$LOGS/pid"
estado() { print -r -- "$(date '+%Y-%m-%d %H:%M:%S') $*" >> "$LOGS/estado.txt"; }

# terminada <n> <log>: 0 si el resultado fue SUCCESS y la respuesta dice "ETAPA n: TERMINADA"
terminada() {
  local r
  r="$(grep '"event":"result"' "$2" 2>/dev/null)"
  [[ "$r" == *'"status":"SUCCESS"'* && "$r" == *"ETAPA $1: TERMINADA"* ]]
}

# etapa <n> <archivo> <timeout>
etapa() {
  local n=$1 archivo="$AQUI/$2" limite=$3 log="$LOGS/etapa-$1.jsonl"
  local prompt
  prompt="$(cat "$archivo")"$'\n\n---\n\n'"$(cat "$REGLAS")"
  estado "etapa $n: inicio ($2, modelo $MODELO, límite $limite)"
  ( cd "$RAIZ" && "$AGY" -p "$prompt" --dangerously-skip-permissions --model "$MODELO" \
      --output-format stream-json --print-timeout "$limite" < /dev/null > "$log" 2> "$LOGS/etapa-$n.err" )
  local rc=$?
  if terminada "$n" "$log"; then estado "etapa $n: TERMINADA (exit $rc)"; return 0; fi
  estado "etapa $n: no terminó (exit $rc); reintento único"
  local reintento
  reintento="$prompt"$'\n\n## Reintento (continuación)\n\nUn intento anterior de esta misma etapa se cortó o quedó incompleto. El usuario sigue durmiendo: no preguntes nada. Revisá `git status`, `git log --oneline -30` y el informe de esta etapa si existe; hacé commit de lo que sirva de lo que quedó sin commit, terminá lo que falta y actualizá el informe. No empieces de cero.\n'
  ( cd "$RAIZ" && "$AGY" -p "$reintento" --dangerously-skip-permissions --model "$MODELO" \
      --output-format stream-json --print-timeout 90m < /dev/null > "$LOGS/etapa-$n-reintento.jsonl" 2> "$LOGS/etapa-$n-reintento.err" )
  rc=$?
  if terminada "$n" "$LOGS/etapa-$n-reintento.jsonl"; then estado "etapa $n: TERMINADA en el reintento (exit $rc)"
  else estado "etapa $n: INCOMPLETA tras el reintento (exit $rc); se sigue con la siguiente"; fi
  return 0
}

estado "=== inicio de la noche (pid $$, raíz $RAIZ) ==="
( etapa 1 01-fiber-motor-base.md 2h; etapa 2 02-fiber-motor-misiones.md 3h; etapa 3 03-puente-castor.md 90m ) &
MOTOR=$!
etapa 4 04-app-tauri-svelte.md 3h &
APP=$!
wait $MOTOR $APP
etapa 5 05-integracion.md 150m
estado "=== fin de la noche ==="
git -C "$RAIZ" log --oneline -40 > "$LOGS/commits-al-final.txt"
rm -f "$LOGS/pid"
