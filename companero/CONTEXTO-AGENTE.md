# Contexto para el agente (léelo completo antes de tocar código)

Este archivo resume lo que se hizo hasta el 19-nov-2026 para que puedas continuar sin preguntar lo ya decidido. Lee también `LEEME-COMPANERO.md` (arranque), `companero/ESTADO.md` (hecho y pendiente) y `companero/GUIA-detallada.md` (requisitos Mac/Windows).

## Qué es el producto
**Castor** ayuda a un FDE (consultor que trabaja en campo con empresarios) a convertir entrevistas en proyectos: transcribe sesiones con pistas (FDE y empresario), extrae requisitos, dolores, contradicciones y preguntas pendientes, y mantiene una biblioteca privada de casos. **Castor Trabajos** (idea nueva) es un mercado: el empresario sube un audio con su problema, Castor lo convierte en un brief, un FDE lo acepta, y cada FDE acumula una puntuación según sus trabajos (calificación, plazo, requisitos cumplidos, experiencia, disputas). Pagos por hitos con custodia: solo diseñado, NO implementado.

## Arquitectura (todo en esta rama)
- `buscador/` (Go): servidor HTTP y buscador (SQLite FTS5 + sqlite-vec, embeddings de Ollama, reranker opcional), cuentas con tokens Bearer (solo se guarda el hash SHA-256), sesiones, proyectos y dispositivos. Contrato en `buscador/openapi*`. Compilar con `-tags sqlite_fts5`.
- `castor-app/prototipo/` (Svelte 5 + TypeScript + Tauri 2, Rust para lo nativo): app de escritorio del FDE. Módulos en `src/lib/modulos/<nombre>/`, estado en `src/lib/estado/*.svelte.ts`, datos de ejemplo en `src/lib/datos/`, servicios en `src/lib/servicios/` (interfaz en `tipos.ts`; implementaciones `ejemplo.ts` y `tauri/`), tipos en `src/lib/tipos.ts`, componentes reutilizables en `src/lib/ui/` (Grabador, AnilloPuntuacion, Pasos). El token se guarda en el llavero del sistema (servicio `castor`, usuario `fde`).
- `castor-app/docs/`: maquetas HTML (`rediseno/` para el FDE, `empresario/` para el empresario). `castor-app/empresario-pwa/`: PWA del empresario (instalable, sin conexión; la publicación está simulada en `js/api.js`).
- `orchestor/`: código previo de ORCHESTOR, igual que en `main`. No lo toques salvo que se pida.

## Reglas del proyecto (obligatorias)
- Ningún archivo de código supera **950 líneas**; si se acerca a 800, divídelo por responsabilidad. `bun run check` lo verifica.
- Commits en español. **No hagas push ni merge a `main`** sin que el usuario lo pida; trabaja en tu propia rama.
- Sin APIs de pago. No subas tokens, `cuenta.txt`, claves ni bases de datos reales. Nunca imprimas un token.
- Español neutro en textos de interfaz y documentos (sin voseo ni modismos).
- Dirección visual **«Taller»** (crema, verde oscuro, lima, tipografía mono para etiquetas; tokens en `castor-app/prototipo/src/app.css`; modo claro y oscuro).
- Diseño simple: **una acción principal por pantalla**, información por capas (`<details>`), sin pestañas ni exceso de botones. El usuario rechazó una primera maqueta por «muchos botones, mucha información, muchas opciones».

