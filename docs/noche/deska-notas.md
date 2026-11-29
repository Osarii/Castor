# Encargo 2: copia de notas locales

Implementado el 29-11-2026 en `Notas.svelte`, `notasModelo.ts` y
`notasModelo.test.ts`. No había cambios parciales en estos archivos.

- «Copiar» utiliza Clipboard API sobre el contenido actual del editor, incluso
  cuando falla el guardado local. «Exportar Markdown» solicita la descarga de
  `quimera-notas.md` como texto UTF-8 sin procesar ni renderizar HTML.
- Ambas acciones se deshabilitan con contenido vacío. Hay avisos accesibles de
  resultado y error; un fallo conserva el apunte. La interfaz dice «Descarga
  solicitada», porque el WebView puede bloquearla sin informar del resultado.
  Copiar sigue disponible como alternativa, además de la selección manual.
- El enlace temporal se retira y su URL se libera en `finally`, también si falla
  la creación, inserción o activación del enlace. Los blobs solo se crean al
  exportar. Se mantienen los tokens, el montaje existente y la persistencia;
  sin dependencias, imports de servicios, procesos, sondeos ni temporizadores.

Verificación en `prototipo/`: `bun test src`: **352 pasan, 0 fallan**;
`bun run check`: **0 errores, 0 avisos**, control de 950 líneas aprobado.
Pruebas de Notas: almacenamiento no disponible, copia rechazada o no disponible,
contenido sin guardar, Unicode, CRLF y LF, bytes sin transformar, nombre del
archivo y limpieza de URL/DOM en éxito y error. Revisión estática de estilos
sin hallazgos y `git diff --check` correcto.

Pendiente manual en Tauri: comprobar que se crea el archivo y comparar su texto
con el editor, probar permisos reales del portapapeles y revisar la presentación
en ambos temas y con texto ampliado. No se ejecutaron Tauri, Playwright ni
navegadores, ni se midieron arranque, memoria, tamaño o fluidez nativos. No se
añadió trabajo continuo; esto no sustituye una medición de rendimiento.
Se mantiene la descarga local sin ampliar permisos ni arquitectura si el WebView
la bloquea. No se promete compatibilidad Android.

No se tocaron el Encargo 1, asistente, cuenta/correo, Rust, manifiestos,
lockfiles ni servicios reales. No corresponde `cargo test`.
