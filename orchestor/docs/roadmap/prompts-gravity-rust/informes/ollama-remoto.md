# Ollama remoto configurable vía Tailscale en Weir.app

## 1. Arranque de Castor y origen de la URL de Ollama

- **Naturaleza del servicio Castor:** Castor es un servicio independiente implementado en Go (`cmd/servidor`), compilado como binario nativo (`castor-servidor`). **No es lanzado ni administrado como un subproceso por Fiber ni por Weir.app** en ejecución regular de escritorio; opera como un demonio desacoplado (gestionado por `systemd` en Linux vía `infra/oracle/castor.service` o ejecutado de forma manual en desarrollo).
- **Origen de la URL de Ollama en Castor:** Castor lee su URL de Ollama exclusivamente a través de la variable de entorno `CASTOR_OLLAMA` (documentada en `infra/oracle/env.example` y configurada en `/etc/weir/env`). Castor utiliza esta dirección para generar embeddings vectoriales mediante el modelo configurado (`bge-m3`).
- **Comunicación Fiber → Castor:** Fiber interactúa con Castor estrictamente por HTTP en `http://127.0.0.1:8080` (`DEFAULT_CASTOR_URL` / `CASTOR_URL`), invocando endpoints como `GET /health` y `POST /search` (puente opcional para sugerencias de reparación).
- **Inspección de salud en `consultar_salud_castor`:** Fiber ejecuta una petición `GET /health` con un tiempo de espera estricto y corto (750 ms). En su respuesta JSON, Castor devuelve su propio estado y un informe del estado de la PC remota (`pc.ollama` y `pc.reranker`).
- **Comprobación directa en `real_backend.rs`:** Cuando Castor no se encuentra en ejecución o no reporta conectividad con Ollama, `RealFiberBackend::estado_servicios` consulta directamente la URL remota mediante `verificar_salud_ollama_remoto(&url, timeout)` consultando `GET /api/version`.

---

## 2. Archivo de configuración de usuario y precedencia

Se implementó el módulo `fiber::config` (`orchestor/fiber/src/config.rs`) para persistir y resolver la configuración del usuario de forma segura y portable:

- **Ubicación del archivo:**
  1. Si `WEIR_CONFIG_PATH` está definida, se utiliza esa ruta explícita (útil en pruebas y entornos controlados).
  2. Si existe `~/.config/weir/config.json`, se lee de ahí.
  3. Si existe `<data_dir>/config.json` (por ejemplo en `~/Library/Application Support/Weir/config.json`), se utiliza.
  4. Si no existe ninguno, se prefiere `~/.config/weir/config.json` (o `<data_dir>/config.json` si no hay `HOME`).
- **Formato del archivo:** JSON con esquema extensible `WeirConfig`:
  ```json
  {
    "ollama_url": "http://100.x.y.z:11434"
  }
  ```
  Los campos desconocidos se preservan mediante `#[serde(flatten)]` para evitar pérdidas ante futuras extensiones.
- **Precedencia estricta:**
  1. **Variable de entorno:** `OLLAMA_URL` (o `CASTOR_OLLAMA`). Si está definida y es válida, toma prioridad absoluta (`origen: "entorno"`).
  2. **Archivo de configuración:** `config.json` (`origen: "archivo"`).
  3. **Valor por defecto:** `None` / sin configurar (`origen: "por_defecto"`).
- **Validación rigurosa de URLs:**
  - Solo esquemas `http://` y `https://`.
  - Prohibición explícita de credenciales (usuario o contraseña incrustados, como `http://user:pass@host`).
  - Validación de presencia de host válido y normalización sin diagonales finales redundantes.
  - Permisos restrictivos `0600` en sistemas Unix al crear o actualizar el archivo.

---

## 3. Interfaz de usuario (Svelte 5) y comandos API

