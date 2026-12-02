# Apps

El área Apps implementa el manifiesto `quimera-app.json` del commit actual, plantillas, diagnóstico, preparación, pruebas aisladas, vista previa, lectura de repositorios públicos de GitHub y resúmenes de cambios.

## Seguridad y ejecución

- El manifiesto se lee exclusivamente desde `HEAD`; rechaza campos desconocidos, comandos de texto, rutas inválidas, enlaces, archivos mayores de 16 KiB y direcciones no locales.
- Crear un proyecto solo copia archivos propios de `prototipo/plantillas/apps/`; la carpeta de destino debe estar vacía.
- La preparación solo acepta `bun install --frozen-lockfile --ignore-scripts`, usa caché temporal y requiere aceptación visible. Red se habilita para descargar las dependencias.
- Las pruebas y el arranque vuelven a leer el manifiesto base y requieren aceptación. Corren mediante el aislamiento nativo del sistema. El manifiesto controla el permiso de red y la app solo puede abrir una URL en `127.0.0.1`. Las plantillas con servidor local declaran red para que el navegador del host pueda conectarse; el panel muestra ese permiso antes de arrancar.
- Las pruebas y `quimera-app.json` quedan protegidos por el enganche `Modulo::protegidos`; una prueba configurada ausente produce `revisar`.
- GitHub se consulta desde Tauri con `reqwest`. El explorador solo lee árboles de repositorios públicos y permite abrir texto UTF-8 hasta 64 KiB; no descarga el repositorio ni ejecuta archivos.
- «Explicar cambios» informa nombres de archivos y estadísticas de Git sin leer el código.

## Plantillas

`prototipo/plantillas/apps/` contiene web estática, web-servidor, consola, escritorio Tauri y Android Tauri, en el orden de la planificación. La instalación Bun de escritorio/Android usa sus archivos `bun.lock` generados con scripts desactivados. Android requiere configurar el SDK y la plataforma Tauri Android desde el proyecto creado.

## Integración MCP y cierre

- Las herramientas MCP `apps_tipos`, `apps_doctor`, `apps_manifiesto` y `apps_explicar` son de solo lectura. Crear proyectos, preparar, probar y arrancar apps sigue requiriendo usar el panel Apps y su aprobación visible.
- La detención de procesos está disponible en la vista Apps. Cada proceso de vista previa vigila la ventana principal y se cancela si Quimera se cierra; el módulo también expone `apps::cerrar_todo` para el cierre explícito.
- No se añade ningún campo a `castor.json` ni se alteran archivos compartidos.
