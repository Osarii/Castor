Desde la raíz del repositorio:

```sh
zsh prototipo/scripts/e2e-motor.sh
```

También funciona desde cualquier directorio indicando la ruta al script. Requiere Rust, Git y Bun en PATH para resolver el ejecutable de pruebas; no usa Node, red, cuentas ni agentes reales. Cargo usa `--offline` y necesita las dependencias de Rust ya disponibles.

La prueba Rust ignorada `e2e_motor::e2e_motor` crea un repositorio temporal Mini Tickets (Bun, Vite, React y TypeScript), valida el plan e instala mediante `instalador-rs` con un gestor determinista inyectado. Ejecuta tres fases con Fiber, agentes y auditor simulados y pruebas TypeScript ejecutadas realmente con Bun; comprueba snapshots, confirma e integra los resultados. Incluye residuos de coverage tanto en el candidato como en la fase, escrituras rechazadas de manifiesto y lockfile, solicitud excepcional de zod y rechazo previo de una dependencia git+.

El script muestra la carpeta temporal de cada ejecución: `informe.txt` contiene cada caso y todas las fallas que permiten continuar; `compilacion.txt` conserva la salida de Cargo, incluidos errores previos a ejecutar los casos. No reescribe archivos del repositorio de trabajo; los commits de instalación y fases ocurren solo en el repositorio temporal.

Los casos de procesos sobrantes ejecutan Bun con permisos Medio y el perfil `ProyectoPrivado`: conservan el resultado de las pruebas, cierran el `sleep` y registran el aviso de limpieza.

El caso de puertos abre `127.0.0.1:0`, sirve HTTP y exige que una conexión externa sea denegada, tanto sin ajuste de permisos como con Medio. El caso de reparación produce primero una causa distinta y luego el mismo fallo en dos reparaciones consecutivas: exige detener la fase antes de una tercera reparación. Los casos de aislamiento necesitan ejecutarse en macOS con permiso para aplicar Seatbelt; un sandbox exterior que rechace `sandbox_apply` impide verificarlos.

Un caso adicional recorre el objetivo persistente con el despachador real, el almacén de Quimera y la compuerta real de integración: exige tres fases integradas, el objetivo `Verificado`, exactamente dos intentos en la fase que pide zod y exactamente dos instalaciones en todo el proyecto.
