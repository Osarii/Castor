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
predeterminada del usuario no se puede eliminar. Para Claude aislado en macOS,
sigue los pasos de **Claude Code**.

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
- **Claude Code en macOS:** Seatbelt bloquea el llavero y `/usr/bin/security`.
  Usa un token propio de Quimera o una sesión propia en `.credentials.json`.
  Los ajustes heredados del llavero se conservan y se ignoran al lanzar Claude.

  1. En **Ajustes · Agentes · Cuentas de Claude**, crea una cuenta y copia la
     ruta de su carpeta `cuentas-claude/<id>`. Si configuraste
     `claude_config_dir` por otra vía, usa esa ruta.
  2. En tu terminal, ejecuta `claude setup-token` con una suscripción compatible.
  3. Desde la raíz del repositorio, ejecuta
     `scripts/guardar-token-claude.sh "/ruta/de/la/cuenta"`. Pega el token solo
     cuando el script lo pida. La entrada queda oculta y el archivo `oauth-token`
     se guarda con permisos `0600`.
  4. Elige la cuenta al crear el objetivo o márcala como predeterminada.
     **Comprobar** detecta un archivo local válido en la cuenta propia. La
     vigencia del token se comprueba al conectarse Claude.

  Fiber entrega el token al proceso mediante `CLAUDE_CODE_OAUTH_TOKEN`.
  Conserva el inicio de sesión habitual del CLI evitando copiar
  `.credentials.json` o exportar la sesión del llavero.

  En Windows, sigue el flujo de **Iniciar sesión** y **Comprobar**. Quimera usa
  `CLAUDE_CONFIG_DIR` para las cuentas propias y comprueba el estado con
  `claude auth status --json`.
- **Gravity (`agy`):** el CLI no ofrece en `agy --help` un comando de login/status
  ni un método documentado para redirigir su estado. Abrir **Iniciar sesión**
  lanza la CLI interactiva (no existe un subcomando de login en su ayuda). Un reporte upstream indica
  que `agy` no respeta un directorio de configuración alternativo; por eso Quimera
  no pasa variables de ruta no documentadas y solo intenta cambiar `HOME`. Esto
  **no garantiza** que login y ejecución usen una sesión distinta: la UI muestra
  esta limitación y no confirma el estado de la sesión. En macOS Gravity lee su token
  ejecutando `/usr/bin/security` (no usa `~/.gemini/oauth_creds.json`), así que con el llavero
  cerrado pide iniciar sesión. El sandbox lo bloquea por defecto. Con
  `ORCHESTOR_AGY_KEYCHAIN_CLI=1`, **solo en esa corrida y solo para Gravity**, se permite
  ejecutar `/usr/bin/security`, leer `~/Library/Keychains` y `/Library/Keychains` y usar el servicio
  de llavero. **Riesgo:** el agente puede entonces leer cualquier ítem del llavero que no pida
  confirmación (por ejemplo, sesiones guardadas por otras herramientas de línea de comandos como
  Claude Code). Actívalo solo con proyectos de confianza. Claude y Codex nunca reciben esta excepción. En Windows `APPDATA` tampoco se separa. El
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
