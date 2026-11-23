# Seguridad y Alineación ISO — Castor

> **Declaración de alcance:** La arquitectura y controles de seguridad de **Castor** están **diseñados y alineados con controles técnicos de ISO/IEC 27001:2022, los 5 pilares de seguridad de ISO/IEC 25010 y principios de privacidad de ISO/IEC 27701**, complementados con buenas prácticas OWASP. Esto constituye una alineación técnica de ingeniería y no una certificación organizacional externa.

---

## 1. Superficie de ataque y arquitectura de confianza

Castor opera con cuatro componentes diferenciados:

1. **Aplicación de escritorio (Tauri 2 + Svelte 5):** WebView con Content Security Policy (CSP) explícita en `prototipo/src-tauri/tauri.conf.json` y almacenamiento de credenciales locales en el llavero del sistema operativo (`keyring` en `prototipo/src-tauri/src/castor/token.rs`).
2. **Servidor local embebido (`prototipo/servidor-rs`):** API HTTP en Rust (`axum` + `rusqlite`) vinculada a `127.0.0.1:8080`, con aislamiento estricto por `usuario_id` y base SQLite (`castor.db`) restringida al propietario del sistema (`0600` en Unix).
3. **Motor Fiber (`prototipo/fiber-rs`):** Guardia loopback en `security.rs` con allowlist de `Host`/`Origin`, cookie `HttpOnly; SameSite=Strict`, token anti-CSRF derivado con HMAC-SHA256 y rate-limit de emparejamiento.
4. **Backend en la nube (Supabase Postgres + Storage + Edge Functions):** Control de acceso a nivel de fila (RLS) en todas las tablas, triggers ABAC (`guardar_trabajo()`), bitácora inmutable de auditoría (`auditoria_seguridad`) y Edge Functions (`canjear-codigo`, `recibir-reporte`).

---

## 2. Matriz de cumplimiento — ISO/IEC 25010 (Calidad de Software: Seguridad)

| Subcaracterística | Controles implementados en Castor | Evidencia en el repositorio |
| :--- | :--- | :--- |
| **Confidencialidad** | RLS en todas las tablas de Supabase; bucket privado `audios` aislado por carpeta `auth.uid()`; tokens locales en `keyring` del SO; permisos `0600` en `castor.db` y `0700` en su carpeta. | `prototipo/supabase/esquema.sql`, `prototipo/src-tauri/src/castor/token.rs`, `prototipo/servidor-rs/src/lib.rs` |
| **Integridad** | Trigger `guardar_trabajo()` bloquea modificaciones no autorizadas de estado, `reparaciones` y propiedad; validación estricta de *magic bytes* y dimensiones en adjuntos; consultas SQL 100% parametrizadas. | `prototipo/supabase/cambios-03.sql`, `prototipo/supabase/functions/recibir-reporte/index.ts`, `prototipo/servidor-rs/src/lib.rs` |
| **Autenticidad** | Autenticación vía Supabase Auth + vinculación QR de un solo uso con expiración; Bearer token con hash SHA-256 en `servidor-rs`; código de operador con rate-limit en `fiber-rs`. *(En ampliación paralela: MFA TOTP para `fde` y OAuth PKCE).* | `prototipo/supabase/functions/canjear-codigo/index.ts`, `prototipo/fiber-rs/src/security.rs` |
| **Responsabilidad (Accountability)** | Tabla `public.auditoria_seguridad` registra automáticamente `actor_id`, `actor_rol`, `accion`, `entidad`, `entidad_id`, `metadatos` y marca de tiempo UTC para trabajos, QR y dispositivos; más `escucha_auditoria` para reportes públicos. | `prototipo/supabase/cambios-10-iso.sql`, `prototipo/supabase/cambios-08.sql` |
| **No repudio** | `public.auditoria_seguridad` es **técnicamente inmutable** (trigger `bloquear_modificacion_auditoria` impide `UPDATE` y `DELETE`) y firma cada registro con un `hash_evidencia` SHA-256, incluyendo la aceptación formal de propuestas por el empresario (`trabajo.propuesta_aceptada`). | `prototipo/supabase/cambios-10-iso.sql` |

---

## 3. Matriz de controles — ISO/IEC 27001:2022 (Anexo A)

| Control ISO 27001:2022 | Descripción | Estado | Implementación / Responsable |
| :--- | :--- | :--- | :--- |
| **A.5.15 / A.8.2** | Control de acceso y derechos privilegiados | Implementado | Roles `empresario` y `fde` en `public.perfiles`; promoción a `fde` bloqueada desde la app (solo SQL administrativo); RLS denegar-por-defecto. |
| **A.8.3** | Restricción de acceso a la información | Implementado | Aislamiento por `empresario_id` / `fde_id` en Supabase y por `usuario_id` en `servidor-rs`. |
| **A.8.5** | Autenticación segura | Parcial → En curso | Base de Supabase Auth + QR de un solo uso + `keyring`. MFA (TOTP) para `fde`, política de contraseñas y OAuth PKCE se integran en la rama de endurecimiento web. |
| **A.8.8** | Gestión de vulnerabilidades técnicas | Implementado | Workflow `.github/workflows/seguridad.yml` con `cargo-audit` (en `servidor-rs`, `fiber-rs`, `src-tauri`), `gitleaks` y pruebas automatizadas semanales y por PR. |
| **A.8.13** | Copias de seguridad de la información | Documentado | Respaldos automáticos gestionados en Supabase; respaldo manual recomendado de `castor.db` en `app_data_dir`. |
| **A.8.15** | Registro de eventos (Logging) | Implementado | Tabla inmutable `public.auditoria_seguridad` con triggers en `trabajos`, `codigos_vinculacion` y `dispositivos`; `escucha_auditoria` para reportes. |
| **A.8.24** | Uso de criptografía | Implementado | TLS en Supabase; HMAC-SHA256 en `fiber-rs`; SHA-256 para tokens de seguimiento, evidencias de auditoría y tokens locales; permisos `0600` en `castor.db` + cifrado de disco del SO (FileVault/BitLocker) como control compensatorio. |
| **A.8.25 / A.8.28** | Ciclo de vida de desarrollo seguro y codificación segura | Implementado | Este documento (`docs/SEGURIDAD.md`), pruebas unitarias/HTTP en Rust (`cargo test`, `clippy -D warnings`), tipado estricto (`svelte-check`) y separación de secretos mediante `.env.local` excluido de Git. |

