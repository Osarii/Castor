#!/bin/bash
# Revisa si esta Mac está lista para trabajar y presentar Quimera.
# Solo LEE: no instala, no borra, no usa sudo. Te dice qué falta y cómo arreglarlo.
#
# Uso:
#   bash revisar-mac-nueva.sh                 # revisión rápida
#   bash revisar-mac-nueva.sh --pruebas       # además corre bun test y bun run check
#   REPO=~/Documents/Castor bash revisar-mac-nueva.sh
#
# Si tu clon está en otro sitio, pásalo con REPO=...

COMMIT_ESPERADO="1f7db985"
RAMA="integrado"
REPO="${REPO:-}"
CORRER_PRUEBAS=0
[ "$1" = "--pruebas" ] && CORRER_PRUEBAS=1

OK=0; FALTA=0; AVISO=0
ok()     { printf "  \033[32m✓\033[0m %s\n" "$1"; OK=$((OK+1)); }
falta()  { printf "  \033[31m✗\033[0m %s\n      → %s\n" "$1" "$2"; FALTA=$((FALTA+1)); }
aviso()  { printf "  \033[33m!\033[0m %s\n      → %s\n" "$1" "$2"; AVISO=$((AVISO+1)); }
titulo() { printf "\n\033[1m%s\033[0m\n" "$1"; }
tiene()  { command -v "$1" >/dev/null 2>&1; }
# versión >= mayor.menor
version_ge() { echo "$1 $2" | awk '{split($1,a,".");split($2,b,"."); exit !((a[1]+0>b[1]+0)||(a[1]+0==b[1]+0&&a[2]+0>=b[2]+0))}'; }

titulo "1. Máquina"
ARQ="$(uname -m)"
if [ "$ARQ" = "arm64" ]; then ok "Apple Silicon (arm64)"; else aviso "Arquitectura $ARQ, no arm64" "Esta revisión se pensó para la Mac mini nueva"; fi
ok "macOS $(sw_vers -productVersion)"
if xcode-select -p >/dev/null 2>&1; then ok "Herramientas de línea de comandos de Xcode"; else falta "Faltan las herramientas de Xcode" "xcode-select --install"; fi

titulo "2. Gestor de paquetes"
if tiene brew; then ok "Homebrew en $(command -v brew)"; fi
if tiene port; then ok "MacPorts en $(command -v port)"; fi
if ! tiene brew && ! tiene port; then aviso "No hay Homebrew ni MacPorts" "Instala el que prefieras; la memoria dice que en la Mac vieja usabas MacPorts"; fi

titulo "3. Lenguajes y herramientas"
if tiene rustc; then
  V="$(rustc --version | awk '{print $2}')"
  if version_ge "$V" "1.90"; then ok "Rust $V (el proyecto pide 1.90 o más)"; else falta "Rust $V es menor que 1.90" "rustup update stable"; fi
else
  falta "Rust no está instalado" "Instala rustup desde https://rustup.rs y reabre la terminal"
fi
if tiene cargo; then ok "cargo $(cargo --version | awk '{print $2}')"; else falta "Falta cargo" "Viene con rustup"; fi
if tiene bun; then ok "bun $(bun --version)"; else falta "Falta bun" "Instálalo con tu gestor de paquetes o desde https://bun.sh"; fi
if tiene node; then aviso "Node está instalado" "No hace falta; tu regla es no usar Node. Si algo lo pide, avísame"; fi
if tiene git; then ok "git $(git --version | awk '{print $3}')"; else falta "Falta git" "Viene con las herramientas de Xcode"; fi
if tiene gh; then
  if gh auth status >/dev/null 2>&1; then ok "gh con sesión iniciada"; else aviso "gh instalado sin sesión" "gh auth login"; fi
else
  aviso "No hay gh (GitHub CLI)" "Opcional; sirve para PRs"
fi

titulo "4. Agentes (sus sesiones hay que iniciarlas a mano)"
for a in claude codex agy gemini; do
  if tiene "$a"; then ok "$a en $(command -v $a)"; else
    if [ "$a" = "gemini" ]; then aviso "Falta $a" "Opcional salvo que lo uses como agente"; else falta "Falta $a" "Instálalo y abre una sesión (en la Mac vieja estaba en ~/.local/bin)"; fi
  fi
done
if [ "$ORCHESTOR_AGY_KEYCHAIN_CLI" = "1" ]; then
  ok "ORCHESTOR_AGY_KEYCHAIN_CLI=1 está en este entorno"
else
  aviso "ORCHESTOR_AGY_KEYCHAIN_CLI no está en 1" "Sin eso el auditor falla con AGY_AUTH_REQUIRED. Abre Quimera desde una terminal con: ORCHESTOR_AGY_KEYCHAIN_CLI=1 <ruta de la app>"
fi

titulo "5. Repositorio"
if [ -z "$REPO" ]; then
  for c in "$PWD" "$HOME/Documents/Castor" "$HOME/Documents/ORCHESTOR_MVP_INTEGRATION_ANCHOR" "$HOME/Castor"; do
    if [ -d "$c/.git" ] || [ -f "$c/.git" ]; then REPO="$c"; break; fi
  done
