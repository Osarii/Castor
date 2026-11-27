# Puente Quimera → Fiber

## Qué hace Fiber hoy (investigado, sin lanzar nada)
- API HTTP local solo en loopback (puerto 4327). Hoy **no está corriendo** (`/api/health` no responde).
- Una misión (`POST /api/sessions/<id>/runs` con `mode: "mission"`) exige: cookie de cliente + token CSRF
  (`GET /api/bootstrap`), una sesión (`POST /api/sessions/open`), un proyecto desechable
  (`POST /api/live-projects`) y el código de operador, salvo que Fiber arranque con
  `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1` (solo loopback).
- **La misión no recibe el plan por la API**: Fiber lee un manifiesto fijo desde la variable
  `ORCHESTOR_MISSION_MANIFEST` al arrancar. El manifiesto ata proyecto, commit base, objetivo
  (máx. 1200 caracteres), asignaciones (agente + archivos permitidos), presupuesto y aceptación
  (`node --test`). Por eso **cada trabajo necesita su propio manifiesto y un arranque de Fiber con él**.
- Agentes: Claude supervisor → Codex + Antigravity → Claude auditor. Evidencia en `evidence/<run_id>.json`.
  Antigravity necesita `ORCHESTOR_AGY_KEYCHAIN_CLI=1` solo en una corrida autorizada.

## Flujo
1. El FDE toma un trabajo (o crea uno propio) y pulsa **Lanzar** en el detalle, escribiendo el objetivo.
2. La app inserta una fila en `lanzamientos` (`pendiente`) y agrega un evento a la línea de tiempo.
3. El servicio puente (`prototipo/puente/`, en la Mac) consulta Supabase cada pocos segundos (solo
   llamadas salientes; sin túnel ni puertos abiertos), toma el lanzamiento (`pendiente → tomado`).
4. El puente crea el proyecto desechable en Fiber, genera el manifiesto desde la plantilla E2E_MANIFEST_006
   (cambia proyecto, base, objetivo, asignaciones, archivos permitidos), arranca Fiber con ese manifiesto
   y abre la misión.
5. Mientras corre, copia estado (`en_curso`), eventos y al final `verificado`/`fallido` con
   resultado (candidato, archivos, pruebas, veredicto del auditor) a `lanzamientos` y `eventos_trabajo`.
6. El iPhone solo lee esas filas.

## Reglas de seguridad
- El puente usa la clave de servicio de Supabase desde un archivo local `puente/.env` (ignorado por git); nunca se imprime.
- No lanza nada sin una fila `pendiente` creada por un FDE asignado (RLS). Un solo lanzamiento activo por trabajo.
- Fiber y el puente solo hablan por 127.0.0.1. La primera misión real requiere autorización del usuario.

## Cambios de esquema
`prototipo/supabase/cambios-06.sql`: tabla `lanzamientos` con RLS. No se aplica desde aquí.

## Preguntas abiertas
1. Asignaciones: el primer corte reparte dos módulos genéricos entre Codex y Antigravity. ¿Quién define los archivos reales de cada trabajo?
2. Proyecto base: cada trabajo parte de un repositorio desechable vacío. ¿Debe enlazarse un repositorio real del cliente?
3. Aprobación: ¿se mantiene la autorización manual del usuario para cada misión real, o se pasa a un tope por día?
4. Clave de servicio en la Mac vs. un usuario de Supabase dedicado para el puente.

## Decisiones posteriores (2026-11-19)
- Cada FDE usa sus propias suscripciones (Codex, Antigravity, Claude), sin APIs de pago.
- Meta: Fiber y el puente empaquetados dentro de la app de escritorio (Tauri, sidecar); el iPhone solo lee.
- El puente de la app usará la sesión del FDE, no la clave `service_role` (cambia el SQL de cambios-06).
- Windows: aislamiento directo con AppContainer / token restringido, sin modo básico. Fiber hoy exige macOS (`sandbox-exec`, llavero).
- Pendiente: probar en la PC Windows (SSH: ver memoria) que los tres agentes arrancan dentro de un AppContainer.
- Mientras tanto, en la Mac: `puente/arrancar.sh` o `puente/instalar-servicio.sh`.

## Windows: prueba de aislamiento (2026-11-19)
Hecha por SSH en la PC (Windows 11, usuario administrador), solo con `--version`/`--help`, sin prompts ni cuota. Se creó un AppContainer temporal con API de Win32 (`CreateAppContainerProfile` + `PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES`), ACE solo sobre el ejecutable y una carpeta de trabajo, y se borró todo al terminar.

