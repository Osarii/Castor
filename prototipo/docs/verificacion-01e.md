# Verificación de escritorio · 01e

«Sí» indica una comprobación de código o automatizada. «No» indica que el punto queda sin cumplir o está fuera de la función de esa vista. «NC» significa «no se pudo comprobar» en la app real. La conexión de loopback para el puente de UI devolvió `EPERM`. Las verificaciones de macOS quedan pendientes.

| Criterio | Hoy | Conversar | Fases | Diseño | Código | Ajustes | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Abre sin portada web ni tarjetas flotantes | Sí | Sí | Sí | Sí | Sí | Sí | Sí |
| Abre en trabajo útil o último contexto | Sí | Sí | Sí | Sí | Sí | Sí | Sí |
| Selección y ubicación identificables | Sí | Sí | Sí | Sí | Sí | Sí | Sí |
| Una acción principal visible | NC | NC | NC | NC | NC | NC | No |
| Propiedades del objeto en un inspector | Sí | No | Sí | Sí | Sí | No | No |
| Divisores y superficies delimitan las áreas | Sí | Sí | Sí | Sí | Sí | Sí | Sí |
| Ajustes en ventana propia con ⌘, | Sí | Sí | Sí | Sí | Sí | Sí | Sí |
| Flecha al pasar sobre controles | NC | NC | NC | NC | NC | NC | NC |
| Arrastrar barras o títulos sin seleccionar texto | NC | NC | NC | NC | NC | NC | NC |
| Texto de trabajo seleccionable y copiable | Sí | Sí | Sí | Sí | Sí | Sí | No |
| Sin rebote de ventana ni zoom de teclado o pellizco | NC | NC | NC | NC | NC | NC | NC |
| Barra de título arrastra y deja libres los semáforos | NC | NC | NC | NC | NC | NC | NC |
| Menú contextual nativo útil | NC | NC | NC | NC | NC | NC | NC |
| Comandos de la vista en el menú nativo | Sí | Sí | Sí | No | No | Sí | No |
| Recorrido con teclado, búsqueda, Escape y atajos | NC | NC | NC | NC | NC | NC | NC |
| Foco de teclado visible | Sí | Sí | Sí | Sí | Sí | Sí | Sí |
| Selección y acentos se atenúan al perder el foco | NC | NC | NC | NC | NC | NC | NC |
| Temas y preferencias de accesibilidad del sistema | NC | NC | NC | NC | NC | NC | NC |
| Cambio de vista sin spinner ni recarga | Sí | Sí | Sí | Sí | Sí | Sí | Sí |
| Transiciones de navegación de hasta 150 ms en la app | NC | NC | NC | NC | NC | NC | NC |
| Carga y errores se muestran en su propio panel | Sí | Sí | Sí | Sí | Sí | Sí | Sí |
| Decisiones, actividad y verificaciones distinguibles | Sí | No | Sí | No | No | No | Sí |
| Estado de agentes con datos observados | Sí | No | Sí | No | No | Sí | Sí |
| Se puede revisar qué se hará antes de aprobar | Sí | No | Sí | Sí | No | No | No |
| Veredicto, criterios, evidencia y acceso al diff | No | No | Sí | No | Sí | No | No |
| Diff ordenado y notas por línea | No | No | Sí | No | Sí | No | No |
| Hitos y detalle técnico plegado | Sí | No | Sí | No | Sí | No | No |
| Modelo, rama o worktree, contexto y motivo visibles | No | No | Sí | No | No | No | No |
| Consumo distingue caché de gasto nuevo | Sí | No | Sí | No | No | No | Sí |
| Colores por tokens | Sí | NC | NC | Sí | Sí | NC | Sí |
| Cobre para selección, foco, acción o atención | Sí | Sí | Sí | Sí | Sí | Sí | Sí |
| Movimiento expresivo localizado y sin frenar la app | NC | NC | NC | NC | NC | NC | NC |
| Tipografía compacta y cifras tabulares | Sí | NC | Sí | Sí | Sí | Sí | Sí |
| Datos reales y ausencia de dato explícita | Sí | Sí | Sí | Sí | Sí | Sí | Sí |
| Controles con una acción conectada | Sí | Sí | Sí | Sí | Sí | Sí | Sí |
| Español neutro | Sí | NC | Sí | Sí | Sí | Sí | Sí |
| Roles y contraste efectivo | NC | NC | NC | NC | NC | NC | NC |
| Hasta 950 líneas y sin dependencias nuevas | Sí | Sí | Sí | Sí | Sí | Sí | Sí |

## Bloqueantes

- **Conversar.** El import y el plazo dependían de dos callbacks de pintura. Ahora empiezan al montar la vista y un import pendiente o fallido muestra un error local en un máximo nominal de ocho segundos. Un estilo global oculta visualmente la etiqueta accesible del esqueleto. Queda pendiente reproducir en release el origen del primer bloqueo observado por el usuario.
- **Diseño.** El scroll usa una cola serial que envía entradas de Chrome y recibe un PNG completo por lote a través de IPC. Cada PNG debe decodificarse en WebKit. El sondeo de capturas comparte la cola. La interacción ahora aplaza el sondeo de Diseño, suprime los movimientos del armazón y pide decodificación asíncrona. Con el medidor de desarrollo activo, la marca `Quimera · scroll CDP + captura + IPC` mide el tiempo de ida y vuelta sin instalar un bucle de cuadros. La comparación con la landing real queda pendiente.
- **Aviso de macOS.** El actualizador tenía permisos para reemplazar `Quimera.app`. En macOS quedan habilitadas las consultas de actualización y la descarga se abre en la página de publicación. Las rutas de exportación, perfiles temporales y preparación de Diseño rechazan destinos dentro de paquetes, incluidos los destinos físicos de enlaces. Código lee el estado de Git sin bloqueos opcionales. Queda pendiente atribuir a una operación concreta el aviso observado durante la prueba.

## Datos y límites

- Hoy usa decisiones, pasos de corridas, bitácoras de verificación, registro de agentes, consumo y lecturas de cuota. El último proyecto proviene de la navegación de Quimera. El grupo de verificadas retrocede hasta siete días si hoy no tiene cierres fechados.
- Ajustes usa los perfiles instalados de los CLI, el llavero y las lecturas de cuota. La sesión de Gemini se inicia en la terminal del sistema.
- Código usa las rutas y estados de Git y el diff guardado por Fiber. En el alcance de la última aprobación, la bitácora determina qué corridas ya existían al aprobar. Una corrida antigua puede conservar el parche sin conservar las dos versiones de un binario. En ese caso la vista indica la ausencia de ese archivo.
- La paleta conserva los tokens documentados en [Paleta del armazón](./paleta-rediseno.md).


## Verificaciones automatizadas

- `bun test src` ejecutó 844 pruebas, incluido el inventario de movimiento y las regresiones de Conversar, texto de auditoría, Código y el contador.
- `bun run check` terminó con cero errores y cero avisos.
- `bun run build` generó la compilación de producción.
- `bun scripts/lineas.ts` comprobó un máximo de 939 líneas.
- `bun scripts/contraste.ts` comprobó 98 pares sin fallos.
- `cargo check` terminó sin errores y conservó dos avisos existentes sobre un método obsoleto y una función sin uso.
