# Seguridad y Alineación ISO — Quimera

> **Declaración de alcance:** La arquitectura y controles de seguridad de **Quimera** están **diseñados y alineados con controles técnicos de ISO/IEC 27001:2022, los 5 pilares de seguridad de ISO/IEC 25010 y principios de privacidad de ISO/IEC 27701**, complementados con buenas prácticas OWASP. Esto constituye una alineación técnica de ingeniería y no una certificación organizacional externa.

Resumen de integraciones, evidencias y pendientes: [registro del proyecto](INTEGRACIONES-SEGURIDAD-Y-PROYECTO.md).

Clasificación de riesgos y cobertura parcial: [OWASP Top 10:2025 aplicado a Quimera](OWASP-TOP-10-2025.md).

Guías complementarias: [operación y validación de controles](SEGURIDAD-OPERACION-Y-VALIDACION.md) y [registro detallado del trabajo realizado](REGISTRO-TRABAJO-REALIZADO.md).

**Interpretación del estado:** «Implementado» en las matrices identifica código o SQL existente. Su operación en producción requiere despliegue y pruebas específicas. Los resultados históricos de auditoría se conservan con su alcance y no sustituyen una revisión actual.

---

## 1. Superficie de ataque y arquitectura de confianza

Quimera opera con cuatro componentes diferenciados:

1. **Aplicación de escritorio (Tauri 2 + Svelte 5):** WebView con Content Security Policy (CSP) explícita en `prototipo/src-tauri/tauri.conf.json` y almacenamiento de credenciales locales en el llavero del sistema operativo (`keyring` en `prototipo/src-tauri/src/quimera/token.rs`).
2. **Servidor local embebido (`prototipo/servidor-rs`):** API HTTP en Rust (`axum` + `rusqlite`) vinculada a `127.0.0.1:8080`, con aislamiento estricto por `usuario_id` y base SQLite (`castor.db`) restringida al propietario del sistema (`0600` en Unix).
3. **Motor Fiber (`prototipo/fiber-rs`):** Guardia loopback en `security.rs` con allowlist de `Host`/`Origin`, cookie `HttpOnly; SameSite=Strict`, token anti-CSRF derivado con HMAC-SHA256 y rate-limit de emparejamiento.
4. **Backend en la nube (Supabase Postgres + Storage + Edge Functions):** Políticas de control de acceso a nivel de fila (RLS) definidas en el esquema y las migraciones, triggers ABAC (`guardar_trabajo()`), bitácora de auditoría con bloqueo de modificaciones (`auditoria_seguridad`) y Edge Functions (`canjear-codigo`, `recibir-reporte`).

---

## 2. Correspondencia técnica — ISO/IEC 25010 (Calidad de Software: Seguridad)

| Subcaracterística | Controles implementados en Quimera | Evidencia en el repositorio |
| :--- | :--- | :--- |
| **Confidencialidad** | Políticas RLS definidas para las tablas del proyecto; bucket privado `audios` aislado por carpeta `auth.uid()`; tokens locales en `keyring` del SO; permisos `0600` en `castor.db` y `0700` en su carpeta. | `prototipo/supabase/esquema.sql`, `prototipo/src-tauri/src/quimera/token.rs`, `prototipo/servidor-rs/src/lib.rs` |
| **Integridad** | Trigger `guardar_trabajo()` bloquea modificaciones no autorizadas de estado, `reparaciones` y propiedad; validación estricta de *magic bytes* y dimensiones en adjuntos; consultas SQL parametrizadas en las operaciones revisadas. | `prototipo/supabase/cambios-03.sql`, `prototipo/supabase/functions/recibir-reporte/index.ts`, `prototipo/servidor-rs/src/lib.rs` |
| **Autenticidad** | Autenticación vía Supabase Auth + vinculación QR de un solo uso con expiración; Bearer token con hash SHA-256 en `servidor-rs`; código de operador con rate-limit en `fiber-rs`. *(MFA TOTP para `fde` y OAuth PKCE: pendientes de comprobación de implementación y despliegue).* | `prototipo/supabase/functions/canjear-codigo/index.ts`, `prototipo/fiber-rs/src/security.rs` |
| **Responsabilidad (Accountability)** | Tabla `public.auditoria_seguridad` registra automáticamente `actor_id`, `actor_rol`, `accion`, `entidad`, `entidad_id`, `metadatos` y marca de tiempo UTC para trabajos, QR y dispositivos; más `escucha_auditoria` para reportes públicos. | `prototipo/supabase/cambios-11-iso.sql`, `prototipo/supabase/cambios-08.sql` |
| **No repudio (cobertura parcial)** | El trigger `bloquear_modificacion_auditoria` bloquea `UPDATE` y `DELETE` del registro bajo la configuración prevista; cada entrada incluye un `hash_evidencia` SHA-256. El hash no es una firma digital independiente ni acredita por sí solo no repudio frente a quien administra la base. | `prototipo/supabase/cambios-11-iso.sql` |

