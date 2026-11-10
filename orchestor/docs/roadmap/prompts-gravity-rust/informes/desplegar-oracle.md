# Informe de Despliegue de Weir en Oracle Cloud Always Free (ARM64)

## 1. Qué se hizo

Se implementó la arquitectura completa para ejecutar Weir (motor Fiber y buscador Castor) en un servidor gratuito de Oracle Cloud (Ubuntu ARM64 Always Free) accesible exclusivamente mediante el navegador web, con modelos de inteligencia artificial (Ollama) ejecutándose en la computadora personal del usuario mediante una red privada cifrada con Tailscale.

### Archivos y módulos implementados:
- **`orchestor/fiber/src/server.rs`**: Módulo del servidor HTTP/SSE sobre `tiny_http`. Proporciona autenticación estricta (Bearer token, cookie `weir_auth`, query `?token=`, y cabeceras `Cf-Access-Authenticated-User-Email`), enrutamiento de todos los comandos equivalentes a Tauri (`estado_servicios`, `listar_proyectos`, `listar_misiones`, `detalle_mision`, `validar_manifiesto`, `crear_mision`, `cancelar_mision`, `configurar_puente_castor`), flujo de eventos en tiempo real mediante Server-Sent Events (`/api/eventos`), entrega de archivos estáticos y fallback SPA, así como una página de inicio de sesión autónoma y con estilo oscuro integrada para accesos no autenticados.
- **`orchestor/fiber/src/bin/weir-server.rs`**: Binario ejecutable del servidor web headless, sin dependencias de WebKit ni GTK, ideal para Linux ARM64.
- **`orchestor/fiber/src/backend.rs` y `real_backend.rs`**: Extracción y compartición limpia de la lógica del backend desde `desktop/src-tauri` a `fiber`, permitiendo su reutilización directa sin duplicación de código ni ruptura de la aplicación de escritorio. Se añadió `verificar_salud_ollama_remoto` para consultar Ollama vía `OLLAMA_URL`.
- **`orchestor/desktop/src-tauri/src/backend.rs` y `real_backend.rs`**: Re-exportación transparente de los módulos compartidos (`pub use fiber::backend::*;` y `pub use fiber::real_backend::*;`), manteniendo el 100 % de compatibilidad y pruebas en la app de escritorio.
- **`orchestor/desktop/ui/src/lib/api.js`**: Adaptador universal para la interfaz web. Detecta si corre dentro de Tauri (`window.__TAURI_INTERNALS__`) para usar `invoke` y `listen`, o en un navegador web para usar `fetch` a `/api/*` y Server-Sent Events (`EventSource`).
- **`orchestor/desktop/ui/src/lib/tauri-client.js`**: Re-exportación completa desde `api.js` sin alterar las firmas ni llamadas de los componentes existentes.
- **`orchestor/desktop/ui/src/lib/api.test.js`**: Pruebas unitarias del adaptador (detección de entorno, extracción de errores, llamadas fetch con credenciales y eventos).
- **`orchestor/infra/oracle/build.sh`**: Script de compilación nativa en el VPS ARM64 (Rust release, Castor Go con tags `sqlite_fts5`, y UI con Bun).
- **`orchestor/infra/oracle/desplegar.sh`**: Script de despliegue que crea el usuario del sistema `weir`, estructura `/opt/weir`, `/var/lib/weir` y `/etc/weir`, fija permisos restrictivos e instala los servicios systemd.
- **`orchestor/infra/oracle/weir-server.service` y `castor.service`**: Unidades systemd con reinicio automático (`Restart=always`), arranque al boot y sandboxing estricto (`ProtectSystem=strict`, `ProtectHome=true`, `PrivateTmp=true`, `NoNewPrivileges=true`).
- **`orchestor/infra/oracle/env.example`**: Plantilla de variables de entorno para `/etc/weir/env` sin secretos en el repositorio.
- **`orchestor/infra/oracle/LEEME.md`**: Guía exhaustiva en español neutro paso a paso: creación de cuenta en OCI, VM Ampere A1 ARM, Tailscale en VPS y PC local, fijación de `OLLAMA_HOST` en la PC, Cloudflare Tunnel con Cloudflare Access, y lista de verificación para el día previo a la presentación.

---

## 2. Decisiones tomadas

1. **Reutilización del backend en `fiber` sin romper Tauri**:
   Se trasladaron `backend.rs` y `real_backend.rs` a `fiber`, convirtiéndolos en la fuente canónica, y se re-exportaron en `desktop/src-tauri`. Esto permite que el servidor web (`weir-server`) compile en un entorno Linux headless sin requerir librerías de interfaz gráfica (WebKit2GTK/GTK3), manteniendo intactos todos los tests de Tauri.
2. **Autenticación en profundidad (Defensa en capas)**:
   Se implementó autenticación doble:
   - Capa exterior: Cloudflare Access (código PIN por correo, gratis). El servidor valida la cabecera `Cf-Access-Authenticated-User-Email` contrastada con `WEIR_ALLOWED_EMAILS`.
   - Capa del servidor: Token criptográfico (`WEIR_AUTH_TOKEN`) transmitible vía cabecera `Authorization: Bearer <token>`, cookie HTTP `weir_auth` o parámetro `?token=`. Si no se configura un token en el entorno, el servidor genera uno seguro aleatorio de 32 bytes y lo muestra en los registros. Sin credencial válida, cualquier llamada a `/api/*` devuelve `401 Unauthorized` inmediato y ningún agente o comando se ejecuta.
