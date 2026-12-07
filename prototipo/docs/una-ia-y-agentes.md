# Una IA por proyecto, registro de agentes y API keys

## Diagnóstico del flujo anterior

- `fiber-rs/src/mission.rs` validaba los roles del manifiesto. El auditor omitido tomaba Claude y el validador rechazaba que también figurara en `assignments`. `proveedor_real.rs` repetía el rechazo antes de invocar al implementador. `objetivo_fases.rs` aplicaba el mismo criterio si una fase cambiaba de agente.
- En la interfaz, `rolesAgentes.ts` cambiaba el auditor por otro proveedor al armar el manifiesto. `SelectorRoles.svelte` filtraba el proveedor del implementador en las opciones de auditoría. El validador de objetivos rechazaba la combinación aunque se escribiera a mano. El coordinador también aplicaba dos marcas al sustituir al implementador.
- `FasesPrevistas.svelte` pide la confirmación para consultar al planificador. El proveedor predeterminado salía del implementador. Se podía preparar un plan con una sola cuenta, pero la misión terminaba requiriendo también los ejecutables de supervisión y auditoría. Las cuentas aisladas de `cuentas_agente.rs` eran perfiles de cada CLI. El problema era la combinación de roles y valores predeterminados, no una exigencia de dos cuentas por sí sola. `config_agentes.rs` define ajustes globales de ejecución. `ConfigAgentes` y el despacho de Fiber resolvían binarios y cuentas, y el preflight rechazaba binarios faltantes.
- Codex y Claude tenían comprobaciones de sesión. Antigravity se invocaba con `agy` y su autenticación podía quedar sin comprobar. Gemini aparecía como familia de modelos de Antigravity, en precios y en iconos. El ejecutable separado `gemini` carecía de adaptador.

## Roles y evidencia

Nueva tarea y Nuevo proyecto consultan las cuentas del escritorio. Con un solo proveedor apto asignan los tres roles a ese proveedor. Con varios, eligen un auditor distinto por defecto. Las opciones avanzadas permiten elegir explícitamente cada rol.

Fiber invoca al auditor en un proceso nuevo con su propio prompt y con el worktree en modo de solo lectura. Claude usa sesiones sin persistencia. Codex usa `--ephemeral` y se bloquea el acceso del auditor al historial de la cuenta. Antigravity se inicia en modo `plan`, sin argumentos de continuación. La revisión reutiliza la huella exacta del árbol, los lotes completos, la evidencia de pruebas y la comprobación del snapshot antes del cierre. La evidencia guarda `audit_session_isolated` cuando el auditor comparte proveedor con un implementador y la fase muestra «Auditoría con el mismo proveedor (sesión aislada)». Para los CLI con esfuerzo de razonamiento compatible, Fiber aumenta el esfuerzo predeterminado si no se pidió un modelo de auditoría.

## Registro y puntos de extensión

`fiber-rs/src/registro_agentes.rs` define `AgenteCli` y la tabla de CLI. Agregar un agente requiere registrar su binario y sus capacidades, validar los argumentos de ejecución sin interacción y diseñar su política de archivos, salida y autenticación. La resolución y el diagnóstico están en `objetivo_proveedores.rs`. La invocación prepara una `SolicitudAislada` en `agents.rs`. El lector de resultado se comparte con `proveedor_real/salida.rs`. `provider_usage.rs` convierte los eventos medidos a recibos. El control de cuota y sus señales están en `cerebro/cupos`. El rol debe admitirse también en el manifiesto y el selector. La tabla de Ajustes consulta el registro de Rust.

