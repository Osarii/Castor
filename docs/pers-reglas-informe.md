# Informe: Reglas de objetivos persistentes en Castor

**Rama:** `gravity/pers-reglas`  
**Fecha:** 2026-11-20  
**Alcance:** Reglas puras del motor persistente (`prototipo/fiber-rs/src/{objetivo_horario,objetivo_division,objetivo_validacion}.rs`)

---

## 1. Qué se hizo

Se implementaron en Rust nativo las reglas puras del trabajo persistente para Castor Fiber, portando y adaptando la lógica original de Weir (`amigo/feat-yubran`) a los tipos propios de `prototipo/fiber-rs` (`ManifiestoMision`, `invocation_budget`, `sha256_hex`). Los tres módulos son lógica pura desacoplada, sin dependencias circulares ni SQLite (`rusqlite` evitado), con validaciones cerradas y pruebas unitarias exhaustivas integradas en cada archivo.

### Módulos desarrollados:

1. **Horarios y ventanas UTC (`prototipo/fiber-rs/src/objetivo_horario.rs`):**
   - Estructura `VentanaUtc` con días ISO 8601 (1 = Lunes .. 7 = Domingo; lista vacía representa todos los días), `inicio` (0..=1439) y `fin` (0..=1440) en minutos del día UTC.
   - Manejo completo de intervalos dentro del mismo día e intervalos que cruzan la medianoche UTC (`inicio > fin`). En un intervalo que cruza medianoche, el tramo posterior al inicio pertenece al día de partida y el tramo anterior al fin pertenece al día previo.
   - Validación estricta (`validar()`): descarta duraciones nulas (`inicio == fin`), límites mayores al día, duplicados y días fuera del rango 1..=7.
   - Función `puede_iniciar(ahora_utc_epoch_s, ventanas)`: si la lista está vacía permite el inicio inmediato; si contiene ventanas, exige que al menos una ventana válida esté abierta.
   - Control de vencimiento absoluto opcional: `esta_vencido` y `puede_iniciar_con_vencimiento`.
   - Proyección `proxima_ventana(ahora_utc_epoch_s, ventanas)` y `proxima_ventana_con_vencimiento`: si ya está abierta o no hay restricciones devuelve el instante actual; si está cerrada, proyecta a lo largo del ciclo semanal (horizonte de 8 días) el timestamp UNIX exacto en segundos donde iniciará la próxima ventana. Si el vencimiento ocurre antes, devuelve `None`.

2. **División por alcance de archivos (`prototipo/fiber-rs/src/objetivo_division.rs`):**
   - Extracción de archivos autorizados y ámbitos de escritura desde `ManifiestoMision` (`extraer_rutas_escritura`), unificando y ordenando léxicamente con `BTreeSet`.
   - Partición determinista (`particionar_rutas`) de 2 a 8 grupos con reparto balanceado de excedentes. Falla si hay menos archivos que grupos solicitados.
   - Propuesta de división (`proponer_division`): genera de 2 a 8 etapas. Las primeras `G - 1` partes se configuran como subtareas estrictamente consecutivas (`etapa[i].depende_de = vec![etapa[i-1].id]`). La última parte queda reservada para el cierre.
   - Tarea de cierre con alcance completo: conserva el objetivo original, sus criterios de aceptación y todos los archivos autorizados originales para verificación integral.
   - Presupuesto de invocaciones adicionales (`calcular_presupuesto_adicional`): computado formalmente a través de `crate::mission::invocation_budget` sobre los implementadores asignados.
   - Huella SHA-256 (`calcular_huella_propuesta`): calculada canónicamente sobre la revisión del plan, el identificador de la tarea y las subtareas generadas.
   - Aplicación estricta (`aplicar_division`): exige que la revisión vigente del plan coincida con la propuesta y que la huella proporcionada coincida exactamente con la calculada internamente. Al aplicar, vincula la tarea de cierre a la última subtarea consecutiva e incrementa la revisión del plan.

3. **Validación del host (`prototipo/fiber-rs/src/objetivo_validacion.rs`):**
   - Enumeración `Comprobacion` con las cuatro observaciones operativas obligatorias: `continuidad`, `recuperacion`, `sustitucion` y `paralelismo` (serialización y deserialización `snake_case`).
   - Entrada del operador `ObservacionInput` con validación estricta de notas:
     - Longitud entre 1 y 1000 caracteres Unicode.
     - Prohibición explícita de caracteres de control (`char::is_control`), impidiendo inyecciones o caracteres no imprimibles.
   - Estructura `ObservacionHost` que sella la observación con fecha UTC formateada en RFC3339.
   - Estructura `RegistroValidacionHost` con límite máximo de 100 entradas, consulta de observaciones aprobadas más recientes (`comprobaciones_aprobadas`), verificación de que las cuatro comprobaciones estén en verde (`todas_aprobadas`) y reporte de comprobaciones pendientes (`faltantes`).

---

## 2. API pública para integración

Los demás módulos (como `autonomia.rs`, el comando Tauri o los coordinadores) pueden interactuar con estas APIs públicas:

