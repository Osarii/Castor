#!/bin/sh
# Cargo llama a este archivo con el binario recién compilado. Usa el mismo identificador que la app instalada.
if ! /usr/bin/codesign --force --sign "$QUIMERA_FIRMA" --identifier cr.castor.fde --timestamp=none "$1"; then
  echo "No se pudo firmar Quimera: macOS puede volver a pedir la contraseña del llavero." >&2
fi
unset QUIMERA_FIRMA
exec "$@"
