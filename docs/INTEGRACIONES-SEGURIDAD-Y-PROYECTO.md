# Registro de integraciones de seguridad y mejoras del proyecto Quimera

Fecha de revisión: 24 de noviembre de 2026.
Base examinada: rama principal `integrado`, commit `903a7bf`.

Este informe reúne las medidas incorporadas al proyecto y las mejoras tramitadas durante esta colaboración. La atribución individual se consulta en los autores y revisiones de Git. El documento distingue el código que forma parte de la base examinada, las comprobaciones realizadas y los cambios que aún requieren integración o despliegue.

Para los procedimientos de configuración y prueba, consultar [operación y validación de seguridad](SEGURIDAD-OPERACION-Y-VALIDACION.md). El [registro detallado del trabajo](REGISTRO-TRABAJO-REALIZADO.md) explica el motivo y alcance de las correcciones y de las últimas entregas documentales.

## 1. Resumen de lo integrado

Quimera reúne una aplicación Tauri/Svelte, una API local Rust/SQLite, el motor de agentes Fiber y servicios de Supabase. Las integraciones de seguridad cubren autenticación, autorización, protección de credenciales, validación de entradas, transporte, privacidad, ejecución de agentes y actualizaciones.

Las mejoras asociadas incluyen un panel de proyectos minimizable, navegación en la parte inferior del riel, correcciones del inspector y la exportación de capturas, pruebas de interfaz y ajustes del flujo de lanzamiento. Estas funciones se adaptaron al diseño existente de `claude/ui-logica` y posteriormente se consolidaron en `integrado`.

El detalle de las diez categorías, incluida SSRF en A01 y el manejo de condiciones excepcionales en A10, se encuentra en [OWASP Top 10:2025 aplicado a Quimera](OWASP-TOP-10-2025.md). Ese documento incorpora la presentación adjunta como referencia educativa y distingue cobertura de código y verificación de despliegue.

## 2. Medidas de seguridad presentes en el código

| Área | Integración y finalidad | Evidencia principal | Límite de la evidencia |
| --- | --- | --- | --- |
| Autenticación | Supabase Auth para iniciar sesión y comprobación del rol FDE en escritorio. | [Estado de autenticación](../prototipo/src/lib/estado/authEscritorio.svelte.ts) | La configuración y las sesiones reales de producción requieren comprobación. |
| Autorización | Roles `empresario` y `fde`, políticas RLS y controles de cambios de propietario y estado. | [Esquema](../prototipo/supabase/esquema.sql), [controles de trabajos](../prototipo/supabase/cambios-03.sql) | Las migraciones deben estar aplicadas en la base usada por la aplicación. |
| Credenciales locales | El token de la API local se guarda en el llavero del sistema; el servidor compara su hash SHA-256 y comprueba la cuenta. | [Llavero](../prototipo/src-tauri/src/quimera/token.rs), [servidor](../prototipo/servidor-rs/src/lib.rs) | El llavero protege ese token local; no implica que todos los datos de la aplicación estén cifrados. |
| Archivos locales | Permisos Unix `0600` para SQLite y `0700` para su directorio. | [Servidor y pruebas de permisos](../prototipo/servidor-rs/src/lib.rs) | Los permisos de archivo no equivalen a cifrado de la base de datos. |
| Inyección SQL | Consultas parametrizadas y validación de tipos, campos y tamaños. | [Servidor SQLite](../prototipo/servidor-rs/src/lib.rs), [pruebas HTTP](../prototipo/servidor-rs/tests/http.rs) | Las pruebas cubren las operaciones ejercitadas, no todas las consultas futuras. |
| XSS y recursos web | Escape de texto con Svelte y CSP en Tauri para limitar recursos, scripts, objetos y URL base. | [Prueba del título](../prototipo/tests/seguridad/titulo.test.ts), [configuración Tauri](../prototipo/src-tauri/tauri.conf.json) | La CSP corresponde a la aplicación de escritorio; el sitio web necesita su propia configuración de despliegue. |
| CSRF y orígenes | Fiber comprueba Host/Origin, cookie `HttpOnly; SameSite=Strict` y token CSRF HMAC-SHA256. La API nativa rechaza solicitudes con `Origin`. | [Seguridad de Fiber](../prototipo/fiber-rs/src/security.rs), [API nativa](../prototipo/servidor-rs/src/lib.rs) | Rechazar `Origin` complementa la autenticación; no la sustituye. |
| CORS y formato HTTP | Las Edge Functions usan orígenes exactos, métodos permitidos, JSON y respuestas sensibles con `Cache-Control: no-store`. | [Política HTTP compartida](../prototipo/supabase/functions/_shared/seguridad-http.ts) | `CASTOR_ORIGENES_PERMITIDOS` debe coincidir con los clientes desplegados. |
| Abuso y adjuntos | Límites de intentos, cuerpos HTTP, número de archivos, bytes, dimensiones y memoria de imágenes; el reporte rechaza continuar si falla su contador persistente. | [Límites](../prototipo/supabase/functions/_shared/limites.ts), [recepción de reportes](../prototipo/supabase/functions/recibir-reporte/index.ts), [contador y permisos](../prototipo/supabase/cambios-10.sql) | El límite del canje sigue siendo por instancia; el límite persistente depende de la migración y del servicio. |
| Transporte | HTTPS fuera de loopback, rechazo de credenciales/parámetros en la URL del servidor y bloqueo de redirecciones autenticadas. | [Transporte del cliente](../prototipo/src-tauri/src/quimera/transporte.rs) | Debe comprobarse con el servidor y la aplicación empaquetada de cada plataforma. |
| Auditoría y privacidad | Migración con registro de actor, acción, entidad, fecha y hash de evidencia; bloqueo de modificaciones del registro, trazabilidad del consentimiento y funciones de purga y anonimización. | [Migración ISO y privacidad](../prototipo/supabase/cambios-11-iso.sql) | Un hash de evidencia no es una firma digital independiente. La aplicación de la migración y la programación de la purga deben verificarse. |
| Agentes y archivos | Comprobación de alcance autorizado, confirmación de acciones de misión, controles de rutas/enlaces simbólicos e implementaciones de aislamiento para Windows/macOS. | [Aislamiento](../prototipo/fiber-rs/src/isolation/mod.rs), [confirmaciones](../prototipo/src-tauri/src/objetivos.rs), [lectura de fuentes](../navegador/design-mode/src/source.rs) | No hay implementación nativa de aislamiento de Fiber para Linux. La protección efectiva necesita pruebas en cada plataforma compatible. |
| Dependencias y secretos | Workflow de Gitleaks, auditoría Rust y pruebas de seguridad; revisiones documentadas de dependencias. | [Workflow de seguridad](../.github/workflows/seguridad.yml), [documentación de seguridad](SEGURIDAD.md) | La existencia del workflow no acredita una ejecución reciente aprobada ni ausencia actual de vulnerabilidades. |
| Actualizaciones | Plugin de actualización, llave pública, generación de archivos firmados y secretos de firma gestionados por GitHub Actions. | [Cliente de actualización](../prototipo/src/lib/servicios/actualizacion.ts), [Tauri](../prototipo/src-tauri/tauri.conf.json), [lanzamiento](../.github/workflows/lanzamiento.yml) | La descarga, verificación criptográfica e instalación deben comprobarse de extremo a extremo. |

