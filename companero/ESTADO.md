# Estado Castor / Castor Trabajos (18-nov-2026)

## Hecho (commits locales en castor-app-diseno, rama main, sin push)
- 6ecf68f / f57ce86: aceptar sesión en servidor, ligar a dispositivo; turnos «sin pista» ya no salen como empresario.
- 9cce8bc: menú contextual del lienzo (clic derecho). Probado en GUI por el usuario.
- 8b1ba8d + dc2ca77: maqueta Castor Trabajos (8 pantallas), dividida en html/css/js (máx. 950 líneas).
- 03c72fb: módulo Trabajos en prototipo/ con datos de ejemplo (31 pruebas verdes).
- e78d9fa: docs/castor-componentes.html (grabador con onda, anillo, pasos).
- b6bf753: docs/rediseno/ (5 pantallas simples; aprobado en revisión visual de las pantallas 3 y 4).
- Rama integracion-fase2 (repo ORCHESTOR, worktree integracion-fase2-5cbba7): README con nota sin_coincidencia vs hay_caso (0af8ccd). Decisión de producto pendiente: ¿la web migra a hay_caso?
- 547b332: módulo Trabajos rehecho en la app (5 pantallas, componentes Grabador/AnilloPuntuacion/Pasos en src/lib/ui).
- 4b5508d: docs/empresario/ (maqueta móvil del empresario, 4 pantallas).

- 417b040: app del FDE solo con tablero, detalle y perfil (sin grabar; el grabador es del empresario).
- 544f74e: empresario-pwa/ (PWA instalable, sin conexión; micrófono real y iPhone sin probar).
- Búsqueda real: base de 3562 casos con 7124 embeddings en servidor-castor-local (respaldo busqueda.db.bak), Ollama por Tailscale 100.69.82.115:11434. 5 consultas OK, hay_caso true. Informe: informes/base-casos.md.
- Paquete para el compañero: paquete-companero/ (42 MB; bundles de git al día, GUIA.md Mac y Windows, datos demo ficticios). Verificado desde clones; Windows sin probar.

- Windows: paquete-companero/windows/ con servidor.exe y castor-cuentas.exe (cross-compilados con Zig 0.17.1 desde Mac, SIN probar en Windows). Zip del paquete: ORCHESTOR_COLA/paquete-companero.zip.

## Pendiente
- Reranker en la PC (bloqueado por política de Windows; plan: servidor en Python con bge-reranker-v2-m3 en 11435, con Codex frente a la PC).
- Probar la PWA en un celular real (necesita HTTPS: Tailscale Serve o túnel).
- Decisión de producto: por dónde entra el empresario; si la web pasa de sin_coincidencia a hay_caso.
- Conectar empresario-pwa a un servidor real (hoy enviarTrabajo() es simulado).
- Chat, aprobar hito y calificar con los principios simples.
- Revisar en pantalla las pantallas 2, 3 y 5 del rediseño y modo claro/móvil del módulo Trabajos.
- Servidor local: no se pudo reiniciar el proceso del puerto 8080 desde Codex; ya usa la base nueva.
- Probar los .exe en la PC Windows (castor-cuentas.exe primero).
- Sin push de ningún repo (castor-app-diseno main y ORCHESTOR integracion-fase2).

## Reglas
Sin push ni merge a main; commits en español con Co-Authored-By; sin APIs de pago; archivos de código ≤ 950 líneas; copiar prompts al portapapeles con LC_ALL=en_US.UTF-8.