**Instalado**
| Agente | Versión | Ejecutable | Sesión / credenciales (solo rutas) |
|---|---|---|---|
| Claude Code | 2.1.326 | `%LOCALAPPDATA%\Claude-Data\…\claude-code\<ver>\claude.exe` (no está en PATH) | `~\.claude\`, `~\.claude.json` |
| Codex | 0.167.0-alpha.4.1 | `%LOCALAPPDATA%\OpenAI\Codex\bin\<hash>\codex.exe` | `~\.codex\` (`auth.json`, `config.toml`, sqlite, `sessions\`) |
| agy | 1.5.13 | `~\.gemini\bin\agy.exe` | `~\.gemini\` (`antigravity\`, `config\`) y `%APPDATA%\Antigravity\` |

Codex ya trae su propio aislamiento en Windows (usuarios `CodexSandboxOnline/Offline`, grupo `CodexSandboxUsers`).

**Resultado en AppContainer** (con y sin capacidades de red)
- **Claude Code: funciona** (`--version` y `--help`, exit 0).
- **Codex: falla** con 0xC0000142 (fallo de inicialización de DLL), también desde la copia de `WindowsApps`.
- **agy: falla** con `panic: Failed to load user32`.
- Aislamiento comprobado: dentro del contenedor se niega leer o escribir lo que no tiene ACE (`Desktop`, `.claude\projects`, `.gemini`); con ACE heredable en una carpeta, lee y escribe sin problema.
- Token restringido (`CreateRestrictedToken`): todas las variantes fallaron, incluso `cmd /c ver` (0xC0000142).

**Lectura probable, no confirmada:** los fallos de Codex, agy y los tokens son de `user32`, que necesita una estación de ventanas/escritorio. La prueba corrió por SSH (sin escritorio interactivo); Claude Code no carga `user32`, por eso pasa. Hay que repetir la prueba desde un proceso en la sesión interactiva (la propia app Tauri) antes de decidir. Si ahí también falla, esos dos agentes quedarían con token restringido más ACL o con su propio sandbox.

**Excepciones que haría falta conceder**
- Lectura y ejecución del directorio del binario de cada agente y de las DLL que use.
- Escritura en la carpeta de trabajo del trabajo.
- Escritura en las carpetas de sesión (`.codex`, `.claude`, `.gemini`, `%APPDATA%\Antigravity`) y lectura de `auth.json`/`.claude.json`. Los ACE deben ir en carpetas (heredables): uno puntual sobre `~\.claude.json` no bastó para leerlo (sin explicar), así que conviene mover o enlazar esa credencial a una carpeta concedida.
- Capacidades `internetClient` (S-1-15-3-1) y `privateNetworkClientServer` (S-1-15-3-3) para hablar con las APIs.
- Revocar los ACE al terminar (`icacls /remove`) y borrar el perfil con `DeleteAppContainerProfile`.

**Pendiente:** repetir en sesión interactiva para Codex, agy y token restringido; probar un arranque real con sesión iniciada (requiere cuota, no se hizo).

### Repetición en sesión interactiva (misma fecha)
Se repitió con una tarea programada temporal en la sesión de escritorio (ya borrada), sin gastar cuota.
- **AppContainer (con red): Claude Code, Codex y agy arrancan** (`--version` y `--help`, exit 0). Confirma que los fallos anteriores eran por falta de escritorio en SSH. Codex avisa «Could not find home directory» (el contenedor no tiene `USERPROFILE`; hay que pasarle `HOME`/`USERPROFILE` y la carpeta de sesión).
- **Token sin Administradores ni privilegios (sin restricting SIDs): los tres arrancan.**
- **Token restringido con restricting SID `S-1-5-12`: los tres fallan** (0xC0000142); descartado salvo que se afine la lista.
- **Decisión:** AppContainer, con las excepciones de arriba. Falta probar un arranque real con sesión (usa cuota) y que cada agente lea su `auth.json` desde la carpeta concedida.

### Arranque real dentro del AppContainer (misma fecha)
Un prompt mínimo («responde solo OK») en sesión interactiva, con red, `HOME`/`USERPROFILE`/`CODEX_HOME` definidos y permiso de modificación sobre `~\.codex` y `~\.claude`.
- **Codex:** arranca, lee `config.toml` y llega a `api.openai.com`, pero responde 401 «Missing bearer»: no usó la sesión guardada.
- **Claude Code:** «Not logged in». No existe `.credentials.json` en esta PC, así que su login no está en un archivo de la carpeta concedida.
- **Causa de Codex, probada a medias:** dentro del contenedor `config.toml` se lee, pero `auth.json` da «Acceso denegado» aunque `icacls` reporte el permiso aplicado. Pasa igual con `.claude.json`. No se pudo explicar (se descartó cifrado y etiquetas de integridad).
- **Consecuencia:** el aislamiento con AppContainer **no queda validado de punta a punta**. Falta resolver cómo entregar la sesión al agente dentro del contenedor.
- **Opciones a probar:** (a) copiar `auth.json` a una carpeta de trabajo concedida por trabajo (ojo: si Codex rota el token, la copia desincroniza la original); (b) usar token sin Administradores (sí arrancó en las pruebas anteriores) más ACL de carpetas, que mantiene el acceso del usuario a sus credenciales y aísla solo el resto.
- Agy: no se llegó a probar un prompt real.

### Regla: sin Node (2026-11-19)
Quimera es solo Rust y Svelte; no se empaqueta Node (pesa demasiado). Por tanto Fiber y el puente se reescriben en Rust dentro de la app Tauri, y el aislamiento de Windows (perfil de AppContainer, ACL, lanzamiento con `CreateProcessW`) también va en Rust (crate `windows`). Corrige lo dicho antes: no basta con dejar Fiber en Node.

### Módulo Rust y arranque real (2026-11-19)
Código en `prototipo/puente-windows/` (Rust, crate `windows`; compilado en la PC, binario de 137 KB). Corrido desde la sesión interactiva:
- `--version` de Claude Code, Codex y agy dentro del AppContainer: **funcionan** (exit 0).
- **Codex, arranque real con la sesión guardada: funciona** («Responde solo OK» → «OK», 7.7k tokens). Requiere: `--rx` al directorio del binario, `--rw` a `~\.codex` **y** a `~\.codex\auth.json` (su DACL está protegido y no hereda), `--red`, y `HOME`/`CODEX_HOME` en el entorno.
- Control: sin permiso, la lectura de `auth.json` da «Acceso denegado».
- Corrige el diagnóstico anterior: lo que fallaba era el DACL protegido de `auth.json` y, en la corrida previa, el entrecomillado de `cmd`, no el contenedor.
- **Pendiente:** Claude Code (`~\.claude.json` no se lee ni con permiso sobre el archivo, y no hay `.credentials.json`; su login está en otro sitio) y agy con prompt real. Los permisos se revocaron y no quedaron ACE ni perfiles residuales.

### Claude Code y agy en el AppContainer (2026-11-19)
- El `claude.exe` anterior era el embebido de la app de escritorio. Se instaló el CLI (`~\.local\bin\claude.exe`, fuera del PATH) y se hizo el login.
- **Claude Code, arranque real: funciona** (prompt mínimo → «OK»). Requiere `--rx ~\.local`, `--rw ~\.claude`, `--rw ~\.claude\.credentials.json`, `--rw ~\.claude.json`, `--red` y `HOME`.
- **agy, arranque real: no concluyente.** Dentro del contenedor pide autenticación (OAuth de Google) y vence a los 60 s. Falta confirmar si el CLI `agy` tiene sesión iniciada en esta PC y dónde la guarda (se concedió `~\.gemini` y `%APPDATA%\Antigravity`).
- Resumen: Codex y Claude Code validados de punta a punta; agy solo `--version`/`--help`.

### agy: la sesión vive en el Administrador de credenciales (2026-11-19)
- Fuera del contenedor, `agy -p` responde «OK» con la sesión iniciada. Dentro del AppContainer pide login de nuevo, aunque se concedan `~\.gemini` y `%APPDATA%\Antigravity`.
- Causa: su token está en el Administrador de credenciales de Windows (entrada `gemini:antigravity`), y un AppContainer no puede leer el almacén de credenciales del usuario. Claude Code y Codex guardan la sesión en archivos, por eso sí funcionan.
- **Decisión para agy:** no usar AppContainer. Opciones: token restringido sin Administradores (en la prueba sí arrancó, falta el prompt real) con permisos de carpeta, o que Fiber lo lance con el token del usuario y limite solo la carpeta de trabajo.

### Resultado final por agente (2026-11-19)
Modo `--token` añadido al módulo Rust (mismo usuario, sin Administradores ni privilegios). Prompt real en sesión interactiva:
| Agente | AppContainer | Token restringido |
|---|---|---|
| Codex | funciona (sesión en `auth.json`) | funciona |
| Claude Code (CLI) | funciona (sesión en `.credentials.json`) | funciona |
| agy | no (sesión en el Administrador de credenciales) | funciona |

**Propuesta:** AppContainer para Codex y Claude Code; token restringido para agy, con la salvedad de que no limita carpetas (solo quita el rol de administrador y los privilegios). Si se quiere el mismo aislamiento de carpetas para agy, habría que sumar nivel de integridad bajo con etiqueta en la carpeta de trabajo (sin probar).
