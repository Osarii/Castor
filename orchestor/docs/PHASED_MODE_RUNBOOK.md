# Runbook de Operación: Modo por Fases (Phased Mode)

Este documento describe la operación, configuración, diagnóstico y resolución de incidentes del modo por fases en ORCHESTOR.

---

## 1. Qué es el modo por fases

El modo por fases es el mecanismo de ejecución multi-agente supervisado de ORCHESTOR para abordar misiones de ingeniería complejas dividiéndolas en un grafo acíclico dirigido (DAG) de fases con aislamiento estricto.

El flujo se compone de las siguientes etapas:

1. **Planificador (Claude Supervisor):** El agente Claude recibe el objetivo de la misión, el contrato de pruebas y el listado de archivos del repositorio. Emite una propuesta estructurada en formato JSON estricto describiendo las fases, sus dependencias, implementadores asignados y archivos permitidos por fase.
2. **Validación del motor:** El motor de ORCHESTOR valida formalmente la propuesta contra la política del operador (`validatePlannerPolicy` y `parsePhasedPlanProposal`). Verifica que no existan ciclos, que las fases no excedan los límites, que los scopes de archivos sean disjuntos donde corresponda y que no se toquen archivos protegidos.
3. **Implementadores en sandbox (Codex / Antigravity):** Cada fase se ejecuta en un worktree aislado de Git y bajo un perfil estricto de sandbox de macOS (`sandbox-exec`), impidiendo fugas de credenciales, accesos fuera de la raíz del proyecto y modificaciones no autorizadas.
4. **Pruebas automáticas del motor:** Tras la ejecución de cada fase o intento de reparación, el motor ejecuta el contrato de pruebas de aceptación (`test_contract`) de forma independiente en un entorno no contaminado.
5. **Auditoría (Claude Auditor):** Un agente auditor independiente examina el diff producido frente a los criterios de aceptación y la evidencia generada por las pruebas.
6. **Candidato en su rama (`candidate`):** Todo cambio aprobado queda depositado exclusivamente en su rama de candidato con formato `task/<id>-p<índice>-candidate-<n>` (por ejemplo `task/…-p2-candidate-0`). El índice corto mantiene cada nombre de worktree dentro del límite de 64 caracteres; el id legible de la fase permanece en eventos y evidencia. **Nada se integra automáticamente** en `main` ni en el repositorio base; la integración final es potestad exclusiva del operador humano.

---

## 2. Requisitos previos

Antes de iniciar una misión en modo por fases, verifique los siguientes requisitos:

### A. Sesión de Claude CLI
Compruebe que la sesión de Claude esté activa y válida:
```bash
claude auth status
```
La salida debe indicar que la autenticación es correcta. Si la sesión ha expirado o el token fue revocado, ejecute:
```bash
claude auth login
```

### B. Cuota y disponibilidad de Codex
Verifique que la CLI de Codex esté instalada, responda y cuente con cuota de uso disponible:
```bash
codex --version
codex doctor
```

### C. Código de operador
Para autorizar operaciones sensibles (como el emparejamiento, aprobación de planes y preparación de tareas), el operador debe definir un código con formato estricto:
- **Formato:** `XXXX-XXXX` (exactamente 4 caracteres alfanuméricos en mayúsculas, un guion, y otros 4 caracteres alfanuméricos en mayúsculas, cumpliendo `^[A-Z0-9]{4}-[A-Z0-9]{4}$`).
- **Entropía mínima:** Al menos 4 caracteres únicos distintos (se rechazan patrones triviales como `AAAA-AAAA` o `1111-1111`).
- **Confidencialidad:** El código **nunca se guarda en disco**, nunca se incluye en respuestas de API y nunca se muestra en los registros; permanece de forma efímera en la memoria del proceso.
- **Entrada segura:** Se solicita de manera interactiva mediante `read -r -s` en el arranque para que no se muestre en pantalla ni quede registrado en el historial de comandos.

---

## 3. Cómo arrancar

### Variables de entorno del script de arranque

El servidor API y los ejecutores de misiones se configuran mediante las siguientes variables de entorno:

| Variable | Tipo | Descripción |
| :--- | :--- | :--- |
| `ORCHESTOR_MISSION_ENABLED` | Booleano (`1` o `0`) | Activa el ejecutor de misiones cuando vale `1`. |
| `ORCHESTOR_MISSION_IMPLEMENTERS` | Cadena | Lista separada por comas de implementadores autorizados (ej. `codex,antigravity`). |
| `ORCHESTOR_MISSION_CODEX_HOME` | Ruta absoluta | Directorio aislado para la configuración, datos locales y caché de Codex. |
| `ORCHESTOR_PLANNER_POLICY` | Ruta a archivo JSON | Ruta al archivo JSON con la política que gobierna al planificador. |
| `ORCHESTOR_AGY_KEYCHAIN_CLI` | Booleano (`1` o `0`) | Autorización explícita para que Antigravity consulte credenciales en el Keychain (`1`). |
| `ORCHESTOR_API_PORT` | Numérico (ej. `4317`) | Puerto de escucha para la API HTTP de Orchestor (por defecto `4317`). |
| `ORCHESTOR_DATA_DIR` | Ruta | Directorio persistente de proyectos y metadatos (por defecto `.data`). |

