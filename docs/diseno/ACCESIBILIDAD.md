# Preferencias de accesibilidad

En **Ajustes → Accesibilidad**, disponibles en la interfaz Svelte:

- Texto: 75%, 90%, 100%, 110%, 125% y 150%, con botones para aumentar o reducir.
  Los estilos de texto usan unidades relativas para conservar la jerarquía y
  aplicar el tamaño fuera de Ajustes, incluidas las vistas de entrada y móvil.
- Modo daltónico: paletas para dificultad rojo/verde o azul/amarillo, y estados
  sin color. Los nombres e iconos de estado se conservan. No se aplican filtros
  de color a imágenes ni a las capturas de proyectos.
- Reducir movimiento y destellos: desactiva animaciones y transiciones de Quimera,
  evita la transición circular de tema, reduce las animaciones del lienzo y
  detiene la reproducción animada de trazas y la oscilación del visualizador
  de audio. No controla el contenido de páginas externas.
- Restablecer accesibilidad: recupera solo estas preferencias. No borra proyectos,
  cuentas, sesiones ni datos de trabajo.

Las preferencias se aplican antes de montar la interfaz y se guardan localmente
en `castor-accesibilidad-v1`. También se sincronizan entre ventanas del mismo
origen mediante el evento `storage`. Si no se puede guardar, se mantiene el
cambio durante la sesión y se informa en Ajustes. Los datos corruptos vuelven
a valores válidos. La preferencia de movimiento reducido del sistema se respeta
aunque el interruptor propio de Quimera esté desactivado.

## Mantenimiento

El modelo y la validación están en `estado/accesibilidad.ts`; la aplicación y
persistencia, en `estado/accesibilidad.svelte.ts`. Los colores y la reducción de
animaciones se encuentran en `ui/accesibilidad.css`. Los nuevos componentes deben
usar tamaños `rem` o los tokens `--f-*` para participar en el ajuste de texto.
Las animaciones programadas deben consultar `movimientoReducido` o
`duracionAccesible`; las reglas CSS por sí solas no detienen un bucle JavaScript.

## Verificación

Pruebas de validación y regresión: `bun test src`.
La paleta vigente es C, Grafito y rojo. `src/lib/ui/paleta.test.ts` lee los tokens
reales de `app.css`: texto normal y estados ≥4,5:1; controles y foco ≥3:1.
Incluye selección, hover, botones primarios/secundarios y fondos de estado
superpuestos. `bun scripts/contraste.ts` imprime los pares sólidos.
Error se distingue mediante mensaje o icono además de un rojo rosado; la acción
principal conserva su rojo y el texto sobre acento propio de cada tema.

Suite de interacción existente (no ejecutada para la entrega de paleta C), incluyendo:

- Aumentar y reducir texto y comprobar su tamaño en componentes fuera de Ajustes.
- Recargar y recuperar las preferencias.
- Conservar controles y navegación móvil al 150%.
- Cambiar paletas en ambos temas conservando nombres e iconos.
- Detener animaciones activas y evitar la transición animada de tema.
- Respetar el movimiento reducido del sistema.
- Recuperar datos corruptos y manejar el almacenamiento no disponible.

Estas comprobaciones validan el comportamiento de la interfaz, no constituyen
una evaluación médica ni una certificación de accesibilidad.

## Evolución del escritorio · noviembre de 2026

Barras divididas y dock reordenable, tarjetas sin altura de texto fija y títulos
multilínea. Los controles compartidos usan altura mínima, y las fases pueden
crecer según el contenido. El panel de proyectos se retira también de la
interacción al cerrarse; en ventana angosta depende del menú móvil, sin heredar
una caja vacía de la preferencia de escritorio. Escape cierra proyectos y
restaura foco, respetando menús y diálogos abiertos.

El resplandor de actividad usa `--pri`, no el color de error. Solo transiciona
opacidad; se apaga sin foco, oculto, al terminar, cerrar o fallar. Las preferencias
de movimiento del sistema y de Quimera eliminan esa transición. Las pruebas
cubren los estados que lo encienden y apagan, y la visibilidad de proyectos.

La suite de código y contraste está en verde; el servicio de inspección visual
no estuvo disponible. No se certifican aquí la lectura de pantalla, la disposición
renderizada al 150% ni la operación con tacto en Android real. Véase
[la entrega](../noche/diseno.md).
