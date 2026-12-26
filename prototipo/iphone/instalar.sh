#!/bin/sh
# Firma la app con la cuenta de Xcode, deja la .ipa en iphone/salida y la instala en el iPhone conectado.
# Con una cuenta gratis la firma vence a los 7 días: volver a correrlo la renueva sin perder el vínculo.
# Si Apple no admite la pantalla bloqueada con esa cuenta: SIN_ACTIVIDAD=1 ./instalar.sh
set -e
cd "$(dirname "$0")"
equipo=${EQUIPO:-$(defaults read com.apple.dt.Xcode IDEProvisioningTeamByIdentifier 2>/dev/null | sed -n 's/.*teamID = "\{0,1\}\([A-Z0-9]*\)"\{0,1\};.*/\1/p' | head -1)}
[ -n "$equipo" ] || { echo "Falta iniciar sesión en Xcode, en Settings, Accounts."; exit 1; }
iphone=${IPHONE:-$(xcrun devicectl list devices --hide-headers --filter "State BEGINSWITH 'connected' OR State BEGINSWITH 'available'" 2>/dev/null | grep -oE '[0-9A-F]{8}-[0-9A-F]{16}' | head -1)}
[ -n "$iphone" ] || { echo "Conectá el iPhone por cable o a la misma red."; exit 1; }
proyecto=Quimera.xcodeproj
if [ -n "$SIN_ACTIVIDAD" ]; then
  # Copia de paso del proyecto sin la extensión; al terminar se borra.
  proyecto=QuimeraSinActividad.xcodeproj
  trap 'rm -rf QuimeraSinActividad.xcodeproj' EXIT
  mkdir -p "$proyecto"
  grep -v 'solo-actividad' Quimera.xcodeproj/project.pbxproj > "$proyecto/project.pbxproj"
fi
rm -rf salida; mkdir -p salida/Payload
supa_url=""
supa_key=""
if [ -f ../.env ]; then
  supa_url=$(sed -n 's/^VITE_SUPABASE_URL=//p' ../.env | head -1 | sed 's/^"\(.*\)"$/\1/;s/^'\''\(.*\)'\''$/\1/')
  supa_key=$(sed -n 's/^VITE_SUPABASE_ANON_KEY=//p' ../.env | head -1 | sed 's/^"\(.*\)"$/\1/;s/^'\''\(.*\)'\''$/\1/')
fi
# Compilar para el teléfono concreto lo registra en la cuenta; un archivo genérico no puede hacerlo.
xcodebuild -project "$proyecto" -scheme Quimera -configuration Release -destination "id=$iphone" \
  -derivedDataPath salida/datos -allowProvisioningUpdates -allowProvisioningDeviceRegistration \
  DEVELOPMENT_TEAM="$equipo" \
  QUIMERA_SUPABASE_URL="$supa_url" \
  QUIMERA_SUPABASE_ANON_KEY="$supa_key" \
  build -quiet
app=salida/datos/Build/Products/Release-iphoneos/Quimera.app
codesign --verify --deep --strict "$app"
# Una .ipa es la app firmada dentro de Payload.
ditto "$app" salida/Payload/Quimera.app
(cd salida && /usr/bin/zip -qry Quimera.ipa Payload)
rm -rf salida/datos salida/Payload
echo "Lista: $PWD/salida/Quimera.ipa"
xcrun devicectl device install app --device "$iphone" salida/Quimera.ipa
