# Decisiones de diseño pendientes de la auditoría

Verificación hecha en la rama `logica/ui-decisiones` el 2026-11-25. Los cinco puntos siguen vigentes en el código. Las prioridades ordenan riesgo y esfuerzo: primero proteger credenciales y asegurar el destino del token; después definir recuperación de corridas y mejorar concurrencia de UI; al final endurecer dependencias de CI.

## Prioridad 1 — Bearer del servidor local (esfuerzo bajo–medio)

**Problema verificado.** El puente intenta escuchar en `127.0.0.1:8080`; si el puerto está ocupado solo registra un aviso y vuelve. El cliente no obtiene del servidor una prueba de identidad ligada a esa instancia antes de adjuntar el Bearer. Si otro proceso controla el puerto, el token podría enviarse a ese proceso. Evidencia: [servidor.rs](../prototipo/src-tauri/src/castor/servidor.rs#L18) enlaza la dirección fija y retorna ante fallo (líneas 18–23); [cliente.rs](../prototipo/src-tauri/src/castor/cliente.rs#L21) prepara la solicitud autenticada; [transporte.rs](../prototipo/src-tauri/src/castor/transporte.rs#L45) construye el endpoint.

**Opciones.**

1. Elegir un puerto libre y publicar el endpoint solo después del `bind`. Pros: elimina la colisión fija. Contras: por sí solo no autentica al proceso que escucha.
2. Handshake de instancia: el servidor presenta un secreto aleatorio de arranque y el cliente lo comprueba antes de enviar Bearer. Pros: establece identidad cliente-servidor incluso con endpoint equivocado. Contras: requiere acordar y probar el protocolo de arranque.
3. Mantener 8080 y fallar cerrado si el bind no funciona. Pros: cambio menor y nunca se envía token tras fallo detectado. Contras: un proceso ajeno que ya ocupa el puerto aún puede contestar al cliente.

**Recomendación firme.** Implementar 1 y 2 juntas: bind a puerto efímero, escribir endpoint y secreto de instancia en estado privado de la aplicación solo después del bind, y exigir handshake autenticado antes de cualquier petición Bearer. El cliente debe negarse a autenticar si falla la comprobación.

**Plan.** 1) Definir el formato/versionado del handshake y su ciclo de vida. 2) Ajustar `prototipo/src-tauri/src/castor/servidor.rs` para crear la instancia y publicar el destino tras iniciar el listener. 3) Ajustar `castor/config.rs`, `castor/transporte.rs` y `castor/cliente.rs` para leer el destino y verificar la identidad; no incluir el secreto en logs. 4) Agregar pruebas de unidad para bind fallido, endpoint obsoleto, handshake correcto/incorrecto y garantía de que el Bearer no sale antes de validar identidad; prueba de integración con servidor falso.

## Prioridad 2 — Independencia de credenciales del auditor (esfuerzo medio–alto)

**Problema verificado.** Separar roles por nombre no separa las credenciales: la solicitud de auditor utiliza el `HOME` de `ConfigAgentes`, y la ruta de revisión habilita el llavero de `agy` según configuración compartida. El auditor podría tener acceso a identidad o credenciales disponibles al implementador. Evidencia: [agents.rs](../prototipo/fiber-rs/src/agents.rs#L22) define `home_dir`; la solicitud `agy` exporta ese HOME (líneas 182–225) y el permiso al llavero (línea 224); el despacho configura auditor y config de auditor por separado solo como valores, pero aún usa el constructor de rol común ([agents.rs](../prototipo/fiber-rs/src/agents.rs#L427)).

**Opciones.**

1. HOME de solo lectura y restringido por sandbox. Pros: bajo cambio y limita escrituras. Contras: los CLIs pueden cargar credenciales desde el llavero o rutas globales.
2. Perfil de auditor aislado, sin credenciales del implementador, con HOME temporal y credencial de revisión independiente por proveedor. Pros: separación verificable y explícita. Contras: algunos proveedores/CLIs no admiten fácilmente identidades paralelas.
3. Ejecutar auditor en proceso/usuario externo dedicado. Pros: frontera fuerte. Contras: coste operativo y de distribución alto.

**Recomendación firme.** Adoptar opción 2 y denegar el arranque si el proveedor de auditor no puede demostrar el perfil aislado configurado; documentar excepciones por plataforma/proveedor, sin degradar silenciosamente al HOME compartido.

**Plan.** 1) Inventariar credenciales que lee cada CLI y capacidades de perfil aislado por OS. 2) Añadir un `PerfilCredencialesRevision` explícito a `fiber-rs/src/agents.rs` y construir HOME/config temporal de solo lectura, sin llavero de implementador. 3) Pasar el perfil por `fiber-rs/src/mission.rs` y el despacho de auditor (`fiber-rs/src/agents.rs`); mantener lectura del worktree autorizada. 4) Probar variables de entorno, rutas legibles/escribibles, ausencia de secretos del implementador y comportamiento de proveedor no soportado con solicitudes simuladas por OS.

## Prioridad 3 — Cierre de `tauri dev` durante una corrida (esfuerzo medio)

**Problema verificado.** El trabajador vive dentro del proceso; no se encuentra un manejador de salida de Tauri que detenga y espere a los workers antes de destruir el proceso. El arranque sí llama recuperación de objetivos en `src-tauri/src/lib.rs` líneas 38–44, pero esa recuperación no evita que una corrida activa sea cortada abruptamente al cerrar.

**Opciones.**

