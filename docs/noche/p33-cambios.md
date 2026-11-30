# p33 · Pestaña Cambios

Se conservaron los comentarios por corrida, ruta y ancla, su clave local
`castor:diff-comentarios:<objetivo>` y el borrador enviado al chat. No se envía
ningún mensaje automáticamente.

## Cambios

- Se lee una corrida al entrar; las restantes se solicitan con «Cargar siguiente
  corrida». Se conserva lo ya cargado si falla otra lectura y se permite reintentar.
- Todos los archivos comienzan plegados. Solo al abrirlos se generan sus líneas,
  con 200 iniciales y «Mostrar más» en tandas de 200. Al plegar se liberan las líneas
  analizadas. La evidencia original permanece intacta.
- `ArchivoDiff.svelte` contiene la vista; `diffModelo.ts`, las transformaciones
  puras; `diffServicio.ts`, la lectura y el worker. No es un panel nuevo del registro.
- Un worker por pestaña, creado al abrir el primer archivo, analiza los parches.
  Solo devuelve las líneas solicitadas. Las respuestas obsoletas se ignoran y el
  worker se termina al desmontar. Los errores permiten cerrar y abrir para reintentar.
- Los comentarios se indexan una vez por cambio de la colección, con mapas de
  archivo y ancla; no se filtran por cada línea. Se preservan resolver y reabrir.
- Se aplica `content-visibility: auto` con tamaño intrínseco a archivos y líneas;
  el plegado condicional funciona también sin soporte de esa propiedad.
- EntregaPR se importa y monta al desplegar «Subir rama y abrir PR».
  No se cambiaron sus acciones ni confirmaciones de publicación.

## Comprobación de las sospechas

La plantilla anterior ejecuta el analizador de parches para cada archivo al
renderizar. Para 10 corridas × 20 archivos × 1.000 líneas, genera 200.000 filas,
cada una con cuatro elementos: contenedor, botón, número y código.
Instrumentando el render anterior con 200 comentarios de otras rutas se midieron
**200.000 llamadas a `filter` y 40.000.000 evaluaciones del predicado**.
No se midió la frecuencia de reevaluación de la plantilla durante una interacción
en WebKit; el nuevo analizador depende solo del parche y la cantidad solicitada,
y corre fuera del hilo de interfaz.

`leerFase` invoca `fase_evidencia`, que ya es asíncrono: lectura de disco,
deserialización, cerrojo y consulta SQLite están en `spawn_blocking`
(`src-tauri/src/objetivos.rs`). El problema de solicitar todas las corridas juntas
estaba en `Promise.all` de la vista. Ahora hay como máximo una lectura pendiente.
Esto se comprobó en el código; no se midieron tiempos de IPC con datos reales.

El montaje de EntregaPR consulta candidatos, que leen objetivo y evidencias;
no lanza Git ni GitHub. Preparar/publicar sí pueden ejecutar procesos, solo tras
la acción humana. Todo el comando `entrega_pr` ya corre en `spawn_blocking`.
No fue necesario modificar Rust ni ejecutar sus pruebas.

## Medición reproducible sin navegador

`prototipo/scripts/medir-diff.ts` compila el marcado real con el compilador SSR de
Svelte. Inyecta el estado de la prueba para representar archivos cargados y una
página ya analizada; no ejecuta efectos, Tauri ni servicios. Cuenta elementos HTML
en los artículos de archivos, excluyendo texto, comentarios de Svelte, cabecera
general y EntregaPR. Estos son **nodos elemento**, no un perfil de DOM nativo.
El caso de prueba ocupa menos de 32 KiB de parche por archivo.

| Estado | Archivos | Filas de diff | Elementos HTML |
| --- | ---: | ---: | ---: |
| Antes: todas las corridas | 200 | 200.000 | 801.400 |
| Ahora: primera corrida, plegada | 20 | 0 | 160 |
| Ahora: primera corrida, un archivo abierto | 20 | 200 | 962 |
| Ahora: todas las corridas cargadas, plegadas | 200 | 0 | 1.600 |
| Ahora: todas cargadas, un archivo abierto | 200 | 200 | 2.402 |

Se ejecutó desde `prototipo/` con:

```sh
rtk bun scripts/medir-diff.ts /private/tmp/p33-DiffTarea-antes.svelte
```

El archivo anterior es la copia sin modificar de `DiffTarea.svelte` del commit
`e0b0388da997d9082a1e3354ab90464c1efb644e`. Puede recuperarse con `git show`
de ese commit para repetir la comparación. Sin argumento, el script verifica los
cuatro estados nuevos. Sus aserciones comprueban que no aparecen filas plegadas
ni por encima de la tanda inicial. Los tiempos SSR varían entre ejecuciones y
no representan latencia de la aplicación.

## Verificación y límites

- `bun test src`: **538 pruebas, 0 fallos**. Incluye anclas, paginación, índice,
  borrador, errores de evidencia, worker real, respuestas fuera de orden y cierre.
- `bun run check`: **0 errores, 0 avisos**. Ningún archivo supera 950 líneas.
- `bun run build`: correcto; worker independiente de **686 bytes**.
- `git diff --check`: correcto.
- Sin dependencias nuevas, Node, Playwright, Chromium, servicios reales ni
  operaciones de escritura de Git.

**Desviación pendiente de la restricción de tamaño:** comparando builds Vite con
la vista anterior y la actual, el total de JS/CSS generado pasa de 1.772.634 a
1.777.307 bytes: **+4.673 bytes (0,264 %)**. El archivo JS principal mantiene
106.659 bytes; el código nuevo se carga con la pestaña y el worker con el primer
archivo. No se afirma que el tamaño total haya mejorado ni que se cumpla esa
restricción estricta. La comparación anterior usa el resto del árbol actual y
sustituye únicamente `DiffTarea.svelte` por la versión original durante el build,
sin cambiar archivos del repositorio.

Pendiente verificar en WebKit/Tauri y Android reales el foco, tacto, comentarios,
desplazamiento, CSP del worker, memoria y tiempos de respuesta. Las pruebas Bun
del worker y el build no certifican esos entornos. No se midió el arranque nativo.
Se decidió no añadir virtualización ni abrir archivos automáticamente para
mantener la carga inicial acotada y evitar otra dependencia.