### Ejemplo de política del planificador (`planner-policy.json`)

El archivo de política es la autoridad contractual del operador sobre el planificador. Las claves opcionales `package_roots`, `test_network`, `frontend_checks`, `quality_bar`, `phase_supervisor` y `audit_context` se validan junto con los campos requeridos.

Los contratos de prueba válidos son exclusivamente `"npm test (node --test)"` y `"node --test --experimental-test-isolation=none"`. El valor de `max_repairs` puede ser como máximo 2 (en este ejemplo se utiliza 1):

```json
{
  "implementers": ["codex", "antigravity"],
  "test_contract": "npm test (node --test)",
  "max_total_invocations": 15,
  "timeout_per_invocation_ms": 600000,
  "max_phases": 4,
  "max_repairs": 1,
  "allowed_prefixes": ["src/", "server/", "tests/"],
  "phase_supervisor": "model",
  "audit_context": { "max_file_bytes": 24576, "max_total_bytes": 98304 }
}
```

### SPEC.md por área

`spec_files` acepta `off` (predeterminado), `advisory` y `required`. `off` conserva los prompts existentes. Los modos activos validan los specs de las áreas tocadas; `advisory` reporta errores como advertencias y `required` los convierte en bloqueos reparables. `spec_context` limita cada spec a 4096 bytes y todos los bloques a 32 KiB por defecto.

Las rutas reconocidas son `backend/SPEC.md` para `app` y `backend/src/modulos/<id>/SPEC.md` para módulos instalados. El encabezado `# <área>` debe ir seguido, en este orden, de `Qué hace`, `Endpoints`, `Tablas`, `Páginas`, `Roles`, `Dependencias`, `Puntos de ajuste` y `Pruebas`. El validador de plantilla es la fuente de paridad del motor; el límite es 4096 bytes y 120 líneas, y se rechazan controles, HTML, bloques de código y delimitadores `CASTOR_`.

Para cada fase, el motor comprueba archivos de prueba referenciados, prefijos estáticos de endpoints, tablas, páginas, elementos nuevos añadidos en el diff y la ficha de módulos. Los chequeos de código son heurísticos: rutas construidas con variables y SQL generado dinámicamente pueden no detectarse. Los prompts insertan contenido validado como datos delimitados con nonce; los specs inválidos o que exceden límites se omiten y el planificador vuelve a las herramientas.

Los eventos `spec_check`, `spec_scope_added`, `spec_scope_skipped`, `spec_context_used` y `spec_context_fallback` registran validación, asignación y uso del contexto. La evidencia por fase guarda el resultado del último chequeo y la evidencia del run guarda el modo `spec_files`.

### Bloques de contexto

Los contextos de fase y catálogo de módulos se envuelven como datos del repositorio/plan, no instrucciones, con `CASTOR_PHASE_<nonce>` nuevo en cada prompt; `CASTOR_MODULE_<nonce>` usa un nonce por run para conservar el prefijo cacheable entre ciclos. Si un campo de módulo contiene el delimitador de ese prompt, se omite el campo y se registra `fields_omitted: [{ field, reason: "delimiter" }]`. Los módulos reducen primero sus descripciones, después omiten las listas de archivos conservando `file_count`, `files_omitted`, tablas, roles y puntos de ajuste; solo al final conservan id, API y páginas. Las reglas de montaje y propiedad se conservan en todos los niveles; `module_context_trimmed` informa `descriptions_shortened`, `files_omitted` o `minimal`. Las fases de la misma ola se etiquetan `parallel`; las de olas posteriores, `later`.

> **Nota de seguridad:** Nunca coloque secretos ni claves privadas en este archivo. Utilice siempre rutas relativas dentro de `allowed_prefixes`.

### Comando de inicio de ejemplo

El código de operador **nunca se escribe en la línea de comandos**. Se solicita interactivamente mediante `read -r -s` (sin mostrarse en pantalla ni quedar grabado en el historial del shell, tal como hace el script de arranque):

```bash
# Lectura segura del código de operador sin exponerlo en historial ni pantalla
read -r -s -p "Código de operador (XXXX-XXXX): " ORCHESTOR_OPERATOR_CODE
echo
export ORCHESTOR_OPERATOR_CODE

# Arranque del servidor API con variables de entorno operativas
ORCHESTOR_MISSION_ENABLED=1 \
ORCHESTOR_MISSION_IMPLEMENTERS="codex,antigravity" \
ORCHESTOR_MISSION_CODEX_HOME="/tmp/codex-isolated-home" \
ORCHESTOR_PLANNER_POLICY="/path/to/planner-policy.json" \
ORCHESTOR_AGY_KEYCHAIN_CLI=1 \
ORCHESTOR_API_PORT=4317 \
ORCHESTOR_DATA_DIR="/path/to/.data" \
node bin/orchestor-api.mjs
```

