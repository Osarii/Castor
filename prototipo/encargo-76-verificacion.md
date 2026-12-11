# Encargo 76: implementación y verificación

Base revisada: `efd9f41c` (encargo 75). Sin commit ni push.

## Cambios

1. Las solicitudes `ModoAislamiento::Pruebas` conservan el sandbox estricto, cierran los descendientes y preservan el código de salida.
2. La limpieza deja «Las pruebas dejaron procesos abiertos; Quimera los cerró» en la salida y la evidencia; el agente y el canario conservan la política estricta.
3. La guía indica los scripts `quimera:dev`/`dev` en `package.json` y el contrato exacto de `quimera.arranque.json`, con ejemplo completo.
4. `comando` en la raíz se ignora con aviso; otros campos desconocidos indican sus nombres, la corrección y el contrato al auditor. Se conservan las validaciones de requisitos y endpoints.
5. Se agregaron diez pruebas unitarias y dos casos al E2E ignorado; el registro clasifica los incidentes como `motor/procesos_sobrantes_pruebas` y `motor/contrato_arranque_ambiguo`.

Windows ya cierra su Job sin la comprobación `TERMINATION_LEAK`; Linux no tiene aislamiento nativo implementado. No se modificaron esas plataformas.

## Resultados

| Comprobación | Antes | Después |
| --- | --- | --- |
| `bun test` | 1196 aprobadas, 0 fallidas | 1196 aprobadas, 0 fallidas |
| Fiber: `cargo test --lib --tests --no-fail-fast` | 747 aprobadas, 20 fallidas, 11 ignoradas | Compila; repetición final interrumpida antes del arnés. Se agregaron 10 pruebas, sin eliminar existentes. |
| Tauri: `cargo test --lib --no-fail-fast` | 241 aprobadas, 11 fallidas, 2 ignoradas | 241 aprobadas, 11 fallidas, 2 ignoradas en la primera repetición; repetición posterior interrumpida antes del arnés. |
| `bun run check` | — | 0 errores, 0 avisos |
| `bun scripts/lineas.ts` | — | Ningún archivo sobre 950; máximo 949 |
| `git diff --check` | — | Sin errores |
| `zsh scripts/e2e-motor.sh` | Informe previo: 0 fallas | Compila; ejecución detenida antes del arnés e interrumpida. Sin resultado final. |

La prueba nueva de limpieza con procesos reales pasó: códigos 0 y 7 preservados, descendientes cerrados y error estricto para comandos del agente. En la primera repetición también pasaron tres pruebas nuevas del contrato; la cuarta detectó que Serde aceptaba una raíz `[]`, se agregó la exigencia de objeto JSON y la repetición quedó detenida antes del arnés.

Las fallas de base incluyen restricciones de loopback y `sandbox-exec`, además de las fallas conocidas indicadas en `_comun-apps-e2e.md`. El comando Cargo sin `--lib --tests` también confirmó que el ejemplo preexistente `medir_actividad` no compila; se dejó intacto, como indica esa guía. No se certifica la ausencia de regresiones Rust ni el E2E con 0 fallas: falta completar esas ejecuciones.

## Archivos tocados

- `fiber-rs/src/isolation/{mod.rs,macos.rs}`
- `fiber-rs/src/proveedor_real.rs`
- `fiber-rs/src/proveedor_real/pruebas.rs`
- `fiber-rs/src/proveedor_real/tests/candidato.rs`
- `fiber-rs/src/guia_web.rs`
- `fiber-rs/src/arranque_proyecto.rs`
- `fiber-rs/src/arranque_proyecto/contrato.rs` (nuevo)
- `fiber-rs/src/evidencia_fase.rs`
- `fiber-rs/src/registro_fallos/{clasificacion.rs,tests.rs}`
- `scripts/e2e-motor.sh`
- `src-tauri/src/e2e_motor.rs`
- `src-tauri/src/e2e_motor_regresiones.rs` (nuevo)
- `e2e-motor.txt` (estado real de la ejecución)
- Este informe.
