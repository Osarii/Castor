#!/bin/zsh
# Instala Fiber + puente como servicio de usuario de macOS: arranca al iniciar sesión y se reinicia solo.
# Quitar: ./instalar-servicio.sh quitar
ETIQUETA=com.castor.puente
PLIST="$HOME/Library/LaunchAgents/$ETIQUETA.plist"
AQUI="${0:A:h}"
if [[ "$1" == "quitar" ]]; then
  launchctl bootout "gui/$UID/$ETIQUETA" 2>/dev/null; rm -f "$PLIST"; echo "Servicio quitado."; exit 0
fi
BUN="$(command -v bun)" || { echo "No encuentro bun."; exit 1; }
grep -Eq '^SUPABASE_SERVICE_ROLE_KEY=.+' "$AQUI/.env" || { echo "Falta SUPABASE_SERVICE_ROLE_KEY en puente/.env"; exit 1; }
mkdir -p "$HOME/Library/LaunchAgents" "$HOME/Library/Logs"
cat > "$PLIST" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>Label</key><string>$ETIQUETA</string>
  <key>ProgramArguments</key><array><string>/bin/zsh</string><string>$AQUI/arrancar.sh</string></array>
  <key>EnvironmentVariables</key><dict><key>PATH</key><string>$(dirname "$BUN"):/usr/local/bin:/opt/homebrew/bin:/usr/bin:/bin</string></dict>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>ThrottleInterval</key><integer>30</integer>
  <key>StandardOutPath</key><string>$HOME/Library/Logs/castor-puente.log</string>
  <key>StandardErrorPath</key><string>$HOME/Library/Logs/castor-puente.log</string>
</dict></plist>
P
launchctl bootout "gui/$UID/$ETIQUETA" 2>/dev/null
launchctl bootstrap "gui/$UID" "$PLIST" && echo "Servicio instalado. Log: ~/Library/Logs/castor-puente.log"
