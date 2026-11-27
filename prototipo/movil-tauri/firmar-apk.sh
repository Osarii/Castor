#!/bin/zsh
set -euo pipefail

cd "${0:A:h}"
manifest=gen/publicar/movil.json
[[ -f "$manifest" ]] || { print -u2 'Prepará primero la versión con preparar-version.ts'; exit 1; }
archivo=$(bun -p "JSON.parse(await Bun.file('$manifest').text()).archivo")
version=$(bun -p "JSON.parse(await Bun.file('$manifest').text()).version")
[[ "$version" =~ '^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$' && "$archivo" == "quimera-${version}.apk" ]] || { print -u2 'Nombre de APK inválido en movil.json'; exit 1; }
[[ -n "${ANDROID_HOME:-}" ]] || { print -u2 'Configurá ANDROID_HOME'; exit 1; }
herramientas=(${ANDROID_HOME}/build-tools/*(N/))
(( ${#herramientas} )) || { print -u2 'Faltan Android Build Tools'; exit 1; }
herramientas=${herramientas[-1]}
apks=(gen/android/app/build/outputs/apk/**/*release-unsigned.apk(N))
(( ${#apks} == 1 )) || { print -u2 'Se espera exactamente un APK release sin firmar'; exit 1; }
clave=${CASTOR_KEYSTORE:-$HOME/.android/debug.keystore}
[[ -f "$clave" ]] || { print -u2 "No existe el keystore: $clave"; exit 1; }
alias_clave=${CASTOR_KEY_ALIAS:-castor}
if [[ -z "${CASTOR_KEYSTORE:-}" ]]; then
  print -u2 'AVISO: se usa debug.keystore; firma solo de prueba, no publiques este APK.'
  alias_clave=androiddebugkey
fi
temporal=$(mktemp /tmp/quimera-alineado.XXXXXX.apk)
trap 'rm -f "$temporal"' EXIT
"$herramientas/zipalign" -f -p 4 "$apks[1]" "$temporal"
"$herramientas/apksigner" sign --ks "$clave" --ks-key-alias "$alias_clave" --out "gen/publicar/$archivo" "$temporal"
"$herramientas/apksigner" verify --verbose "gen/publicar/$archivo"
print "APK listo: gen/publicar/$archivo"
