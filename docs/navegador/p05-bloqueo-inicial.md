# P05 parcial — Bloqueo de documentos y redirects

Fecha: 20-11-2026. Rama local `navegador/fase-1`.

La feature experimental `navegador` carga perezosamente una lista de 2 893
dominios únicos. `HostBlocklist` decide antes de la solicitud inicial y antes
de cada redirect. El conteo acumulado aumenta solo cuando la política bloquea
una solicitud. La UI indica explícitamente «Solo documentos»; imágenes,
scripts, estilos y demás subrecursos aún no se descargan ni se filtran.

## Origen y licencia de los datos

- Origen: `data/StevenBlack/hosts` de
  [StevenBlack/hosts](https://github.com/StevenBlack/hosts/tree/ce25ce24d6dca08fa484612091a822bc93587086/data/StevenBlack).
  Se eligió la lista personal del autor, no la lista agregada que mezcla
  licencias de varias fuentes.
- Revisión fijada: `ce25ce24d6dca08fa484612091a822bc93587086`.
- Tamaño original: 98 127 bytes. SHA-256 del contenido reconstruido:
  `FF23DAE18957DE81E4EA634EC7A9ECCD9949CFB0EB50345B7AAF5D6172914FC3`.
- Licencia: MIT; el texto completo está en
  `navegador/browser-core/data/stevenblack-license.txt` y acompaña a la lista.
- Para respetar el límite de 950 líneas por archivo, los datos se dividieron
  en cuatro partes de 850, 850, 850 y 778 líneas. Concatenarlas reproduce
  exactamente el hash original.

## Límites y estado

El parser rechaza listas vacías, líneas inválidas, más de 200 KiB o más de
5 000 reglas. Bloquea por nombre de host exacto, no por heurísticas ni reglas
cosméticas. Las excepciones por sitio son reversibles en la API Rust; todavía
no hay control de excepciones en la UI ni persistencia. La lista inicial está
fijada en el binario. `privacy_store` ya instala versiones validadas en archivos
nombrados por SHA-256, ignora escrituras incompletas o datos corruptos y
recupera la última versión válida, o la embebida como respaldo. La descarga
de actualizaciones y el enlace del almacén con el perfil aún faltan. Estos
puntos, más la cobertura de subrecursos, impiden cerrar P05.

Pruebas locales: el dominio bloqueado no abrió conexión; una excepción sí la
permitió; el contador quedó en una decisión de bloqueo. La lista real cargó
dentro de límites y los datos dañados se rechazaron. El almacén pasó una
prueba de instalación, recuperación y reparación de una versión corrupta.
La suite del workspace había pasado con 26 pruebas locales y Clippy limpio
antes del nuevo módulo; repetir la suite completa. No se anuncia paridad con Brave
ni protección general de navegación.
