#!/bin/zsh
# El informe conserva todos los casos ejecutables incluso si alguno falla.
set -u
setopt pipefail
raiz=${0:A:h:h}
export QUIMERA_E2E_INFORME="$raiz/e2e-motor.txt"
unset QUIMERA_INSTALACION_EN_FASE
print -r -- 'Iniciando Mini Tickets, procesos sobrantes de pruebas y contrato de quimera.arranque.json…' > "$QUIMERA_E2E_INFORME"
cargo test --offline --manifest-path "$raiz/src-tauri/Cargo.toml" --lib e2e_motor::e2e_motor -- --ignored --exact --nocapture 2>&1 | tee "$raiz/e2e-motor-compilacion.txt"
resultado=$?
if (( resultado != 0 )); then
  print -r -- "La prueba terminó con código $resultado. Diagnóstico: e2e-motor-compilacion.txt" >> "$QUIMERA_E2E_INFORME"
fi
cat "$QUIMERA_E2E_INFORME"
exit $resultado
