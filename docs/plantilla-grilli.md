# Plantilla Grilli — motor de zips

Implementada como plantilla propia de Quimera: `prototipo/plantillas/fuentes/grilli/`, manifiesto versión 1, `modo: repo`, salida `src/grilli`, cuatro huecos directos y licencia MIT. Landing responsive con carta ilustrativa, carrito en memoria, cantidades, total en céntimos y notas. El enlace `wa.me` incluye el pedido codificado y solo se habilita con teléfono internacional válido y carrito no vacío. No tiene dependencias externas, pagos ni llamadas a modelos.

## Registro y construcción

El catálogo (`prototipo/fiber-rs/src/plantillas/catalogo.rs`, `listar_plantillas_locales`) descubre automáticamente cada `.zip` en la carpeta de plantillas; no hay registro estático que modificar. `grilli.zip` queda al lado de `crm-basico.zip`. La carpeta puede sustituirse con `ORCHESTOR_PLANTILLAS_DIR` (ver `EMPEZAR.md` y `ESTADO.md`).

Construcción ejecutada: `sh prototipo/plantillas/construir.sh`. Se comprobaron integridad del zip y coincidencia byte a byte con sus fuentes. El procedimiento también reconstruye CRM; su contenido resultó idéntico y se conservaron los bytes del zip original para evitar un cambio de metadatos ajeno a la tarea.

## Información pendiente

La búsqueda de Grilli en el repositorio no encontró documentación, notas, una plantilla original ni identidad visual de referencia. No se afirma equivalencia con una plantilla externa llamada Grilli. Falta confirmar si el nombre alude a alguna obra concreta y aportar su referencia/licencia si se espera usarla. Se entregó una implementación original basada en la función solicitada.

Tampoco se aportaron menú, precios, moneda, teléfono, dirección u horario reales. El nombre y teléfono vienen de `proyecto.empresa.nombre` y `proyecto.contacto.telefono`; dirección y horario son opcionales. Antes de publicar hay que sustituir la carta y precios de ejemplo en EUR (`datos.js`) y su aviso. El total suma platos; cualquier cargo o condición adicional debe confirmarse con el restaurante. El carrito se pierde al recargar y el mensaje debe enviarse y confirmarse en WhatsApp.

## Verificación realizada

- `node --check` sobre `app.js`, `datos.js` y el guion de navegador: correcto.
- `node --test prototipo/plantillas/grilli.test.cjs`: 2 pruebas correctas. Ejecutan los scripts reales con un DOM mínimo: suma/resta, carrito vacío, límite de 99 unidades, recuperación de foco, teléfono inválido y pedido de ejemplo (dos hamburguesas y una limonada: 28,50 EUR) con acentos, saltos de línea y caracteres especiales codificados. No sustituye una prueba visual.
- Comprobación estática del HTML: etiquetas equilibradas, IDs únicos y marcadores exactamente correspondientes al manifiesto.
- `cargo test --manifest-path prototipo/fiber-rs/Cargo.toml --lib plantillas::tests --offline`: 16 pruebas correctas. No se modificó Rust.
- `bun test prototipo/src/lib/servicios/plantillas.test.ts`: bloqueada porque no está instalado `@tauri-apps/api/core`. No se instalaron dependencias ni se modificaron archivos de bloqueo.
- Apertura de HTML intentada con Playwright: el entorno deniega la escritura en su caché habitual; usando caché temporal, Chrome termina con `SIGABRT`/`EPERM`. El servicio alternativo de navegador también está indisponible. No pudo verificarse el render, la consola ni el comportamiento responsive en navegador. Se incluye `verificar-grilli.js` para repetir esa comprobación donde haya navegador disponible: abrir `fuentes/grilli/index.html` con `playwright-cli -s=grilli open file:///ruta/absoluta/index.html` y ejecutar `playwright-cli -s=grilli run-code --filename=prototipo/plantillas/verificar-grilli.js`. Prueba teclado, 320/760/1280 px, consola, cantidades y enlace sin navegar a WhatsApp; usa un número ficticio y deja capturas en `/tmp`.

No se lanzaron misiones reales, no se enviaron pedidos y no se tocaron Rust, Svelte ni modo Diseño.

## Entrega

Cambios preparados en `codex/trello-grilli`, sin push ni cambio de rama. El commit solicitado quedó bloqueado: `git add` no puede crear `index.lock` en el directorio administrativo del worktree, fuera de las rutas con escritura permitida. La alternativa GitKraken exige aprobación y la política de esta sesión es `never`.
