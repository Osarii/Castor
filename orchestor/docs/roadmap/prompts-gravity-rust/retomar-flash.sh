#!/bin/zsh
# Retoma la noche con Gemini 3.8 Flash (High) porque la cuota de Argon se estaba acabando (2026-11-10 ~01:10).
# Etapas 1 y 4 ya terminaron con Argon. La 2 se cortó a medias: se continúa (no se reinicia), luego 3 y 5.
# Uso: nohup caffeinate -is zsh retomar-flash.sh > logs/nohup-flash.out 2>&1 &
set -u

AQUI="${0:A:h}"
RAIZ="$(git -C "$AQUI" rev-parse --show-toplevel)"
LOGS="$AQUI/logs"
AGY="$HOME/.local/bin/agy"
MODELO="${MODELO:-gemini-3.8-flash-high}"
REGLAS="$AQUI/00-reglas-comunes.md"
export PATH="$HOME/.bun/bin:$HOME/.cargo/bin:/opt/local/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin:$HOME/.local/bin"

echo $$ > "$LOGS/pid"
estado() { print -r -- "$(date '+%Y-%m-%d %H:%M:%S') $*" >> "$LOGS/estado.txt"; }
terminada() {
  local r
  r="$(grep '"event":"result"' "$2" 2>/dev/null)"
  [[ "$r" == *'"status":"SUCCESS"'* && "$r" == *"ETAPA $1: TERMINADA"* ]]
}
CONTINUAR=$'\n\n## Continuación\n\nUn intento anterior de esta misma etapa (con otro modelo) se cortó a medias. El usuario sigue durmiendo: no preguntes nada. Revisá `git status`, `git log --oneline -30` y el informe de esta etapa si existe; hacé commit de lo que sirva de lo que quedó sin commit (solo tus rutas), terminá lo que falta y escribí o actualizá el informe. No empieces de cero.\n'

# etapa <n> <archivo> <timeout> [continuar]
etapa() {
  local n=$1 archivo="$AQUI/$2" limite=$3 log="$LOGS/etapa-$1-flash.jsonl"
  local prompt
  prompt="$(cat "$archivo")"$'\n\n---\n\n'"$(cat "$REGLAS")"
  [[ "${4:-}" == continuar ]] && prompt="$prompt$CONTINUAR"
  estado "etapa $n: inicio ($2, modelo $MODELO, límite $limite${4:+, continuación})"
  ( cd "$RAIZ" && "$AGY" -p "$prompt" --dangerously-skip-permissions --model "$MODELO" \
      --output-format stream-json --print-timeout "$limite" < /dev/null > "$log" 2> "$LOGS/etapa-$n-flash.err" )
  local rc=$?
  if terminada "$n" "$log"; then estado "etapa $n: TERMINADA (exit $rc)"; return 0; fi
  estado "etapa $n: no terminó (exit $rc); reintento único"
  ( cd "$RAIZ" && "$AGY" -p "$prompt$CONTINUAR" --dangerously-skip-permissions --model "$MODELO" \
      --output-format stream-json --print-timeout 90m < /dev/null > "$LOGS/etapa-$n-flash-reintento.jsonl" 2> "$LOGS/etapa-$n-flash-reintento.err" )
  rc=$?
  if terminada "$n" "$LOGS/etapa-$n-flash-reintento.jsonl"; then estado "etapa $n: TERMINADA en el reintento (exit $rc)"
  else estado "etapa $n: INCOMPLETA tras el reintento (exit $rc); se sigue con la siguiente"; fi
  return 0
}

estado "=== se retoma con $MODELO (pid $$); la etapa 2 con Argon se cortó a mano por cuota ==="
etapa 2 02-fiber-motor-misiones.md 3h continuar
etapa 3 03-puente-castor.md 90m
etapa 5 05-integracion.md 150m
estado "=== fin de la noche ==="
git -C "$RAIZ" log --oneline -40 > "$LOGS/commits-al-final.txt"
rm -f "$LOGS/pid"
