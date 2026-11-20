#!/bin/sh
# Empaqueta plantillas/fuentes/<nombre> en plantillas/<nombre>.zip (sin metadatos de fecha ajenos al contenido).
set -e
cd "$(dirname "$0")"
for dir in fuentes/*/; do
  nombre=$(basename "$dir")
  rm -f "$nombre.zip"
  (cd "$dir" && zip -X -q -r "../../$nombre.zip" . -x '.*')
  echo "plantillas/$nombre.zip"
done
