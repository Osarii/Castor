# Corregir el plan sin rehacerlo

Antes de consultar otra vez al agente, `fiber-rs` completa las rutas de configuración que faltan en `archivos` y vuelve a validar el plan. Elige la carpeta común de la fase o la raíz del repositorio. Para Cargo también detecta cada crate por sus archivos Rust y asigna el `Cargo.toml` raíz a las fases que crean miembros del workspace. Para Bun contempla tanto el `package.json` raíz como el del paquete. Cada ruta agregada se registra junto al ID de la fase.

El reintento incluye el error y pide las fases modificadas completas, con sus mismos IDs, y los paquetes nuevos en `dependencias_nuevas` cuando corresponda. El motor reemplaza esas fases por ID y conserva el orden y las demás fases. También admite un plan completo. Si la validación vuelve a fallar, conserva el mensaje de error y guarda el candidato en `planificacion-respuestas` para continuar desde allí.

| Suite | Antes | Después |
| --- | --- | --- |
| `fiber-rs` | 819 (783 aprobadas, 19 fallidas, 17 ignoradas) | 822 (786 aprobadas, 19 fallidas, 17 ignoradas) |
| `src-tauri` | 273 (260 aprobadas, 11 fallidas, 2 ignoradas) | 276 (263 aprobadas, 11 fallidas, 2 ignoradas) |

La línea base se tomó con los cambios parciales de la corrida anterior. Los conteos corresponden a las suites de biblioteca ejecutadas por `cargo test -q` con el sandbox activo. Pasaron las 25 pruebas enfocadas, incluidas las seis nuevas. La última corrida de cada suite reprodujo los fallos de la línea base, incluido `coordinador_alcance::tests::no_propone_node_ni_comandos_vacios`. Una prueba de MCP falló intermitentemente y pasó tanto aislada como en la repetición completa. El sistema de aprobación rechazó ejecutar las suites fuera del sandbox para comprobar los fallos de permisos.

La reparación agrega rutas al plan. La política de instalación y autorización de manifiestos durante la ejecución sigue a cargo del motor de fases.