La documentación del proyecto relaciona estos controles con ISO/IEC 27001, 25010 y 27701. Ese mapeo técnico no constituye una certificación organizacional ni una auditoría independiente. El detalle está en [SEGURIDAD.md](SEGURIDAD.md).

## 3. Correcciones de ejecución y auditoría de agentes

La integración de la auditoría del 24 de noviembre incorporó cambios relevantes para proteger el trabajo del usuario:

- Obtención del diff mediante un índice Git temporal, evitando modificar el índice del repositorio del usuario al recoger evidencia.
- Bloqueo de un resultado de auditoría favorable cuando el diff entregado al auditor está truncado.
- Confirmación explícita para continuar o aprobar tareas, con registro del origen y la hora de la aprobación.
- Recuperación de misiones huérfanas al iniciar la aplicación y mejoras del diagnóstico de fallos del supervisor.
- Corrección del contrato `baseCommit` entre interfaz y Tauri y de los campos devueltos al listar objetivos.

Evidencia: commit `2d96b13`, [informe de auditoría](AUDITORIA_2026-11-24.md), [evidencia de Fiber](../prototipo/fiber-rs/src/evidence.rs), [proveedores](../prototipo/fiber-rs/src/proveedor_real.rs) y [comandos de objetivos](../prototipo/src-tauri/src/objetivos.rs).

El informe de auditoría conserva hallazgos y preguntas de su fecha. Su listado completo no debe interpretarse como una relación de problemas todavía abiertos: cada punto requiere contrastarse con las correcciones posteriores.

## 4. Mejoras funcionales e integraciones asociadas

### Proyectos y navegación

- Panel de proyectos minimizable utilizando el estado del árbol existente.
- Accesos de navegación situados en la parte inferior del riel.
- Comportamiento adaptado a escritorio, móvil y teclado.
- Corrección de la cuadrícula para que el contenido central conserve su ancho al ocultar el árbol.
- Conservación del actualizador, las vistas de fases, tareas, cambios y reportes de la rama de interfaz.

Evidencia: [Riel](../prototipo/src/lib/shell/Riel.svelte), [Ventana](../prototipo/src/lib/shell/Ventana.svelte) y [aplicación](../prototipo/src/App.svelte).

