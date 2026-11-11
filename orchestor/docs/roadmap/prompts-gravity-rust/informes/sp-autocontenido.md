# Packs `.sp` autocontenidos

## Hecho

- Parser y serializador: versión de formato y pack, `alias-de`, `incluir`, componentes locales con props tipadas y `pagina`.
- Fusión: sustitución por id con alias numérico estable; error con línea para colisiones e inclusiones desconocidas.
- Compilador: valida packs al cargar, desactiva `raw` por defecto, acepta packs autocontenidos y devuelve versión y hash corto. El CLI acepta `--pack archivo.sp` y `--permitir-raw`.
- Validación: rechaza HTML/CSS prohibido y advierte sobre ids estándar, tokens y colores no definidos.
- Áurea contiene los diez componentes y cambia la estructura de `hero` y `card.proyecto`; Minimal conserva `incluir componentes`.
- El prompt muestra firmas y reglas sin plantillas. La vista muestra advertencias y ofrece la opción explícita para `raw`.

## Gramática

`sp 1` versiona el formato. `version X.Y.Z` versiona el pack. `alias-de viejo` conserva el id anterior. `incluir componentes` incorpora la base; un `comp id alias` local la sustituye. Cada `comp` admite `prop nombre texto|url|numero|hueco|enum(a|b)`, `html`, `css` y `variante`. `pagina` contiene líneas indentadas de especificación por defecto.

## Verificación

- Precondición: HEAD `25e0a5a`; `bun test`: 76/76.
- Final: `bun test`: 81/81. `bun run build`: correcto; entrada `index-*.js` 50,13 KB gzip (límite aproximado 60 KB).
- `bun run sp:medir`: Minimal 2.134 caracteres de pack, 11.097 con base, ~479 tokens por llamada; Áurea 10.691, 19.654, ~437; Monolito 1.883, 10.846, ~434. Estimación caracteres/4, no tokens facturados.
- `bun run sp:compilar` con Minimal y Áurea y ambos ejemplos: cuatro compilaciones correctas. `ejemplo-2` requirió `--permitir-raw` deliberadamente.
- `bun run dev --host 127.0.0.1`: servidor Vite inició en el puerto 1420.

## No verificado

La comprobación interactiva de la vista «Estilos», selección de cada pack, «Cumple» y consola quedó pendiente: el navegador de automatización respondió «browser access host is unavailable» al abrir el servidor local. Por ello, la verificación obligatoria de UI no está completa. No se hizo la prueba real `prompt-codex-sp-prueba.md`, según lo solicitado. No se implementó el empaquetador opcional.

SP-AUTOCONTENIDO: INCOMPLETO