---

## 3. Matriz de controles — ISO/IEC 27001:2022 (Anexo A)

| Control ISO 27001:2022 | Descripción | Estado | Implementación / Responsable |
| :--- | :--- | :--- | :--- |
| **A.5.15 / A.8.2** | Control de acceso y derechos privilegiados | Implementado | Roles `empresario` y `fde` en `public.perfiles`; promoción a `fde` bloqueada desde la app (solo SQL administrativo); RLS denegar-por-defecto. |
| **A.8.3** | Restricción de acceso a la información | Implementado | Aislamiento por `empresario_id` / `fde_id` en Supabase y por `usuario_id` en `servidor-rs`. |
| **A.8.5** | Autenticación segura | Parcial → En curso | Base de Supabase Auth + QR de un solo uso + `keyring`. MFA (TOTP) para `fde`, política efectiva de contraseñas y OAuth PKCE requieren comprobación antes de describirlos como desplegados. |
| **A.8.8** | Gestión de vulnerabilidades técnicas | Configurado; ejecución por verificar | Workflow `.github/workflows/seguridad.yml` con `cargo-audit` (en `servidor-rs`, `fiber-rs`, `src-tauri`), `gitleaks` y pruebas automatizadas semanales y por PR. |
| **A.8.13** | Copias de seguridad de la información | Documentado | Capacidades de respaldo del proveedor y respaldo manual de `castor.db` por definir y comprobar según el despliegue; la configuración y una restauración real siguen pendientes. |
| **A.8.15** | Registro de eventos (Logging) | Implementado | Tabla `public.auditoria_seguridad` con bloqueo de modificaciones mediante triggers en `trabajos`, `codigos_vinculacion` y `dispositivos`; `escucha_auditoria` para reportes. |
| **A.8.24** | Uso de criptografía | Implementado | TLS en Supabase; HMAC-SHA256 en `fiber-rs`; SHA-256 para tokens de seguimiento, evidencias de auditoría y tokens locales; permisos `0600` en `castor.db`. El cifrado en reposo y la activación de FileVault/BitLocker dependen del equipo y requieren comprobación. |
| **A.8.25 / A.8.28** | Ciclo de vida de desarrollo seguro y codificación segura | Implementado | Este documento (`docs/SEGURIDAD.md`), pruebas unitarias/HTTP en Rust (`cargo test`, `clippy -D warnings`), tipado estricto (`svelte-check`) y separación de secretos mediante `.env.local` excluido de Git. |

---

## 4. Privacidad y protección de datos — ISO/IEC 27701

Quimera trata datos personales (nombre, correo, negocio, audios de empresarios y reportes públicos). La migración `prototipo/supabase/cambios-11-iso.sql` define los siguientes controles; su despliegue debe verificarse:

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

| Amenaza | Vector en Quimera | Mitigación principal |
| :--- | :--- | :--- |
| **Suplantación (Spoofing)** | Robo de token local, fuerza bruta de QR o sesiones web. | `keyring` del SO, QR de un solo uso con expiración, rate-limit en Edge Functions y `fiber-rs`, MFA para `fde` (en curso). |
| **Manipulación (Tampering)** | Cliente alterando `rol`, `reparaciones` o estados de `trabajos`. | RLS `with check` + trigger `guardar_trabajo()` en Postgres. |
| **Repudio (Repudiation)** | Empresario niega haber aceptado una propuesta o FDE niega una acción. | Registro con bloqueo de modificaciones y `hash_evidencia` SHA-256; no constituye por sí solo una firma digital o prueba completa de no repudio. |
| **Divulgación (Information Disclosure)** | Lectura local de `castor.db`, fuga de secretos en Git o acceso a audios ajenos. | Permisos `0600` en `castor.db`, `gitleaks` en CI, bucket privado `audios` con RLS. |
| **Denegación de servicio (DoS)** | Carga masiva de imágenes bomba o abuso de endpoints públicos. | Validación de dimensiones/memoria (máx. 4096×4096, 64 MiB), límite de 3 MiB y rate-limit persistente. |
| **Elevación de privilegios (EoP)** | Empresario intentando ascender a `fde`. | Política `perfil_actualizar` exige `rol = public.mi_rol()`. |