### En `fiber_rs::objetivo_horario`:
- `VentanaUtc { dias: Vec<u8>, inicio: u16, fin: u16 }`
  - `VentanaUtc::nueva(dias: Vec<u8>, inicio: u16, fin: u16) -> Self`
  - `v.validar() -> bool`
  - `v.cruza_medianoche() -> bool`
  - `v.abierta_en(timestamp_secs: u64) -> bool`
- `puede_iniciar(ahora_utc_epoch_s: u64, ventanas: &[VentanaUtc]) -> bool`
- `esta_vencido(ahora_utc_epoch_s: u64, vence_en: Option<u64>) -> bool`
- `puede_iniciar_con_vencimiento(ahora_utc_epoch_s: u64, ventanas: &[VentanaUtc], vence_en: Option<u64>) -> bool`
- `proxima_ventana(ahora_utc_epoch_s: u64, ventanas: &[VentanaUtc]) -> Option<u64>`
- `proxima_ventana_con_vencimiento(ahora_utc_epoch_s: u64, ventanas: &[VentanaUtc], vence_en: Option<u64>) -> Option<u64>`

### En `fiber_rs::objetivo_division`:
- `SubtareaPropuesta { id: String, archivos: Vec<String>, depende_de: Vec<String>, objetivo: String }`
- `PropuestaDivision { revision_plan: u32, tarea_id: String, subtareas: Vec<SubtareaPropuesta>, archivos_para_el_cierre: Vec<String>, invocaciones_minimas_adicionales: u64, huella: String }`
- `CierreDivision { tarea_id: String, depende_de: Vec<String>, alcance_completo: Vec<String>, motivo: String }`
- `ResultadoAplicacionDivision { nueva_revision_plan: u32, subtareas_creadas: Vec<SubtareaPropuesta>, cierre: CierreDivision }`
- `extraer_rutas_escritura(manifiesto: &ManifiestoMision) -> Vec<String>`
- `particionar_rutas(rutas: &[String], grupos: usize) -> Result<Vec<Vec<String>>, String>`
- `calcular_presupuesto_adicional(num_subtareas: usize, implementadores: &[&str], max_repairs: u32) -> u64`
- `calcular_huella_propuesta(revision: u32, tarea_id: &str, subtareas: &[SubtareaPropuesta]) -> String`
- `verificar_huella_propuesta(propuesta: &PropuestaDivision) -> bool`
- `proponer_division(revision_plan: u32, tarea_id: &str, manifiesto: &ManifiestoMision, dependencias_previas: &[String], grupos: usize) -> Result<PropuestaDivision, String>`
- `aplicar_division(revision_vigente: u32, propuesta: &PropuestaDivision, huella_proporcionada: &str, alcance_completo_original: &[String]) -> Result<ResultadoAplicacionDivision, String>`

### En `fiber_rs::objetivo_validacion`:
- `enum Comprobacion { Continuidad, Recuperacion, Sustitucion, Paralelismo }`
  - `Comprobacion::TODAS: [Comprobacion; 4]`
  - `c.as_str() -> &'static str`
  - `Comprobacion::parse(s: &str) -> Option<Comprobacion>`
- `ObservacionInput { comprobacion: Comprobacion, aprobada: bool, notas: String }`
  - `ObservacionInput::nueva(comprobacion, aprobada, notas) -> Self`
  - `input.validar() -> Result<(), String>`
  - `input.registrar() -> Result<ObservacionHost, String>`
  - `input.registrar_con_fecha(fecha: String) -> Result<ObservacionHost, String>`
- `ObservacionHost { entrada: ObservacionInput, fecha: String }`
- `RegistroValidacionHost { observaciones: Vec<ObservacionHost> }`
  - `reg.agregar(obs: ObservacionHost) -> Result<(), String>`
  - `reg.comprobaciones_aprobadas() -> HashSet<Comprobacion>`
  - `reg.todas_aprobadas() -> bool`
  - `reg.faltantes() -> Vec<Comprobacion>`

---

## 3. Estado de validación

### Verificado:
- **Pruebas unitarias y de integración (`cargo test --offline`):**
  - **116 pruebas en verde**, 0 fallos, 0 errores:
    - `src/lib.rs`: 105 pruebas unitarias (incluyendo 16 nuevas pruebas de horario, división y validación).
    - `src/main.rs`: 1 prueba unitaria.
    - `tests/objetivos_persistentes.rs`: 10 pruebas de integración.
- **Auditoría estricta de Clippy (`cargo clippy --offline --all-targets -- -D warnings`):**
  - **0 advertencias, 0 errores**, compilación limpia en todos los targets.
- **Git status limpio en archivos externos:**
  - Solo modificados los 3 archivos del alcance (`prototipo/fiber-rs/src/{objetivo_horario,objetivo_division,objetivo_validacion}.rs`). No se modificaron `lib.rs`, `autonomia.rs`, `.gitignore`, `bun.lock`, ni configuración de empaquetado.

### NO verificado:
- **Agentes reales o llamadas a APIs comerciales:** No se lanzaron misiones contra Claude Code, Codex o Antigravity para no consumir cuotas ni costos de API (todo fue validado mediante estructuras y dobles de prueba puros).
- **Entorno Windows nativo:** Validado en macOS; el código implementado es completamente portable y libre de llamadas dependientes del sistema operativo.
- **Interfaz Svelte / Tauri:** El alcance de esta tarea comprende exclusivamente las reglas puras del motor Rust.
