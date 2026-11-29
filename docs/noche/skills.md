# Skills y plugins

Disponible en **Añadir panel → Skills y plugins**, en el escritorio de Quimera.
El registro solo incorpora el nombre y el icono; el componente, el servicio y
la primera consulta se cargan al abrir el panel. No hay consultas al arrancar,
sondeos, precarga de repositorios ni dependencias nuevas.

## Funcionalidad y decisiones

- Recientes destacados: repositorios con cambios (`pushed`) en los últimos
  siete días UTC, ordenados por estrellas **totales**. No se presenta como
  estrellas ganadas hoy: GitHub no ofrece ese dato en la búsqueda.
- Más estrellas: búsqueda por los temas `claude-skills`,
  `claude-code-plugins`, `agent-skills`, `codex` y `mcp`, unidos con OR.
- Por categoría: una consulta para el tema seleccionado, ordenada por estrellas.
- Búsqueda: palabras en nombre/descripción, enviadas únicamente al confirmar
  el formulario. Abarca repositorios públicos en general; se indica en pantalla.
  No admite calificadores, URLs ni consultas construidas con datos de proyectos.
- Se excluyen forks y repositorios archivados. Se muestran como máximo 30
  resultados por consulta, sin paginación automática. Los temas los declaran
  sus autores: esta selección no es un ranking exhaustivo de todo GitHub.
- Nombre, autor, descripción, estrellas, licencia SPDX, creación y último cambio.
  Toda cadena remota se interpola como texto plano; no se renderizan Markdown,
  HTML, README, imágenes ni enlaces suministrados por la respuesta.
- Abrir repositorio construye exclusivamente `https://github.com/autor/nombre`.
  En escritorio reutiliza el abridor del navegador del sistema, con validación
  adicional en Rust y ejecución fuera del hilo de interfaz. En web abre una
  pestaña con `noopener,noreferrer`.
- Aviso visible de código de terceros sin revisar. No hay instalación, descarga
  de código, ejecución ni acciones sobre repositorios.

## Red, caché y privacidad

GET a `https://api.github.com/search/repositories`, sin token, cookies ni
referente. Se habilita solo ese origen adicional en `connect-src` de escritorio.
No se leen proyectos, cuentas, sesiones o rutas locales. GitHub recibe la IP de
red y los términos públicos que la persona decide buscar; no se adjunta contexto.

Caché local `quimera-skills-v1`, caducidad de una hora, máximo doce consultas de
treinta resultados, descripción limitada a mil caracteres. Se validan los datos
de red y los recuperados. Si el almacenamiento falla, se conserva la caché de
sesión y se avisa. No se guardan tokens ni contenido de proyectos.

Se limita a una petición simultánea, diez por minuto y sesenta por hora; se
persisten los intentos y el bloqueo. Se respetan `Retry-After`,
`X-RateLimit-Reset` y el agotamiento indicado por `X-RateLimit-Remaining`.
403/429 activan al menos un minuto de espera. No hay reintentos automáticos.
El presupuesto también depende de otras aplicaciones que compartan la IP;
GitHub puede limitar antes. El plazo de cada petición es de doce segundos y
cerrar la vista cancela la petición.

Sin conexión o ante fallos se conservan los resultados anteriores de la consulta,
aunque estén vencidos, con fecha, procedencia y aviso visibles. Sin caché se
muestra el error, sin contenido de ejemplo. Restablecer la conexión no dispara
peticiones; la persona puede volver a consultar. Las respuestas parciales de
GitHub se rotulan como tales.

## Arquitectura y alcance

- `lib/modulos/skills/modelo.ts`: consultas, tipos y validación pura.
- `lib/modulos/skills/servicio.ts`: transporte, presupuesto, caché y apertura.
- `lib/modulos/skills/Skills.svelte`: interfaz con tokens vigentes, controles
  etiquetados, estado anunciado y rejilla adaptable sin animaciones nuevas.
- `src-tauri/src/skills.rs`: comando limitado a abrir una ruta de repositorio.
- Registro y carga diferida en `registro.ts` y `PanelesEscritorio.svelte`.

Decisión sin consulta nocturna: se añade al escritorio de herramientas, sin
modificar la navegación independiente de empresarios/FDE de Android. El módulo
se adapta a ventanas estrechas; no se incorpora a la app móvil en esta entrega.
Se preservan los diseños de escritorio y la paleta Grafito y rojo existentes.

## Verificación

- `bun test src`: 473 pruebas, todas pasan. Incluye consultas, límites locales,
  persistencia y caducidad, desconexión, 429/reset, caché bloqueada/corrupta,
  resultados parciales, cancelación, fallo HTTP y carga diferida.
- `bun run check`: sin errores ni advertencias; ningún archivo supera 950 líneas.
- `bun run build`: pasa. Bloque diferido de la galería: aproximadamente 12 kB de
  JavaScript y 1,7 kB de CSS sin comprimir. No se carga al arrancar. No se ha
  medido el rendimiento del binario nativo ni se afirma coste de tamaño cero.
- `cargo test --offline` en `src-tauri`: 82 pasan, dos fallan al intentar
  `TcpListener::bind` con `PermissionDenied / Operation not permitted` por las
  restricciones del entorno: `auth_github::tests::cancelacion_y_plazo_liberan_listener`
  y `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.
  La prueba nueva `skills::tests::permite_solo_rutas_de_repositorio` pasa.
  Repitiendo con `--skip` de esas dos pruebas: 82 pasan y dos se filtran.
- Detector mecánico de diseño: sin hallazgos. `git diff --check`: pasa.

No se ejecutó Playwright, Node, descarga/instalación de paquetes ni una consulta
real a la API. No se probó visualmente en WebKit, con lector de pantalla o en
hardware Android; tampoco se abrió un navegador externo durante las pruebas.
Queda pendiente verificar CORS/CSP y resultados con GitHub en una sesión real
autorizada, y medir arranque/memoria en la app instalada.

Referencias consultadas: [búsqueda pública de GitHub](https://docs.github.com/en/rest/search/search),
[límites de GitHub](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api)
y [dirección de producto Deska](https://deska.dev), sin copiar recursos ni código.
