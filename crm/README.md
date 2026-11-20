# Castor · Escucha — Rust y Svelte

CRM independiente de Castor: servidor Rust (Axum) y cliente Svelte 5, compilado a archivos estáticos. No necesita Node en producción ni ejecuta agentes. Conserva el almacenamiento JSON de `feat-crm`.

## Qué incluye esta versión

| Área | Implementación |
| --- | --- |
| Portal público | Reportes de errores, recomendaciones y experiencias; contacto opcional y consentimiento |
| Archivos | Capturas y registros con vista previa y confirmación de revisión |
| Seguimiento privado | Comprobante descargable, carga desde JSON, historial de estados y avisos del navegador |
| Gestión | Bandeja paginada, búsqueda global, filtros, prioridad y notas internas |
| Equipo | Cuentas individuales, roles, revocación de sesiones y auditoría |
| Integración con Weir | Propuestas de misión revisables e importación de contexto y criterios en Fiber |
| Persistencia | JSON con reemplazo atómico, bloqueo exclusivo y migración con respaldo |

### Cambios recientes en `feat-crm`

- **`33737e5`:** migración del servidor Node a Rust y de la interfaz HTML/JavaScript a Svelte; incorporación de seguimiento, adjuntos, cuentas, auditoría, búsqueda global e integración mediante propuestas con Fiber.
- **`a3a213a`:** pulido de la experiencia: aviso de cambios de clasificación sin guardar, recuperación de propuestas al reabrirlas, importación del comprobante privado, filtros reiniciables, mensajes de conexión y sesión, mejoras de teclado y vista móvil, formato uniforme y pruebas adicionales.

El servicio sigue siendo independiente del buscador y del motor de misiones. El CRM no necesita Ollama ni credenciales de proveedores para funcionar.

## Arquitectura y estructura

```text
Navegador → interfaz Svelte → API Rust → archivo JSON privado
                                  └→ cuentas y auditoría

Reporte → propuesta JSON → importación en Weir → revisión del operador → Fiber
```

```text
crm/
├── Cargo.toml / Cargo.lock   # Dependencias y compilación del servidor
├── src/
│   ├── main.rs              # Configuración y arranque
│   ├── lib.rs               # API, sesiones, permisos y validaciones
│   └── store.rs             # Persistencia, bloqueo y migración
├── tests/api.rs             # Pruebas de integración Rust
└── ui/
    ├── src/App.svelte       # Portal, seguimiento y gestión
    ├── src/api.js           # Cliente HTTP y comprobantes
    ├── src/api.test.js      # Pruebas del cliente y validación
    ├── src/style.css        # Estilos adaptables y foco accesible
    └── tests/workflow.spec.js # Recorrido completo en Chromium
```

El CRM tiene su propio workspace de Cargo: sus comandos se ejecutan desde `crm/`, sin compilar Tauri. La aplicación Weir incorpora el importador en [`Objetivos.svelte`](../orchestor/desktop/ui/src/lib/components/control/Objetivos.svelte) y valida el formato en [`crm-draft.js`](../orchestor/desktop/ui/src/lib/crm-draft.js).

## Preparar y ejecutar

Requisitos: Rust estable (probado con 1.100), compilador C y Bun 1.4.5 para compilar el cliente. Desde la raíz:

```sh
cd crm/ui
bun install --frozen-lockfile
bun run build
cd ..
cargo build --locked --release
# Inyectar CRM_BOOTSTRAP_USER y CRM_BOOTSTRAP_PASSWORD mediante el gestor de secretos.
./target/release/castor-crm
```

La primera ejecución exige un nombre y una contraseña de 12–128 bytes para crear un administrador. No hay cuentas predeterminadas. Después se usan las cuentas persistidas; retire las variables iniciales. La contraseña anterior compartida `CRM_ADMIN_TOKEN` no se convierte en una cuenta. Los administradores crean usuarios, cambian roles, restablecen contraseñas y desactivan cuentas desde Equipo. No se permite modificar la propia cuenta desde este panel, para conservar un administrador activo. Contraseñas con Argon2id y sal individual; no se registran valores ni cuerpos HTTP.

### Primer inicio local en Bash

Después de compilar, desde `crm/`, puede introducir la cuenta inicial sin escribir la contraseña en el historial:

```bash
read -r -p 'Usuario administrador: ' CRM_BOOTSTRAP_USER
read -r -s -p 'Contraseña inicial (12–128 bytes): ' CRM_BOOTSTRAP_PASSWORD
printf '\n'
export CRM_BOOTSTRAP_USER CRM_BOOTSTRAP_PASSWORD
./target/release/castor-crm
unset CRM_BOOTSTRAP_USER CRM_BOOTSTRAP_PASSWORD
```

