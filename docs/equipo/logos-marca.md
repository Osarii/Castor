# Actualización de los logos de Quimera

## Cambios

- Se añadieron las dos imágenes entregadas como `prototipo/src/lib/assets/quimera-logo-oscuro.png` y `quimera-logo-claro.png`. Se redujeron de 1280 × 1280 a 512 × 512 para mantener calidad suficiente para pantallas e iconos sin incorporar los PNG originales de varios megabytes.
- `prototipo/src/lib/ui/Logo.svelte` ahora selecciona el logo oscuro o claro según `html[data-theme]`. Como este componente se comparte, el cambio se ve en la barra principal, accesos, pantallas FDE y empresariales, pantallas públicas y vistas móviles.
- Se amplió el logo de ingreso móvil para que el nombre dentro de la imagen sea legible; se conserva un encabezado accesible para lectores de pantalla.
- `prototipo/scripts/iconos-quimera.ts` ahora genera los iconos desde las imágenes nuevas: iconos Tauri de escritorio, Windows/macOS, Android/iOS, PWA, Apple Touch y favicon. La variante oscura alimenta escritorio y PWA; la clara alimenta los recursos móviles nativos.
- Los iconos generados se actualizaron en `prototipo/src-tauri/icons/`, `prototipo/movil-tauri/icons/` y `prototipo/public/`. También se actualizó `prototipo/visual.html`.
- `node_modules` no se añadió a Git: `prototipo/node_modules` coincide con `.gitignore` y Git no tiene archivos de esa carpeta en seguimiento.

## Verificación

- `bun run iconos`: correcto; generó los iconos de escritorio, móviles y web.
- `bun run check`: correcto; Svelte encontró 0 errores y 0 advertencias.
- `bun run build`: compilación web de escritorio correcta.
- La compilación web informó una advertencia no bloqueante de Vite sobre `NuevaTarea.svelte`, que tiene importación estática y dinámica.
- `bun run build:movil`: compilación web móvil correcta.
- `cargo check --manifest-path src-tauri/Cargo.toml`: correcto, con advertencias existentes de Fiber y Quimera.
- `bun test`: 639 aprobadas y 4 fallidas de 643. Fallaron la prueba de enlaces simbólicos por `EPERM` en Windows, una prueba de movimiento reducido que reporta un error de sintaxis al construir la función, y las pruebas de arranque de `App` y de diálogos/menús HTML. Ninguna de esas cuatro pruebas valida el cambio de logos.

No se ejecutó el empaquetado Android; esta PC no tiene JDK ni Android SDK. Sí se regeneraron sus iconos nativos y pasó la compilación web móvil.