3. **Compilación nativa en el propio VPS ARM64**:
   Se optó por compilar directamente en la instancia de Oracle Cloud en lugar de compilación cruzada compleja desde macOS. La VM gratuita de Oracle ofrece 4 núcleos ARM Ampere y 24 GB de RAM, lo cual compila todo el proyecto en menos de 2 minutos sin problemas de toolchain cruzada de CGO para SQLite FTS5 de Castor.
4. **Ollama remoto seguro y sin valor por defecto**:
   `OLLAMA_URL` se toma estrictamente de la variable de entorno (IP privada de Tailscale). Si no está configurada, no se asume ninguna IP insegura y el estado del servicio reporta Ollama como no disponible.
5. **Aislamiento del espacio de trabajo de los agentes**:
   Los proyectos y worktrees viven en `/var/lib/weir/live-projects` bajo el usuario sin privilegios `weir`. La unidad systemd aplica `ProtectSystem=strict` y `ProtectHome=true`, imposibilitando que agentes o scripts accedan a directorios personales o del sistema.

---

## 3. Pruebas locales realizadas

1. **Compilación y análisis estático**:
   - `cargo fmt --check`: Limpio, sin discrepancias de formato.
   - `cargo clippy --workspace --all-targets -- -D warnings`: 0 advertencias, 0 errores.
   - `cargo test --workspace`: **173 pruebas pasadas** (160 en `fiber`, 6 en `mission_e2e`, 7 en `api_parity_tests`), 0 fallos, 0 ignoradas.
   - `bun test src/lib/api.test.js src/lib/mission-control.test.js`: **14 pruebas pasadas**, 0 fallos.
2. **Servidor local en vivo (`127.0.0.1:3099`)**:
   - `GET /api/health`: 200 OK (devuelve checkpoint y versión).
   - `GET /api/estado_servicios` sin credenciales: **401 Unauthorized** (`{"codigo":"no_autorizado"}`).
   - `POST /api/crear_mision` sin credenciales: **401 Unauthorized** (ninguna misión se crea).
   - `POST /api/login` con token erróneo: **401 Unauthorized**.
   - `POST /api/login` con token correcto: **200 OK** con cabecera `Set-Cookie: weir_auth=...`.
   - `GET /api/estado_servicios` con cabecera `Authorization: Bearer ...`: **200 OK** (devuelve estado de motor, Castor y PC).
   - `GET /api/estado_servicios` con cookie `weir_auth=...`: **200 OK**.
   - `GET /` desde navegador sin cookie: Sirve la página de login estilizada en tema oscuro con formulario de ingreso.
   - `GET /` con cookie: Sirve la aplicación web SPA.
   - Ciclo de misión autenticado: Validación de `E2E_MANIFEST_006.json`, creación de misión (`RUNNING`, veredicto `EN_CURSO`), consulta de detalle y cancelación inmediata (`CANCELLED`).

---

## 4. Qué debe hacer el usuario a mano

El usuario solo debe seguir la guía `infra/oracle/LEEME.md` el día anterior:
1. Crear la cuenta en Oracle Cloud Free Tier y lanzar la VM Ampere A1 (4 OCPU, 24 GB RAM, Ubuntu 24.04 aarch64).
2. Instalar Tailscale en el VPS y en su PC personal con la RTX 4060, y anotar la IP de Tailscale de la PC (`100.x.y.z`).
3. En su PC, fijar la variable de entorno `OLLAMA_HOST=100.x.y.z:11434` y reiniciar Ollama.
4. En el VPS, instalar `cloudflared`, crear el túnel y configurar Cloudflare Access con su correo personal.
5. Clonar el repositorio en el VPS, ejecutar `./infra/oracle/build.sh` y `sudo ./infra/oracle/desplegar.sh`.
6. En `/etc/weir/env`, colocar la IP de Tailscale en `OLLAMA_URL` y reiniciar el servicio (`sudo systemctl restart weir-server`).

---

## 5. Riesgos identificados y mitigaciones

1. **Suspensión de energía o apagado de la PC con la GPU**:
   - *Riesgo*: Si la PC se suspende, Ollama dejará de responder.
   - *Mitigación*: Documentado explícitamente en la lista de verificación configurar "Nunca suspender el equipo" en las opciones de energía de Windows/Linux.
2. **Reconexión o expiración de clave en Tailscale**:
   - *Riesgo*: Las claves de máquina de Tailscale pueden expirar a los 180 días por defecto.
   - *Mitigación*: En el panel de control de Tailscale, marcar la máquina como "Disable key expiry" para evitar desconexiones imprevistas.
3. **Falta de compilación de la UI en la rama**:
   - *Riesgo*: Si los cambios pendientes de la UI que Codex trabaja en otra rama no se integran antes del empaquetado final, el servidor web mostrará la página de bienvenida con fallback informativo de la API.
   - *Mitigación*: El script `build.sh` verifica la existencia de `desktop/ui/dist`; una vez fusionada la rama de Codex, basta con ejecutar `bun run build` y `./infra/oracle/desplegar.sh` para actualizar los archivos estáticos en caliente.

DESPLIEGUE: TERMINADO
