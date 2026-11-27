# OWASP Top 10:2025 aplicado a Quimera

Fecha: 24 de noviembre de 2026.
Rama de documentación: `docs/integraciones-seguridad-proyecto`.
Base de código de este análisis: `integrado`, commit `903a7bf`.

## 1. Alcance y fuentes

Este documento relaciona las diez categorías solicitadas con controles presentes en Quimera, evidencia verificable y acciones pendientes. La incorporación es documental: no instala controles nuevos, cambia la autenticación ni acredita que todas las categorías estén resueltas en producción.

Fuentes utilizadas:

- [OWASP Top 10:2025, publicación oficial](https://owasp.org/Top10/2025/).
- [Índice del repositorio oficial consultado](https://github.com/OWASP/Top10/blob/3a31f35346c3f4e90f350395124382fa53af2afe/2025/docs/en/index.md). La clasificación se contrastó con esa fuente; también se consultaron los capítulos A01, A03, A09 y A10. El sitio web directo devolvió 403 desde el entorno de trabajo.
- Presentación adjunta **Seguridad_Express (3).pptx**, 27 diapositivas, utilizada como material educativo sobre autenticación, autorización, criptografía, sesiones y endurecimiento. El archivo original no se incorpora al repositorio.
- [Registro de integraciones](INTEGRACIONES-SEGURIDAD-Y-PROYECTO.md), [seguridad del proyecto](SEGURIDAD.md), [auditoría del 24 de noviembre](AUDITORIA_2026-11-24.md) y código citado en cada categoría.

Los estados describen cobertura parcial y disponibilidad de evidencia. Un control en código no demuestra que una migración esté desplegada, que una alerta esté operativa o que una prueba de penetración haya sido aprobada. OWASP Top 10 es una referencia de riesgos, no una certificación ni una lista exhaustiva de requisitos.

Los procedimientos para comprobar estos controles están en [operación y validación](SEGURIDAD-OPERACION-Y-VALIDACION.md). La extracción de la presentación y los cambios de esta documentación se explican en el [registro del trabajo realizado](REGISTRO-TRABAJO-REALIZADO.md).

## 2. Matriz general de cobertura

| Categoría | Riesgo aplicado a Quimera | Controles identificados | Estado y brecha principal |
| --- | --- | --- | --- |
| A01:2025 — Pérdida de Control de Acceso, incluye SSRF | Leer datos de otros usuarios, aprobar misiones sin permiso o usar el navegador privilegiado para acceder a destinos indebidos. | Roles, RLS, aislamiento por cuenta, comprobación de alcance y política de destinos locales. | Parcial: verificar permisos desplegados y restringir el acceso a los servicios locales autorizados del proyecto. |
| A02:2025 — Configuración de Seguridad Incorrecta | Orígenes, permisos, CSP, servicios o workflows mal configurados. | CSP, permisos Tauri, orígenes CORS explícitos y HTTPS para el servidor remoto. | Parcial: revisar cada despliegue y actualizar los filtros de CI a las ramas vigentes. |
| A03:2025 — Fallas en la Cadena de Suministro de Software | Incorporar dependencias, acciones de CI o artefactos comprometidos. | Lockfiles, instalación congelada, auditorías y Gitleaks configurados. | Parcial: confirmar auditorías recientes, procedencia y fijación inmutable de acciones. |
| A04:2025 — Fallas Criptográficas | Exponer tokens, claves o datos sensibles; confundir hash con cifrado. | TLS, llavero, hash de tokens y firma de actualizaciones. | Parcial: verificar gestión de claves, protección en reposo y configuración del proveedor de identidad. |
| A05:2025 — Inyección | Interpretar datos como SQL, HTML o comandos. | SQL parametrizado, escape Svelte, validación y alcance de ejecución. | Parcial: ampliar la revisión de comandos, plantillas y salidas que llegan al navegador. |
| A06:2025 — Diseño Inseguro | Diseñar flujos sin límites de confianza, aprobación o recuperación seguros. | Roles, confirmaciones, separación de funciones, límites y evidencia de misiones. | Parcial: completar modelos de amenazas y validar los límites reales entre agentes y procesos. |
| A07:2025 — Fallas de Autenticación | Suplantar cuentas, reutilizar códigos o mantener sesiones comprometidas. | Supabase Auth, QR con expiración, Bearer local y límites en rutas concretas. | Parcial: verificar MFA, recuperación, revocación y controles específicos del inicio de sesión. |
| A08:2025 — Fallas en la Integridad del Software o de los Datos | Instalar actualizaciones alteradas o aceptar evidencia/manifiestos incompletos. | Llave pública del updater, firmas, auditoría y control del diff. | Parcial: completar actualización real e integrar la corrección de publicación `8dbb0d7`. |
| A09:2025 — Fallas en el Registro, Alerta y Monitoreo de Seguridad | No detectar ni responder a accesos, aprobaciones o fallos sospechosos. | Registros de auditoría, actor/origen de aprobaciones y evidencia de ejecución. | Parcial: no se acredita un sistema de alertas, umbrales y respuesta operativa completo. |
| A10:2025 — Manejo Inadecuado de Condiciones Excepcionales | Continuar sin controles al fallar un servicio, agotar recursos o dejar estado inconsistente. | Errores HTTP definidos, cancelación de lecturas, transacciones y bloqueo ante fallos concretos. | Parcial: ampliar pruebas de caídas, concurrencia, interrupciones y recuperación. |

## 3. Análisis por categoría

### A01:2025 — Pérdida de Control de Acceso (Broken Access Control, incluye SSRF)

**Qué se protege.** Datos, archivos, dispositivos y acciones que solo deben estar disponibles para una identidad y un rol autorizados. OWASP 2025 incluye CWE-918, Server-Side Request Forgery, dentro de esta categoría.

**Implementado en el repositorio:**

- Políticas RLS basadas en `auth.uid()`, roles y relación con los trabajos en el [esquema de Supabase](../prototipo/supabase/esquema.sql) y sus migraciones.
- Autenticación y aislamiento de consultas por cuenta en el [servidor Rust](../prototipo/servidor-rs/src/lib.rs).
- Confirmación de acciones sensibles en [objetivos Tauri](../prototipo/src-tauri/src/objetivos.rs) y comprobación de archivos autorizados en [scope_audit.rs](../prototipo/fiber-rs/src/scope_audit.rs).
- Restricción de destinos del inspector a loopback y rechazo de credenciales en URL en [policy.rs](../navegador/design-mode/src/policy.rs); validación de navegación y solicitudes en [browser.rs](../navegador/design-mode/src/browser.rs).

**Evidencia y pendiente.** Hay [pruebas HTTP](../prototipo/servidor-rs/tests/http.rs) y pruebas de destinos engañosos en el módulo de política. Deben verificarse RLS y permisos con dos usuarios/roles reales y operaciones sobre recursos ajenos. La lista de loopback reduce destinos remotos, pero no autoriza por sí misma cualquier puerto o servicio local: falta comprobar la vinculación con el servidor del proyecto, los destinos finales, la resolución de nombres y las redirecciones.

### A02:2025 — Configuración de Seguridad Incorrecta (Security Misconfiguration)

**Implementado en el repositorio:**

- CSP y capacidades de la aplicación en [tauri.conf.json](../prototipo/src-tauri/tauri.conf.json) y [capabilities/default.json](../prototipo/src-tauri/capabilities/default.json).
- Lista exacta de orígenes, métodos y encabezados en [seguridad-http.ts](../prototipo/supabase/functions/_shared/seguridad-http.ts).
- HTTPS obligatorio fuera de loopback y ausencia de redirecciones autenticadas en [transporte.rs](../prototipo/src-tauri/src/quimera/transporte.rs).

**Evidencia y pendiente.** Las pruebas de CORS están en [seguridad-http.test.ts](../prototipo/supabase/functions/_shared/seguridad-http.test.ts). Verificar los valores reales de configuración, la separación desarrollo/producción, la exposición de servicios y los permisos mínimos. La CSP permite estilos inline: no debe describirse como una política que los bloquea por completo. HSTS y cabeceras del sitio web dependen de su despliegue y no quedan demostrados por la CSP de Tauri. Los filtros push/PR del [workflow de seguridad](../.github/workflows/seguridad.yml) conservan nombres de ramas anteriores a `integrado`.

### A03:2025 — Fallas en la Cadena de Suministro de Software (Software Supply Chain Failures)

**Implementado en el repositorio:**

- Versionado de `bun.lock` y `Cargo.lock`, e instalación `bun install --frozen-lockfile` en CI.
- Gitleaks, auditoría Rust y pruebas de seguridad configurados en [seguridad.yml](../.github/workflows/seguridad.yml).
- Auditorías y actualizaciones de dependencias registradas en [SEGURIDAD.md](SEGURIDAD.md).

**Evidencia y pendiente.** La configuración puede inspeccionarse en Git, pero los resultados históricos no prueban que todas las dependencias actuales estén libres de avisos. Revisar dependencias transitivas, procedencia de herramientas y artefactos, permisos de CI, acciones referenciadas mediante versiones mutables y plan de respuesta a vulnerabilidades. No se acredita una SBOM ni atestación de procedencia de los instaladores. La revisión de dependencias debe complementarse con el análisis del proceso de construcción y distribución.

### A04:2025 — Fallas Criptográficas (Cryptographic Failures)

**Implementado en el repositorio:**

- Token local almacenado en el [llavero del sistema](../prototipo/src-tauri/src/quimera/token.rs) y hash SHA-256 del token en el servidor.
- HMAC-SHA256 para el token CSRF de [Fiber](../prototipo/fiber-rs/src/security.rs).
- TLS para servicios remotos, firma de artefactos y llave pública del actualizador.

**Evidencia y pendiente.** Distinguir hash, cifrado y codificación: Base64 no protege secretos; un hash de evidencia no es cifrado ni firma digital; firmar una actualización no cifra su contenido. SHA-256 se usa aquí para tokens, no como propuesta para almacenar contraseñas humanas. Las contraseñas de usuario se delegan a Supabase Auth; no se verificaron sus algoritmos, parámetros o políticas de producción. Los permisos `0600`/`0700` de SQLite tampoco acreditan cifrado de datos en reposo. El uso de AES-GCM, KMS y rotación descrito en la presentación es una referencia de diseño, no una implementación confirmada en Quimera.

### A05:2025 — Inyección (Injection)

**Implementado en el repositorio:**

- Consultas parametrizadas con `rusqlite` en el [servidor local](../prototipo/servidor-rs/src/lib.rs).
- Escape de texto Svelte, comprobado en [titulo.test.ts](../prototipo/tests/seguridad/titulo.test.ts).
- Validación de JSON, límites de tamaño y campos de los endpoints públicos.
- Comprobación del alcance de archivos en Fiber y pruebas de rutas sensibles del inspector.

**Evidencia y pendiente.** Revisar de forma diferenciada SQL, HTML, comandos de sistema y plantillas. Los datos de usuario no deben convertirse en código de shell ni en fragmentos HTML sin un contrato seguro. La prueba del título y las [pruebas HTTP](../prototipo/servidor-rs/tests/http.rs) cubren comportamientos concretos; no acreditan automáticamente todos los puntos de entrada ni todas las herramientas de los agentes.

### A06:2025 — Diseño Inseguro (Insecure Design)

**Implementado en el repositorio:**

- Separación de identidad, rol, recurso y aprobación de acciones.
- Confirmación para continuar/aprobar misiones, alcance autorizado, registro de evidencia y bloqueo del auditor ante diffs truncados.
- Límites de uso de endpoints y estados de ejecución/recuperación de objetivos.

**Evidencia y pendiente.** Consultar [AUDITORIA_2026-11-24.md](AUDITORIA_2026-11-24.md), contrastando cada hallazgo con el código y sus correcciones posteriores. Completar un modelo de amenazas para escritorio, servidor local, agentes, repositorios inspeccionados y Supabase. Verificar independencia efectiva entre implementador y auditor, identificación del servidor local antes de enviar credenciales, resistencia a instrucciones maliciosas dentro del proyecto y recuperación tras cancelaciones. El aislamiento nativo de Fiber no está implementado para Linux.

### A07:2025 — Fallas de Autenticación (Authentication Failures)

**Implementado en el repositorio:**

- Inicio/cierre de sesión y comprobación de rol mediante [authEscritorio.svelte.ts](../prototipo/src/lib/estado/authEscritorio.svelte.ts).
- Cliente Supabase con persistencia de sesión y renovación automática en [supabase.ts](../prototipo/src/lib/supabase.ts).
- Vinculación QR, código con expiración y canje mediante la [Edge Function](../prototipo/supabase/functions/canjear-codigo/index.ts).
- Bearer token para la API local y límites de emparejamiento o canje según el endpoint.

**Evidencia y pendiente.** Revisar MFA, recuperación, revocación de sesiones/dispositivos, reautenticación de operaciones sensibles y límites por cuenta e IP del inicio de sesión. Los límites de reportes o del canje QR no demuestran que el login de Supabase tenga la misma protección. La presentación recomienda Argon2id, políticas de contraseñas y rotación de refresh tokens; no se acreditan esas configuraciones concretas del proveedor. Tampoco se ha comprobado que todos los tokens de sesión se almacenen en memoria o en cookies HttpOnly: el llavero documentado corresponde al token local de Quimera.

### A08:2025 — Fallas en la Integridad del Software o de los Datos (Software or Data Integrity Failures)

**Implementado en el repositorio:**

- Plugin de actualización y llave pública en Tauri; artefactos de actualización habilitados en la base integrada.
- Registro de auditoría y hash de evidencia en [cambios-11-iso.sql](../prototipo/supabase/cambios-11-iso.sql).
- Diff de misión mediante índice temporal y rechazo de auditorías favorables con evidencia truncada.

**Evidencia y pendiente.** La verificación criptográfica del instalador corresponde al actualizador; no se ha completado su prueba real de extremo a extremo. Un hash guardado junto a un registro no es una firma independiente ni prueba de integridad frente a un administrador con control de toda la base. La corrección [8dbb0d7](https://github.com/Osarii/Castor/commit/8dbb0d7), con validación del manifiesto, plataformas, firmas presentes y archivos antes de publicar, no pertenece a la base `903a7bf` documentada aquí. Su integración y ejecución real deben confirmarse. La cadena de suministro A03 y la integridad A08 se complementan y no son intercambiables.

### A09:2025 — Fallas en el Registro, Alerta y Monitoreo de Seguridad (Security Logging and Alerting Failures)

**Implementado en el repositorio:**

- Registro de actor, rol, acción, entidad, fecha y evidencia en la migración de auditoría.
- Auditoría de reportes, registro del origen de aprobaciones y evidencia de corridas de Fiber.
- Diagnósticos de fallos de agentes y artefactos de errores de las pruebas de interfaz.

**Evidencia y pendiente.** La documentación y los registros no demuestran la existencia de alertas operativas. Definir eventos prioritarios, umbrales, responsables, tiempos de respuesta y pruebas de recepción de alertas. Revisar permisos, retención, integridad y disponibilidad de los logs; evitar contraseñas, tokens, datos personales innecesarios y salida no saneada de agentes. El monitoreo debe permitir actuar sobre accesos denegados repetidos, cambios de permisos, fallos de firma, bloqueos del auditor y fallos persistentes de servicios. Una falla de CI es evidencia técnica, no un sistema completo de detección y respuesta.

### A10:2025 — Manejo Inadecuado de Condiciones Excepcionales (Mishandling of Exceptional Conditions)

**Implementado en el repositorio:**

- Lectura acotada y cancelación del cuerpo HTTP, con rechazo de formato/tamaño inválido en [limites.ts](../prototipo/supabase/functions/_shared/limites.ts).
- Respuesta `503` y detención del reporte si falla su contador persistente en [recibir-reporte](../prototipo/supabase/functions/recibir-reporte/index.ts).
- Transacciones en operaciones del servidor Rust y recuperación de objetivos huérfanos.
- Limpieza de archivos tras error de escritura de capturas y rechazo de sobrescritura en [capture_export.rs](../prototipo/src-tauri/src/capture_export.rs).

**Evidencia y pendiente.** Añadir o repetir pruebas de caída de Supabase, timeouts, disco lleno, JSON truncado, concurrencia, cancelación y reinicio entre operaciones. Confirmar que no se concedan permisos, aprueben misiones o publiquen versiones cuando falla una comprobación obligatoria. Verificar liberación de recursos y consistencia del estado tras excepciones, preservando detalles útiles para el operador y mensajes adecuados para el cliente. La existencia de bloques `try/catch` no demuestra por sí sola un manejo seguro.

## 4. Aplicación de la presentación adjunta al proyecto

Los ejemplos de Express se usan como referencias conceptuales. No se añaden Express, Helmet, Redis, Zod, Argon2 o una implementación JWT nueva por documentar la presentación: Quimera tiene una arquitectura Tauri/Rust/Supabase.

| Contenido de Seguridad_Express (3).pptx | Diapositivas | Relación OWASP | Aplicación o pendiente en Quimera |
| --- | --- | --- | --- |
| Autenticación frente a autorización, defensa en capas | 4–6 | A01, A02, A06, A07 | Distinguir comprobación de identidad, rol y propiedad; contrastar frontend, Rust y RLS. |
| Hash, cifrado, codificación y contraseñas | 8–11 | A04, A07 | SHA-256/HMAC para sus usos concretos y llavero; revisar contraseña y cifrado en reposo con el proveedor y el despliegue. |
| Ciclo de vida, login, recuperación y MFA | 13–16 | A07, A09, A10 | Supabase Auth y QR presentes; MFA, recuperación, alertas y políticas efectivas pendientes de comprobación. |
| Sesiones, cookies, JWT, expiración y renovación | 18–23 | A04, A07, A08 | Revisar el almacenamiento y revocación de sesiones del SDK y la configuración de Supabase; no afirmar controles propios de algoritmo, issuer o audience sin verificarlos. |
| Roles, propiedad de recursos y endurecimiento | 25–27 | A01, A02, A05, A09 | RLS, autorización nativa, CORS, CSP, validación y logs como controles equivalentes en esta arquitectura. |

Las cookies de Fiber son locales y su configuración debe evaluarse con ese contexto; no deben describirse como prueba de que todas las sesiones web usan cookies `Secure`. Las recomendaciones sobre HTTPS/HSTS del material requieren además verificar el despliegue web real.

## 5. Plan de comprobación priorizado

Las prioridades siguientes ordenan la revisión propuesta; no son puntuaciones de vulnerabilidades confirmadas.

| Prioridad | Acción verificable | Categorías | Criterio de cierre |
| --- | --- | --- | --- |
| P1 | Probar permisos con identidades/roles distintos y recursos ajenos. | A01, A07 | Se rechazan lectura, modificación y aprobación no autorizadas en backend y base desplegada. |
| P1 | Validar destinos del inspector y vinculación con el servidor del proyecto. | A01, A06 | Destinos no autorizados, puertos ajenos y redirecciones indebidas se bloquean en las rutas relevantes. |
| P1 | Completar una actualización firmada real y comprobar rechazo de un artefacto alterado en un entorno de prueba. | A03, A04, A08 | Publicación completa, verificación de firma e instalación de la versión prevista; rechazo de alteraciones. |
| P1 | Probar fallos de controles obligatorios. | A06, A10 | No se continúa al fallar autenticación, autorización, contador, firma o auditoría. |
| P2 | Revisar configuración de autenticación y recuperación en Supabase. | A04, A07 | Política documentada, revocación comprobada y decisión explícita sobre MFA y sesiones. |
| P2 | Ejecutar auditorías actuales y alinear CI con `integrado`. | A02, A03 | Resultados recientes revisados y workflow activado en las ramas/PR previstos. |
| P2 | Definir y ejercitar alertas y respuesta a incidentes. | A09, A10 | Alertas recibidas por responsables identificados, con escalamiento y evidencias. |
| P2 | Probar restauración, purga, anonimización y permisos de logs. | A04, A06, A09 | Procedimientos reproducibles y resultados documentados con cuentas/datos de prueba. |

## 6. Evidencia y actualización del documento

- Este cambio solo añade documentación. No se ejecutaron nuevas pruebas funcionales, auditorías de dependencias ni pruebas de penetración para declarar cobertura OWASP.
- Los resultados históricos y comandos de repetición están en el [registro de integraciones](INTEGRACIONES-SEGURIDAD-Y-PROYECTO.md#6-evidencia-de-verificaciones-realizadas).
- Para pruebas HTTP, consultar [http.rs](../prototipo/servidor-rs/tests/http.rs); para CORS y tamaño de solicitudes, [seguridad-http.test.ts](../prototipo/supabase/functions/_shared/seguridad-http.test.ts) y [limites.test.ts](../prototipo/supabase/functions/_shared/limites.test.ts).
- Para archivos y rutas del inspector, consultar [workflow.rs](../navegador/design-mode/tests/workflow.rs) y [history_capture.rs](../navegador/design-mode/tests/history_capture.rs).
- Los hallazgos confirmados deben registrarse con versión, ruta, evidencia, impacto, corrección y verificación. Los controles pendientes se mantienen como pendientes hasta completar su comprobación.
