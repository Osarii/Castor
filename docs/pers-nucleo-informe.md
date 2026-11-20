# Informe: Port del núcleo de trabajo persistente a Castor

**Rama:** `gravity/pers-nucleo`  
**Fecha:** 2026-11-20  
**Alcance:** Núcleo de trabajo persistente (`prototipo/fiber-rs` y `prototipo/src-tauri`)

---

## 1. Qué se hizo

Se portó la arquitectura de objetivos persistentes desde Weir (`amigo/feat-yubran`) a Castor Fiber en Rust nativo (`prototipo/fiber-rs`), prescindiendo de SQLite (`rusqlite` evitado) y sin agregar dependencias externas nuevas. Toda la solución se apoya en los tipos propios de Castor (`EjecutorMision` en `runner.rs`, `ManifiestoMision` y `validar_manifiesto` en `mission.rs`, `safe_git.rs`).

### Componentes implementados en el núcleo:

1. **Tipos de datos y validaciones de contrato (`prototipo/fiber-rs/src/objetivos.rs`):**
   - Estructuras: `Objetivo`, `Tarea`, `Politica`, `Modo` (`Supervisado`, `Semiautonomo`, `AutonomoControlado`), `EstadoObjetivo` (`pausado`, `en_curso`, `esperando_operador`, `verificado`, `cancelado`, `bloqueado`), `EstadoTarea` (`pendiente`, `esperando_aprobacion`, `en_curso`, `verificada`, `fallida`, `descartada`, `bloqueada`), `Variante`, `UsoIntento`, `Traspaso`, etc.
   - Validación estricta en `NuevoObjetivo::validar()`:
     - Grafo de dependencias acíclico mediante algoritmo de Kahn; ordenación topológica obligatoria.
     - Archivos de aceptación (`archivos_aceptacion`) estrictamente excluidos del alcance de escritura (`write_scope` y `authorized_files`).
     - Validación formal del manifiesto mediante `crate::mission::validar_manifiesto`.
     - Idempotencia por `solicitud_id`: reutilizar el mismo UUID con parámetros distintos es rechazado de inmediato.

2. **Almacén de objetivos persistentes (`prototipo/fiber-rs/src/objetivos_store.rs`):**
   - Definición del trait `ObjetivosStore`.
   - Implementación concreta `JsonObjetivosStore` con versión de esquema (`castor.objetivos/v1`).
   - Escritura atómica a disco (archivo temporal único + `sync_all` / fsync + renombrado atómico).
   - Protección contra corrupción: si el archivo `objetivos.json` existe pero no es un JSON válido o la versión no coincide, falla cerrado y **jamás se sobreescribe**.
   - Bloqueo exclusivo mediante archivo `.lock` (`create_new` + PID del proceso) con detección de procesos huérfanos.

3. **Concurrencia por proyecto (`prototipo/fiber-rs/src/misiones_activas.rs`):**
   - Estructura `MisionesActivas` con límite configurable (1 a 4 ejecuciones simultáneas).
   - Bloqueo exclusivo por repositorio de proyecto (`.castor-mision.lock`) y mutex en memoria. Dos tareas del mismo proyecto no corren a la vez; la segunda espera.

4. **Resultados y evidencia terminal (`prototipo/fiber-rs/src/objetivo_resultado.rs`):**
   - Guardado atómico en carpeta `objetivos-resultados/<run_id>.json`.
   - `leer_resultado()` con verificación rigurosa: coincide ID y manifiesto, estado terminal válido, terminación confirmada (`CLEAN` / `CONFIRMED`) en todos los recibos.
   - Para `VERIFIED`, exige auditoría con veredicto `PASS` y alcance limpio sin mutaciones fuera de `authorized_files`.

5. **Recuperación tras reinicio (`prototipo/fiber-rs/src/objetivo_reinicio.rs`):**
   - Detección de arranque con `identidad_arranque()` y `cambio_arranque()`.
   - Reconciliación: si la misión en curso tiene evidencia válida en `objetivos-resultados/`, se aplica una sola vez.
   - Si falta la evidencia o es incierta (como en un cierre forzado o corte de energía a mitad de un intento), la tarea se coloca en `EstadoTarea::Bloqueada` y **no se repite automáticamente**, requiriendo intervención humana explícita.

6. **Orquestación y bucle del trabajador (`prototipo/fiber-rs/src/autonomia.rs`):**
   - `comando()` despacha todas las acciones requeridas por el contrato.
   - `paso()` y `Trabajador` gestionan el ciclo continuo de despacho.
   - **Registro atómico del intento ANTES de despachar** al ejecutor (UUID de misión, incremento de intentos y persistencia en disco previo a la invocación).
   - Política de intentos: 3 por agente, 6 totales (el contador total nunca se reinicia), pausa por estancamiento ante 2 firmas de error idénticas consecutivas, y sustitución de variante en modo autónomo controlado.

7. **Integración con Tauri (`prototipo/src-tauri`):**
   - `prototipo/src-tauri/src/objetivos.rs`: comando Tauri `objetivos(app, accion, datos)` que resuelve la carpeta de datos y delega en `fiber_rs::autonomia::comando`.
   - Registrado en `prototipo/src-tauri/src/lib.rs` dentro de `generate_handler!`.

8. **Pruebas integrales (`prototipo/fiber-rs/tests/objetivos_persistentes.rs`):**
   - 10 pruebas integrales que verifican todos los requerimientos, incluyendo el caso de cierre forzado a mitad de un intento.

