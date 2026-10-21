#!/bin/bash
set -euo pipefail

usage() {
  cat << 'HELP_EOF' >&2
Uso: scripts/sandbox-denials.sh --start "YYYY-MM-DD HH:MM:SS" --end "YYYY-MM-DD HH:MM:SS" [--process <proceso>]

Opciones:
  --start <fecha>     Fecha y hora de inicio del intervalo (ej. "2026-10-21 08:18:28")
  --end <fecha>       Fecha y hora de fin del intervalo (ej. "2026-10-21 08:18:58")
  --process <nombre>  Filtra por nombre de proceso (ej. codex, git, node)
  --help, -h          Muestra este mensaje de ayuda
HELP_EOF
}

validate_date() {
  local d="$1"
  [[ -z "$d" ]] && return 1
  date -j -f "%Y-%m-%d %H:%M:%S" "$d" "+%s" >/dev/null 2>&1 && return 0
  date -j -f "%Y-%m-%d %H:%M" "$d" "+%s" >/dev/null 2>&1 && return 0
  date -j -f "%Y-%m-%d" "$d" "+%s" >/dev/null 2>&1 && return 0
  return 1
}

START=""
END=""
PROCESS=""
FROM_FILE=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --start)
      if [[ $# -lt 2 ]]; then usage; exit 2; fi
      START="$2"
      shift 2
      ;;
    --end)
      if [[ $# -lt 2 ]]; then usage; exit 2; fi
      END="$2"
      shift 2
      ;;
    --process)
      if [[ $# -lt 2 ]]; then usage; exit 2; fi
      PROCESS="$2"
      shift 2
      ;;
    --from-file)
      if [[ $# -lt 2 ]]; then usage; exit 2; fi
      FROM_FILE="$2"
      shift 2
      ;;
    --help|-h)
      usage
      exit 0
      ;;
    *)
      usage
      exit 2
      ;;
  esac
done

if [[ -z "$FROM_FILE" ]]; then
  if [[ -z "$START" ]] || [[ -z "$END" ]]; then
    usage
    exit 2
  fi
  if ! validate_date "$START" || ! validate_date "$END"; then
    usage
    exit 2
  fi
else
  if [[ ! -f "$FROM_FILE" ]]; then
    echo "Error: archivo '$FROM_FILE' no encontrado." >&2
    exit 2
  fi
fi

parse_and_aggregate() {
  awk -v filter_proc="$PROCESS" '
  {
    rep = 1
    if (match($0, /[0-9]+ duplicate report/)) {
      s = substr($0, RSTART, RLENGTH)
      sub(/ duplicate report.*/, "", s)
      rep = s + 0
    }

    if (filter_proc != "") {
      patt = "Sandbox: " filter_proc "("
      if (index($0, patt) == 0) next
    }

    idx = index($0, "Sandbox: ")
    if (idx == 0) next
    rest = substr($0, idx + 9)

    pidx = index(rest, "(")
    if (pidx == 0) next
    proc = substr(rest, 1, pidx - 1)

    rest = substr(rest, pidx)
    cidx = index(rest, ")")
    if (cidx == 0) next
    rest = substr(rest, cidx + 1)

    sub(/^[ \t]+/, "", rest)
    if (!match(rest, /^deny(\([^)]*\))?[ \t]+/)) next
    rest = substr(rest, RLENGTH + 1)

    match(rest, /^[^ \t]+/)
    op = substr(rest, 1, RLENGTH)
    target = substr(rest, RLENGTH + 1)
    sub(/^[ \t]+/, "", target)
    sub(/[ \t]+$/, "", target)

    gsub(/\/Users\/[^\/ \t]+/, "~", target)
    gsub(/\/private\/var\/folders(\/[^ \t]*)?/, "<var-folders>", target)

    key = proc "\t" op "\t" target
    counts[key] += rep
  }
  END {
    for (k in counts) {
      print counts[k] "\t" k
    }
  }
  '
}

format_table() {
  awk -F'\t' '
  BEGIN {
    printf "%-7s %-25s %-25s %s\n", "VECES", "PROCESO", "OPERACIÓN", "DESTINO"
  }
  NF >= 3 {
    printf "%-7d %-25s %-25s %s\n", $1, $2, $3, $4
  }
  '
}

if [[ -n "$FROM_FILE" ]]; then
  parse_and_aggregate < "$FROM_FILE" | sort -t$'\t' -k1,1nr -k2,2 -k3,3 -k4,4 | format_table
else
  /usr/bin/log show --predicate 'eventMessage CONTAINS "deny"' --style syslog --start "$START" --end "$END" \
    | parse_and_aggregate \
    | sort -t$'\t' -k1,1nr -k2,2 -k3,3 -k4,4 \
    | format_table
fi
