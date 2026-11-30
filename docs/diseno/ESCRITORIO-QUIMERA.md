# Escritorio de Quimera en Svelte

La estructura de escritorio se inspira en la captura de Deska: ventanas
superpuestas, cápsulas superiores, riel flotante y dock inferior agrupado.
Conserva la identidad Quimera, paleta C, Grafito y rojo, tema oscuro glass,
tema claro y ajustes de accesibilidad.

## Composición vigente · noviembre de 2026

- Identidad Quimera y ruta del proyecto arriba a la izquierda. La rama procede
  de la última lectura Git del tablero, compartida sin consultas adicionales.
  Si solo hay referencia base, se etiqueta «Base»; no se inventa `main`.
- Acciones de búsqueda, navegador y tema arriba a la derecha. Tareas abiertas
  en una fila desplazable propia, conservando abrir/cerrar y sus estados.
- Riel único de 64 px; proyectos, tareas y filtros en un panel desplegable
  sobre el escritorio. Puede cerrarse con su botón o Escape, devolviendo foco.
  Sin preferencia guardada comienza cerrado; se respeta la elección anterior.
- Dock: lanzador y recuperación de ventanas a la izquierda, panda/asistente
  al centro y atención/consumo a la derecha. Con poco espacio, los grupos se
  reorganizan en filas; las ventanas abiertas siguen siendo desplazables.
- Asistente de escritorio ancho sobre el dock, sin datos simulados. Muestra
  el estado real, propuesta pendiente y acciones realizadas por separado.
  «Detener» conserva la cancelación existente de consulta y aplicación.
- Borde rojo de muy baja opacidad durante escritura, consulta o aplicación,
  exclusivamente con panel abierto, foco y documento visible. Una capa sin
  interacción, sombras interiores estáticas y transición de opacidad. No pulsa;
  sin movimiento no transiciona. Error conserva su texto y apaga el borde.
- Tarjetas con esquinas de 16–18 px, cabeceras compactas, foco rojo y estado
  escrito con icono. Solo se muestra agente cuando existe en los datos reales.
  Trabajo, fases y Ajustes heredan las mismas superficies y escala tipográfica.

Terminales e inspector de código se incorporan con carga diferida y conservan
las ventanas descritas a continuación. Alcance, límites y comprobaciones:
[terminales e inspector](../noche/terminal.md). Evidencia del diseño general:
[docs/noche/diseno.md](../noche/diseno.md).

## Opciones disponibles

El área de trabajo mantiene la navegación y componentes existentes: proyectos,
tareas, chat, fases, cambios, navegador y herramientas de diseño. El dock
conserva las rutas de trabajo, proyectos, reuniones, reportes, biblioteca y ajustes.

«Añadir panel» abre ventanas internas de configuración, reuniones, reportes,
biblioteca y el módulo existente de trabajos y vinculación del teléfono. Sus
formularios, servicios y confirmaciones siguen siendo los de Quimera. Las
cuentas y conexiones requieren su configuración habitual. Los estados vacíos
y errores muestran el resultado real de los servicios.

La ventana de concentración incorpora un temporizador local con duración de
5, 20, 25 o 45 minutos, inicio, pausa y reinicio. Continúa minimizado y termina
con un mensaje de estado, sin sonidos, destellos ni ejecución de agentes.

## Manejo de ventanas

- Arrastrar la cabecera mueve la ventana. Las flechas del teclado sobre la
  cabecera hacen lo mismo; Mayús aumenta el paso.
- El tirador inferior derecho cambia el tamaño con puntero o flechas.
- Minimizar conserva el componente montado y sus borradores. La barra inferior
  recupera la ventana. Cerrar un panel adicional lo desmonta.
- Maximizar ocupa el área disponible y restaurar recupera el tamaño anterior.
- «Organizar ventanas» devuelve la distribución inicial. «Mostrar escritorio»
  minimiza todas las ventanas y mantiene el lanzador y los accesos disponibles.
- Solo hay una instancia de cada panel, salvo Terminales: cada sesión tiene
  su ventana independiente, hasta cuatro, sin pestañas internas. Navegar a otra
  vista conserva las terminales. En las demás vistas, navegar al área principal
  retira el panel adicional para evitar formularios e identificadores duplicados.
- La distribución de ventanas pertenece a la sesión actual. Las preferencias
  previas de tema, texto, accesibilidad y menú siguen guardándose como antes.

En pantallas pequeñas las ventanas se ajustan al espacio disponible y se operan
con sus controles y la barra inferior. No hace falta arrastrarlas fuera de la
pantalla. La aplicación móvil instalable conserva su navegación propia.

El marco de las ventanas usa tinte sin desenfoque; el riel y las cápsulas
conservan sus capas existentes. Los menús flotantes y el navegador conservan sus coordenadas. Los
rectángulos se limitan al área disponible al mover, redimensionar o cambiar
el tamaño de la pantalla.

El refinamiento p32 comparte cabecera baja, controles sin cajas y borde neutro
entre ventanas de trabajo, herramientas y terminales. El foco de teclado mantiene
su contorno accesible. Internet y Diseño comparten pestañas verticales contraíbles
y dirección redondeada, conservando sus acciones y límites. Véase
[alcance y verificación de p32](../noche/p32.md).

## Verificación

Desde `prototipo/`:

```sh
bun test src
bun run check
bun run build
bun scripts/contraste.ts
```

Las pruebas incluyen gestión real de ventanas, teclado, paneles, conservación
del tamaño de texto al minimizar, temporizador con reloj controlado, teléfono,
tema claro y oscuro, móvil y las regresiones existentes de diseño y navegador.
Las respuestas nativas se aíslan en pruebas; no se inicia ningún agente.
Esta implementación utiliza los componentes y servicios de Quimera y no
incorpora servicios privados ni el binario de Deska.

Los fondos incorporados usan grafito, blanco y rojo en ambos temas. Conservan
los identificadores `cielo/bruma/nieve/noche/granate` para leer preferencias anteriores;
«Cielo» se muestra como «Grafito» y «Granate» como «Rojo». No se borra la imagen,
atenuación, ajuste ni ASCII guardados. Los colores antiguos solo permanecen en
la tabla de migración y sus pruebas. Valores y contraste: [APARIENCIA-DESKA.md](APARIENCIA-DESKA.md)
y [paleta-c.md](../noche/paleta-c.md).