---

## 4. Privacidad y protección de datos — ISO/IEC 27701

Castor trata datos personales (nombre, correo, negocio, audios de empresarios y reportes públicos). Se aplican los siguientes controles en `prototipo/supabase/cambios-10-iso.sql`:

1. **Minimización y aislamiento:** Los audios se almacenan en un bucket privado (`audios`) accesible solo al propietario (`auth.uid()`). La consulta pública de seguimiento (`consultar_seguimiento_escucha`) nunca expone correos, nombres ni notas internas.
2. **Trazabilidad del consentimiento:** `public.escucha_reportes` registra `consent`, `consent_version` y `consent_at`.
3. **Política de retención y purga:** La función `public.purgar_datos_expirados_iso(p_dias_codigos, p_dias_reportes)` (ejecutable solo por `service_role` o `pg_cron`) elimina códigos QR usados/vencidos (> 24 h por defecto) y anonimiza datos de contacto en reportes antiguos (> 180 días por defecto), registrando cada ejecución en `auditoria_seguridad`.
4. **Derecho de supresión (ARCO):** La función `public.eliminar_mis_datos_privacidad()` permite a cualquier usuario autenticado eliminar sus dispositivos vinculados, borrar códigos pendientes y anonimizar su perfil (`nombre = 'Usuario eliminado'`, `negocio = ''`), dejando registro de trazabilidad.

---

## 5. Matriz de roles y permisos (RBAC / ABAC)

| Recurso / Acción | `empresario` | `fde` | `service_role` (Edge Functions / Backend) |
| :--- | :---: | :---: | :---: |
| Ver / editar su propio perfil (sin cambiar `rol`) | Sí | Sí | Sí |
| Ver perfiles de clientes con trabajo abierto o asignado | No | Sí | Sí |
| Crear trabajo | Sí | Sí | Sí |
| Editar título/resumen de trabajo en estado `recibido` | Solo propios | No | Sí |
| Tomar trabajo abierto y mover `recibido → revision → propuesta` | No | Sí | Sí |
| Aceptar propuesta (`propuesta → aceptado`) | Solo propios | No | Sí |
| Pausar trabajo / modificar contador `reparaciones` | No | No | Sí |
| Generar código QR de vinculación | No | Sí | Sí |
| Leer `public.auditoria_seguridad` | No | Sí | Sí |
| Modificar o borrar `public.auditoria_seguridad` | No | No | **No (bloqueado por trigger)** |
| Ejecutar `purgar_datos_expirados_iso` | No | No | Sí |

---

## 6. Modelo de amenazas resumido (STRIDE)

| Amenaza | Vector en Castor | Mitigación principal |
| :--- | :--- | :--- |
| **Suplantación (Spoofing)** | Robo de token local, fuerza bruta de QR o sesiones web. | `keyring` del SO, QR de un solo uso con expiración, rate-limit en Edge Functions y `fiber-rs`, MFA para `fde` (en curso). |
| **Manipulación (Tampering)** | Cliente alterando `rol`, `reparaciones` o estados de `trabajos`. | RLS `with check` + trigger `guardar_trabajo()` en Postgres. |
| **Repudio (Repudiation)** | Empresario niega haber aceptado una propuesta o FDE niega una acción. | Tabla inmutable `auditoria_seguridad` con `hash_evidencia` SHA-256. |
| **Divulgación (Information Disclosure)** | Lectura local de `castor.db`, fuga de secretos en Git o acceso a audios ajenos. | Permisos `0600` en `castor.db`, `gitleaks` en CI, bucket privado `audios` con RLS. |
| **Denegación de servicio (DoS)** | Carga masiva de imágenes bomba o abuso de endpoints públicos. | Validación de dimensiones/memoria (máx. 4096×4096, 64 MiB), límite de 3 MiB y rate-limit persistente. |
| **Elevación de privilegios (EoP)** | Empresario intentando ascender a `fde`. | Política `perfil_actualizar` exige `rol = public.mi_rol()`. |

---

## 7. Manejo de secretos y respuesta ante incidentes

* **Secretos:** Nunca se versionan claves en Git (`.env.local` está en `.gitignore` y verificado por `gitleaks`). El frontend solo utiliza `VITE_SUPABASE_ANON_KEY`; `SUPABASE_SERVICE_ROLE_KEY` vive únicamente en el entorno seguro de las Edge Functions.
* **Protocolo ante compromiso de credenciales:**
  1. **Token local de `servidor-rs` comprometido:** Marcar `activo = 0` en la tabla `usuarios` de `castor.db`, borrar la entrada del `keyring` y generar un nuevo token.
  2. **Dispositivo móvil perdido/robado:** Desvincular el dispositivo desde Castor escritorio, revocar sesiones activas en Supabase Auth y revisar `auditoria_seguridad`.
  3. **Clave `service_role` o secreto expuesto:** Rotar inmediatamente en el panel de Supabase / GitHub Secrets, revisar logs de acceso y auditar registros recientes en `auditoria_seguridad`.