---

## 7. Manejo de secretos y respuesta ante incidentes

* **Secretos:** Nunca se versionan claves en Git (`.env.local` está en `.gitignore` y verificado por `gitleaks`). El frontend solo utiliza `VITE_SUPABASE_ANON_KEY`; `SUPABASE_SERVICE_ROLE_KEY` vive únicamente en el entorno seguro de las Edge Functions.
* **Protocolo ante compromiso de credenciales:**
  1. **Token local de `servidor-rs` comprometido:** Marcar `activo = 0` en la tabla `usuarios` de `castor.db`, borrar la entrada del `keyring` y generar un nuevo token.
  2. **Dispositivo móvil perdido/robado:** Desvincular el dispositivo desde Quimera escritorio, revocar sesiones activas en Supabase Auth y revisar `auditoria_seguridad`.
  3. **Clave `service_role` o secreto expuesto:** Rotar inmediatamente en el panel de Supabase / GitHub Secrets, revisar logs de acceso y auditar registros recientes en `auditoria_seguridad`.

---

## 8. Endurecimiento HTTP del mini proyecto


La rama `seguridad/mini-proyecto` refuerza las rutas HTTP de Quimera y reúne la evidencia defensiva para la asignación. La aplicación conserva sus rutas, sus consultas parametrizadas y su esquema de base de datos.

| Requisito | Implementación y evidencia |
| --- | --- |
| Inyección SQL | El servidor SQLite usa `params!`, marcadores posicionales y sentencias preparadas. Las Edge Functions pasan valores mediante el cliente de Supabase. La prueba HTTP crea y recupera literalmente un nombre con apóstrofo y acento. Los endpoints revisados validan tipos, campos requeridos y límites según la operación. |
| XSS | Svelte interpola el texto de usuario con escape y la prueba renderiza el título de un objetivo con caracteres de marcado inerte. El único bloque `{@html}` identificado en `prototipo/src` consume el catálogo de iconos SVG del proyecto. Tauri añade `base-uri 'none'` y `object-src 'none'` a su CSP. La CSP de Tauri corresponde a la aplicación de escritorio. |
| CSRF | Fiber ya emite la cookie `orch_cid` con `HttpOnly` y `SameSite=Strict`. Sus mutaciones verifican origen, cookie y token CSRF en `x-orchestor-csrf`. La prueba verifica los atributos y el rechazo sin token. La API Rust de Quimera utiliza Bearer explícito y rechaza solicitudes con `Origin`. Las Edge Functions no usan cookies de sesión para autorizar y exigen JSON, evitando el envío como formulario HTML tradicional. |
| CORS | Las Edge Functions autorizan orígenes exactos y solo `POST`, con `OPTIONS` para el preflight. Permiten `authorization`, `x-client-info`, `apikey` y `content-type`. Las pruebas verifican el origen permitido y rechazan orígenes, métodos y encabezados ajenos a la política. La API Rust se consume desde código nativo y no habilita CORS de navegador. |

### Configurar los orígenes de Supabase

Define `CASTOR_ORIGENES_PERMITIDOS` en la configuración de Edge Functions como una lista separada por comas. Usa el valor exacto de `Origin` enviado por cada cliente autorizado. Incluye esquema y puerto cuando corresponda, sin rutas ni barra final. Un ejemplo para desarrollo es `http://127.0.0.1:5199`. Antes de desplegar, confirma el origen del sitio y los que envía la aplicación empaquetada en cada plataforma que llame a estas funciones.

Si la variable está vacía, se rechazan todas las solicitudes con `Origin`. El comodín y el origen opaco `null` tampoco se autorizan. Las llamadas nativas sin `Origin` conservan el acceso con POST JSON y quedan sujetas a las validaciones del endpoint. CORS gobierna el acceso desde navegadores y las reglas de autenticación de cada endpoint siguen aplicando.