El servidor permanece en primer plano; `unset` se ejecuta al detenerlo. En producción, use el gestor de secretos y el supervisor de su plataforma. No agregue estas variables con valores reales al repositorio.

| Pantalla o ruta | Uso |
| --- | --- |
| `/` | Enviar comentarios y descargar el comprobante |
| `/seguimiento` | Consultar un reporte con referencia y clave privada |
| `/admin` | Iniciar sesión y gestionar reportes, equipo y auditoría |
| `/health` | Comprobar que el proceso responde |

Con la configuración local predeterminada, el puerto es 4330. Para comprobarlo desde la misma máquina:

```sh
curl --fail --silent http://127.0.0.1:4330/health
```

La respuesta esperada es `{"status":"ok","version":"2.0.0"}`. Esta comprobación no sustituye la prueba completa de envío y gestión.

### Configuración

| Variable | Predeterminado | Uso |
| --- | --- | --- |
| `CRM_HOST` | `127.0.0.1` | Interfaz de escucha |
| `CRM_PORT` | `4330` | Puerto |
| `CRM_ORIGIN` | `http://127.0.0.1:<puerto>` | Origen exacto autorizado para escrituras |
| `CRM_DATA_FILE` | `crm/.data/reports.json` | JSON privado persistente |
| `CRM_UI_DIR` | `crm/ui/dist` | Interfaz compilada |
| `CRM_BOOTSTRAP_USER` | Sin valor | Administrador inicial, solo si no hay cuentas |
| `CRM_BOOTSTRAP_PASSWORD` | Sin valor | Contraseña inicial, introdúzcala de forma segura |

Para desarrollo con Vite, configure `CRM_ORIGIN=http://127.0.0.1:4332` al arrancar Rust y ejecute `bun run dev` en `crm/ui`. Vite reenvía `/api` al puerto 4330. No configure este origen para la interfaz servida directamente desde otro puerto.

## Flujos

- **Reportar:** errores, ideas y experiencias, con pasos, resultado esperado y contacto opcional con consentimiento.
- **Adjuntos:** hasta tres PNG, JPEG, WebP o registros UTF-8; 3 MiB sumados. Se revisan y previsualizan antes de enviar. El servidor decodifica imágenes con límites de 4096 × 4096 y 64 MiB de memoria. Los archivos se guardan dentro del JSON privado y solo los consulta el equipo autenticado. Se descargan como archivos, nunca se interpretan como HTML.
- **Seguimiento:** el comprobante contiene referencia y clave aleatoria privada, mostrada una sola vez. Solo se almacena su hash. Puede cargarse el comprobante JSON desde la pantalla de seguimiento sin copiar la clave a mano. La consulta usa POST para evitar claves en URL o historial. Expone título, estado e historial de estados; nunca contacto, notas o adjuntos. El equipo puede reemplazar una clave perdida, revocando la anterior.
- **Avisos:** la página de seguimiento consulta cambios cada 15 segundos. El usuario puede activar notificaciones del navegador; requieren permiso y que la página siga abierta. No se envían correos automáticos ni notificaciones con el navegador cerrado.
- **Equipo:** roles `admin` (cuentas, auditoría y gestión), `agent` (gestión) y `viewer` (consulta). Sesiones de ocho horas en cookie HttpOnly/SameSite=Strict; Secure cuando el origen es HTTPS. Restablecer contraseña, desactivar o cambiar un rol revoca las sesiones de esa cuenta. Las sesiones no sobreviven a reinicios.
- **Búsqueda global:** texto en referencia, título, descripción, pasos y resultado esperado; filtros de tipo, estado y prioridad aplicados antes de paginar, 50 resultados por página.
- **Auditoría:** registro persistente del actor, acción, referencia y fecha, incluida preparación de propuestas y cambios de cuentas. El panel presenta las últimas 200 acciones. No se incluyen contraseñas, claves privadas ni cuerpos de reportes.
- **Reporte → Fiber:** el operador revisa objetivo y criterios, guarda y exporta una propuesta JSON. En Weir, Trabajo persistente → Crear objetivo → Importar propuesta del CRM carga contexto y criterios. El operador prepara el manifiesto S0, revisa alcance y proveedores y guarda el objetivo en pausa. La importación selecciona modo supervisado y revisión manual; vacía el plan y los manifiestos anteriores del formulario, no inicia agentes ni importa permisos del reporte.

## Cómo usarlo

### Enviar y seguir un reporte