| Agente | Resultado de la investigación local | Alcance actual |
| --- | --- | --- |
| Codex | Instalado. `exec --help` confirmó JSON, modo efímero y control de configuración. `login --help` muestra `OPENAI_API_KEY` y la lectura por stdin al iniciar sesión. | CLI de suscripción o llave. Quimera no ejecuta el comando de inicio de sesión ni escribe un archivo de credenciales. |
| Claude Code | Instalado. La ayuda de `--bare` confirma `ANTHROPIC_API_KEY` sin OAuth ni llavero. | CLI de suscripción o llave. |
| Antigravity | Instalado como `agy`. La ayuda confirma modo plan, sandbox, salida estructurada y consulta de uso. | Mantiene el adaptador de suscripción. El estado de sesión puede quedar sin comprobar. |
| Gemini CLI | Instalado. La ayuda confirmó `-p`, `--approval-mode plan\|auto_edit` y JSON. La documentación distribuida con el binario confirma `GEMINI_CLI_HOME`, `GEMINI_API_KEY` y el formato de respuesta. | CLI con llave de Google y perfil efímero. Queda pendiente comprobar el uso de una sesión de suscripción de Gemini dentro del aislamiento. |
| OpenCode, Cursor Agent, Grok y GitHub Copilot CLI | No se hallaron ejecutables en el PATH local. | Detección en el registro. Quedan pendientes la ayuda local, el diseño de aislamiento, la invocación y el formato de uso. |
| Ollama | No se halló el CLI local. | La planificación usa el daemon del equipo en `127.0.0.1:11434` y lista los modelos instalados. No solicita descargas. Pendiente probarlo con el daemon y un modelo real. |
| Agente personalizado | El usuario elige su ejecutable, un argumento por línea y el modo. | La terminal abre el ejecutable elegido. En ejecución sin interacción, sustituye `{prompt}` y `{cwd}` dentro de cada argumento. Interpreta toda la salida estándar o un campo JSON. Fiber aplica el mismo aislamiento por rol y registra una invocación, aunque el ejecutable no declare tokens. |

Desk, Symvibe, T3 Code, clideck y 1Code se tomaron como referencia de alcance del brief. La comparación se hizo sobre la lista objetivo suministrada. La investigación de este encargo se limitó a la instalación local.

## API keys, uso y presupuesto

Ajustes guarda la llave, el estado y el modo en el llavero del sistema bajo `quimera-llaves`. La lectura para la interfaz devuelve los últimos cuatro caracteres. La prueba consulta el proveedor por HTTPS, no sigue redirecciones y devuelve los errores con la llave redactada. El modo de suscripción es el valor inicial en Claude y Codex. La opción API key prepara un perfil temporal y establece la variable en el agente. Automático comienza por la suscripción. Ante una señal de cuota, la revisión de solo lectura puede recurrir a la llave. Si Cupos ya conoce el agotamiento, la siguiente invocación usa la llave. Una implementación se reintenta automáticamente cuando el CLI confirma que el turno falló antes de ejecutar herramientas. Una ejecución que pudo modificar archivos queda pendiente de revisión.

DeepSeek y OpenRouter están disponibles para el planificador y para los roles de revisión de solo lectura por API. Un rol de revisión exige un modelo indicado por el usuario. El transporte solo recibe el prompt y no entrega herramientas al servicio remoto. Pendiente confirmar, con pruebas reales, la interoperabilidad de DeepSeek con las versiones locales de Claude Code o Codex CLI antes de habilitar implementación con esa llave. También queda pendiente un bucle de herramientas Rust para proveedores sin CLI.

Consumo registra tokens cuando el agente los informa. La tabla editable de tarifas y vigencias determina el costo asociado a una llamada por API. El presupuesto acumulado por proyecto se comprueba antes de la siguiente invocación y después de registrar el costo observado. Una única llamada puede rebasar el tope antes de emitir su recibo. Un monto indeterminado con tope activo detiene la corrida y solicita revisar el consumo. El costo de planificación de un proyecto aún sin ID se atribuye a su carpeta.

## Verificación local

La simulación cubre los tres roles con un proveedor y el rechazo del auditor. También comprueba que alcanzar el tope deja el recibo y detiene el cierre aunque la respuesta simulada sea PASS. Las pruebas del registro usan un PATH temporal. Las de manejo de llaves usan memoria y comprueban la redacción antes de serializar.

Las suites completas de Rust requieren ejecutar `sandbox-exec` y abrir listeners en loopback. Este entorno denegó esas operaciones. Las pruebas con llaves reales y con los CLI de producción quedan pendientes de ejecutar.
