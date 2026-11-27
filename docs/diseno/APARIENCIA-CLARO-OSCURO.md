# Apariencia global de Quimera

La dirección visual actual está descrita en `APARIENCIA-DESKA.md`. Este documento
conserva la referencia de la base clara/oscura anterior y sus comprobaciones.

Implementación en Svelte 5 a partir de las vistas suministradas en
`Castor-vistas-claro-oscuro.zip`. Los HTML se utilizaron como referencia visual;
no se incorporaron sus datos de ejemplo, código compilado o conexiones simuladas
a la aplicación.

## Sistema visual

- Claro: superficies blancas, fondo lavanda, texto índigo y acento violeta.
- Oscuro: superficies y bordes en grises neutros, con estados semánticos visibles.
- Tokens compartidos en `prototipo/src/app.css`; controles, tarjetas y mensajes
  comunes en `prototipo/src/lib/ui/base.css`.
- Menú lateral con etiquetas, ajustes al pie y modo compacto persistente.
  En móvil, navegación inferior y árbol de proyectos desplegable.
- Tablero de tareas por estado con búsqueda y filtro locales, conservando la
  navegación por teclado y la apertura de las tareas reales.
- Chat, ajustes, cuentas de agentes, acceso, reuniones, biblioteca, reportes,
  portal público y diseño comparten superficies, controles y colores de estado.
- Diseño permite mostrar u ocultar explorador e inspector y mantiene captura,
  selección, anotaciones, exportación y navegación del proyecto.

Autenticación, servicios, credenciales y ejecución de agentes conservan sus
contratos. Este cambio visual no sustituye el motor del navegador.

## Comprobaciones

Desde `prototipo/`:

```sh
bun test
bun --bun svelte-check --tsconfig ./tsconfig.json
bun run build
bun run test:design
```

En Linux con Chromium del sistema:

```sh
CASTOR_TEST_CHROMIUM_BIN=/usr/bin/chromium bun run test:design
```

Las pruebas nuevas de `tests/design/appearance.pw.ts` ejercitan los componentes
Svelte de producción con datos y respuestas aislados exclusivamente en la
composición de prueba. Cubren ambos temas, filtros, navegación, persistencia
del menú, móvil, login y portal; comprueban que esas interacciones no solicitan
ejecución de agentes. Capturan las vistas en `node_modules/.cache/design-test-results/`.

No constituyen una prueba de autenticación con cuentas reales ni de integración
nativa del motor de Zephium.
