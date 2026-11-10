# Weir · Lienzo

Modo **Operate**. Dirección de la fase 1: lienzo infinito sin temática. El usuario inspecciona todos sus proyectos, acerca para ver agentes y abre evidencia sin abandonar el contexto.

## Sistema visual

- Lienzo oscuro `#0a0a0e`, rejilla de puntos tenue; tema claro por `prefers-color-scheme`.
- Inter local, texto de interfaz 12–14 px; espaciado de 4/8 px. Un solo acento violeta suave para foco y trabajo en curso.
- Estados siempre con etiqueta y punto: verificado verde, reparando ámbar, falló rojo, cancelado gris.
- Proyectos como marcos de borde translúcido de 1 px y esquinas suaves. A escala distante muestran nombre y estado; al acercar muestran agentes. Los nodos tienen icono de rol, Orquestador más grande y chips de skills disponibles.
- Nombres cortos para proyectos y misiones, renombrables en el lienzo y guardados localmente. El prompt completo de la misión está colapsado en el panel de evidencia.
- Pan y zoom de Svelte Flow; cámara 220 ms. `prefers-reduced-motion` quita las animaciones. Lista lateral, foco visible y entrada por teclado ofrecen la alternativa accesible.

## Límites de esta fase

Conexiones, minimapa, panel de detalle y Mission Control conservan su comportamiento. Terminal solo de lectura, montada tras clic. No hay fuentes ni servicios CDN en ejecución. El backend no expone modelo, esfuerzo ni extensiones de agentes: la interfaz presenta esas ausencias.