| Solicitud | Respuesta esperada |
| --- | --- |
| Preflight con origen, método y encabezados permitidos | `204` con el origen exacto y la política CORS. |
| Solicitud desde un origen ajeno | `403` sin `Access-Control-Allow-Origin`. |
| GET desde un origen autorizado | `405` con `Allow: POST, OPTIONS`. |
| POST desde un origen autorizado sin tipo JSON | `415`. |

Las respuestas de los endpoints incluyen `Cache-Control: no-store` porque el canje y el reporte pueden devolver credenciales o claves de seguimiento. La política añade sus campos de CORS a `Vary` y conserva los que ya existían en la respuesta.

Tras configurar el entorno de pruebas, comprueba un preflight permitido y uno rechazado en ambas funciones. Después confirma desde los clientes reales que se puede canjear un código de prueba y enviar un reporte de prueba. Estos pasos comprueban que el origen y los encabezados que envía el navegador coinciden con la configuración desplegada.

### Repetir las pruebas

Ejecuta desde `prototipo/` con Bun y Rust disponibles:

```bash
bun test
bun --bun svelte-check --tsconfig ./tsconfig.json
bun run build
cargo test --locked --manifest-path servidor-rs/Cargo.toml
cargo test --locked --manifest-path fiber-rs/Cargo.toml
```

Las pruebas de HTTP usan un servidor local y una base SQLite temporal. Las pruebas de CORS ejercitan el módulo que envuelve las dos funciones sin conectarse a Supabase. La prueba de XSS renderiza el componente real de Svelte con Vite. El despliegue de las Edge Functions y la ventana Tauri requieren verificación en sus plataformas.

En esta rama pasaron 191 pruebas de Bun, 3 pruebas HTTP y 137 pruebas de Fiber. La compilación web terminó y Svelte no reportó errores ni advertencias. Bun también pudo empaquetar ambas Edge Functions con la dependencia remota marcada como externa.

### Revisión adicional de los endpoints públicos

| Hallazgo | Corrección |
| --- | --- |
| El cuerpo completo se leía antes de comprobar su tamaño. | Se limita la lectura a 4 KiB para el canje y 5 MiB para el reporte. Se cuentan los bytes recibidos aunque no llegue `Content-Length`. Se devuelve `413` si se supera el límite y `400` si el cuerpo no es un objeto JSON válido en UTF-8. |
| Las solicitudes paralelas podían iniciar trabajo antes de registrarse y el mapa por IP podía crecer sin límite. | Se registra cada intento antes de cualquier espera. Cada instancia conserva como máximo 4096 ventanas activas por función y elimina ventanas vencidas. Los valores de origen que no son IP comparten un contador. |
| El RPC de Escucha admitía llamadas directas de `anon` y `authenticated`, y el primer registro de un origen podía competir con otro. | `cambios-10.sql` restringe la ejecución a `service_role` y reemplaza la secuencia de lectura e inserción por una sola operación atómica. Si el contador persistente falla, el reporte devuelve `503` en vez de continuar sin ese control. |
| El consentimiento convertía cualquier cadena no vacía en verdadero. | El endpoint acepta únicamente un booleano cuando se proporciona. |

Aplica `prototipo/supabase/cambios-10.sql` después de `cambios-09.sql` en el proyecto de pruebas antes de desplegar el código nuevo. Ejecuta `prototipo/supabase/pruebas-seguridad.sql` en esa base para verificar permisos, cupo, parámetros y reinicio de ventana. El archivo revierte sus datos de prueba. La migración y sus comprobaciones pasaron en PGlite con los roles de Supabase recreados. Queda por comprobar el entorno de Supabase y que su puerta de enlace solo entregue encabezados de IP confiables. El límite del canje sigue siendo por instancia.

La auditoría de Bun no reportó avisos de gravedad moderada o superior en las 140 dependencias comprobadas.

### Transporte del cliente de escritorio

El cliente de Quimera exige HTTPS para servidores fuera del equipo, incluidas las direcciones de la red local. HTTP queda disponible para las direcciones de loopback y `localhost`. Las conexiones locales omiten el proxy y `localhost` se resuelve a loopback sin consultar la red. El cliente no sigue redirecciones, por lo que `servidor.txt` debe apuntar a la URL final y puede mantener un prefijo de ruta.

