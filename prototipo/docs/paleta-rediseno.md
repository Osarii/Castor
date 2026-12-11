# Paleta del armazón de Quimera

La ventana usa grafito en oscuro y caliza en claro. Son neutros de baja saturación que dejan distinguir las superficies y las filas con divisores de 1 px. El cobre de marca se reserva para la acción principal, la selección y el foco. El verde azulado señala actividad y el rojo carmín identifica errores.

| Uso | Token | Claro | Oscuro |
| --- | --- | --- | --- |
| Lista de fuentes y navegación | `--lado` | `#eae7e1` | `#141516` |
| Área de trabajo | `--centro` | `#f4f2ee` | `#191a1b` |
| Inspector | `--panel` | `#ffffff` | `#232426` |
| Selección | `--sel` | `#f0dcd5` | `#352622` |
| Texto principal | `--txt` | `#222521` | `#f1eeea` |
| Metadatos | `--txt3` | `#615b53` | `#a9a19b` |
| Foco | `--focus-line` | `#933a2b` | `#f1a28c` |
| Acción principal | `--boton-pri` | `#bf4f27` | `#bf4f27` |
| Actividad | `--ok` | `#345859` | `#a3bcbc` |
| Error | `--rojo` | `#9c2444` | `#ffacb7` |

En macOS, la lista de fuentes y la barra superior exponen el material `sidebar` con `--lado-translucido`. El área de trabajo y el inspector conservan sus fondos opacos. El ajuste de Quimera, la preferencia del sistema y la consulta de AppKit al recuperar foco pueden activar el respaldo opaco. Al quedar inactiva la ventana, la selección usa una superficie neutra y el foco pierde el acento de cobre.

En 01b, el tinte de grafito o caliza deja pasar el 42 % del material `sidebar` en ambos temas. Así la navegación comparte el acabado nativo sin cambiar los colores del área de trabajo, del inspector ni de los controles. La vista y el ajuste de accesibilidad conservan `--lado` como respaldo opaco.

En 01c, la pastilla de selección toma `--sel` y las superficies al pasar el puntero toman `--hover`. El divisor del inspector combina `--centro`, `--linea` y `--panel` para conservar una línea visible de 1 px dentro de la zona de arrastre. Los esqueletos usan `--panel-2` y `--carga-brillo`, derivado de `--panel` en claro y de `--linea2` en oscuro. El brillo neutro queda asociado exclusivamente a una lectura en curso.

`bun scripts/contraste.ts` comprueba 130 pares de texto, estados, bordes, foco, controles y barras de la traza. La prueba de paleta también comprueba tintes sobre las superficies. El contraste del material compuesto depende del escritorio y queda pendiente de comprobar en macOS.

## Hoy y lista de fuentes · 01j

Hoy conserva la paleta de caliza, grafito y cobre. La bandeja de decisiones usa `--panel` para elevarse sobre el centro. En marcha, verificaciones e indicadores usan `--campo`, con divisores `--linea` de 1 px. Esta diferencia de tono sostiene la jerarquía en claro y oscuro. El fondo `--atnf` del ícono de atención y el texto `--atn` señalan decisiones o problemas reales. El verde azulado `--ok` marca actividad confirmada, verificaciones y cuota disponible. La lista de fuentes conserva el material translúcido de la ventana con el respaldo opaco descrito arriba.


En 01e se conserva la paleta de caliza, grafito y cobre. Los botones secundarios usan `--superficie-vista` y `--linea2` para distinguir sus bordes de los divisores entre áreas. Los controles segmentados combinan `--segmento-fondo` con `--segmento-activo` y un relieve de 1 px basado en `--linea`. Diseño mantiene la superficie opaca de la vista previa y el cobre identifica la acción de anotar.

En 01f, Agentes usa el centro de caliza o grafito para el inventario y el panel opaco para el inspector y las hojas. Los divisores usan `--linea`, la selección usa `--sel` y los metadatos usan `--txt2` y `--txt3`. El punto de estado comparte `--ok`, `--txt3` y `--atn` con la lista de fuentes. El cobre de la barra identifica «Volver a detectar» y el del inspector queda reservado para el foco y la atención.

En 01g, la lista secundaria de Ajustes conserva el tono de navegación con `--lado` y `--lado-translucido`. Consumo usa divisores `--linea` para separar el resumen del detalle. La barra de estado reserva `--atn` para la cuota agotada.

