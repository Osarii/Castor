# Paleta C · Grafito y rojo

La elección C sustituye la paleta anterior. Se conserva la estructura del
escritorio del compañero, la navegación móvil y los recursos de logo y panda.

| Rol | Claro | Oscuro |
| --- | --- | --- |
| Fondo | `#F5F5F6` | `#121315` |
| Panel | `#FFFFFF` | `#1D1F22` |
| Texto | `#17181A` | `#ECECEE` |
| Superficie suave / selección | `#E3E4E8` | `#3A3D43` |
| Acción principal | `#B4232A` | `#E5484D` |
| Texto sobre acción | `#FFFFFF` | `#121315` |

## Cambios

- Tokens en `prototipo/src/app.css`, incluidos foco, secundarios, bordes,
  estados, sombras, escritorio y cinco pares de fondos. Neutros grafito;
  el rojo es el único color de marca.
- Texto de acento separado del relleno: `#A01F25` claro y `#FF969A` oscuro.
  Evita perder AA al superponer tintes o selección sin alterar el acento elegido.
- Colores escritos a mano sustituidos por roles en escritorio, móvil, portal
  público, diagnóstico, actualizador, maquetas y herramientas de diseño.
  Grabación y acciones de error tienen texto sobre su fondo adecuado al tema.
  El color predeterminado de proyectos sin color recibido usa el acento;
  los colores que ya vienen en datos del proyecto se conservan.
- Éxito verde, aviso ámbar y error rosado. Se mantienen mensajes, nombres e
  iconos existentes: un fallo no se comunica únicamente mediante el rojo.
- Superficies de lectura opacas en `glass.css`; reflejos y riel translúcido
  siguen siendo neutros. No se añadieron efectos, animaciones, imágenes ni fuentes.
- Arranque HTML, barra de tema móvil, manifiesto PWA, fondo de ventanas Tauri y
  fondos de iconos adaptativos Android actualizados. El generador conserva
  el mismo fondo para futuras regeneraciones; no se regeneraron logos.
- Documentos vigentes actualizados: `APARIENCIA-DESKA.md`,
  `ESCRITORIO-QUIMERA.md`, `ACCESIBILIDAD.md`, `bases.md` y referencia del navegador.

## Preferencias conservadas

No cambia la clave `quimera-fondo-v1`, ni el almacenamiento de imágenes,
atenuación, ajuste o ASCII. Se conservan los identificadores
`cielo/bruma/nieve/noche/granate` y su migración desde los cinco colores antiguos.
Solo las etiquetas visibles «Cielo» y «Granate» pasan a «Grafito» y «Rojo».
Los códigos anteriores permanecen exclusivamente como compatibilidad y pruebas.
La preferencia `castor-tema` sigue decidiendo el tema; el arranque sin preferencia
coincide con el oscuro inicial de la aplicación.

## Verificación

`scripts/contraste.ts` dejó de comprobar una copia obsoleta de Medianoche:
ahora lee los tokens reales del CSS. Evalúa 94 pares sólidos: texto normal y
estados ≥4,5:1; controles y foco ≥3:1. El texto sobre acción mide **6,53:1** en
claro y **4,75:1** en oscuro.

Las pruebas de `src/lib/ui/paleta.test.ts` comprueban además los colores exactos,
estados sobre superficies teñidas, modos daltónicos, conservación de los fondos
guardados y arranque con tema claro, oscuro, ausente o corrupto.

Resultados finales desde `prototipo/`:

- `bun test src`: 381 pruebas en verde, 0 fallos.
- `bun run check`: 0 errores, 0 avisos; archivo más largo: 941 líneas (límite 950).
- `bun run build`: en verde.
- `bun run build:movil`: en verde.
- `bun scripts/contraste.ts`: 94 pares sólidos en verde.
- `git diff --check`: sin problemas de espacios.

El detector de diseño señala nueve advertencias de bordes laterales existentes
(incluidas las esquinas del visor QR). Se conserva esa geometría porque esta
tarea cambia la paleta y mantiene el diseño vigente.

## Decisiones y límites

- Se conserva el color del dibujo de marca y de iconos de proveedores.
  El QR usa blanco y grafito fijo para seguir siendo legible al escanearlo.
  Los colores de anotaciones y de contenido/capturas de proyectos son datos,
  no colores de la interfaz; no se recolorean páginas externas.
- Los informes nocturnos anteriores son históricos; esta entrega prevalece
  sobre sus menciones a la paleta anterior. Los prototipos Slint independientes
  de `navegador/` quedan fuera de la aplicación Svelte/Tauri en `prototipo/`.
- No se ejecutó Playwright ni Chromium, ni se instalaron dependencias.
  No se tocaron Rust, servicios reales, credenciales ni operaciones de Git de escritura.
- Pendiente de comprobación visual en WebKit/Tauri y Android real: renderizado,
  barras del sistema, fondos personalizados y visibilidad del logo/panda.
  Las ratios de tokens no certifican cada combinación de contenido externo.
  No se midieron arranque, memoria o fluidez en hardware; el cambio conserva
  dependencias y recursos, reduce reglas de transparencia y no añade tareas persistentes.
