# Castor · Escucha — Rust y Svelte

CRM independiente de Castor: servidor Rust (Axum) y cliente Svelte 5, compilado a archivos estáticos. No necesita Node en producción ni ejecuta agentes. Conserva el almacenamiento JSON de `feat-crm`.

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

Abra el formulario, `/admin` para gestión o `/seguimiento` para consulta privada. `GET /health` devuelve el estado del proceso.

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

## Migración y persistencia

Detenga el servidor Node anterior antes de migrar. El Rust abre el mismo `CRM_DATA_FILE`, valida todos los reportes, crea una copia `reports.v1.backup.json` si es versión 1 y escribe versión 2 con cuentas y auditoría. Conserva los campos de cada reporte. Un JSON corrupto o una versión desconocida bloquea el arranque sin sobrescribir datos. No migra SQLite: esta rama usa JSON; conserve cualquier base SQLite histórica y trátela como una importación separada.

Los reportes anteriores no tienen clave privada; un gestor puede generar el primer comprobante desde el detalle. Las escrituras usan un archivo temporal en la misma carpeta, sincronización y reemplazo atómico. Un bloqueo exclusivo impide dos instancias Rust sobre el mismo archivo; el Node antiguo no respeta ese bloqueo, por eso debe detenerse. El JSON incluye adjuntos y puede crecer: esta entrega está diseñada para un equipo pequeño y una sola instancia. Los datos y respaldos se protegen con permisos 0600 en Unix. Monte almacenamiento durable, proteja el directorio y haga respaldos con el servicio detenido. La auditoría local no es un registro externo inmutable.

## Publicación

Sirva el binario detrás de HTTPS y configure `CRM_ORIGIN` con el dominio público exacto. No publique datos ni respaldos junto a los archivos estáticos. Solo active `CRM_HOST=0.0.0.0` con esa infraestructura preparada. No se confía en `X-Forwarded-For`; los límites locales son por conexión: diez intentos de reporte, veinte de acceso y 120 consultas privadas por diez minutos. Para un proxy público, añada límites por cliente en el proxy. Los contadores se reinician con el proceso. El tamaño máximo del cuerpo es 5 MiB; configure además tiempos de espera y límites de conexiones en el proxy.

## Verificar

```sh
cd crm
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

La interfaz avisa antes de descartar cambios de clasificación, conserva las propuestas guardadas al reabrir reportes, permite limpiar filtros y presenta errores de conexión o sesión con instrucciones para continuar. Incluye acceso directo al contenido con teclado, foco visible y navegación activa.