fi
if [ -n "$REPO" ] && git -C "$REPO" rev-parse --git-dir >/dev/null 2>&1; then
  ok "Repositorio en $REPO"
  git -C "$REPO" fetch -q origin 2>/dev/null || aviso "No pude hacer git fetch" "Revisa tu sesión de GitHub o la red"
  if git -C "$REPO" cat-file -e "$COMMIT_ESPERADO^{commit}" 2>/dev/null; then
    if git -C "$REPO" merge-base --is-ancestor "$COMMIT_ESPERADO" "origin/$RAMA" 2>/dev/null; then
      ok "origin/$RAMA contiene $COMMIT_ESPERADO"
    else
      falta "origin/$RAMA no contiene $COMMIT_ESPERADO" "git fetch origin; revisa que estés mirando el remoto correcto"
    fi
  else
    falta "No existe el commit $COMMIT_ESPERADO" "git fetch origin (si sigue faltando, el push de la Mac vieja no llegó)"
  fi
  RAMA_ACTUAL="$(git -C "$REPO" rev-parse --abbrev-ref HEAD 2>/dev/null)"
  HEAD_CORTO="$(git -C "$REPO" rev-parse --short=8 HEAD 2>/dev/null)"
  if [ "$RAMA_ACTUAL" = "$RAMA" ] && git -C "$REPO" merge-base --is-ancestor "$COMMIT_ESPERADO" HEAD 2>/dev/null; then
    ok "Estás en $RAMA ($HEAD_CORTO), con el commit esperado incluido"
  else
    aviso "Estás en $RAMA_ACTUAL ($HEAD_CORTO)" "Para la demo: git checkout $RAMA && git pull"
  fi
  if [ -n "$(git -C "$REPO" status --porcelain 2>/dev/null | grep -v '^??')" ]; then aviso "Hay cambios sin commit" "Para la demo conviene un árbol limpio"; fi
  if [ -d "$REPO/prototipo/node_modules" ]; then ok "prototipo/node_modules existe"; else falta "Faltan las dependencias del front" "cd $REPO/prototipo && bun install"; fi
else
  falta "No encontré el repositorio" "git clone https://github.com/Osarii/Castor.git y vuelve a correr con REPO=<ruta>"
fi

titulo "6. Memoria de Claude"
MEM=""
for d in "$HOME"/.claude/projects/*/memory; do
  [ -f "$d/project_estado_2026_12_13_migracion_mac_mini.md" ] && MEM="$d" && break
done
if [ -z "$MEM" ]; then
  for d in "$HOME"/.claude/projects/*ORCHESTOR*ANCHOR*/memory; do [ -f "$d/MEMORY.md" ] && MEM="$d" && break; done
fi
if [ -n "$MEM" ] && [ -f "$MEM/MEMORY.md" ]; then
  ok "Memoria en $MEM ($(ls "$MEM" | wc -l | tr -d ' ') archivos)"
  if [ -f "$MEM/project_estado_2026_12_13_migracion_mac_mini.md" ]; then ok "Está la nota de estado del 2026-12-13"; else falta "No está la nota de estado del 2026-12-13" "Copia otra vez la carpeta memory/ de la Mac vieja"; fi
  # Claude lee la memoria según la ruta desde la que abres el proyecto (la raíz del clon).
  if [ -n "$REPO" ]; then
    RAIZ="$(git -C "$REPO" rev-parse --show-toplevel 2>/dev/null)"
    ESPERADO="$(printf '%s' "$RAIZ" | sed 's#[/_.]#-#g')"
    if [ "$(basename "$(dirname "$MEM")")" = "$ESPERADO" ]; then
      ok "La carpeta de memoria coincide con la ruta del repo"
    else
      aviso "La memoria está en $(basename "$(dirname "$MEM")"), y la ruta del repo daría $ESPERADO" "Si abres Claude en $RAIZ, renombra la carpeta en ~/.claude/projects/ para que coincida; si no, no la leerá"
    fi
  fi
else
  falta "No encontré la memoria" "Copia memory/ a ~/.claude/projects/<ruta-del-proyecto-con-guiones>/memory"
fi

titulo "7. Firma de la app"
if security find-identity -v -p codesigning 2>/dev/null | grep -qi quimera; then
  ok "Hay una identidad de firma «Quimera»"
else
  aviso "No hay identidad de firma «Quimera»" "La app compila sin firmar, pero el llavero puede pedir permisos otra vez. Pruébalo en el ensayo"
fi

if [ "$CORRER_PRUEBAS" = "1" ] && [ -d "$REPO/prototipo" ] && tiene bun; then
  titulo "8. Pruebas (esto tarda unos minutos)"
  ( cd "$REPO/prototipo" && bun test 2>&1 | tail -4 ) && true
  ( cd "$REPO/prototipo" && bun run check 2>&1 | tail -3 ) && true
  echo "  Esperado en la Mac vieja: 863 pass / 0 fail y svelte-check con 0 errores (cambia si integrado avanzó)."
fi

printf "\n\033[1mResumen:\033[0m %s bien, %s por arreglar, %s avisos\n" "$OK" "$FALTA" "$AVISO"
if [ "$FALTA" = "0" ]; then
  echo "Lo siguiente: bun run build:escritorio (en prototipo/), y un recorrido completo de la demo."
else
  echo "Arregla primero los ✗ y vuelve a correr el script."
fi
