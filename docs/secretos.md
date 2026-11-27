# Claves privadas por intento

La tarjeta del detalle de objetivo conserva hasta 20 claves únicamente en memoria. El nombre es una variable de entorno de 2 a 64 caracteres: empieza por A–Z y continúa con A–Z, 0–9 o `_`. El valor admite 8–4096 bytes, sin NUL ni saltos de línea. Reemplazar o borrar una clave revoca sus permisos pendientes. Cerrar Quimera borra la bóveda; nada sobrevive al reinicio.

Se rechazan las variables `PATH`, `HOME`, `TMPDIR`, `TMP`, `TEMP`, `USER`, `LOGNAME`, `SHELL`, `LANG`, `TERM`, `IFS`, `ENV`, `BASH_ENV`, `ZDOTDIR`, `PWD`, `NODE_OPTIONS`, `PYTHONPATH`, `PYTHONSTARTUP`, `PERL5OPT`, `RUBYOPT`, `JAVA_TOOL_OPTIONS`, `RUSTFLAGS`, `RUSTC`, `RUSTC_WRAPPER`, `SSH_AUTH_SOCK`, `NODE_PATH`, `NODE_EXTRA_CA_CERTS`, `PYTHONHOME`, `PERL5LIB`, `RUBYLIB`, `GEM_HOME`, `CLASSPATH`, `GOFLAGS`, `MAKEFLAGS`, `PROMPT_COMMAND`, `SHELLOPTS`, `BASHOPTS`, `PS4`, `CDPATH`, `GLOBIGNORE`, `SSL_CERT_FILE`, `SSL_CERT_DIR`, `NO_COLOR`; los prefijos `LD_`, `DYLD_`, `GIT_`, `CARGO_`, `CODEX_`, `CLAUDE_`, `ORCHESTOR_`, `CASTOR_`, `XDG_`, `LC_`, `NPM_CONFIG_`, `BUN_`, `RUSTUP_`, `BASH_FUNC_`; y los sufijos `_PROXY`, `_BASE_URL`. Estas variables pueden cambiar rutas, carga de código, red, herramientas o configuración de procesos.

«Permitir en el próximo intento» se limita al objetivo, la fase y el destino elegidos. No inicia la fase, no aumenta el presupuesto ni aprueba el objetivo. El permiso se consume una vez, al despachar un intento. «Solo pruebas, sin red» entrega la variable solo al comando de pruebas aislado, después de la sonda de aislamiento. «Implementador» la entrega solo al proceso del agente implementador; ese agente y su proveedor pueden leerla y el agente tiene red. Supervisor y auditor no reciben la variable como entorno. La clave nunca se pone deliberadamente en argumentos, prompts, manifiestos ni eventos. La salida se redacta y los archivos cambiados se revisan antes de seguir; un hallazgo detiene la misión y exige revisar el worktree, sin borrar archivos en modo serial.

Con destino «implementador» tampoco se admiten `ANTHROPIC_*`, `OPENAI_*`, `GEMINI_*` ni `GOOGLE_*`: cambiarían la cuenta o la facturación del agente. La lista de rechazo no es exhaustiva: no uses nombres que tus herramientas interpreten como configuración.

La redacción cubre actividad, evidencia, resultados, diffs y salidas de los procesos de la misión. No reescribe el almacén de objetivos completo (podría corromperlo): no escribas una clave en el título, el criterio ni el comando de pruebas. Mientras una clave esté guardada, cualquier archivo o diff que contenga ese mismo texto detiene la misión y bloquea el PR, incluso sin permiso concedido: guarda solo claves aleatorias, no palabras comunes.

## Límites

- Otro proceso del mismo usuario puede ver el entorno de un proceso en ejecución, por ejemplo con `ps eww`.
- El código de pruebas escrito por un agente corre con la clave. Puede transformarla —partirla, invertirla o cifrarla— para evadir la redacción y terminar en una salida que lea el auditor o en un archivo.
- Con destino «implementador», el agente y su proveedor pueden leer la clave y tienen red.
- La memoria no se borra de forma garantizada, incluidos webview e IPC. El puente de UI de depuración, si se activa voluntariamente, puede operar la interfaz.
- Windows no está probado para esta función.
- Nada sobrevive al reinicio de Quimera.
- La revisión de archivos solo ve lo que Git ve como modificado o sin seguimiento: un archivo ignorado (`.gitignore`) o escrito fuera del worktree no se revisa.
- Los agentes pueden guardar sus propios registros (por ejemplo, en `~/.claude` o `~/.codex`) fuera del control de Quimera.
- Con destino «implementador», el agente quizá no llegue a usarla: Claude se lanza sin Bash, Antigravity con una lista corta de comandos y Codex puede filtrar variables con nombres como `*KEY*`, `*SECRET*` o `*TOKEN*` en sus subprocesos. No se ha probado con agentes reales.
- La redacción reconoce el valor exacto y sus codificaciones habituales completas, no fragmentos ni codificaciones de un texto más largo que la contenga.
- Las claves se pueden usar solo en objetivos despachados por la app; las misiones directas y el servidor MCP no las reciben.
