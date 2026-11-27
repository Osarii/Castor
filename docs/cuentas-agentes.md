# Cuentas de agentes en Quimera

Quimera permite guardar una carpeta por cuenta para Codex, Claude Code y Gravity
(`agy`). Se puede escoger una cuenta por proveedor al crear un objetivo o tarea.
Todos los roles de ese proveedor en el objetivo usan esa selección. Cada tarea
puede fijar además `cuenta`, que sustituye la cuenta del objetivo para el
proveedor implementador de esa tarea; el identificador queda en el tablero y el
despacho lo pasa al ejecutor.

## Uso

En **Ajustes · Agentes**, crea una cuenta con un nombre, pulsa **Iniciar sesión**
y completa el acceso en la Terminal nueva. Vuelve a Quimera y pulsa **Comprobar**.
Puedes fijar una cuenta por defecto o elegir otra en el formulario de objetivo.
Eliminar pide confirmación y borra solo la carpeta propia de Quimera. La cuenta
predeterminada del usuario no se puede eliminar. Quimera no copia sesiones ni lee
archivos de credenciales.

En formularios guiados, los selectores aparecen solo para los proveedores que
usan Supervisor, Implementador o Auditor. La selección se fija al guardar el
objetivo y no cambia si luego cambia la cuenta por defecto. Cada fase del plan por fases
puede fijar su propia cuenta (solo se ofrecen las del proveedor implementador). Con
«Repartir fases entre las cuentas» activo y 2 o más cuentas con sesión del mismo
proveedor, las fases sin cuenta explícita rotan en orden (round-robin); una
cuenta explícita siempre gana. Ver [informe_cuentas_por_fase.md](informe_cuentas_por_fase.md).

## Aislamiento y comprobación

- **Codex:** cada cuenta usa `CODEX_HOME` propio (`~/.codex` para la
  predeterminada). `codex login status` comprueba el estado sin devolver salida
  sensible. El formato y los comandos Tauri históricos se conservan; los datos
  existentes siguen en `cuentas-codex/`, `cuentas_codex.json` y
  `cuentas_codex_elegida.json`.
- **Claude Code:** el CLI acepta `CLAUDE_CONFIG_DIR`; Quimera lo apunta a
  `cuentas-claude/<id>`. `claude auth status --json` comprueba el estado y Quimera
  solo conserva el booleano. La ayuda local indica que `--bare` omite lecturas de
  Keychain/OAuth, por eso no se usa para el login normal. En macOS, si Claude
  guarda OAuth en Keychain, esa credencial puede seguir siendo compartida por el
  sistema aunque se separen los archivos de configuración. El selector lo advierte.
  En Ajustes > Agentes, «Permitir que Claude use el llavero de macOS» habilita,
  solo cuando se activa expresamente, ejecutar `/usr/bin/security` dentro del
  sandbox. Está apagado por defecto y se guarda en la configuración local de la
  app. Esto permite leer la sesión de Keychain pero amplía lo que Claude puede
  consultar en el llavero del usuario. En Windows no aplica.
- **Gravity (`agy`):** el CLI no ofrece en `agy --help` un comando de login/status
  ni un método documentado para redirigir su estado. Abrir **Iniciar sesión**
  lanza la CLI interactiva (no existe un subcomando de login en su ayuda). Un reporte upstream indica
  que `agy` no respeta un directorio de configuración alternativo; por eso Quimera
  no pasa variables de ruta no documentadas y solo intenta cambiar `HOME`. Esto
  **no garantiza** que login y ejecución usen una sesión distinta: la UI muestra
  esta limitación y no confirma el estado de la sesión. En macOS el CLI puede
  requerir Keychain; el sandbox bloquea `/usr/bin/security` salvo
  `ORCHESTOR_AGY_KEYCHAIN_CLI=1` (se conserva para compatibilidad). En Windows `APPDATA` tampoco se separa. El
  aislamiento por cuenta Gravity es parcial y la credencial o los datos del
  sistema podrían seguir compartidos.

Fuentes técnicas: [ajustes de Claude Code](https://code.claude.com/docs/en/settings)
documenta `CLAUDE_CONFIG_DIR`; el [reporte upstream de agy](https://github.com/google-antigravity/antigravity-cli/issues/155)
describe la falta de un equivalente compatible para redirigir el directorio de configuración.

Las carpetas nuevas se crean con permisos `0700` en Unix. IDs se restringen a
`[a-z0-9-]`, entre 1 y 32 caracteres; las rutas se canonizan y se rechazan
enlaces simbólicos. En macOS el sandbox solo concede escritura a la configuración
del proveedor activo; Gravity mantiene su perfil de token restringido.

Para más detalle del formato histórico de Codex y sus comandos, consulta
[cuentas-codex.md](cuentas-codex.md).