---

## 4. Tabla de errores frecuentes

A continuación se resumen los incidentes operativos comunes, su causa raíz y la acción de remediación (los códigos `CODEX_STARTUP_DENIED` y `PROVIDER_NETWORK_DENIED` existen e ingresaron en las correcciones F8D y F8E respectivamente):

| Error | Causa Raíz | Acción Correctiva |
| :--- | :--- | :--- |
| `PROVIDER_AUTH_FAILED` | Sesión caducada o credenciales revocadas en Claude CLI o en el proveedor invocado (ej. HTTP 401 "OAuth token revoked"). | Ejecute `claude auth login` para renovar la autenticación. En el caso de Codex, verifique la validez de la sesión o clave en `ORCHESTOR_MISSION_CODEX_HOME`. |
| `PLAN_INVALID` / `PHASED_PROPOSAL_INVALID` | El planificador propuso un plan que excede las restricciones del validador (ej. objetivos mayores al límite de 300 caracteres, JSON malformado, bloques markdown \`\`\`, dependencias cíclicas, fases mayores a `max_phases`, o paths fuera de `allowed_prefixes`). | Verifique la paridad entre `ORCHESTOR_PLANNER_POLICY` y el validador estricto. Compruebe que la longitud de cada objetivo no exceda 300 caracteres y que los prefijos permitidos cubran los archivos requeridos. |
| `IMPLEMENTER_CONTAINMENT_UNPROVEN`:<br>`CODEX_STARTUP_DENIED`<br>*(disponible desde F8D)* | El sandbox de macOS bloqueó el arranque de Codex (el kernel denegó `file-read-metadata` sobre la raíz de `worktrees` en los primeros 0,4 segundos). | El perfil del sandbox debe permitir `file-read-metadata` sobre la raíz de worktrees. El preflight temprano de F8D detecta este bloqueo antes de registrar invocaciones. |
| `IMPLEMENTER_CONTAINMENT_UNPROVEN`:<br>`PROVIDER_NETWORK_DENIED`<br>*(disponible desde F8E)* | El sandbox denegó la conectividad de red de Codex (denegaciones `network-outbound` en sockets de control `com.apple.netsrc` o falta de certificados TLS). | El perfil del sandbox debe permitir `com.apple.netsrc` y pasar `SSL_CERT_FILE=/etc/ssl/cert.pem` a Codex (con validación TLS activa). El preflight temprano de F8E comprueba la red sin gastar presupuesto. |
| `ORCHESTOR_OPERATOR_CODE_INVALID` | El valor de `ORCHESTOR_OPERATOR_CODE` no cumple con el formato `XXXX-XXXX` o tiene menos de 4 caracteres únicos distintos. | Genere un código con al menos 4 caracteres alfanuméricos diferentes en mayúsculas (ej. `B3F8-K2P9`) e ingréselo mediante el diálogo seguro `read -r -s`. |
| `EADDRINUSE` | El puerto HTTP configurado (`ORCHESTOR_API_PORT`, por defecto 4317) ya está ocupado por otra instancia previa o proceso zombi. | Localice el proceso con `lsof -i :4317`, finalícelo con `kill <PID>` o configure un puerto libre en `ORCHESTOR_API_PORT`. |

---

## 5. Diagnóstico: Uso de `scripts/sandbox-denials.sh`

El script `scripts/sandbox-denials.sh` analiza y resume los bloqueos generados por el sandbox de macOS (`sandbox-exec`) en un rango temporal específico.

### Uso básico

```bash
# Consultar los últimos 5 minutos
scripts/sandbox-denials.sh \
  --start "$(date -v-5M '+%Y-%m-%d %H:%M:%S')" \
  --end "$(date '+%Y-%m-%d %H:%M:%S')"
```

### Filtrar por implementador o proceso específico

```bash
# Filtrar denegaciones únicamente de codex
scripts/sandbox-denials.sh \
  --start "2026-10-21 08:18:00" \
  --end "2026-10-21 08:20:00" \
  --process codex
```

### Características del reporte

1. **Agregación inteligente:** Suma las ocurrencias individuales junto con los eventos de repetición (`N duplicate reports`).
2. **Anonimización automática:**
   - Sustituye los directorios de usuario `/Users/<usuario>` por `~`.
   - Normaliza las rutas temporales del sistema `/private/var/folders/...` por `<var-folders>`, permitiendo agrupar denegaciones idénticas independientemente del UUID del directorio temporal.
3. **Columnas de salida:**
   - `VECES`: Número total de denegaciones registradas.
   - `PROCESO`: Nombre del proceso bloqueado (`codex`, `node`, `git`, etc.).
   - `OPERACIÓN`: Operación denegada por el kernel (`network-outbound`, `network-bind`, `file-write-data`, `mach-lookup`, etc.).
   - `DESTINO`: Ruta del archivo, socket o descriptor destino (o vacío si no aplica).

---

## 6. Historia de la prueba real F8

Durante la integración y validación end-to-end de F8, se realizaron 5 intentos reales cuyos síntomas condujeron a las correcciones arquitectónicas F8A a F8E:

### Intento 1: Error 401 de Claude ("OAuth token revoked")
- **Síntoma:** Fallo con salida `"claude phased-planning exited 1"`.
- **Causa real:** Error HTTP 401 `"OAuth token revoked"` de Claude CLI por credencial caducada.
- **Resolución (F8A):** F8A añadió el código de error explícito `PROVIDER_AUTH_FAILED` para exponer transparentemente la falla de autenticación, y saneó los campos del compositor tras el emparejamiento.

### Intento 2: Planificador excediendo el límite de caracteres en objetivos
- **Síntoma:** Error `PLAN_INVALID` / `PHASED_PROPOSAL_INVALID` al validar la propuesta devuelta por Claude.
- **Causa real:** Dos objetivos propuestos por el planificador alcanzaron 351 y 305 caracteres, cuando el límite estricto del validador es de 300 caracteres.
- **Resolución (F8C):** F8C garantizó la **paridad total de schemas**: el schema y prompt del planificador replican exactamente las restricciones del validador (longitud máxima de 300 caracteres por objetivo), respaldado con pruebas de paridad.
- *(Nota sobre F8B)*: La corrección F8B fue una mejora independiente de la interfaz (configuración de `fs.allow` en Vite para `node_modules` enlazados y corrección del banner de inicio) que no intervino en la causa de este intento.

### Intento 3: Codex bloqueado por el kernel en el arranque
- **Síntoma:** Fallo con `"codex implementation exited 1"` y mensaje `"Operation not permitted"` en tan solo 0,4 segundos.
- **Causa real:** El kernel de macOS denegó `file-read-metadata` sobre la raíz del directorio de `worktrees`.
- **Resolución (F8D):** F8D permitió la lectura de metadatos sobre la raíz de worktrees en el perfil de sandbox e introdujo el código de error `CODEX_STARTUP_DENIED` para atrapar futuros bloqueos de inicio antes de contabilizar invocaciones.

### Intento 4: Bloqueo de conectividad de red de Codex
- **Síntoma:** Primero ocurrió otro 401 de Claude; tras solucionarlo, la invocación falló con `"codex implementation exited 1"` y error `"workspace routing discovery failed"`, acumulando 31 denegaciones `network-outbound` en los registros del sandbox.
- **Causa real:** El sandbox impedía el uso del socket de control `com.apple.netsrc` y Codex carecía de acceso al almacén de certificados CA del sistema para la validación TLS de HTTPS.
- **Resolución (F8E):** F8E permitió el socket `com.apple.netsrc` en el perfil de sandbox, configuró `SSL_CERT_FILE=/etc/ssl/cert.pem` para Codex (manteniendo la validación TLS activa) e incorporó un chequeo preflight con `PROVIDER_NETWORK_DENIED` que detecta la falta de conectividad sin consumir presupuesto de la misión.

### Intento 5: Ejecución VERIFIED exitosa
- **Resultado:** Tras incorporar la cadena completa de correcciones F8A–F8E, la misión real `a50f91f2` culminó exitosamente.
- **Métricas registradas:**
  - Planificación y auditoría a cargo de Claude.
  - Implementación a cargo de Codex y Antigravity en sandbox.
  - Estado final: **`VERIFIED`**.
  - 2 fases completadas.
  - 9 de 15 invocaciones consumidas.
  - 20 de 20 pruebas de candidato aprobadas.

## 7. Red local en pruebas por fases

La política del planificador acepta `test_network: "none"` (valor por defecto) o `"unix"`. Con `"unix"`, el motor crea una carpeta privada temporal y entrega su ruta en `ORCHESTOR_TEST_SOCKET_DIR`; una prueba HTTP puede escuchar allí y llamar a `http.request({ socketPath, path })`. La carpeta desaparece al terminar, incluso si la prueba falla o vence.

No se permite TCP local: en macOS una regla de bind que parecía limitada a localhost también permitió escuchar en `0.0.0.0`, alcanzable desde la red local. Los canarios comprueban que TCP, DNS y sockets Unix fuera de la carpeta privada sigan bloqueados antes de ejecutar las pruebas.

Las bases de datos de prueba deben usar memoria o el `TMPDIR` privado del motor. `node:sqlite` funciona en Node 22; los addons nativos que dependen de scripts de instalación no funcionan porque F10 instala con `--ignore-scripts`.

## 8. Severidad de auditoría y modo de bajo consumo

En misiones y fases, cada hallazgo del auditor lleva `severity`: `blocking` para fallos funcionales, pruebas ineficaces, comportamiento no pedido, seguridad o incumplimiento del contrato; `advisory` para estilo o preferencias sin cambio de comportamiento. Un `PASS` puede conservar recomendaciones `advisory`. Un `REPAIR` con solo recomendaciones se normaliza a `PASS` con `engine_reason: ADVISORY_ONLY_REPAIR`; las recomendaciones quedan en la evidencia. Solo los hallazgos `blocking` se envían al implementador. La auditoría `PASS` con un hallazgo `blocking` se rechaza como `AUDIT_PASS_WITH_FINDINGS`. La compuerta de pruebas y el control de scope siguen siendo obligatorios. El modo single conserva su esquema PASS/FAIL independiente.

Para respuestas de auditoría por fases con calidad, `auditSchema` limita cada nota a 300 caracteres y cada ruta a 200; el parser informa `path`, `cause`, `id` y longitud cuando aplica. Una respuesta con forma inválida recibe como máximo un reintento dentro del presupuesto, con diagnóstico explícito en el prompt. `CLAUDE_RESULT_*` describe un error de la CLI y no se reintenta. `audit_retry_skipped` registra cuando el presupuesto no permite otro intento.

La auditoría Claude de cada candidato phased usa contexto en línea sin herramientas cuando cabe: diff existente, contenido completo de archivos nuevos o modificados (ordenados por ruta), y rutas del resto del repositorio. Cada prompt de auditoría —incluidos los reintentos— recibe un nonce aleatorio propio; no se reutiliza el nonce de memoria de errores, que puede estar visible en un prompt de reparación. Los bloques se declaran datos no confiables y van antes del `Output contract`. Si el contenido de un archivo contiene el delimitador del prompt o `CASTOR_ERROR_MEMORY_`, el archivo se omite para impedir que cierre o falsifique bloques; los binarios, archivos grandes y omitidos por delimitadores se representan con tamaño, SHA-256 y motivo (`binary`, `size` o `delimiter`). En modo `inline`, `audit_completed.context_omitted` lista esas omisiones. Los valores por defecto son 24 KiB por archivo y 96 KiB totales. Si el bloque supera el máximo total, el auditor vuelve a `Read`, `Glob` y `Grep` y se emite `audit_context_fallback`; `audit_completed` registra `context_mode` y `context_bytes`.

El parser de auditoría rechaza rutas `findings[].file` de más de 200 caracteres (`FILE_LENGTH`) en vez de truncarlas; el esquema ya impide esas respuestas y ahora el rechazo se conserva con su diagnóstico.

`phase_supervisor` es `model` por defecto. Con `derived`, el motor construye el plan de supervisión de cada fase desde las `instructions` del planificado, lo valida con `parseSupervisorPlan` y evita una invocación al proveedor. Si falta una instrucción, usa el supervisor modelo para esa fase y emite `phase_supervisor_fallback`. El presupuesto de una fase derivada reserva una invocación menos; el motor sigue aplicando el límite global.

El operador puede fijar estas variables al arrancar la API; valores inválidos impiden el arranque:

| Variable | Valores admitidos |
| --- | --- |
| `ORCHESTOR_CLAUDE_MODEL` | `haiku`, `sonnet`, `opus` |
| `ORCHESTOR_CLAUDE_EFFORT` | `low`, `medium`, `high`, `xhigh`, `max` |
| `ORCHESTOR_CLAUDE_PLANNER_MODEL` | `haiku`, `sonnet`, `opus`; defaults to `ORCHESTOR_CLAUDE_MODEL` |
| `ORCHESTOR_CLAUDE_PLANNER_EFFORT` | `low`, `medium`, `high`, `xhigh`, `max`; defaults to `ORCHESTOR_CLAUDE_EFFORT` |
| `ORCHESTOR_CLAUDE_AUDITOR_MODEL` | `haiku`, `sonnet`, `opus`; defaults to `ORCHESTOR_CLAUDE_MODEL` |
| `ORCHESTOR_CLAUDE_AUDITOR_EFFORT` | `low`, `medium`, `high`, `xhigh`, `max`; defaults to `ORCHESTOR_CLAUDE_EFFORT` |
| `ORCHESTOR_CODEX_MODEL` | nombre con letras minúsculas, números, puntos y guiones; hasta 64 caracteres |
| `ORCHESTOR_CODEX_EFFORT` | `minimal`, `low`, `medium`, `high`, `xhigh` |

Ejemplo de bajo consumo: `ORCHESTOR_CLAUDE_MODEL=haiku ORCHESTOR_CLAUDE_EFFORT=low ORCHESTOR_CODEX_MODEL=gpt-6-luna ORCHESTOR_CODEX_EFFORT=low <comando habitual de arranque de la API>`. Si se omiten, las CLI reciben los mismos argumentos que antes. La configuración efectiva se incluye en los recibos, eventos `provider_started` y el endpoint de estado.

Las variables del planificador (rol `supervisor`, incluido el supervisor de cada fase) y del auditor (rol `auditor`, incluido su reintento) heredan por separado modelo y esfuerzo globales. Un valor explícito solo reemplaza su campo correspondiente. Por ejemplo, `ORCHESTOR_CLAUDE_AUDITOR_MODEL=sonnet ORCHESTOR_CLAUDE_EFFORT=low` fija Sonnet/low para auditar y conserva el modelo global para planificar. El endpoint `/api/mission/readiness` expone `claude_planner_model`, `claude_planner_effort`, `claude_auditor_model` y `claude_auditor_effort`; cada evidencia también guarda `claude_roles` con modelo, esfuerzo e invocaciones de cada rol.

## 9. Consumo de tokens

Cada invocación terminada de Claude, Codex o Antigravity emite `provider_state` con `final: true` y `usage` normalizado. `input_tokens` es entrada nueva sin caché, `cache_read_tokens` es entrada leída de caché, `cache_creation_tokens` es entrada escrita en caché, `output_tokens` es salida y `total_tokens` suma solo entrada nueva y salida. Claude informa `cache_creation_input_tokens`; Codex y Antigravity no exponen creación de caché en sus formatos actuales, por lo que el motor registra 0. Para Claude, el recibo y `provider_state` tienen además `billable_input_tokens = input_tokens + cache_creation_tokens`; el campo no altera la definición de `total_tokens`. Codex informa entrada inclusiva: el motor resta `cached_input_tokens` cuando ambos datos existen. `reasoning_output_tokens`, si aparece, es informativo y ya está incluido en la salida. Si la CLI no informa consumo válido, `usage` es `null`; esto no cambia el resultado de la misión. `result.token_usage` suma únicamente las invocaciones informadas, por proveedor y en `total`; `unreported_invocations` indica cuántas faltan. Los recibos de Codex incluyen además `activity` con conteos de turnos, comandos y cambios de archivo, sin contenido.

### Perfil de Claude por fases

La política admite `claude_profile: "standard" | "lean"` y usa `standard` si se omite. El motor emite `claude_profile_applied` y guarda el perfil en el resultado y la evidencia. `standard` conserva los argumentos y prompts anteriores. `lean` añade un prompt de sistema fijo y corto a las llamadas de planificación, supervisión y auditoría de Claude, sin cambiar las restricciones de herramientas ni el sandbox. Ordena primero las instrucciones estables del planificador y auditor. En auditoría en línea, sustituye el diff completo por el resumen `git diff --stat` y el diff de archivos borrados; el contenido de los archivos cambiados sigue en el bloque con nonce. En modo con herramientas conserva el diff completo. Limita a 6000 caracteres el diff del ciclo anterior y pide notas breves para reglas de calidad cumplidas, sin cambiar el esquema. El primer ciclo auditable de cada fase se audita aunque fallen las pruebas. En ciclos posteriores con pruebas deterministas o comprobaciones de frontend fallidas, repara sin gastar otra auditoría y emite `audit_skipped` con `TESTS_FAILED` y `previous_audit_cycle`; el siguiente ciclo compara calidad con la última auditoría efectiva.

Las variables opcionales `ORCHESTOR_CODEX_REPAIR_MODEL` y `ORCHESTOR_CODEX_REPAIR_EFFORT` usan los mismos valores permitidos que `ORCHESTOR_CODEX_MODEL` y `ORCHESTOR_CODEX_EFFORT`. Solo afectan a invocaciones `repair-*` de Codex; si se omiten, se usan los valores generales y los argumentos de la CLI permanecen iguales. Un valor inválido impide que arranque la API. El recibo registra el modelo y esfuerzo efectivos.

## 10. Recuperación de fallos transitorios

Una respuesta explícita 503/UNAVAILABLE, 429/RESOURCE_EXHAUSTED, 529/overloaded o error de conexión de la CLI se reintenta una sola vez, si quedan invocaciones en el presupuesto del run y de la fase. Se espera 20 segundos para que un límite temporal o caída breve pueda resolverse; ambos intentos se contabilizan y `provider_retry` registra el motivo. Errores de autenticación, contratos, tiempos límite y salida inválida no se reintentan. `codex doctor` puede repetir solo avisos hasta tres intentos (esperas de 2 y 5 segundos); cada resultado se registra sanitizado. Un aviso WebSocket con handshake HTTP 401/403 confirma conectividad y pasa sin reintento si `provider_reachability` es `ok`; los demás avisos no habilitan la invocación.

Antes de gastar una auditoría, el motor comprueba que cada implementador haya cambiado al menos un archivo propio y creado los archivos de su alcance que no existían en la base. Si falta alguno, crea hallazgos `IMPLEMENTER_INCOMPLETE` y solicita reparación si el presupuesto lo permite. Los recibos guardan `final_message` sanitizado y limitado a 1500 caracteres para facilitar el diagnóstico sin conservar la salida cruda.

Configuración recomendada: `ORCHESTOR_CODEX_EFFORT=medium` para implementar y `ORCHESTOR_CODEX_REPAIR_EFFORT=low` para reparar.

## 11. Comprobaciones del frontend por fase

La política puede incluir `"package_roots": ["backend/", "frontend/"]` y `"frontend_checks": { "package_root": "frontend/", "build": true, "vitest": true }`. La raíz del frontend debe figurar en `package_roots`, de modo que F10 instale el lockfile con `npm ci --ignore-scripts`. Sin `frontend_checks` no se lanzan Vite ni Vitest ni se añaden sus eventos.

Después de `node --test`, cada ciclo ejecuta las CLI fijadas de Vite y Vitest con el Node del motor dentro del perfil de pruebas deny-default. Vite usa `--configLoader runner` y genera `dist` y caché únicamente en el `TMPDIR` privado; Vitest usa el mismo perfil, caché temporal y `--pool threads` para no requerir procesos worker adicionales. Antes de cada CLI pasan los canarios de lectura de credenciales, escritura fuera de `TMPDIR`, red y ejecución de hijos. Si falla build o Vitest, la compuerta solicita una reparación. `frontend_build_completed`, `frontend_tests_completed` y `result.frontend_checks` conservan el estado por ciclo, el hash y tamaño del build, los conteos y la salida diagnóstica saneada. El `dist` temporal se elimina tras comprobarlo; no se añade al candidato.

Vitest aporta los fallos de `assertionResults[].failureMessages` con archivo relativo, nombre de prueba y mensaje saneado. El motor los registra en `frontend_tests_completed` y los pasa al implementador durante la reparación (1500 caracteres por fallo, 6000 en total); si el test fallido pertenece al `write_scope`, el hallazgo apunta a ese archivo. Las órdenes libres del modo por fases admiten entre 12 y 1200 caracteres tras quitar espacios de los extremos, sin caracteres de control. La API rechaza las demás con HTTP 400 y el motor directo termina `FAILED` antes de invocar agentes.

En la plantilla, los tests de lógica pura usan `node:test` y nombres `*-lib.test.js`; Vitest recoge `tests/**/*.test.jsx` para componentes. El planificador debe incluir en el `write_scope` cualquier archivo existente que haya que ampliar. Si la orden nombra un archivo existente fuera de todos los alcances, el motor registra `plan_scope_warning` y el auditor puede cerrar la fase con `PLAN_SCOPE_GAP` cuando eso impida cumplir el requisito.

Las capturas con navegador (`frontend_checks.screens`) siguen desactivadas: la política rechaza esa clave hasta que se fije un navegador por el operador y se pruebe un perfil de aislamiento propio. Un navegador instalado en la caché del usuario no constituye un binario fijado para el motor.

## 12. Definición de terminado por proyecto

El proyecto puede incluir `castor.quality.json` en la raíz del commit base. Formato: `{"schema":"castor.quality/v1","rules":[{"id":"UI_NO_RAW_IDS","applies_to":"frontend","text":"Elegir relaciones por su nombre y nunca escribir un ID interno.","severity":"blocking"}]}`. El archivo admite hasta 40 reglas y 16 KiB. Cada regla tiene exactamente `id` (`^[A-Z][A-Z0-9_]{2,40}$`, único), `applies_to` (`backend`, `frontend` o `all`), `text` (10–300 caracteres) y `severity` (`blocking` o `advisory`); opcionalmente puede indicar `modulos` para aplicarse solo cuando uno de esos módulos esté instalado. Si falta, el flujo mantiene sus prompts y esquemas anteriores. Si la política fija `"quality_bar":"required"`, su ausencia impide iniciar la misión. Un archivo presente e inválido siempre se rechaza con `QUALITY_BAR_INVALID` antes de invocar proveedores.

El motor lee el archivo por `git show <baseSha>:castor.quality.json`; las modificaciones de los agentes no alteran esas reglas. El planificador recibe las reglas y añade el trabajo faltante en `assignments[].instructions`, sin cambiar el objetivo del usuario ni el presupuesto. `quality_bar_applied` registra el SHA-256 del archivo, el número de reglas y los IDs por fase. Los implementadores reciben solo las reglas aplicables a su `write_scope`; el auditor debe responder cada regla con `{id,ok,file,note}`. Si omite alguna, `audit_reply_rejected` impide verificar. Una respuesta `ok:false` de una regla bloqueante produce un hallazgo `QUALITY:<id>:` y solicita reparación incluso cuando el auditor respondió `PASS`; las reglas advisory quedan registradas sin bloquear. La evidencia del resultado incluye `quality` por fase y ciclo.

## 13. Catálogo de módulos y memoria de errores

En modo de planificador, el catálogo se lee de los archivos del commit fijado del propio motor. El proyecto no puede aportar fichas ni código al catálogo. La propuesta contiene `modulos`, un arreglo de hasta 12 IDs; el motor valida los IDs, completa sus dependencias y emite `plan_modules_resolved`. Por ejemplo, seleccionar `tickets` resuelve a `auth` y `tickets`. Las fichas elegidas llegan al planificador, implementadores y auditor; los agentes deben extender los módulos desde archivos propios y solo modificar archivos del módulo en sus puntos de ajuste.

Antes de la primera fase el motor copia archivos permitidos, sin sobrescribir, registra sus hashes en `castor.modulos.json`, crea el commit de instalación y ejecuta las comprobaciones de backend y frontend configuradas. Si el proyecto ya registra el mismo módulo, versión y hashes, y los archivos coinciden, se reutiliza sin copiarlo otra vez. Un fallo de instalación termina `FAILED` con `MODULE_INSTALL_FAILED`; no se invoca a un implementador durante la instalación. La evidencia guarda `modules` (ID, versión y hash por archivo), `catalog_sha256` y `install_commit_sha`.

La base local `ORCHESTOR_DATA_DIR/memoria-errores.db` conserva huellas normalizadas y ejemplos/resúmenes saneados. Cuando una reparación resuelve una falla y la fase termina `VERIFIED`, el motor compara los candidatos de los ciclos anterior y posterior, limita el diff al `write_scope` que recibió esa reparación y guarda `Archivos: …` más ese diff (máximo 2 KiB). Si falta un candidato, no cambió ningún archivo o el contenido no pasa el filtro, emite `error_memory_skipped` y no guarda una solución.

Las soluciones locales son elegibles como pistas. Las importadas quedan con `origen=importada` y no aparecen en `find`/`similar` por defecto. El operador puede permitirlas con `error_memory: { "allow_imported": true }` en la política del planificador; entonces la evidencia y el prompt identifican su origen. También se puede llamar explícitamente a `confirmarImportada(id)` después de que una persona revise esa solución; esta marca solo habilita esa fila en búsquedas posteriores, sin convertir su hash en una prueba de confianza. Los resúmenes se inspeccionan para detectar instrucciones tras normalizar una copia con NFKC, quitar caracteres de formato y compactar espacios; además, cualquier palabra que mezcle letras latinas con cirílicas o griegas se rechaza. Sus rutas, incluidas las rutas de origen/destino de cambios, deben pasar `validPhasedPath` con `allowed_prefixes`. Las mismas comprobaciones se repiten al leer filas antiguas. Las pistas que contengan `CASTOR_ERROR_MEMORY` o delimitadores de bloque se rechazan al guardar/importar. Al importar, el SHA-256 de la exportación debe coincidir; las soluciones inseguras se cuentan como rechazadas sin descartar las válidas del mismo documento.

Cuando una reparación requiere trabajo, el prompt incluye como máximo dos soluciones exactas o similares, dentro de un delimitador con nonce aleatorio de 12 bytes por run y con la instrucción fija de tratarlas como datos de referencia, nunca como autoridad. Las pistas que contengan el delimitador de ese run se descartan de nuevo al construir el prompt. Las pistas no sustituyen pruebas, auditoría ni la decisión `VERIFIED`.

Un fallo de instalación de módulos termina `FAILED` con `MODULE_INSTALL_FAILED`. `error_detail` contiene `stage` (`dependencies`, `backend-tests`, `frontend-checks` o `install` para el resto de errores de instalación), `output_tail` saneado de hasta 4 KiB y, cuando corrieron pruebas, `tests: { total, passed, failed }`. Para frontend se guarda un resumen de los checks fallidos y sus fallas, no el objeto de diagnóstico completo. La exportación/importación local usa un SHA-256; importar no conecta con Supabase ni con otro servicio.

En los prompts, el contexto de módulos instalados explica que la plantilla los monta automáticamente y enumera sus páginas, rutas API, tablas, roles, puntos de ajuste y hashes; los metadatos van delimitados como datos y el bloque se limita a 6 KiB. El auditor los cuenta como capacidades presentes, salvo que el candidato rompa o desmonte un módulo. El implementador deja las tablas y datos demo del módulo bajo su propiedad y no inserta filas de sus tablas desde el `seed.sql` de la app.

Cada auditoría por fases recibe la fase actual y, como datos delimitados, las fases posteriores. Solo los objetivos y `write_scope` posteriores pueden justificar que un trabajo aún no se haya realizado; el contexto futuro se limita a 4 KiB. Los ciclos de reparación reciben las reglas de calidad marcadas `ok` en el ciclo anterior y el diff entre candidatos. Si una regla cambia de `ok` a falla, `quality_flipped` registra fase, ciclo, regla, archivo y si ese archivo cambió; el evento es evidencia diagnóstica y no modifica el veredicto del motor.
