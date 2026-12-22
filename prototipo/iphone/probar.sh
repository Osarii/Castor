#!/bin/sh
# Comprueba la app sin Xcode: compila para macOS, corre las pruebas y, si se da una carpeta, dibuja las pantallas.
set -e
cd "$(dirname "$0")"
sdk=${SDK_PRUEBA:-$(ls -d /Library/Developer/CommandLineTools/SDKs/MacOSX26.*.sdk 2>/dev/null | head -1)}
salida=$(mktemp -d)
trap 'rm -rf "$salida"' EXIT
# El punto de entrada de la app se quita: aquí manda Pruebas/main.swift.
sed 's/^@main$//' Quimera/QuimeraApp.swift > "$salida/QuimeraApp.swift"
swiftc -swift-version 6 -D DEBUG ${sdk:+-sdk "$sdk"} -target arm64-apple-macosx15.0 -o "$salida/pruebas" \
  $(find Quimera -name '*.swift' ! -name QuimeraApp.swift) "$salida/QuimeraApp.swift" Pruebas/main.swift
"$salida/pruebas" "$@"
