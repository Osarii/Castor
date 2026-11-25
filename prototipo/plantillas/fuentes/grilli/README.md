# Grilli

Landing de restaurante, carta, carrito en memoria y enlace `wa.me` con pedido codificado. Abrir `index.html`; no requiere servidor ni compilación.

El motor rellena los campos de `plantilla.json` y escribe en `src/grilli/`. Nombre y teléfono son obligatorios; dirección y horario son opcionales. El teléfono debe ser internacional, sin prefijo `00`; se admiten separadores habituales. Si no cumple 8–15 dígitos empezando por 1–9, el envío permanece deshabilitado. Las fuentes sin rellenar muestran ese estado por seguridad.

Antes de publicar, sustituir la carta ilustrativa de `datos.js` (precios enteros en céntimos de EUR) y retirar el aviso de ejemplo de `index.html` después de validar los datos reales. No se aportaron menú, moneda, teléfono, horarios ni identidad visual de un restaurante real. El nombre Grilli identifica esta plantilla propia; no se pudo identificar una plantilla externa concreta en el repositorio.

El carrito admite hasta 99 unidades por plato. No se guarda tras recargar. Las notas solo pasan a WhatsApp al seguir el enlace; no hay pagos, analítica ni peticiones de red previas. El usuario debe enviar el mensaje allí y recibir confirmación; el total solo suma platos y no incluye cargos adicionales.

Reconstruir desde el repositorio con `sh prototipo/plantillas/construir.sh`. El zip en `prototipo/plantillas/grilli.zip` es el registro: el catálogo local descubre los zips automáticamente, como `crm-basico.zip`.
