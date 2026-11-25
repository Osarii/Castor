# Informe de implementación — lógica/diseno-r5

Fecha: 2026-11-25

## Cambios

- Diseño busca `index.html` dentro del repositorio validado en este orden: raíz, `public/`, `src/`, `dist/`, `build/` y `www/`. No sigue directorios simbólicos. Al abrir un proyecto sin una página restaurada, la dirección queda preparada con la ruta hallada; si la página cargada se identifica como listado de directorios, aparece un aviso y el botón **Abrir <ruta>/index.html**.
- El Inspector permite inspeccionar contenedores aunque tengan inputs descendientes. Descarta los controles/editables y scripts/estilos en el propio nivel inspeccionado y al recorrer su HTML y texto. Ningún valor de input ni atributo `value`, `name`, `autocomplete` se copia al resultado; los controles siguen ocultos en capturas.
- Se añadieron pruebas para la ruta sugerida y la detección del listado, prioridad de índices, contenedor decorativo, contenedor con campos y bloqueo de los inputs. La prueba CDP de privacidad está marcada como opt-in porque necesita Chromium local.
- Se actualizaron `docs/design-mode.md` y `docs/navegador/protecciones-brave.md`.

## Decisiones

- La búsqueda solo incluye rutas conocidas y dentro del repo autorizado; no recorre el proyecto arbitrariamente ni sigue symlinks.
- Se reconoce el aviso por títulos y texto de directorio comunes; no se interpreta cualquier respuesta vacía como índice de directorios.
- El cambio de privacidad relaja el bloqueo únicamente para ancestros: un elemento interactivo sensible seleccionado sigue sin inspeccionarse.

## Verificación

- `bun install --frozen-lockfile`: correcto.
- `bun test`: 258 pruebas pasan.
- `bun run check`: pasa, 0 errores y 0 advertencias.
- `bun run lineas`: pasa; máximo 950 líneas (`DesignMode.svelte`).
- `CARGO_TARGET_DIR=/tmp/castor-logica-diseno-r5-target cargo test --locked -p castor-design-mode`: 20 pasan y 5 quedan ignoradas por requerir Chromium/Bun en pruebas de integración. La prueba de privacidad CDP incluye los casos de contenedor decorativo, contraseña, input texto y no exposición de valores.

No se inició Castor, ningún agente real ni misión; no se usaron Node/npm/Playwright ni se hizo push.