## Decisiones tomadas
1. **Roles separados:** el FDE NO graba el problema del cliente. La app del FDE tiene solo tablero de trabajos, detalle con «Aceptar» y perfil. Grabar el problema, confirmar el resumen, publicar y ver el estado son del **empresario** (maqueta en `docs/empresario/`, PWA en `empresario-pwa/`).
2. **Entrada del empresario:** PWA instalable (sin App Store ni APK por ahora). En iPhone se instala desde Safari con «Añadir a pantalla de inicio»; el micrófono exige HTTPS (Tailscale Serve o un túnel). No usar «instaladores web» con certificados empresariales.
3. **Señales de búsqueda:** el buscador conserva dos señales distintas sin fundirlas: `sin_coincidencia` (umbral del reranker; la usa la web) y `hay_caso` / `similitud_top1` (similitud coseno, `CASTOR_SIMILITUD_MIN`; la usa la app). Documentado en `buscador/README.md`. **Pendiente de producto:** decidir si la web migra a `hay_caso`.
4. **«Crear proyecto»** acepta la sesión en el servidor (`POST /sesiones/<id>/aceptar`) y el proyecto queda ligado al dispositivo de la sesión.
5. **Sin pista:** los turnos de transcripción con `quien: sin_pista` se muestran como «SIN PISTA»; no se atribuyen al empresario.

## Estado verificado
- App: `bun test` (31 pruebas), `bun run check` (0 errores) y `bun run build` pasan. Solo se usa **Bun**; Node no hace falta para la app.
- Servidor: `go build` y `go test -tags sqlite_fts5 ./...` pasan.
- Flujo probado en la interfaz de Mac: «Crear proyecto» desde el Panel y desde el menú contextual del lienzo (clic derecho), y el servidor registró proyecto y dispositivo.
- Búsqueda real probada con una base de 3562 casos y 7124 embeddings (`bge-m3` y `nomic-embed-text`) contra Ollama, con `hay_caso: true`. Esa base NO está en el repo.

## Lo que NO está verificado
- **Windows:** nada probado (ni la app, ni el servidor, ni la guía). Existen `servidor.exe` y `castor-cuentas.exe` cross-compilados con Zig, pero se entregan aparte (no están en git) y nadie los ha ejecutado.
- **Reranker:** no funciona. En la PC del usuario, Windows bloquea `llama-server.exe` por una política de Control de aplicaciones. Plan: un servidor en Python con `bge-reranker-v2-m3` en el puerto 11435, compatible con `/v1/rerank` y devolviendo los logits sin transformar (los umbrales -2.5 y 4.22 están calibrados con ellos). No intentes saltarte ni desactivar políticas de seguridad.
- **PWA:** micrófono real y iPhone/Android físicos sin probar. Pantallas 2, 3 y 5 del rediseño y los modos claro/móvil del módulo Trabajos solo se vieron en capturas parciales.
- **Pagos, chat, aprobar hito y calificar:** solo diseñados en la maqueta antigua (`docs/castor-trabajos-maqueta.html`, 8 pantallas, tiene demasiados controles); hay que rehacerlos con los principios simples.

## Pendiente (orden sugerido)
1. Probar el servidor y la guía en Windows (primero `castor-cuentas.exe`).
2. Probar la PWA en un celular real y conectarla a una API real (hoy `enviarTrabajo()` es simulado). Hace falta definir el endpoint en el servidor Go.
3. Chat, aprobar hito y calificar, con los principios simples.
4. Reranker (ver arriba) y medir si mejora `sin_coincidencia` frente a `hay_caso`.
5. Decisiones de producto abiertas: modelo de ingresos, sector de lanzamiento, cómo se verifica a un FDE nuevo, quién elige (FDE directo o el empresario entre candidatos).

## Trampas conocidas
- `sqlite-vec` necesita `sqlite3.h`. En Mac lo toma del SDK; al cross-compilar a Windows con Zig hay que pasar el encabezado de `go-sqlite3` por `CGO_CFLAGS` y añadir `-fno-sanitize=undefined`.
- `bun install` crea `node_modules`: está en `.gitignore`; no lo subas.
- Los comandos de Tauri y el llavero solo funcionan dentro de la app (`Castor.app`), no en el navegador: en `bun run dev` se usa el servicio de ejemplo.
- Antes de decir que algo funciona, ejecútalo y di explícitamente lo que no pudiste verificar.