La validación se ejecuta antes de leer el token del llavero. Se rechazan credenciales en la URL, parámetros de consulta y fragmentos. Tres pruebas del módulo Rust comprueban la configuración, el prefijo de ruta y que una solicitud autenticada reciba un `307` sin seguirlo. Se ejecutaron con la misma versión de Reqwest que usa Tauri en un proyecto aislado. La ventana Tauri queda pendiente de verificación en una plataforma de escritorio compatible.

Se creó `prototipo/src-tauri/src/quimera/transporte.rs` y se modificaron `cliente.rs`, `config.rs`, `mod.rs` y `servidor.rs` en el mismo directorio, además de este README y `docs/EMPEZAR.md`. No se eliminó ningún archivo.

### Auditoría de dependencias Rust

Se revisaron los cinco archivos `Cargo.lock` versionados con `cargo-audit 0.23.0` y RustSec en la revisión `52384ab`. SQLite se actualizó en el servidor local y en Design Mode. También se actualizaron las versiones compatibles de `cookie`, `url` y `rustls` en los proyectos donde se detectaron los avisos.

| Lockfile | Vulnerabilidades antes | Después |
| --- | ---: | ---: |
| Tauri | 3 | 0 |
| Servidor Rust | 1 | 0 |
| Fiber | 0 | 0 |
| Navegador | 1 | 0 |
| Prototipo Servo | 8 | 2 |

