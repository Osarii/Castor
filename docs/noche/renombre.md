# N1 · Renombre visible a Quimera

La marca que se muestra en escritorio, Android, notificaciones, errores, guía para agentes, ejemplos activos y documentación vigente es **Quimera**. El APK nuevo se genera y valida como `quimera-<versión>.apk`. Las referencias siguientes siguen con `castor` por compatibilidad o trazabilidad.

| Referencia conservada | Motivo |
| --- | --- |
| `cr.castor.fde` y `cr.castor.movil` en los dos `tauri.conf.json` | Identifican las apps instaladas y sus datos; cambiarlos crearía otras apps para el sistema operativo. |
| `castor.db`, `/tmp/castor`, rutas de datos, `CASTOR_DATA_DIR`, archivos de bloqueo y nombres de carpetas existentes | Mantienen acceso al estado local previo sin migración ni pérdida. |
| Servicio de llavero `castor`, `CASTOR_KEYSTORE`, `CASTOR_KEY_ALIAS`, alias de firma `castor` y ruta de ejemplo `castor-upload.jks` | Conservan credenciales y capacidad de actualizar instalaciones Android ya firmadas. |
| Claves `castor*` de `localStorage` y atributos `data-castor-ref` | Conservan preferencias, sesiones de interfaz y el contrato del puente UI. |
| Variables `CASTOR_*` y `ORCHESTOR_FIBER_CASTOR_*` | Son la configuración aceptada por instalaciones y scripts existentes. |
| `castor.json`, esquemas `castor.*`, campos/tablas SQL, `castor-design-context`, `CASTOR-EXCEPTIONS/1` | Son contratos de lectura y persistencia. Cambiarlos exigiría migración versionada. |
| Comandos y nombres de API/código como `chat_castor`, `recientes_castor`, `castor-mcp`, `castor_lib`, `castor_movil_lib`, `chatCastor.ts`, `Castor.svelte`, nombres de crates y carpetas | Los usan llamadas, dependencias, imports, binarios y herramientas externas; no forman parte de la marca mostrada. |
| Ramas y referencias Git `castor/fase/*`, `castor/pr/*`, `refs/castor/*`, ramas `castor-v*` y grupo `castor-publicacion` | Son enlaces a trabajo existente y coordinación de publicación; renombrarlos podría romper recuperación e integraciones. |
| URL del actualizador, repositorio `Osarii/Castor`, secretos del release y enlaces históricos | Son destinos actuales o evidencia concreta; cambiar el texto de una ruta no mueve el servicio. |
| Migraciones SQL, especialmente `cambios-12.sql` con el título antiguo, y notificaciones ya guardadas | Son historia aplicada o datos existentes. Las notificaciones nuevas dicen «Quimera»; no se reescribieron registros en Supabase. |
| Documentos fechados, informes de sesiones, rutas de artefactos anteriores, atribuciones originales y nombres de documentos como `docs/mcp-castor.md` | Conservan hechos, referencias y enlaces históricos. No se renombraron archivos ni crates. |
| Prueba móvil que rechaza `castor-0.2.0.apk` | Comprueba explícitamente que el nuevo manifiesto no acepte el nombre anterior. |

## Dudas para una migración posterior

- Si cambia el nombre real del repositorio o del servicio de actualizaciones, actualizar sus enlaces y secretos mediante una operación coordinada; N1 no modifica esos destinos.
- Si se quieren renombrar los identificadores persistentes, diseñar primero una migración de datos, llavero, esquemas y firmas. No se hizo en N1.
- Los avisos remotos que ya se guardaron con «Castor» seguirán con ese título hasta resolverse o migrarse. No se tocó Supabase ni se ejecutaron migraciones.
