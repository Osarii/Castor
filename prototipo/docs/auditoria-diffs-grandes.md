# Auditoría de cambios grandes

## Diagnóstico del 6 de diciembre de 2026

La prueba de diagnóstico leyó `objetivos.json`, los resultados de misión y los repositorios de los candidatos. Para reconstruir los diffs, Git usa un índice y un almacén de objetos temporales. La prueba no llama a proveedores ni escribe en el almacén de objetivos o en los repositorios inspeccionados.

Desde `prototipo/`:

```sh
cd fiber-rs
QUIMERA_DIAGNOSTICO_DATOS="$HOME/Library/Application Support/cr.castor.fde/fiber" \
  cargo test --offline --lib diagnostico_diffs_grandes -- --ignored --nocapture
```

El empaquetador mide caracteres del parche guardado, con las redacciones aplicadas. Los números pueden diferir del mensaje de la corrida original. La columna anterior aplica 40 000 caracteres por lote, un máximo de 8 lotes y el presupuesto del manifiesto menos los recibos anteriores al auditor. La columna nueva calcula la modalidad de revisión. Una modalidad disponible indica que el material cabría, no que el auditor lo haya aprobado.

| Candidato | Evidencia guardada y límite anterior | Repositorio actual y modalidad nueva |
| --- | --- | --- |
| NØVA | 56 archivos, 277 365 caracteres. 8 lotes con 1 invocación disponible. El presupuesto impedía empezar. | 57 archivos, 253 185 caracteres, 9 lotes. Codex puede recibir una copia de lectura en 1 invocación. El conjunto cambió respecto de la evidencia. |
| Tienda de ropa con animaciones | 25 archivos, 88 549 caracteres, 4 lotes y 94 invocaciones. El empaquetador posterior a `f63a5871` admite estos parches. | 27 archivos, 88 027 caracteres, 3 lotes. El tamaño cabe en una revisión por lotes. El conjunto cambió respecto de la evidencia. |
| DropZone | 51 archivos, 245 116 caracteres. `package-lock.json` y `src/styles/theme.css` están truncados, ambos en 32 768 caracteres. El empaquetador se detiene antes de contar lotes. | 2 archivos, 330 caracteres, 1 lote. Esos cambios no reconstruyen los 51 originales. |

### Por qué se truncó el lockfile

En la revisión de evidencia de `3a4e9dea` todavía no existía `archivo_generado`. El límite general de 32 KiB se aplicaba al parche crudo. En `f63a5871` el archivo se identifica y se resume **antes** de la rama que trunca el parche crudo. El orden actual también excluye los resúmenes del límite. El registro de DropZone conserva un parche crudo cortado en el límite de la ruta anterior. Volver a empaquetar ese JSON no regenera el contenido perdido. Hace falta el candidato original, y el corte de `theme.css` impide auditar solo con la evidencia disponible aun si se reconstruyera el lockfile.

### Línea base y estado esperado

De 9 tareas no canceladas había **1 verificada (11 %)**, **7 con `AUDIT_DIFF_TRUNCADO`** y **1 estancada**. Los repositorios inspeccionados de las siete tareas bloqueadas no tienen registrado un worktree de fase recuperable, y sus evidencias no contienen un snapshot comprobable. Para las cuatro corridas que guardaron `Error opening /private/var/select/sh: Operation not permitted`, tampoco se puede confirmar que las pruebas originales hayan pasado. La migración se aplica en lectura y conserva el motivo histórico.

| Tarea | Estado original | Estado con la lógica nueva |
| --- | --- | --- |
| Restaurante de empanadas | Verificada | Verificada histórica |
| Panadería con GSAP | Esperando aprobación · `AUDIT_DIFF_TRUNCADO` | Auditoría incompleta. El material cabría por lectura. Falta identidad original. |
| Cambiar la paleta de colores | Estancada · sesión de Antigravity | Estancada |
| NØVA | Esperando aprobación · `AUDIT_DIFF_TRUNCADO` | Auditoría incompleta. El material actual cabría por lectura. Falta identidad original. |
| Hackathon nada | Esperando aprobación · `AUDIT_DIFF_TRUNCADO` | Auditoría incompleta. Parche histórico de código truncado. Falta identidad original. |
| Tienda de ropa con animaciones | Esperando aprobación · `AUDIT_DIFF_TRUNCADO` | Auditoría incompleta. El material cabría por lotes. Faltan identidad y pruebas confirmadas. |
| DropZone | Esperando aprobación · `AUDIT_DIFF_TRUNCADO` | Auditoría incompleta. Dos parches históricos truncados. Faltan identidad y pruebas confirmadas. |
| Tienda de accesorios para Apple | Esperando aprobación · `AUDIT_DIFF_TRUNCADO` | Auditoría incompleta. 10 lotes en la evidencia, dentro del nuevo tope. Faltan identidad y pruebas confirmadas. |
| Tienda de accesorios para Apple con React | Esperando aprobación · `AUDIT_DIFF_TRUNCADO` | Auditoría incompleta. Lockfile histórico truncado. Faltan identidad y pruebas confirmadas. |

La tasa posterior queda por medir tras las reauditorías válidas. Reclasificar una auditoría incompleta no añade una verificación.

## Evidencia y reauditoría

- El motor conserva el commit, la rama, el árbol candidato y la huella SHA-256 del diff usado para auditar. Comprueba el snapshot después de las pruebas, al auditar y antes de publicar el resultado.
- Los generados se resumen con ruta, tamaño y hash del blob. Los formatos de lockfile de texto admitidos incluyen los paquetes añadidos, eliminados y las versiones cambiadas.
- El auditor recibe parches de hasta 40 000 caracteres por lote. Si no caben en la ronda, Claude Code o Codex pueden consultar una copia aislada de solo lectura de los archivos modificados y sus versiones base, un manifiesto y los resúmenes. El mensaje incluye los parches de mayor riesgo que quepan. Con otros proveedores, o tras una lectura que quedó incompleta, la auditoría puede avanzar por lotes.
- `QUIMERA_MAX_LOTES_AUDITOR` acepta un valor de 1 a 128 y usa 32 por defecto. El presupuesto explícito del manifiesto se respeta durante la misión. El presupuesto automático reserva capacidad adicional hasta el tope. En cada ronda solo se consumen las invocaciones necesarias y las comprobaciones previas de cada lote completado se conservan.
- Cada lote debe declarar sus archivos revisados en `reviewed_files`. Si falta cobertura, la fase queda en `AUDIT_INCOMPLETE`. Un rechazo del auditor queda como fallo de auditoría. Las pruebas fallidas quedan como fallo de la fase.
- En Hoy, Lienzo, Fases o la portada de la tarea, **Volver a auditar** ejecuta solo al auditor. Para agentes MCP, la acción es `tarea_volver_a_auditar` con confirmación explícita. La fase solo pasa a verificada con cobertura completa, pruebas confirmadas para el mismo snapshot y un dictamen aprobatorio. Si el candidato cambió, el comando se detiene y explica el motivo. La evidencia histórica sin una identidad comprobable se mantiene incompleta.