---

## 2. API pública para integración con los demás agentes

Los agentes que desarrollan horario, división, reversión, proveedores y validación de host pueden interactuar con las siguientes interfaces públicas:

### En `fiber_rs::objetivos`:
- **Modelos:** `Objetivo`, `Tarea`, `Politica`, `Modo`, `VentanaUtc`, `NuevoObjetivo`, `TareaInput`, `Variante`, `EstadoObjetivo`, `EstadoTarea`.
- **Métodos en `Objetivo`:** `o.estado()`, `o.lista(i)`, `o.vencio(ahora_secs)`, `o.en_horario(ahora_secs)`, `o.costo_intento(i)`, `o.permite_intento(i)`, `o.fallo(i, firma, bloqueo)`.
- **Utilidades temporales:** `tiempo_actual_rfc3339()`, `formatear_rfc3339(secs)`, `parsear_tiempo_rfc3339(s)`.

### En `fiber_rs::objetivos_store`:
- **Trait `ObjetivosStore`:**
  ```rust
  pub trait ObjetivosStore: Send + Sync {
      fn listar(&self) -> Result<Vec<Objetivo>, String>;
      fn obtener(&self, id: &str) -> Result<Objetivo, String>;
      fn crear(&mut self, objetivo: &Objetivo) -> Result<(), String>;
      fn cambiar(
          &mut self,
          id: &str,
          evento_tipo: &str,
          f: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>,
      ) -> Result<Objetivo, String>;
      fn eventos(&self, id: &str) -> Result<Value, String>;
      fn reporte(&self, id: &str) -> Result<Value, String>;
      fn guardar_plantilla(&mut self, nombre: &str, objetivo: &Objetivo) -> Result<Value, String>;
      fn listar_plantillas(&self) -> Result<Value, String>;
      fn obtener_plantilla(&self, id: &str) -> Result<NuevoObjetivo, String>;
  }
  ```
- **Implementación:** `JsonObjetivosStore::abrir(data_dir: &Path) -> Result<JsonObjetivosStore, String>`.

### En `fiber_rs::misiones_activas`:
- `MisionesActivas::nueva(limite: usize) -> Self`
- `misiones.disponible(proyecto: &str) -> bool`
- `misiones.reservar<'a>(proyecto: &str, raiz: &Path, id: &str) -> Result<ReservaMision<'a>, &'static str>`
- `misiones.cancelar(id: &str) -> bool`
- `misiones.cerrar(&self) -> bool`

### En `fiber_rs::objetivo_resultado`:
- `guardar_resultado(dir: &Path, ev: &EvidenciaCorrida) -> Result<(), String>`
- `leer_resultado(dir: &Path, id: &str, manifiesto: &ManifiestoMision) -> Result<Option<EvidenciaCorrida>, String>`

### En `fiber_rs::objetivo_reinicio`:
- `identidad_arranque() -> Option<String>`
- `cambio_arranque(reserva: Option<&str>, actual: Option<&str>) -> bool`
- `recuperar(store: &mut dyn ObjetivosStore, dir_resultados: &Path) -> Result<(), String>`

### En `fiber_rs::autonomia`:
- `comando(data: &Path, ejecutor: Arc<dyn EjecutorMision>, accion: &str, datos: Value) -> Result<Value, String>`
- `paso(store: &mut dyn ObjetivosStore, ejecutor: &dyn EjecutorMision, data_dir: &Path, misiones: &MisionesActivas) -> Result<(), String>`
- `iniciar(data_dir: PathBuf, ejecutor: Arc<dyn EjecutorMision>, concurrencia: usize) -> Result<Trabajador, String>`

### En Tauri:
- Comando invocable: `invoke('objetivos', { accion: string, datos: object })`
  Acciones soportadas: `listar`, `previsualizar`, `crear`, `eventos`, `reporte`, `continuar`, `pausar`, `cancelar`, `aprobar_tarea`, `descartar_tarea`, `revisar_recuperacion`, `confirmar_integracion`, `reordenar_plan`, `memoria`, `proponer_division`, `aplicar_division`, `comprobar_proveedores`, `comprobar_plan_host`, `registrar_validacion_host`.

---

## 3. Estado de validación

### Verificado:
- `cd prototipo/fiber-rs && cargo test --offline`: **100 pruebas en verde** (89 unitarias de `lib.rs`, 1 de `main.rs`, 10 de integración en `tests/objetivos_persistentes.rs`, 0 fallos).
- `cd prototipo/fiber-rs && cargo clippy --offline --all-targets -- -D warnings`: **0 advertencias, 0 errores**.
- `cd prototipo/src-tauri && cargo test --offline --lib`: **13 pruebas en verde**, 0 fallos.
- `cd prototipo/src-tauri && cargo clippy --offline --all-targets -- -D warnings`: **0 advertencias, 0 errores**.

### NO verificado:
- **Proveedores y modelos reales:** No se invocaron agentes reales (Claude Code, Codex, Antigravity) para no incurrir en costos ni consumir cuotas de API; todo fue validado mediante dobles de prueba controlados.
- **Entorno Windows nativo:** Si bien el código está diseñado de forma portable con fallbacks seguros en caso de no contar con utilidades Unix, las pruebas se ejecutaron en el entorno macOS de trabajo.
- **Frontend Svelte / UI:** No se modificaron componentes de la interfaz de usuario en esta tarea de núcleo.
