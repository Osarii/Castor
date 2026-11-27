# Quimera

Identidad aplicada a escritorio, portal y aplicación móvil en Svelte.

- `panda.png`: logo oficial (panda rojo sobre cuadro oscuro redondeado), sin margen.
- `app.png`: el mismo con el margen de macOS, para escritorio, web y Windows.
- `app-movil.png`: dibujo a sangre sobre `#241B19`, para iOS y Android.
- `NombreMarca.svelte`: nombre Quimera con Nunito Variable de peso grueso y
  un detalle rojo en la Q. Mantiene el estilo redondeado de la referencia;
  no es una extracción de su tipografía original. La fuente se incluye localmente.
- `Logo.svelte`: muestra el logo oficial en ambos temas.

Desde `prototipo/`, `bun run iconos` regenera los iconos de Tauri (Windows,
macOS, Android e iOS), favicon y PWA a partir de estos originales. Los nombres
antiguos `castor-192.png` y `castor-512.png` quedan como alias con el nuevo dibujo
para instalaciones que todavía conservan un manifiesto anterior.

El nombre visible y los metadatos de instalación son Quimera. Se conservan
`cr.castor.fde`, las claves de almacenamiento, los protocolos y los nombres
internos de servicios para mantener las cuentas, preferencias e integraciones.
El service worker utiliza una nueva versión de caché para actualizar los recursos.

Las pruebas de navegador verifican el nombre, carga del panda, fuente local,
temas, vista móvil y dimensiones reales de los iconos del manifiesto.
Los iconos nativos se generan aquí; los instaladores se compilan en sus plataformas.
