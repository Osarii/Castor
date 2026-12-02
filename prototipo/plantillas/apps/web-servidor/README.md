# App web con servidor

Plantilla mínima con Bun y servidor local. Instala dependencias con `bun install --frozen-lockfile --ignore-scripts`; revisa y aprueba cualquier ejecución desde Quimera.

El servidor escucha únicamente en `127.0.0.1:3000`. La plantilla declara acceso de red para que la vista local pueda abrirse fuera del sandbox; revisa el código y desactiva `red` si el proyecto no lo necesita.
