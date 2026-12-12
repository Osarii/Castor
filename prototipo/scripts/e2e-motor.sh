#!/bin/zsh
# El informe conserva todos los casos ejecutables incluso si alguno falla.
set -u
setopt pipefail
raiz=${0:A:h:h}
salidas=$(mktemp -d "${TMPDIR:-/tmp}/quimera-e2e-motor.XXXXXX") || exit 1
export QUIMERA_E2E_INFORME="$salidas/informe.txt"
unset QUIMERA_INSTALACION_EN_FASE
print -r -- 'Iniciando Mini Tickets, procesos sobrantes de pruebas y contrato de quimera.arranque.json, puertos loopback, límite de reparaciones y continuidad tras fallos y cierres…' > "$QUIMERA_E2E_INFORME"
cargo test --offline --manifest-path "$raiz/src-tauri/Cargo.toml" --lib e2e_motor::e2e_motor -- --ignored --exact --nocapture 2>&1 | tee "$salidas/compilacion.txt"
resultado=$?
if (( resultado != 0 )); then
  print -r -- "La prueba terminó con código $resultado. Diagnóstico: $salidas/compilacion.txt" >> "$QUIMERA_E2E_INFORME"
fi
cat "$QUIMERA_E2E_INFORME"
print -r -- "Informe y compilación: $salidas"
exit $resultado