1. Seleccione el tipo, escriba un título y describa lo ocurrido. Para errores, incluya pasos y resultado esperado.
2. Si adjunta capturas o registros, compruebe la vista previa y confirme que eliminó los datos sensibles. El contacto es opcional.
3. Envíe el reporte y guarde el comprobante JSON. Contiene tanto la referencia como la clave privada; trátelo como información confidencial.
4. Abra Seguimiento e importe el comprobante o introduzca ambos valores. El archivo se lee en el navegador; no se guarda la clave en almacenamiento local.
5. Active los avisos del navegador si los necesita. Puede cerrar la consulta para limpiar la referencia y la clave de la pantalla.

Una clave perdida no se puede recuperar. El equipo puede reemplazarla desde el detalle y compartir un nuevo comprobante por un canal privado; esto invalida el anterior.

### Gestionar reportes y cuentas

1. Inicie sesión en Equipo con su cuenta individual.
2. Busque en todos los reportes y aplique los filtros necesarios. «Limpiar filtros» restaura la búsqueda general.
3. Seleccione un reporte, revise sus datos y descargue los adjuntos que necesite.
4. Cambie el estado, la prioridad o las notas y pulse «Guardar seguimiento». La interfaz indica los cambios pendientes y pide confirmación antes de descartarlos al cambiar de reporte, pestaña o cerrar sesión.
5. Si es administrador, gestione las cuentas y consulte el registro de acciones desde las pestañas Equipo y Auditoría.

Los estados disponibles son Nuevo, En revisión, Planificado, Resuelto y Cerrado. Las prioridades son baja, media y alta.

| Capacidad | Administrador | Gestión | Solo consulta |
| --- | --- | --- | --- |
| Leer reportes y descargar adjuntos | Sí | Sí | Sí |
| Cambiar clasificación y notas | Sí | Sí | No |
| Preparar propuestas de misión | Sí | Sí | No |
| Reemplazar claves de seguimiento | Sí | Sí | No |
| Crear y administrar cuentas | Sí | No | No |
| Consultar auditoría | Sí | No | No |

### Preparar una misión para Fiber

1. En el detalle del reporte, abra «Preparar misión en Fiber».
2. Revise el objetivo y los criterios. El texto del reporte procede de un usuario y debe revisarse antes de incorporarlo a una misión.
3. Guarde la propuesta y expórtela como JSON. Al reabrir el reporte se recuperan los textos guardados.
4. En Weir, abra Trabajo persistente → Crear objetivo → Importar propuesta del CRM.
5. Revise el contexto, complete un manifiesto S0 válido y compruebe proyecto, base, archivos autorizados, proveedores y límites.
6. Guarde el objetivo en pausa y autorice el trabajo desde los controles de Fiber.

La propuesta usa el esquema `castor.crm.mission.v1` y contiene referencia, título, objetivo, criterios y `requires_review: true`. No es un manifiesto S0 ejecutable. La importación vacía el plan y los manifiestos que estuvieran en el formulario; revise cualquier trabajo previo antes de importar.

## Migración y persistencia

Detenga el servidor Node anterior antes de migrar. El Rust abre el mismo `CRM_DATA_FILE`, valida todos los reportes, crea una copia `reports.v1.backup.json` si es versión 1 y escribe versión 2 con cuentas y auditoría. Conserva los campos de cada reporte. Un JSON corrupto o una versión desconocida bloquea el arranque sin sobrescribir datos. No migra SQLite: esta rama usa JSON; conserve cualquier base SQLite histórica y trátela como una importación separada.

Los reportes anteriores no tienen clave privada; un gestor puede generar el primer comprobante desde el detalle. Las escrituras usan un archivo temporal en la misma carpeta, sincronización y reemplazo atómico. Un bloqueo exclusivo impide dos instancias Rust sobre el mismo archivo; el Node antiguo no respeta ese bloqueo, por eso debe detenerse. El JSON incluye adjuntos y puede crecer: esta entrega está diseñada para un equipo pequeño y una sola instancia. Los datos y respaldos se protegen con permisos 0600 en Unix. Monte almacenamiento durable, proteja el directorio y haga respaldos con el servicio detenido. La auditoría local no es un registro externo inmutable.

## Publicación

Si mueve el binario fuera del checkout, configure explícitamente `CRM_UI_DIR` y `CRM_DATA_FILE`: las rutas predeterminadas se construyen a partir del directorio usado durante la compilación. Distribuya también `ui/dist/`.

Sirva el binario detrás de HTTPS y configure `CRM_ORIGIN` con el dominio público exacto. No publique datos ni respaldos junto a los archivos estáticos. Solo active `CRM_HOST=0.0.0.0` con esa infraestructura preparada. No se confía en `X-Forwarded-For`; los límites locales son por conexión: diez intentos de reporte, veinte de acceso y 120 consultas privadas por diez minutos. Para un proxy público, añada límites por cliente en el proxy. Los contadores se reinician con el proceso. El tamaño máximo del cuerpo es 5 MiB; configure además tiempos de espera y límites de conexiones en el proxy.

