---
name: estilo-quimera
description: Estilo visual de Quimera, sacado de la app del iPhone y de la pantalla Hoy del escritorio. Usala antes de diseñar, rediseñar o revisar cualquier pantalla de Quimera (Fases, Proyectos, Conversar, Apps, Ajustes, cargas, vacíos), al hacer una propuesta visual o cuando Jared diga que algo se ve antiguo, feo, como página web o que se parezca al iPhone o a Hoy.
---

# Estilo visual de Quimera

Una pantalla dice una sola cosa en grande y deja lo demás callado. El proyecto se reconoce por su figura: un polígono imposible con un lado por fase.

Leé el detalle según lo que vayas a tocar:
- Escritorio (Svelte): [references/escritorio.md](references/escritorio.md). Variables, medidas, recetas, movimiento y trampas.
- iPhone (SwiftUI): [references/iphone.md](references/iphone.md). Valores, pantallas y qué se puede llevar al escritorio.

Si una medida de esos archivos no coincide con el código, manda el código.

## Reglas de Jared
Son pedidos suyos; no se negocian sin preguntarle.
- Nada de bordes que brillan, luces que recorren bordes, glow ni vidrio. Lo activo se destaca quieto.
- Toda animación usa el motor propio, `prototipo/src/lib/ui/movimiento`, y queda anotada en `prototipo/docs/catalogo-movimiento.md`.
- Las bibliotecas web son referencia, no dependencias. Nada de Node: bun.
- Tiene que sentirse como app de escritorio, no como página web.
- Rápido y sin saltos: al volver se ve lo último, y la silueta de carga sale solo si tarda.
- Un cambio visual no quita funciones. Hacé el inventario antes de tocar.

## «Te necesita» en el escritorio: caminos rojos
Jared vio el bloque rojo a media pantalla y dijo que «se ve raro ahí». Propuso «agregar "caminos" formando figuras», eligió la versión sin bloque y pidió «que en fallo parpadeen los caminos». El iPhone conserva su pantalla roja.
- Rojo solo en los caminos, en el lado que falló y en el nombre del proyecto. Título y botones, con los colores normales.
- Los caminos nacen en los bordes de la figura, doblan a 60°, nunca pasan sobre el texto y arman otra figura en el borde. Sin puntas sueltas.
- Parpadeo de 2,4 s, solo opacidad (baja a 35 %), en onda desde la figura y sin brillo. Quietos con movimiento reducido o ventana sin foco.
- Bajo 640 px de ancho no va la segunda figura.
- Reutilizá `CaminosHoy.svelte` y `caminosHoyModelo.ts` de `prototipo/src/lib/modulos/hoy`, y `--camino-1/2/3`. Dejá 44 px libres arriba y abajo. Nacieron en la rama `claude/hoy-caminos` (a5d44858); si no están en la tuya, falta unirla.

## Principios
Los armaron las sesiones a partir de sus quejas; él aprobó el resultado del iPhone en conjunto.
1. **Un foco por pantalla.** Título de unas 2,5 a 4 veces el cuerpo. Lo demás, claramente menor.
2. **La figura lleva el avance.** `FiguraProyecto` grande en el foco, de 42 en las filas. Reemplaza contadores, barras y tarjetas de cifras.
3. **Sin cajas.** Se separa con espacio y tamaño de letra; las filas van directo sobre el fondo.
4. **El color es estado.** Crema o tinta: listo. Verde: trabaja. Rojo: te necesita. Gris azulado: pendiente. No hay color de adorno.
5. **Un solo lugar con caminos rojos,** el que pide la decisión, sobre el fondo normal. En el escritorio no hay bloques rojos. Los demás pendientes van en la lista con texto rojo.
6. **Cada dato aparece una vez.** Si el filtro ya dice «2», no hace falta una tarjeta que diga «2».
7. **Texto completo.** Si un título no cabe, cambiá la forma de la pantalla antes que cortarlo.

## Cómo se arma una pantalla de escritorio
1. Escribí en una frase qué necesita saber Jared al abrirla. Eso es el foco.
2. Decidí los estados: te necesita, trabajando, todo terminado, vacío, cargando y error.
3. Foco: figura, nombre, qué pasó, dato, una acción llena y como máximo una suave.
4. Lista: figura, nombre y estado, cuenta a la derecha. Las acciones de una fila salen con el mouse o el teclado; las urgentes quedan a la vista.
5. Fases de un proyecto: línea vertical de rombos con el título completo, sin tarjeta por fase.
6. Reutilizá `BotonAccionHoy`, `FiguraProyecto`, `ladosProyecto`, `cuentaFases`, `estadoFila` y las variables `--hoy-*`, `--camino-*` y `--figura-*`. No dupliqués colores ni llamés al motor de tareas por tu cuenta.

## Textos
Voseo de Costa Rica, frases cortas y sin jerga. El título cuenta el hecho («La revisión quedó incompleta») y el detalle dice qué sigue. Las acciones son verbos: Continuar, Pausar, Volver a auditar, Ver la fase. Si algo gasta cuota, se dice antes del clic. Si falta un dato, «Sin dato»; nunca un cero inventado.

## Antes de mostrarla
- Se entiende en un vistazo cuál es el foco.
- Funciona en claro y oscuro, en ventana grande y en 1100×700.
- El estado se entiende sin color, el foco del teclado se ve y las filas se recorren con flechas.
- Con «Reducir movimiento» nada se desplaza ni late.
- No se perdió ninguna función del inventario.

## Todavía sin opinión de Jared
El menú corto con «Más herramientas». Los caminos rojos los eligió en un dibujo; todavía no los vio en la app real.
