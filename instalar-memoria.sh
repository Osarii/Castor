#!/bin/bash
# Instala la memoria de Claude (carpeta memory/ de este paquete) donde Claude la va a leer.
# Claude busca la memoria según la ruta desde la que abres el proyecto, así que hay que
# decirle cuál es esa ruta: la raíz del clon de Castor.
#
# Uso (desde cualquier carpeta):
#   bash instalar-memoria.sh /ruta/al/clon/de/Castor
# Si no pasas ruta, usa la raíz del repo en el que estés parado.
#
# No pisa nada: si ya existe un archivo con el mismo nombre, lo deja y lo avisa.

AQUI="$(cd "$(dirname "$0")" && pwd)"
ORIGEN="$AQUI/memory"
[ -d "$ORIGEN" ] || { echo "No encuentro $ORIGEN"; exit 1; }

RAIZ="${1:-$(git rev-parse --show-toplevel 2>/dev/null)}"
[ -n "$RAIZ" ] && [ -d "$RAIZ" ] || { echo "Dime la ruta del clon: bash instalar-memoria.sh /ruta/al/clon"; exit 1; }
RAIZ="$(cd "$RAIZ" && pwd -P)"

# Misma regla que usa Claude: cada «/», «_» y «.» de la ruta pasa a «-».
NOMBRE="$(printf '%s' "$RAIZ" | sed 's#[/_.]#-#g')"
DESTINO="$HOME/.claude/projects/$NOMBRE/memory"
mkdir -p "$DESTINO"

NUEVOS=0; YA=0
for f in "$ORIGEN"/*; do
  b="$(basename "$f")"
  if [ -e "$DESTINO/$b" ]; then YA=$((YA+1)); else cp -p "$f" "$DESTINO/$b"; NUEVOS=$((NUEVOS+1)); fi
done

echo "Memoria instalada en: $DESTINO"
echo "  copiados: $NUEVOS   ya existían (no se tocaron): $YA"
echo
echo "Ahora cierra Claude y vuelve a abrirlo DENTRO de $RAIZ para que cargue la memoria."