## Verificar

```sh
cd crm
cargo build --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
cd ui
bun run test
bun run format:check
bun run build
bunx playwright test
```

Playwright usa `/usr/bin/chromium` (o `CRM_CHROMIUM`), el binario debug creado por `cargo build --locked`, puerto 4336 y datos temporales. Recorre envío con registro adjunto, seguimiento, acceso, clasificación, propuesta Fiber, rol de consulta y vista móvil. Las pruebas Rust verifican además persistencia, privacidad, revocación, búsqueda global, filtros, paginación, límites, validación, bloqueo de archivo y migración.

### Resultados comprobados durante la implementación

- Seis pruebas de integración Rust aprobadas: persistencia y privacidad, permisos y revocación, búsqueda global y paginación, adjuntos y límites, bloqueo de almacenamiento y migración con conservación de reportes.
- Dos pruebas del cliente aprobadas: comprobantes inválidos y manejo de errores de conexión, sesión y respuesta.
- Un recorrido Playwright aprobado en Chromium: envío con adjunto, consulta privada, clasificación, conservación de propuestas, filtros, protección ante descarte, rol de consulta, carga del comprobante y vista móvil de 390 px.
- Compilación Svelte y comprobación de formato aprobadas. Durante la migración también se aprobaron Clippy y las 79 pruebas de la interfaz Weir, incluida la importación de propuestas.

Estos resultados corresponden a comprobaciones locales de desarrollo, no a una certificación de accesibilidad ni a una prueba de despliegue público. El workflow [CRM Rust and Svelte](../.github/workflows/crm.yml) permite repetir las comprobaciones en GitHub Actions; su resultado debe consultarse en cada ejecución.

## API

Todas las escrituras requieren `Origin` exacto y JSON. Las rutas de equipo exigen la cookie de sesión.

| Ruta | Operación |
| --- | --- |
| `POST /api/reports` | Crear reporte y devolver comprobante privado |
| `POST /api/track` | Consultar `{id, token}` sin exponer datos internos |
| `POST /api/login`, `POST /api/logout`, `GET /api/me` | Sesión individual |
| `GET /api/admin/reports?q=&status=&kind=&priority=&page=1` | Buscar y filtrar globalmente |
| `PATCH /api/admin/reports/:id` | Estado, prioridad y notas |
| `GET /api/admin/reports/:id/attachments/:file` | Descargar contenido del adjunto como JSON/base64 |
| `POST /api/admin/reports/:id/tracking` | Reemplazar clave privada |
| `POST /api/admin/reports/:id/mission` | Guardar propuesta `{objective, criteria}` revisable |
| `GET/POST /api/admin/users`, `PATCH /api/admin/users/:id` | Cuentas, roles, contraseña y activación |
| `GET /api/admin/audit` | Últimas 200 acciones |

Las cuentas y sesiones reemplazan el contrato de autenticación Bearer del CRM Node anterior.

## Solución de problemas y límites actuales

| Síntoma | Qué revisar |
| --- | --- |
| Solicita una cuenta inicial | Configure ambas variables `CRM_BOOTSTRAP_*` si el archivo aún no tiene usuarios |
| No encuentra la interfaz | Ejecute `bun run build` en `crm/ui` y revise `CRM_UI_DIR` |
| «Origen no permitido» | Ajuste `CRM_ORIGIN` al origen exacto del navegador, incluido puerto y protocolo |
| No conecta durante desarrollo | Mantenga Rust en 4330 y Vite en 4332; configure el origen para 4332 |
| Otro proceso usa el archivo | Detenga la otra instancia; no elimine datos para sortear el bloqueo |
| El JSON no es válido | Conserve el archivo y revise un respaldo; el servidor no lo sobrescribe |
| La sesión terminó | Inicie sesión otra vez; las sesiones vencen a las ocho horas y se pierden al reiniciar |
| No aparecen notificaciones | Revise el permiso del navegador y mantenga abierta la página de seguimiento |
| Playwright no encuentra navegador | Configure `CRM_CHROMIUM` o instale Chromium con `bunx playwright install chromium` desde `crm/ui` |
| Playwright no encuentra el servidor | Ejecute antes `cargo build --locked` desde `crm/` y deje libre el puerto 4336 |

La entrega está pensada para una instancia con un archivo JSON local. No incluye correo automático, notificaciones con el navegador cerrado, importación de SQLite, borrado desde la interfaz, auditoría externa inmutable ni ejecución automática de misiones desde los reportes. Para un servicio público, complete la configuración de HTTPS, almacenamiento durable y límites del proxy descrita arriba.