1. Cancelación ordenada al cerrar, guardar estado recuperable y esperar un límite breve. Pros: cambio acotado y cierre predecible. Contras: la corrida no continúa mientras la app está cerrada.
2. Trabajador externo persistente gestionado como servicio. Pros: la corrida sobrevive a reinicios de la UI. Contras: más ciclo de vida, IPC e instalación por plataforma.
3. No interceptar cierre y confiar en recuperación al reiniciar. Pros: no agrega protocolo. Contras: proceso hijo puede quedar cortado sin guardar evidencia final.

**Recomendación firme.** Elegir cancelación ordenada para esta arquitectura: al cerrar, marcar cancelación, persistir la transición como interrumpida/recuperable y esperar workers con timeout antes de permitir salida. No prometer continuidad en segundo plano.

**Plan.** 1) Definir estados persistentes para interrupción y qué evidencia conservar. 2) Exponer cierre/espera del trabajador en `prototipo/fiber-rs/src/autonomia/trabajador.rs` y su dueño de corrida. 3) Conectar `RunEvent::ExitRequested`/cierre en `prototipo/src-tauri/src/lib.rs`, evitando bloquear indefinidamente. 4) Asegurar que `objetivo_reinicio.rs` retoma solo tareas recuperables. 5) Pruebas con worker simulado: cierre durante proceso, timeout, persistencia antes de salida y recuperación en arranque.

## Prioridad 4 — Estado compartido del sondeo de objetivos (esfuerzo medio)

**Problema verificado.** `App.svelte` sondea cada 5 s; `AvanceObjetivo.svelte` y `TrabajoPersistente.svelte` también mantienen intervalos de 5 s. Sus respuestas pueden llegar fuera de orden y cada vista conserva errores/estado por separado. El sondeo local de actividad (`ActividadEnVivo`) es distinto, incremental y tiene guardia contra solicitudes simultáneas; no debe mezclarse con el sondeo de objetivos. Evidencia: [App.svelte](../prototipo/src/App.svelte#L74), [AvanceObjetivo.svelte](../prototipo/src/lib/modulos/chat/AvanceObjetivo.svelte#L62), [TrabajoPersistente.svelte](../prototipo/src/lib/modulos/persistente/TrabajoPersistente.svelte#L127), [ActividadEnVivo.svelte](../prototipo/src/lib/modulos/persistente/ActividadEnVivo.svelte#L95).

**Opciones.**

1. Un store compartido de objetivos con un único sondeo y refresco tras mutaciones. Pros: una fuente de verdad y evita peticiones duplicadas. Contras: requiere definir ciclo de vida entre rutas y visibilidad.
2. Mantener sondeos por vista y añadir exclusión/contador de versión por respuesta. Pros: cambio localizado. Contras: sigue haciendo varias lecturas y complica coordinación.
3. Sustituir intervalos por eventos de backend. Pros: actualización inmediata y menos sondeo. Contras: necesita canal de eventos y recuperación ante pérdida de eventos.

**Recomendación firme.** Opción 1 por ahora: store compartido con un único intervalo de 5 s mientras haya consumidor visible, recarga explícita luego de mutaciones y protección contra respuestas viejas; conservar el sondeo incremental de actividad independiente.

**Plan.** 1) Acordar dueño de ciclo de vida y política de error (conservar datos previos y mostrar desactualización). 2) Crear el estado compartido en `prototipo/src/lib/estado/` reutilizando tipos y `servicioObjetivos.listar` de `prototipo/src/lib/servicios/objetivos.ts`. 3) Migrar `App.svelte`, `modulos/chat/AvanceObjetivo.svelte` y `modulos/persistente/TrabajoPersistente.svelte`; sacar sus intervalos propios. 4) Añadir pruebas de store para deduplicación, respuesta tardía, mutación y fallo sin borrar último dato; comprobar montaje/desmontaje de consumidores.

## Prioridad 5 — Pinning de acciones de GitHub Actions (esfuerzo bajo–medio, mantenimiento continuo)

**Problema verificado.** Los workflows siguen usando etiquetas mutables como `actions/checkout@v4`, `oven-sh/setup-bun@v2`, `dtolnay/rust-toolchain@stable` y `tauri-apps/tauri-action@v0`. Evidencia en `.github/workflows/lanzamiento.yml` líneas 125–136; los usos por etiqueta aparecen también en `windows.yml`, `navegador-host.yml`, `seguridad.yml` y `design-mode.yml`.

**Opciones.**

1. Fijar SHA completo de cada acción externa y mantener comentarios con versión legible. Pros: reproducibilidad y control de cambios. Contras: actualización manual si no hay bot.
2. Fijar SHA y habilitar Dependabot para GitHub Actions. Pros: inmutabilidad en ejecución con propuestas periódicas de actualización. Contras: requiere revisar/mergear cada actualización.
3. Conservar tags y confiar en los permisos mínimos actuales. Pros: menos mantenimiento. Contras: un cambio upstream puede alterar lo ejecutado sin revisión.

**Recomendación firme.** Opción 2. Resolver los SHAs desde repositorios upstream confiables y cotejar que cada SHA corresponde a la versión indicada; no escribir hashes recordados o inventados.

**Plan.** 1) Inventariar todos los `uses:` en `.github/workflows/*.yml`, incluidos workflows reservados del área Diseño para coordinar con su responsable. 2) Resolver SHA de releases verificables y fijarlos con comentario de versión. 3) Añadir `.github/dependabot.yml` para `github-actions`. 4) Validar YAML, revisar permisos y ejecutar validación local existente para estructura/valores; observar una ejecución de CI antes de dar por cerrado. No editar Diseño sin coordinar el ownership de ese workflow.
