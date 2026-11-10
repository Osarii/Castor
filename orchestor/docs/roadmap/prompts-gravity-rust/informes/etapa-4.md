# Informe Etapa 4 — App Tauri 2 + Svelte 5 (Mission Control sin Node)

## 1. Qué quedó hecho

- **Eliminación de Node en la app (`desktop/src-tauri/`):** se borró `src/processes.rs` y su invocación en `src/main.rs`. La app ya no lanza Node ni gestiona el ciclo de vida de Castor.
- **Backend en Rust (`desktop/src-tauri/src/backend.rs` y `src/lib.rs`):**
  - Trait `FiberBackend` e implementación `MockFiberBackend` en memoria con errores tipados (`BackendError` con `thiserror`, sin `unwrap()` en producción).
  - Datos de prueba realistas basados en `evidence-mvp-real/` y sección 8 (2 proyectos y 5 misiones cubriendo `VERIFIED` ciclo único, `VERIFIED` con reparación y consulta a Castor, `FAILED` por `AssertionError` donde Castor no se consulta, `BLOCKED` por violación de alcance y `RUNNING` en curso).
  - Consulta real `GET /health` a Castor (`http://127.0.0.1:8080/health`, timeout 750 ms) que clasifica Castor (`ok`, `degradado`, `caido`) y la PC (Ollama `11434` y reranker `11435`).
  - Validador de manifiesto S0 (`validar_manifiesto_s0`) con cálculo de presupuesto de invocaciones y hashes SHA-256.
- **Comandos Tauri registrados (`invoke`):** `estado_servicios`, `listar_proyectos`, `listar_misiones`, `detalle_mision`, `validar_manifiesto`, `crear_mision`, `cancelar_mision`, `configurar_puente_castor`.
- **Firma del trait `FiberBackend` (para la etapa 5):**
  ```rust
  pub trait FiberBackend: Send + Sync {
      fn estado_servicios(&self) -> Result<EstadoServicios, BackendError>;
      fn listar_proyectos(&self) -> Result<Vec<ResumenProyecto>, BackendError>;
      fn listar_misiones(&self, proyecto_id: Option<&str>) -> Result<Vec<ResumenMision>, BackendError>;
      fn detalle_mision(&self, mision_id: &str) -> Result<DetalleMision, BackendError>;
      fn validar_manifiesto(&self, manifiesto_json: &str) -> Result<ResultadoValidacionManifiesto, BackendError>;
      fn crear_mision(&self, manifiesto_json: &str) -> Result<DetalleMision, BackendError>;
      fn cancelar_mision(&self, mision_id: &str) -> Result<DetalleMision, BackendError>;
      fn configurar_puente_castor(&self, activo: bool) -> Result<EstadoServicios, BackendError>;
  }
  ```
- **Interfaz Svelte 5 + Vite con Bun (`desktop/ui/`):**
  - `src/App.svelte`, `src/app.css`, `src/lib/mission-control.js`, `src/lib/tauri-client.js`, `bun.lock`.
  - 4 pantallas en español con temas claro/oscuro por variables CSS (`1000×700`, WebKit): *Inicio y estado*, *Proyectos y misiones*, *Detalle de misión* (veredicto con motivo, asignaciones S0, ciclos, puente Castor, recibos con tokens y línea de tiempo) y *Nueva misión (S0)*, con estados vacíos, de carga y de error.
- **Seguridad Tauri y documentación:** CSP estricta en `tauri.conf.json`, capacidades mínimas en `capabilities/default.json` (`core:default`, sin `shell` ni `fs`), y `desktop/README.md` actualizado.

## 2. Pruebas y empaquetado

- **Rust (`cd orchestor/desktop/src-tauri && cargo test` y `cargo clippy --all-targets`):** 7 pasan, 0 fallan, 0 advertencias.
  ```text
  running 7 tests
  test backend::tests::backend_lista_proyectos_y_misiones_con_todos_los_estados ... ok
  test backend::tests::valida_manifiesto_s0_correcto ... ok
  test backend::tests::rechaza_manifiesto_con_comodines_o_solapamiento_o_presupuesto_invalido ... ok
  test backend::tests::backend_detalle_creacion_y_cancelacion_de_mision ... ok
  test backend::tests::errores_tipados_y_configuracion_puente_castor ... ok
  test backend::tests::salud_castor_ok_degradado_y_caido ... ok
  test backend::tests::valida_manifiestos_reales_de_evidence_mvp_real ... ok
  test result: ok. 7 passed; 0 failed; 0 ignored
  ```
- **Interfaz con Bun (`cd orchestor/desktop/ui && ~/.bun/bin/bun test && ~/.bun/bin/bun run build`):** 9 pasan, 0 fallan (51 `expect()`). `dist/` generado en 768 ms (`index.html` 0.41 kB, CSS 8.30 kB, JS 91.51 kB).
- **Build de Tauri (`cd orchestor/desktop/src-tauri && cargo tauri build --debug`):**
  - Binario debug `target/debug/weir-desktop`: **28 MB**.
  - Paquete `target/debug/bundle/macos/Weir.app`: **27.99 MiB (28 MB)**.

## 3. Qué falta o quedó a medias

- Nada de la etapa 4 quedó pendiente. La conexión del trait `FiberBackend` con la crate real `orchestor/fiber/` corresponde a la etapa 5.

## 4. Decisiones que tomé

- **Parámetros de una sola palabra en comandos Tauri (`id`, `proyecto`, `manifiesto`, `activo`):** evita discrepancias entre `camelCase` y `snake_case` en el puente IPC de Tauri 2.
- **Comandos adicionales listos para la etapa 5:** incluí `cancelar_mision` (garantizando que una misión cancelada pase a `CANCELLED` y nunca a `VERIFIED`) y `configurar_puente_castor` (apagado por defecto) en `FiberBackend`.
- **Cliente HTTP ligero sobre `std::net::TcpStream` para `/health` de Castor:** evita dependencias pesadas en el contenedor de escritorio y respeta el timeout corto de 750 ms.

## 5. Commits hechos

- `893982c` — `feat(desktop-tauri): etapa 4 - backend de prueba con FiberBackend, validación S0 y salud de Castor`
- `49ade95` — `feat(desktop-ui): etapa 4 - interfaz Svelte 5 de Mission Control compilada con Bun sin Node`