En la sección **Avanzado** (pestaña **Servicios**):
- Se añadió la tarjeta **Servidor de modelos (Ollama)** con:
  - Campo de texto monoespaciado para la URL del servidor (`http://100.x.y.z:11434`).
  - Botón **Probar conexión**: invoca `probar_conexion_ollama` con tiempo de espera corto (3 s), mostrando de forma reactiva la insignia **Disponible** con la latencia en milisegundos y la versión del motor, o **No disponible** con un mensaje de error claro en español neutro.
  - Botón **Guardar**: valida la URL, la almacena en `~/.config/weir/config.json`, actualiza la insignia de origen y recarga de inmediato el estado de los servicios.
  - Alerta informativa cuando la variable de entorno `OLLAMA_URL` está activa en el sistema, explicando que tiene prioridad sobre el archivo guardado.
- **Nuevos comandos Tauri e IPC Web:**
  - `obtener_configuracion`: devuelve la URL activa, su origen (`"entorno"`, `"archivo"`, `"por_defecto"`) y la ruta del archivo.
  - `guardar_configuracion_ollama`: valida y guarda la URL en disco.
  - `probar_conexion_ollama`: ejecuta un sondeo HTTP no bloqueante a `/api/version` sin alterar la configuración guardada.
- **Rendimiento de interfaz:**
  - El módulo Avanzado se carga de forma diferida (lazy load).
  - El tamaño de entrada de la aplicación se mantiene en **49,74 KB gzip** (límite exigido: < 150 KB).

---

## 4. Estado de servicios (`estado_servicios`)

- `RealFiberBackend::estado_servicios` resuelve la URL de Ollama aplicando la precedencia.
- Si Ollama no está disponible mediante Castor o la URL difiere de la local, Fiber consulta directamente la instancia remota vía `verificar_salud_ollama_remoto` con tiempo de espera de conexión (`connect_timeout`) y lectura de 750 ms, asegurando que si la PC remota de casa está apagada, suspendida o Tailscale está inaccesible, la interfaz responda instantáneamente sin colgarse.

---

## 5. Guía de Tailscale

Se redactó la guía completa en español neutro en `orchestor/infra/tailscale/LEEME.md`, detallando:
- Instalación de Tailscale en Mac y PC (Windows / Linux).
- Configuración de `OLLAMA_HOST=0.0.0.0:11434` en la PC de casa.
- Reglas de cortafuegos en Windows/Linux para el puerto 11434 en la interfaz Tailscale.
- Verificación con `curl http://100.x.y.z:11434/api/version`.
- Configuración desde Weir.app y diagnóstico ante errores comunes (*Connection refused*, *Timeout*, caducidad de clave de nodo).

---

## 6. Decisiones autónomas

- Al no estar presente el usuario, se implementó la resolución con preferencia a `~/.config/weir/config.json` y fallback a `<data_dir>/config.json`. Esto permite que una app abierta desde Finder lea y escriba en la ruta estándar de configuración de usuario del sistema operativo sin depender de variables de entorno de terminal.
- En la prueba de conexión (`probar_conexion_ollama`), se utilizó un cliente HTTP con `connect_timeout` de 3 segundos para tolerar conexiones iniciales a través de la malla de Tailscale sin bloquear indefinidamente la interfaz en caso de caída de la PC.
- Se incorporó soporte para que `MockFiberBackend` permita ejecutar las pruebas unitarias y de paridad API en memoria sin depender de servidores reales ni de la red.

---

## 7. Verificación

- `cargo fmt --check`: correcto.
- `cargo clippy --workspace --all-targets -- -D warnings`: correcto, 0 advertencias.
- `cargo test --workspace`: 181 pruebas aprobadas (167 en `fiber`, 6 en `mission_e2e`, 8 en `api_parity_tests`).
- `bun test`: 27 pruebas aprobadas en 4 suites.
- `bun run build`: correcto; entrada JS en **49,74 KB gzip** (chunk principal `dist/assets/index-PVrjyE37.js`), `MissionControl` en 18,78 KB gzip diferido.
- `cargo tauri build --bundles app`: empaquetado exitoso; `Weir.app` de 14,07 MiB generado en `target/release/bundle/macos/Weir.app`.
- Medición de memoria en reposo con `footprint`:
  - Proceso principal (`weir-desktop`): **47 MB**.
  - Proceso WebContent (`com.apple.WebKit.WebContent`): **20 MB**.
  - Total memoria en reposo: **67 MB** (meta < 80 MB cumplida).

---

OLLAMA REMOTO: TERMINADO
