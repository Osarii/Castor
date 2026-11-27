# Fondos del escritorio y superficies glass

El selector está en **Ajustes → Fondo del escritorio** y en **Cambiar fondo** cuando todas las ventanas están minimizadas. Muestra una vista previa antes de aplicar y permite restaurar el fondo original. Las preferencias se guardan en `quimera-fondo-v1`; la imagen queda en IndexedDB (`quimera-fondos`). No se hace ninguna solicitud de red con los archivos elegidos.

Hay cinco colores de la paleta oficial, imagen PNG/JPG/WebP/GIF y arte ASCII. La imagen se limita a 150 MiB, se comprueba su firma binaria y su tipo declarado, y una foto de más de 16 megapíxeles se reduce a resolución de pantalla (un GIF así se rechaza). El selector ofrece cubrir, contener, centrar y atenuación. El ASCII acepta hasta 20 000 caracteres y 12 cuadros separados por `---`; dos diseños vienen incluidos. Se muestra como texto, sin evaluar código ni insertar HTML. Las animaciones ASCII usan menos de tres cuadros por segundo y se detienen con movimiento reducido, pestaña oculta o todas las ventanas minimizadas.

Un GIF guarda además un fotograma PNG de hasta 1920 × 1080 para movimiento reducido y pausas. Las URL `blob:` se reutilizan y se revocan al reemplazar la imagen o cerrar la página. La CSP ya permitía `blob:` en `img-src`, así que no se cambió.

Las superficies claras y oscuras usan los tokens existentes con transparencia moderada. El desenfoque de 12 px permanece en la capa de cada ventana y la barra; las tarjetas anidadas solo usan color. Sin soporte de `backdrop-filter`, con `prefers-reduced-transparency` o con `data-solido`, se conservan los tokens opacos. Los campos, menús y diálogos mantienen fondos de lectura. Los diálogos de creación de proyecto, tarea y objetivo, y el modal de división de fases ya usan `Portal`.

## Verificación y dudas

- `bun test src` y `bun run check` desde `prototipo/`.
- No se hizo prueba visual en macOS ni Android, por la prohibición de Playwright y Chromium. Conviene revisar contraste con fotos de alto contraste en ambos temas y el primer fotograma GIF en cada WebView compatible.
- Restaurar el predeterminado borra la imagen local guardada. Si se elige otro color sin restaurar, la imagen queda disponible para volver a seleccionarla.