### Inspector y capturas

- Conservación de la selección durante el intervalo de actualización automática al anotar.
- Control de solicitudes de inspección para que el movimiento del puntero no sustituya una selección en curso.
- Selección coherente desde la vista previa, el selector CSS y el explorador de elementos.
- Exportación de la vista, del elemento seleccionado y de capturas con trazos.
- Guardado nativo de PNG en Descargas, validación de tipo/tamaño y creación de archivos sin sobrescritura.
- Mensajes de resultado y error con posibilidad de reintentar.
- Retirada de la opción de motor estático Lodge de la interfaz de Diseño; sus componentes de prueba y el código experimental del repositorio se conservan.

Evidencia: [DesignMode](../prototipo/src/lib/modulos/design/DesignMode.svelte), [vista dinámica](../prototipo/src/lib/modulos/design/DynamicPreview.svelte), [exportación](../prototipo/src/lib/modulos/design/exportPreview.ts) y [persistencia PNG](../prototipo/src-tauri/src/capture_export.rs).

### Pruebas y preparación del entorno

- Instalación y uso comprobados de Bun 1.4.5 y Rust 1.90 en el entorno de desarrollo utilizado durante la colaboración.
- Configuración de Playwright con Node y preparación explícita de las entradas de prueba de Vite para evitar `504 Outdated Optimize Dep` en arranques sin caché.
- Capturas y trazas de fallos conservadas como artefactos del workflow de interfaz.
- Compatibilidad del truncado UTF-8 de los diffs con Rust 1.90 y prueba con caracteres multibyte.
- Ampliación del tiempo de la prueba de seguridad del título para permitir la inicialización de Vite, conservando las comprobaciones contra XSS.

Evidencia: [configuración Vite de pruebas](../prototipo/vite.design.config.ts), [Playwright](../prototipo/playwright.design.config.ts), [pruebas de navegador](../prototipo/tests/design/browser.pw.ts) y [workflow Design Mode](../.github/workflows/design-mode.yml).

La preparación del entorno no demuestra que una instalación nueva o la aplicación Tauri completa funcionen en todas las plataformas. Tampoco ejecuta misiones reales ni valida credenciales de producción.

## 5. Estado del lanzamiento y corrección pendiente de integración

La base `903a7bf` incorpora el lanzamiento manual o por etiqueta, la validación del formato de versión y la selección de un runner Intel vigente para macOS. Un envío de código o de una etiqueta solicita una ejecución; no prueba que el release se haya publicado.

