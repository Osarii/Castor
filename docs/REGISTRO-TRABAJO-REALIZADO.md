# Registro del trabajo realizado y de la documentación entregada

Fecha: 24 de noviembre de 2026.
Rama de entrega: `docs/integraciones-seguridad-proyecto`.
Código de referencia de los informes: `integrado`, commit `903a7bf`.

## 1. Propósito y atribución

Este registro explica las solicitudes atendidas durante la colaboración, los cambios correspondientes y sus verificaciones. La autoría individual de cada implementación se consulta en Git. Los controles que ya existían se documentan como parte del proyecto; no se atribuyen todos a una sola persona ni se presentan como funciones creadas al escribir estos informes.

Se separan tres resultados: código implementado, documentación incorporada y comprobaciones pendientes en servicios o equipos reales. Subir una rama, documentar un control y publicar una actualización son acciones distintas.

## 2. Cambios funcionales y de seguridad tramitados

| Solicitud o problema | Cambio realizado | Archivos o evidencia | Verificación y límite |
| --- | --- | --- | --- |
| Preparar el entorno de desarrollo | Instalación y validación de Bun/Rust y del flujo local; instrucciones reutilizables guardadas en la configuración del entorno. | Registro de la colaboración y comandos del informe de integraciones. | Entorno local comprobado; no acredita Supabase de producción ni restauración en un equipo nuevo. |
| Minimizar Proyectos y bajar navegación | Integración del control con el árbol existente y colocación de los accesos abajo en el riel. | [Riel](../prototipo/src/lib/shell/Riel.svelte), [Ventana](../prototipo/src/lib/shell/Ventana.svelte), [App](../prototipo/src/App.svelte); `9ea02b3`. | Pruebas de escritorio, teclado y móvil. Se corrigió la columna de ancho cero al ocultar el árbol. |
| Selección que se perdía en el inspector | Pausa/control del refresco al anotar y coordinación de inspección y selección. | [DesignMode](../prototipo/src/lib/modulos/design/DesignMode.svelte), [DynamicPreview](../prototipo/src/lib/modulos/design/DynamicPreview.svelte); `f1c0b36`. | Prueba de conservación de selección durante el intervalo de refresco. |
| Capturas que no se exportaban | Exportación de vista, elemento y trazos; ruta nativa para guardar PNG en Descargas y mensajes de resultado. | [Exportación](../prototipo/src/lib/modulos/design/exportPreview.ts), [persistencia PNG](../prototipo/src-tauri/src/capture_export.rs), [puente Tauri](../prototipo/src-tauri/src/design.rs). | Pruebas de PNG, no sobrescritura y errores/reintento. Parte del IPC se prueba con simulación; falta prueba completa del escritorio. |
| Retirar el motor estático de la vista de Diseño | Eliminación de la opción Lodge estático y su uso en esa vista. | [DesignMode](../prototipo/src/lib/modulos/design/DesignMode.svelte). | El código experimental y los componentes usados por pruebas se conservan. |
| Fallo de Vite en pruebas | Configuración que examina todas las entradas de prueba antes de servirlas; ejecución de Playwright con Node y evidencias de fallo. | [Vite](../prototipo/vite.design.config.ts), [Playwright](../prototipo/playwright.design.config.ts), [workflow](../.github/workflows/design-mode.yml); `91f445c`. | Se reprodujo `504 Outdated Optimize Dep`; las pruebas pasaron con caché previa y sin ella en las validaciones registradas. |
| Inicio lento de Vite en la prueba de seguridad | Ampliación del timeout de la prueba del título. | [titulo.test.ts](../prototipo/tests/seguridad/titulo.test.ts); `62ecc1a`. | Se conservaron las comprobaciones de escape de HTML. No se deduce de este cambio que todo fallo remoto de CI quede resuelto. |
| Compatibilidad con Rust 1.90 | Truncado de diffs que conserva límites UTF-8 sin depender de una API no estable en esa versión. | [evidence.rs](../prototipo/fiber-rs/src/evidence.rs); `657a594`. | Pruebas con texto multibyte y límites de tamaño. |
| Incorporar el trabajo a la interfaz vigente | Adaptación a `claude/ui-logica` y combinación con correcciones concurrentes de auditoría. | `9ea02b3`, `5a9523a`, consolidación `903a7bf`. | Se conservaron las funciones ya existentes de tareas, fases, reportes y actualizador. |
| Preparar el lanzamiento | Activación manual o por etiqueta, versión validada, runner macOS Intel vigente y conservación de las tres plataformas. | [lanzamiento.yml](../.github/workflows/lanzamiento.yml); `d6f8f25`. | Una etiqueta solicita una ejecución. No certifica publicación ni instalación. |
| Corregir el paso final de publicación | Resolución del borrador por versión, validación del ID, manifiesto, firmas presentes y archivos antes de publicar. | [Commit 8dbb0d7](https://github.com/Osarii/Castor/commit/8dbb0d7). | 16 pruebas locales con API simulada. Esa corrección no forma parte de la base `903a7bf`; no se afirma que haya resuelto una ejecución real cuyo registro no pudo leerse. |

Las medidas base de acceso, SQL, XSS, CSRF, CORS, privacidad y auditoría se detallan en [SEGURIDAD.md](SEGURIDAD.md) y en el [registro de integraciones](INTEGRACIONES-SEGURIDAD-Y-PROYECTO.md). Las correcciones de la auditoría de agentes incluyen trabajo de otros participantes, conservado al integrar las ramas.

## 3. Qué se añadió en las entregas de documentación

### Entrega `00d85ee`: inventario y trazabilidad

- Creación de `INTEGRACIONES-SEGURIDAD-Y-PROYECTO.md` desde la base integrada.
- Inventario de controles con rutas de implementación y límites de evidencia.
- Registro de mejoras de interfaz, agentes, entorno, pruebas y lanzamiento.
- Separación de la corrección de publicación aún fuera de la base.
- Enlaces de acceso desde README y la documentación de seguridad.
- Comprobación registrada de 46 enlaces locales y de la pertenencia de los commits citados a la base.

### Entrega `78d2c99`: OWASP Top 10:2025 y presentación adjunta

1. Se leyó `Seguridad_Express (3).pptx` mediante extracción del texto de sus 27 diapositivas. No se ejecutaron sus ejemplos de código ni se copiaron sus configuraciones como requisitos de Castor.
2. Se contrastó la clasificación con el repositorio oficial de OWASP y se confirmó la inclusión de SSRF en A01.
3. Se documentaron A01–A10 con riesgo, controles existentes, archivos de evidencia y pendientes.
4. Se relacionaron las diapositivas de autenticación/autorización, criptografía, usuarios, sesiones/JWT y endurecimiento con Tauri/Rust/Supabase.
5. Se añadió un plan de comprobación priorizado, sin presentar recomendaciones de Express como dependencias instaladas.
6. Se registró la validación de las diez categorías y de 86 enlaces locales. Es un resultado de aquella entrega, no un conteo permanente de todo el repositorio.

Fuentes: [documento OWASP](OWASP-TOP-10-2025.md), [índice oficial consultado](https://github.com/OWASP/Top10/blob/3a31f35346c3f4e90f350395124382fa53af2afe/2025/docs/en/index.md) y presentación proporcionada por el usuario. El archivo binario de la presentación no se subió al repositorio.

### Esta ampliación: operación, validación y precisión de las afirmaciones

- Creación de `SEGURIDAD-OPERACION-Y-VALIDACION.md`: arquitectura, límites de confianza, tratamiento de credenciales y datos, contratos de entrada, configuración, pruebas y procedimiento propuesto de incidentes.
- Creación de este registro con el motivo, alcance, evidencia y límite de cada cambio.
- Organización del acceso a los documentos desde README y enlaces cruzados entre las guías.
- Revisión de afirmaciones del documento principal: hash frente a firma digital, alcance de RLS/SQL revisado, respaldos, cifrado de disco y estado real de las auditorías.
- Conservación de la base de código y de los resultados históricos. Esta ampliación no instala MFA, AES-GCM, alertas ni nuevas políticas de Supabase.

La rama principal recibió el merge `d37e91b`, que incorpora documentación anterior. Se incorporó ese merge a esta rama de documentación. La comparación con `903a7bf` mostró cambios documentales, sin modificar el código de referencia de los informes.

## 4. Inventario documental y cómo usarlo

| Documento | Pregunta que responde |
| --- | --- |
| [SEGURIDAD.md](SEGURIDAD.md) | ¿Qué controles y referencias de seguridad tiene el proyecto? |
| [INTEGRACIONES-SEGURIDAD-Y-PROYECTO.md](INTEGRACIONES-SEGURIDAD-Y-PROYECTO.md) | ¿Qué se integró, dónde está y con qué evidencia histórica? |
| [OWASP-TOP-10-2025.md](OWASP-TOP-10-2025.md) | ¿Cómo se relaciona cada categoría OWASP 2025 con Castor y qué falta comprobar? |
| [SEGURIDAD-OPERACION-Y-VALIDACION.md](SEGURIDAD-OPERACION-Y-VALIDACION.md) | ¿Cómo funcionan los controles y cómo se prueban en un entorno real? |
| Este registro | ¿Qué trabajo se realizó y qué aportaron las últimas entregas? |
| [actualizaciones.md](actualizaciones.md) | ¿Cómo se solicita y verifica un lanzamiento? |
| [AUDITORIA_2026-11-24.md](AUDITORIA_2026-11-24.md) | ¿Qué hallazgos quedaron registrados en la auditoría de esa fecha? |

## 5. Verificación de esta entrega

La validación de documentación comprueba los destinos de enlaces locales, la presencia de A01–A10, las referencias de commits, el inventario y que los cambios de esta ampliación estén limitados a archivos Markdown. Las suites de código no se repiten por una ampliación exclusivamente documental.

Los resultados de Bun, Fiber, Playwright y publicación registrados anteriormente se mantienen en su contexto. No se convierten en pruebas nuevas, cobertura total OWASP ni certificación de seguridad. Los registros remotos de GitHub no pudieron consultarse desde el entorno de trabajo.

## 6. Próximos pasos y criterios de cierre

| Pendiente | Criterio de cierre |
| --- | --- |
| Configuración de Supabase | Migraciones y políticas verificadas con cuentas y roles diferentes. |
| Autenticación y sesiones | Política real del proveedor, recuperación, revocación y MFA comprobados o decisión documentada. |
| Aislamiento de agentes | Validación en Windows/macOS y comprobación del alcance de las misiones. |
| Actualizaciones | Código de publicación integrado, ejecución nueva comprobada e instalación firmada de extremo a extremo. |
| Registro y alertas | Eventos, acceso, retención, umbrales y responsables de respuesta probados. |
| Cadena de suministro | Auditorías recientes revisadas y filtros de CI alineados con las ramas vigentes. |
| Datos y continuidad | Respaldo/restauración, purga y anonimización comprobados en pruebas. |

Estos pendientes son tareas de validación o implementación futura. Su enumeración no acredita que se hayan ejecutado durante la documentación.
