# Correcciones de la captura: ventana única y Fases

Fecha: 27 de noviembre de 2026.

## Cambios

- `VentanaEscritorio.svelte` vuelve a repartir las ventanas visibles cuando cambia el área disponible: plegar el árbol, agrandar o maximizar la aplicación. Una sola ventana llena el área. El ajuste con puntero o teclado guarda la revisión de organización en que ocurrió; se conserva, limitado al área, hasta abrir, cerrar, minimizar, restaurar u organizar ventanas. Enfocar una ventana no lo invalida. Las minimizadas conservan el rectángulo durante su animación de salida.
- `ventanasModelo.ts` concentra esa decisión en `repartirVentana`, usando el mosaico y los límites existentes. Dos pruebas nuevas cubren cambios sucesivos del área con una, dos y cuatro ventanas, conservación y limitación del ajuste manual y su vencimiento al reorganizar. Las pruebas existentes del escritorio verifican qué acciones incrementan esa revisión.
- `BarraEscritorio.svelte` limita cada botón a 15 rem, permite reducirlos y muestra puntos suspensivos. Los iconos conservan su tamaño y el título completo queda en `title` y en el nombre accesible. Se mantiene el desplazamiento como respaldo cuando hay más ventanas de las que caben físicamente.
- `Proyecto.svelte` conserva `.tarea-fases` dentro del ámbito CSS de Svelte. El selector compilado incorpora la clase del ámbito además del contenedor y del descendiente; supera la especificidad de las reglas locales del módulo diferido, independientemente de cuál llegue después. Se corrigieron todas las anulaciones de ese bloque: cabecera, herramientas, lista, padding del módulo, distribución del contenido, fases duplicadas, banner del operador y cabecera del detalle. También se revisó la anulación de `.fases` en `PanelDerecho`: ya tiene un padre con ámbito y no presenta el mismo empate.
- `PanelDerecho.svelte` elimina la cabecera interior que repetía «Fases de la tarea» y el título completo. El `summary` exterior sigue siendo el control para plegar el panel. Los criterios de `FasesResumen.svelte` ocupan como máximo tres líneas; mantienen el texto completo al pasar el puntero y en «Se pidió» al desplegar cada fase, también con teclado.

Se conserva la apariencia existente, sus tokens, las acciones y la carga diferida. No se añadieron dependencias, observadores, temporizadores ni servicios. El reparto reutiliza el efecto que ya responde a las medidas del área; el ajuste manual añade únicamente una revisión por ventana. Se elimina una cabecera renderizada.

## Por qué aparece «Continuar fase» con 1/1 verificadas y «Hecha»

El botón general de `DetalleObjetivo.svelte` se muestra cuando se cumple:

```ts
objetivo.pausado && !objetivo.cancelado && !objetivo.vencido && !hayAprobacionEnTarjeta
```

No comprueba `objetivo.estado` ni si quedan fases por ejecutar. `hayAprobacionEnTarjeta` solo contempla fases esperando aprobación o pendientes con revisión manual y cero intentos; una fase verificada no lo activa.

«Hecha» procede de `estadoTarea` cuando el estado consolidado es `verificado`. Como comprobación de lectura, `Objetivo::estado()` en `fiber-rs/src/objetivos.rs` devuelve `Verificado` para fases terminadas antes de consultar `self.pausado`. Por tanto, `estado = verificado` y `pausado = true` pueden coexistir: son campos distintos y explican lo observado. El contador 1/1 cuenta exclusivamente los estados de las fases.

La captura corresponde por su ubicación al botón general, no al botón de aprobación de una fase. Se infieren sus indicadores a partir de la condición de renderizado; no se consultaron los datos privados de esa tarea. Al pulsarlo se conserva la confirmación de `autorizarYContinuar` y su llamada a `servicioObjetivos.continuar(obj.id, true)`. No se cambió esta condición, el texto ni el comportamiento, como se solicitó.

## Validación y límites

- `bun test src`: 335 pruebas correctas, 0 fallos, 70 archivos.
- `bun run check`: comprobación de tipos y límite de 950 líneas.
- `bun run build`: compilación de producción correcta.
- `git diff --check`: correcto.
- El detector de interfaz señaló únicamente el borde preexistente de la línea de tiempo; se conserva porque pertenece al diseño y queda fuera del arreglo.

Pendiente: comprobar visualmente en la aplicación Tauri con la tarea real, árbol plegado, varias ventanas, zoom de texto y cambios de tamaño. No se ejecutó Playwright, Chromium, Electron, Node ni servicios reales. No se midieron arranque, memoria ni fluidez en hardware; la revisión de coste se limita al código. No se modificó Rust, por lo que no correspondía ejecutar Cargo. No se realizaron operaciones de escritura en Git.
