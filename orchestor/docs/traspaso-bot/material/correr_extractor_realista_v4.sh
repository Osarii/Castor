#!/bin/zsh
set -e
cd "$(dirname "$0")"
{ cat prompt_requisitos.md; printf '\n\n=== TRANSCRIPCIÓN ===\n'; cat ../realista/transcripcion.txt; } \
 | claude -p --tools "" --no-session-persistence --output-format json > ../realista/extraccion_v4.json
python3 -I verificar_citas.py ../realista/transcripcion.txt ../realista/extraccion_v4.json
