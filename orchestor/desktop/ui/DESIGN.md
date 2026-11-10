# Weir · Lienzo

Modo **Operate**. Dirección de la fase 1: lienzo infinito sin temática. El usuario inspecciona todos sus proyectos, acerca para ver agentes y abre evidencia sin abandonar el contexto.

## Sistema visual

- Lienzo oscuro `#0a0a0e`, rejilla de puntos tenue; tema claro por `prefers-color-scheme`.
- Inter local, texto de interfaz 12–14 px; espaciado de 4/8 px. Un solo acento violeta suave para foco y trabajo en curso.
- Estados siempre con etiqueta y punto: verificado verde, reparando ámbar, falló rojo, cancelado gris.
- Proyectos como marcos de borde translúcido de 1 px y esquinas suaves. A escala distante muestran nombre y estado; al acercar muestran agentes. Los nodos tienen icono de rol, Orquestador más grande y chips de skills disponibles.
- Nombres cortos para proyectos y misiones, renombrables en el lienzo y guardados localmente. El prompt completo de la misión está colapsado en el panel de evidencia.
- Pan y zoom de Svelte Flow; cámara 220 ms. `prefers-reduced-motion` quita las animaciones. Lista lateral, foco visible y entrada por teclado ofrecen la alternativa accesible.

## Fase 2 · lectura del flujo

- Conexiones curvas de 1 px, blancas y tenues; un punto indica actividad. El número aparece al seleccionar un paso o al pasar sobre la conexión. Sin movimiento con `prefers-reduced-motion`.
- Salud de Fiber, Castor y PC resumida en tres puntos discretos con nombre accesible y detalle al pasar el cursor. Si no responde el servicio, se indica la falta de datos.
- Explorador y detalle sobre el lienzo en panel translúcido. El detalle entra desde la derecha y se cierra con botón o navegación. La lista de agentes permanece en los nodos; el panel muestra evidencia y terminal solo tras un clic.
- Zoom agrupado abajo a la izquierda y minimapa abajo a la derecha, con bordes y espacio para evitar recortes. Búsqueda ⌘K y alternativa de lista conservadas.

## Límites de esta fase

Conexiones, minimapa, panel de detalle y Avanzado conservan su comportamiento. Terminal solo de lectura, montada tras clic. No hay fuentes ni servicios CDN en ejecución. El backend no expone modelo, esfuerzo ni extensiones de agentes: la interfaz presenta esas ausencias.

## Fase 3 · Avanzado

- El Lienzo sigue siendo el inicio. Avanzado ocupa una entrada secundaria al pie de la barra lateral.
- Avanzado conserva servicios, proyectos y misiones, evidencia, manifiesto y creación de misión. Sus secciones tienen cabecera propia y superficies discretas coherentes con el lienzo.
- Si Ollama o Reranker no responde, la PC muestra el estado sin una latencia que pueda confundirse con disponibilidad.

## Fase 4 · cierre visual

- La cabecera ocupa una franja propia sobre el lienzo. La distribución inicial de proyectos usa dos columnas para que el panel lateral no tape los marcos.
- Capturas de Lienzo, proyecto, misión, agente, terminal y Avanzado en claro y oscuro; prueba de 200 proyectos y navegación por teclado en Chrome.
- El cierre registra por separado las medidas del navegador y las del paquete macOS; una medida nativa sin instrumento disponible queda sin resultado.
