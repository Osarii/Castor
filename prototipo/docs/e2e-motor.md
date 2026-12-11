Desde la raíz del repositorio:

```sh
zsh prototipo/scripts/e2e-motor.sh
```

También funciona desde cualquier directorio indicando la ruta al script. Requiere Rust, Git y Bun en PATH para resolver el ejecutable de pruebas; no usa Node, red, cuentas ni agentes reales. Cargo usa `--offline` y necesita las dependencias de Rust ya disponibles.

La prueba Rust ignorada `e2e_motor::e2e_motor` crea un repositorio temporal Mini Tickets (Bun, Vite, React y TypeScript), valida el plan e instala mediante `instalador-rs` con un gestor determinista inyectado. Ejecuta tres fases con Fiber, agentes y auditor simulados y pruebas TypeScript ejecutadas realmente con Bun; comprueba snapshots, confirma e integra los resultados. Incluye residuos de coverage tanto en el candidato como en la fase, escrituras rechazadas de manifiesto y lockfile, solicitud excepcional de zod y rechazo previo de una dependencia git+.

`prototipo/e2e-motor.txt` contiene cada caso y todas las fallas que permiten continuar. `prototipo/e2e-motor-compilacion.txt` conserva la salida de Cargo, incluidos errores previos a ejecutar los casos. Ambos se reescriben en cada ejecución. Ningún commit se hace en el repositorio de trabajo; los commits de instalación y fases ocurren solo en el repositorio temporal.

Un caso adicional recorre el objetivo persistente con el despachador real, el almacén de Quimera y la compuerta real de integración: exige tres fases integradas, el objetivo `Verificado`, exactamente dos intentos en la fase que pide zod y exactamente dos instalaciones en todo el proyecto.
