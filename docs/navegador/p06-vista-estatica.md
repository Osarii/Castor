# Lodge: primera vista estática

La ruta experimental del host transforma un documento HTML en un árbol DOM
acotado, aplica un subconjunto de CSS y produce cajas de texto y fondos. Las
cajas se dibujan en un `ScrollView` de Slint. Cada pestaña conserva su layout;
una respuesta de navegación obsoleta se descarta antes de modificarlo. La
petición y sus redirecciones siguen pasando por la política de bloqueo.

## Alcance comprobado

- Prueba local: HTTP → extracción → DOM → CSS → cajas, con color y fondo,
  excluyendo contenido de `script`.
- Compilación del host con la feature `navegador`.
- Sin ejecución ni inspección de la ventana tras la regla de usar solo terminal.

## Límites actuales

La anchura del layout se fija a 900 px y no responde aún al cambio de tamaño.
La implementación de CSS solo cubre selectores y propiedades básicas; no hay
imágenes, fuentes externas, CSS externo, tablas, flex, grid, formularios,
interacción con enlaces ni JavaScript. El ancho del texto se estima por
caracteres. Esta vista es un prototipo estático, no un motor web completo.
