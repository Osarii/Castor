# Informe: cuentas multiagente

## Resultado

Castor ahora administra cuentas de Codex, Claude Code y Gravity (`agy`) mediante
un almacén común por proveedor. Conserva los archivos, rutas y comandos
`cuentas_codex_*` existentes; agrega comandos Tauri `cuentas_agente_*` para la
gestión compartida. Cada objetivo puede guardar una cuenta opcional por
proveedor, que se aplica a los roles de ese agente cuando la misión se ejecuta.
El motor sigue ejecutando una misión a la vez.

La interfaz de Ajustes comparte el panel de cuentas y permite crear, iniciar
sesión, comprobar, elegir por defecto y eliminar con confirmación. Los
formularios de objetivos presentan selectores por proveedor según los roles
seleccionados. IDs y nombres pasan por validación; las carpetas nuevas usan
permisos privados en Unix y las eliminaciones se restringen al almacén de Castor,
sin seguir enlaces simbólicos.

## Investigación de aislamiento

La investigación local usó `claude --help`, `agy --help` y lectura de código y
documentación del repositorio. No se inició sesión, no se consultaron archivos de
credenciales ni el llavero, y no se ejecutaron agentes reales.

- **Codex:** mantiene `CODEX_HOME` por cuenta y el formato histórico de Castor.
- **Claude Code:** `CLAUDE_CONFIG_DIR` permite seleccionar una carpeta de
  configuración. La documentación oficial indica que allí vive el estado de
  configuración del CLI; en macOS la autenticación puede integrar Keychain, por
  lo que separar archivos no prueba ni garantiza separar ese almacenamiento.
  El CLI dispone de `claude auth status --json`; Castor solo conserva el estado
  booleano de la comprobación.
- **Gravity:** `agy --help` no ofrece un comando de estado de sesión. La ayuda y
  documentación local tampoco identifican una variable de configuración por
  cuenta. Un [reporte del proyecto upstream](https://github.com/google-antigravity/antigravity-cli/issues/155)
  documenta que no hay un equivalente compatible a `GEMINI_CLI_HOME` para
  redirigir el perfil de Antigravity. Castor no pasa nombres de variables no
  documentadas; intenta cambiar `HOME`, pero eso no garantiza que `agy` use otra
  cuenta. El estado Gravity se muestra como no verificable y Ajustes advierte la
  limitación. En macOS el sandbox deniega `/usr/bin/security` salvo
  `ORCHESTOR_AGY_KEYCHAIN_CLI=1`; en Windows `APPDATA` permanece compartido.
  Es posible que datos y credenciales del sistema sigan compartidos.

Por tanto, Claude cuenta con selección de carpeta de configuración, aunque
Keychain puede seguir compartido; Gravity tiene aislamiento parcial y no se debe
interpretar la selección de cuenta como garantía de credenciales independientes.
La UI no confirma como activa una sesión de Gravity.

## Decisiones de implementación

- Se extrajo el almacenamiento a `cuentas_agente`, parametrizado por Codex,
  Claude y `agy`; el módulo Codex existente reexporta los nombres y comandos de
  compatibilidad.
- Se añadieron `cuenta_claude` y `cuenta_agy` opcionales con compatibilidad con
  datos guardados anteriores. Los valores se validan al crear y al resolver la
  carpeta para la misión.
- Cada rol hereda la cuenta asociada a su proveedor. macOS aplica las variables
  de entorno y las rutas de permisos en Seatbelt. Windows entrega las variables
  al proceso bajo AppContainer/token restringido y aplica ACL a la configuración
  Claude autorizada.
- Se conservó el perfil de token restringido de Gravity y el opt-in de Keychain
  existente. No se copian sesiones ni se exponen contenidos de archivos de
  autenticación.

## Verificación

Resultados de las verificaciones solicitadas:

- `cargo test` para `prototipo/fiber-rs` y `prototipo/src-tauri`: sin fallos.
- `cargo clippy` para ambas crates: sin avisos nuevos atribuibles a este cambio;
  Fiber conserva avisos preexistentes en código ajeno a la funcionalidad.
- `bun run check`: correcto.
- `bun test`: 256 pruebas correctas.
- `bun run lineas`: correcto; el archivo más largo tiene 939 líneas (límite 950).
- `cargo check --target x86_64-pc-windows-msvc` para Fiber: correcto; detectó
  avisos preexistentes en archivos fuera de esta funcionalidad.
- `git diff --check`: correcto.

No se lanzó la aplicación, una misión ni un agente real. No se hizo push.