## Importación de proyectos

La hoja y el inspector usan `--panel` y la lista usa su superficie translúcida habitual. El cobre conserva la jerarquía de agregar, analizar o aceptar fases, y `--atn` distingue errores que requieren atención. Las divisiones usan `--linea` y la evidencia permanece en los tonos de texto de la interfaz. Los 98 pares del control de contraste pasan en claro y oscuro.

En 01k, la barra de clonación toma el verde azulado `--ok` sobre `--campo`, con un borde `--linea2`. El relleno identifica la actividad y el destello toma `--panel` para marcar nuevos porcentajes. Los orbes reutilizan el cobre del estado de trabajo del componente existente. El estado de conexión de Diseño usa la superficie opaca del navegador y reserva el cobre para «Abrir en Terminal». Se conservan los valores de caliza, grafito y cobre en ambos temas.

## Informe de importación · 01l

El informe usa la paleta de caliza, grafito y cobre. Las cabeceras y el inspector usan superficies opacas. Los divisores `--linea` ordenan el resumen, la evidencia y el plan. Los bloques de comandos y las fichas usan `--panel` para facilitar la lectura. El cobre distingue las fases incluidas, el foco y la acción principal. Los motivos que requieren atención usan `--atn`.

## Línea de tiempo de la corrida · 06

Actividad conserva las superficies opacas de caliza y grafito. La regla usa `--campo`, las filas usan `--centro` y el detalle usa `--panel`. La selección y el cabezal usan los tokens de cobre `--sel` y `--focus-line`. El verde azulado `--ok` identifica pasos correctos, el carmín `--rojo` señala errores y el gris `--linea2` identifica pasos en cola o sin cierre registrado. El azul `--traza-en-curso` distingue el trabajo activo y el violeta `--traza-cache` señala resultados de caché.

| Token | Claro | Oscuro |
| --- | --- | --- |
| `--traza-en-curso` | `#275b7a` | `#83bfdc` |
| `--traza-cache` | `#665382` | `#c0a8db` |

## Traza de la corrida · 07

Los hitos terminados usan `--txt2` sobre el centro opaco de caliza o grafito. El azul `--traza-en-curso` mantiene visible el trabajo activo y el violeta `--traza-cache` distingue los resultados que llegaron desde caché. El cobre señala la selección, el cabezal y el botón principal. El carmín `--rojo` acompaña los fallos con un ícono y texto. La parte de cada barra que aún no revela el cabezal queda tenue. El detalle en `--panel` mantiene la separación de superficies con un divisor de un píxel. El contraste se comprueba en ambos temas con `scripts/contraste.ts`.

## Profundidad sin vidrio y vida sutil · 40b

Para dar relieve sin `backdrop-filter`, glow ni grano, se usan tres niveles opacos de superficie (`--centro`, `--panel` y `--tarjeta-elevada`), un borde superior de 1 px apenas más claro (`--borde-superior-tarjeta`) y una sombra suave de una sola capa reservada a elementos flotantes (`--sombra-flotante` en menús, avisos e inspector). El azul pastel informativo (`--traza-en-curso` y `--fondo-informativo`) marca información y actividad en marcha; el cobre de marca queda reservado a la acción principal, la selección, el foco y lo que pide atención.

| Uso | Token | Claro | Oscuro |
| --- | --- | --- | --- |
| Tarjeta elevada (hover) | `--tarjeta-elevada` | `#faf9f7` | `#2a2b2e` |
| Borde superior de tarjeta (1 px) | `--borde-superior-tarjeta` | `#e2dfd9` | `#38393c` |
| Fondo informativo pastel | `--fondo-informativo` | `#e1edf5` | `#283c49` |
| Sombra flotante (una capa) | `--sombra-flotante` | `0 4px 14px #00000018` | `0 4px 16px #00000040` |

## Patrón semántico · 74

La norma vigente es [patron-color.md](patron-color.md). Sustituye las asociaciones históricas de actividad y éxito descritas arriba: éxito es verde, actividad azul con punto del motor, atención ámbar, error carmín e información violeta. La marca #8C0E03 se reserva para acción principal y selección; categorías y datos se presentan en grises. No se cambian las superficies ni los textos base del encargo 73.
