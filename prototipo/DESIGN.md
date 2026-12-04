# Sistema visual de Quimera

## Superficies y color

`src/app.css` define los tokens. `src/lib/ui/base.css` los aplica a botones, campos, barras, listas, avisos y estados. La superficie de trabajo sólida usa `--panel` (blanco en claro y #1d1f22 en oscuro en la paleta base); `--campo` distingue entradas, `--linea` separa regiones y `--linea2` delimita controles. `--txt`, `--txt2` y `--txt3` forman la jerarquía de lectura. `--pri` y `--sobre-pri` identifican la acción primaria. `--ok`, `--atn`, `--rojo` y sus fondos suaves señalan estados con texto. `--focus-line` marca el foco.

`src/lib/ui/glass.css` ajusta los tintes de `--riel`, `--lado`, `--centro` y `--workspace-nav`, además de sombras y reflejos, según tema y preferencia de superficie sólida. El filtro del esquema actual es `none`. Los paneles densos del grupo usan `--panel`, que conserva un valor opaco con ambas variantes.

## Tipografía, radio y ritmo

- `--sans` usa Segoe UI, fuentes de sistema Apple y Helvetica Neue como alternativas. `--mono` usa JetBrains Mono para rutas, código e identificadores.
- Texto base de 13 px. Los tokens de etiqueta, texto secundario, vista y diálogo corresponden a 11, 12, 15 y 18 px con escala de texto al 100 %.
- Radios `--r-sm`, `--r-md` y `--r-lg` de 8, 12 y 16 px. `--r-panel` es 16 px, `--r-control` y `--r-dialogo` son 18 px. `--r-boton` mantiene los botones redondos.
- `--s1` a `--s8` corresponden a 4, 8, 12, 16, 24, 32, 40 y 48 px. Filas y controles de escritorio de 32 a 36 px, barra de 52 px. En las vistas del grupo, los objetivos táctiles alcanzan 44 px.

## Supuestos

El código es la referencia del sistema visual actual. El trabajo conserva el tratamiento existente del lanzador y los botones y usa superficies sólidas para las vistas de trabajo. El diseño de las cuatro vistas se guía por el ancho disponible de cada ventana y por el contenido que debe verse primero.