Existe además una corrección posterior en el commit [8dbb0d7](https://github.com/Osarii/Castor/commit/8dbb0d7), que **no forma parte de la base examinada de este informe**:

- Resolución del borrador por versión mediante el listado autenticado de releases.
- Validación del ID y prevención de cambios sobre releases ya publicados.
- Comprobación de `latest.json`, su versión, las tres plataformas, las firmas presentes y los instaladores cargados antes de publicar.
- Activación de `bundle.createUpdaterArtifacts` en la rama corregida y reintentos para solicitudes transitorias a GitHub.
- Pruebas automatizadas de la lógica de publicación.

Evidencia de esa corrección: [script de publicación](https://github.com/Osarii/Castor/blob/8dbb0d7/.github/scripts/publicar-release.cjs) y [sus pruebas](https://github.com/Osarii/Castor/blob/8dbb0d7/.github/scripts/publicar-release.test.cjs).

La comprobación de firmas presentes en el manifiesto no equivale a verificar criptográficamente cada archivo. El actualizador realiza esa verificación al instalar usando la llave pública configurada. Para aplicar una modificación de workflow se necesita una ejecución nueva desde el código corregido; reintentar una ejecución antigua conserva su workflow anterior. No se deben mover etiquetas ni reescribir releases publicados.

Este documento no certifica que la versión `0.1.8` esté publicada ni instalada. En la última consulta pública realizada durante el trabajo seguía figurando `0.1.7`; ese dato es histórico y debe consultarse de nuevo para conocer el estado actual. Véase [actualizaciones.md](actualizaciones.md).

## 6. Evidencia de verificaciones realizadas

| Comprobación | Resultado registrado durante la colaboración | Alcance |
| --- | --- | --- |
| Pruebas Bun de la interfaz integrada | 223 aprobadas, 0 fallos. | Validación previa a subir la integración `5a9523a`. |
| Playwright | 8 aprobadas. | Selección, anotación, persistencia, exportación PNG, manejo de errores, panel minimizable y navegación móvil/teclado. Usa fixtures y simulación de IPC para las rutas de escritorio. |
| Fiber | 164 aprobadas en la validación posterior a integrar la auditoría. | Suite ejecutada en Linux; no acredita aislamiento nativo en Windows/macOS. |
| Persistencia de capturas | 2 pruebas aprobadas. | Escritura de PNG, rechazo de datos inválidos y prevención de sobrescritura mediante el módulo Rust probado de forma independiente. |
| Svelte y TypeScript | 0 errores y 0 advertencias. | Revisión de tipos/componentes del código integrado. |
| Compilación web y límite de líneas | Aprobados. | No sustituye una compilación e instalación Tauri por plataforma. |
| Publicación corregida `8dbb0d7` | 16 pruebas locales aprobadas. | API simulada: publicación válida, borrador ausente/ambiguo, ID inválido, versiones, manifiesto, plataformas, firmas e instaladores. No publica un release real. |

Estos resultados son registros de validaciones anteriores. Esta entrega de documentación no vuelve a ejecutar las suites ni afirma que los checks actuales de GitHub estén aprobados. Los registros remotos no pudieron consultarse por la restricción de acceso a la API de GitHub del entorno utilizado.

## 7. Pendientes de verificación y despliegue

1. Confirmar en Supabase la aplicación de las migraciones, las políticas RLS y los permisos de las funciones y del almacenamiento.
2. Verificar los orígenes CORS de los clientes reales, la procedencia confiable de las IP y los límites persistentes en producción.
3. Comprobar la ejecución de las funciones de purga/anonimización y los procedimientos de respaldo y restauración.
4. Validar el aislamiento de agentes y el manejo del llavero en Windows/macOS; Linux carece del aislamiento nativo de Fiber.
5. Completar una prueba real de actualización firmada: publicación, detección, descarga, verificación e instalación.
6. Integrar, cuando corresponda, la corrección de publicación `8dbb0d7`; su presencia en el historial local no la convierte en parte de `903a7bf`.
7. Ejecutar auditorías recientes de dependencias y revisar los avisos documentados del prototipo Servo y otros componentes. Las cifras de auditorías antiguas no prueban ausencia actual de vulnerabilidades.
8. Revisar los filtros de ramas del workflow de seguridad: sus eventos push/PR siguen nombrando `castor-v0.0.2` y `feat/**`, mientras la rama principal consultada ya es `integrado`. La programación semanal y el disparo manual están definidos.
9. Verificar MFA, política de contraseñas y OAuth PKCE antes de describirlos como controles desplegados; la documentación existente los presenta como ampliaciones en curso.

## 8. Trazabilidad de las integraciones

| Commit | Aporte registrado | Estado respecto a `903a7bf` |
| --- | --- | --- |
| `b29bad4`, `86f0184` | Endurecimiento HTTP, pruebas de CORS y documentación defensiva. | Incluidos en el historial integrado. |
| `42b03ad` | Protección del transporte y actualización de dependencias Rust. | Incluido. |
| `bed3e86`, `0c34df5` | Controles de auditoría/privacidad y consolidación de la documentación de seguridad. | Incluidos. |
| `f1c0b36` | Correcciones del inspector y exportación de capturas. | Incluido y adaptado al shell posterior. |
| `91f445c`, `62ecc1a` | Estabilidad de pruebas, persistencia PNG y tiempo de la prueba de seguridad. | Incluidos. |
| `d6f8f25` | Preparación del lanzamiento y organización de Escucha. | Incluido; se conservaron las modularizaciones posteriores de la interfaz. |
| `2d96b13` | Correcciones derivadas de la auditoría de agentes, evidencia y confirmaciones. | Incluido. |
| `657a594`, `9ea02b3`, `5a9523a` | Compatibilidad Rust, adaptación del panel/riel y combinación con cambios concurrentes. | Incluidos. |
| `903a7bf` | Consolidación en la rama principal `integrado`. | Base del informe. |
| `8dbb0d7` | Corrección adicional de validación/publicación de releases. | Fuera de esta base; documentada con su evidencia propia. |

## 9. Cómo repetir las comprobaciones

Desde `prototipo/`, con las dependencias del proyecto instaladas:

```bash
bun install --frozen-lockfile
bun test
bun --bun svelte-check --tsconfig ./tsconfig.json
bun run lineas
bun run build
bun run test:design
cargo test --locked --manifest-path servidor-rs/Cargo.toml
cargo test --locked --manifest-path fiber-rs/Cargo.toml
```

Playwright necesita un Chromium instalado. En el entorno utilizado se indicó su ubicación mediante `CASTOR_TEST_CHROMIUM_BIN=/usr/bin/chromium`; en otro equipo se debe usar la instalación y ruta correspondientes. Las pruebas del publicador se ejecutan desde la raíz con `node --test .github/scripts/publicar-release.test.cjs`, una vez integrado el commit que contiene esos archivos.

Para revisar la procedencia de un cambio se puede utilizar `git show <commit>` y `git log -- <ruta>`. Ningún procedimiento de este informe requiere imprimir claves privadas, tokens ni contraseñas.
