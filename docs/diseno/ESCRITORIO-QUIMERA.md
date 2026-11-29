# Escritorio de Quimera en Svelte

La estructura de escritorio se inspira en la captura de Deska: ventanas
superpuestas, dock lateral, lanzador de paneles y barra de ventanas inferior.
Conserva la identidad Quimera, paleta C, Grafito y rojo, tema oscuro glass,
tema claro y ajustes de accesibilidad.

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
- Solo hay una instancia de cada panel. Navegar a esa vista en el área principal
  retira el panel adicional para evitar formularios e identificadores duplicados.
- La distribución de ventanas pertenece a la sesión actual. Las preferencias
  previas de tema, texto, accesibilidad y menú siguen guardándose como antes.

En pantallas pequeñas las ventanas se ajustan al espacio disponible y se operan
con sus controles y la barra inferior. No hace falta arrastrarlas fuera de la
pantalla. La aplicación móvil instalable conserva su navegación propia.

El desenfoque usa capas decorativas, sin transformar los contenedores de las
vistas. Los menús flotantes y el navegador conservan sus coordenadas. Los
rectángulos se limitan al área disponible al mover, redimensionar o cambiar
el tamaño de la pantalla.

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