El prototipo Servo aún depende de `cookie 0.16.2` por WebDriver y de `libsqlite3-sys 0.36.0` por el conjunto de dependencias de Servo 0.8. Resolverlas requiere actualizar esa integración. También siguen abiertos avisos de mantenimiento en varios lockfiles y un aviso de solidez de tipos en `glib 0.18.5` para Tauri. Las cifras de la tabla cuentan vulnerabilidades en los lockfiles, no todos los tipos de aviso. [Base de avisos de RustSec](https://github.com/RustSec/advisory-db/tree/52384ab)

Se modificaron los manifiestos de `servidor-rs`, `design-mode` y `servo-lodge`, y los lockfiles del servidor, Tauri, navegador y Servo. Para repetir la consulta, ejecuta `cargo audit` en el directorio de cada lockfile. El prototipo Servo se verificó mediante resolución de Cargo y auditoría. Su compilación y ejecución de escritorio quedan pendientes.

### Investigación sobre inyección SQL

La inyección SQL aparece cuando la aplicación incorpora datos de una fuente no confiable a la estructura de una sentencia. En esas condiciones, el motor puede interpretar parte del dato como sintaxis y cambiar la operación. El impacto depende de los permisos de la conexión y puede incluir lectura, modificación o pérdida de información. SQLite también requiere la separación entre código y datos, aunque su archivo esté embebido en una app local.

- **En banda.** El canal original devuelve información en la respuesta, por ejemplo mediante resultados anómalos o errores de la base.
- **Inferencial o ciega.** Las diferencias de comportamiento o latencia revelan información indirectamente aunque la respuesta omita los datos.
- **Fuera de banda.** La información se obtiene por otro canal, cuando el motor y su entorno admiten esa comunicación.
- **De segundo orden.** Un dato guardado previamente resulta peligroso cuando otro flujo lo reincorpora más tarde a SQL dinámico.

En el caso **TalkTalk (2015)**, la autoridad británica de protección de datos identificó inyección SQL en páginas heredadas. La exposición afectó datos personales de 156.959 clientes. En **MOVEit Transfer (2023)**, CISA documentó la explotación de una vulnerabilidad de inyección SQL para robar datos. Los casos muestran la necesidad de mantener componentes actualizados y limitar el impacto de una conexión comprometida. [ICO, resolución sobre TalkTalk](https://ico.org.uk/media/action-weve-taken/mpns/2014659/talktalk-monetary-penalty-notice-20161005.pdf) · [CISA, alerta sobre MOVEit](https://www.cisa.gov/news-events/cybersecurity-advisories/aa23-158a)

La defensa principal son las consultas con parámetros. El motor recibe por separado la sentencia y sus valores. Si una parte de la consulta representa un identificador que la biblioteca no permite parametrizar, selecciónala de una lista cerrada definida por la aplicación. Valida tipos, formatos y tamaños según el dominio, aplica mínimos privilegios y conserva los detalles de errores en registros internos. Escapar comillas por cuenta propia es frágil y eliminar caracteres legítimos deteriora datos como nombres. [OWASP, prevención de inyección SQL](https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html) · [MITRE, CWE-89](https://cwe.mitre.org/data/definitions/89.html)

### Guion para la clase

1. Explica el flujo de datos desde la interfaz hasta el servidor Rust y Supabase.
2. Resume qué causa la inyección SQL, qué la distingue de XSS y CSRF, y por qué el origen del navegador se controla con CORS.
3. Muestra las pruebas defensivas en la terminal. Señala que el apóstrofo se conserva literalmente, el marcado inerte se representa como texto, Fiber devuelve 403 sin token CSRF y el origen ajeno se rechaza.
4. Explica las diferencias entre autenticar una solicitud, controlar si su origen puede usar la API y proteger una mutación que recibe cookies.
5. Cierra con lo que se verificó localmente y las comprobaciones pendientes en el entorno de despliegue.

La sección de la asignación que pide reproducir un ataque contra una versión vulnerable, mostrar el antes y después y adjuntar capturas o video queda pendiente. El guion incluye una demostración defensiva reproducible. La coordinación y exposición ante la clase corresponden al equipo.

### Inventario de archivos

| Estado | Archivo | Cambio |
| --- | --- | --- |
| Creado | `docs/SEGURIDAD.md` | Documentación, investigación, guion e inventario. |
| Creado | `prototipo/supabase/functions/_shared/seguridad-http.ts` | Política de orígenes y procesamiento de solicitudes para ambas funciones. |
| Creado | `prototipo/supabase/functions/_shared/seguridad-http.test.ts` | Pruebas de CORS, formato JSON y llamadas nativas. |
| Creado | `prototipo/tests/seguridad/titulo.test.ts` | Regresión de escape del título de un objetivo en Svelte. |
| Modificado | `README.md` | Enlace a la documentación de seguridad. |
| Modificado | `prototipo/supabase/functions/canjear-codigo/index.ts` | Usa la política compartida. |
| Modificado | `prototipo/supabase/functions/recibir-reporte/index.ts` | Usa la política compartida. |
| Modificado | `prototipo/supabase/functions/canjear-codigo/README.md` | Documenta la lista de orígenes y el despliegue con el módulo compartido. |
| Modificado | `prototipo/supabase/functions/recibir-reporte/README.md` | Documenta la lista de orígenes y el despliegue con el módulo compartido. |
| Modificado | `prototipo/servidor-rs/src/lib.rs` | Rechaza solicitudes con `Origin` en la API para clientes nativos. |
| Modificado | `prototipo/servidor-rs/tests/http.rs` | Comprueba el rechazo por origen y la conservación de texto en SQLite. |
| Modificado | `prototipo/fiber-rs/src/security.rs` | Amplía la prueba de la cookie y del requisito CSRF. |
| Modificado | `prototipo/src-tauri/tauri.conf.json` | Refuerza la CSP del escritorio. |
| Eliminado | Ninguno | Se retiró el CORS con comodín de las funciones existentes. |


Archivos de la revisión adicional:

| Estado | Archivo | Cambio |
| --- | --- | --- |
| Creado | `prototipo/supabase/functions/_shared/limites.ts` | Lectura acotada de JSON y límite de intentos por instancia. |
| Creado | `prototipo/supabase/functions/_shared/limites.test.ts` | Pruebas de tamaño real, formato, IP y ventanas. |
| Creado | `prototipo/supabase/cambios-10.sql` | Contador persistente atómico y permisos restringidos. |
| Creado | `prototipo/supabase/pruebas-seguridad.sql` | Verificación del contador en una transacción que se revierte. |
| Modificado | `prototipo/supabase/functions/canjear-codigo/index.ts` | Límites de lectura y de intentos antes del canje. |
| Modificado | `prototipo/supabase/functions/recibir-reporte/index.ts` | Límites, consentimiento booleano y respuesta `503` si falla el contador persistente. |
| Modificado | `prototipo/supabase/functions/canjear-codigo/README.md` y `prototipo/supabase/functions/recibir-reporte/README.md` | Requisitos y límites de las funciones. |
| Modificado | `docs/SEGURIDAD.md` | Hallazgos, validación e inventario. |
| Eliminado | Ninguno | |
