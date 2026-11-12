# Informe: Conectar Weir al LiveRunner de Rust

Fecha: 11 de noviembre de 2026  
Rama de trabajo: `gravity/weir-liverunner`  
Entorno: macOS x86_64 (MacPorts, sin Homebrew)

---

## 1. Resumen de Cambios

Se completó la conexión del backend de Weir (`RealFiberBackend` en `orchestor/fiber/src/real_backend.rs`) con el ejecutor real en Rust (`LiveRunner` en `orchestor/fiber/src/live_runner.rs`), eliminando las simulaciones en el modo real y preservando la arquitectura liviana en Rust sin dependencias de Node para el motor.

### Cambios Principales:
1. **Modo Real bajo `WEIR_EJECUTOR=real`:**
   - En `RealFiberBackend`, se incorporó la detección de la variable de entorno `WEIR_EJECUTOR=real` (desactivada por defecto para preservar intacto el comportamiento simulado preexistente).
   - `crear_mision` valida el manifiesto utilizando `validar_manifiesto_s0`, construye la estructura `StartRunInput` y despacha la ejecución real mediante una instancia compartida de `LiveRunner`. No se ejecutan hilos de simulación ni esperas temporales ficticias en este modo.
   - Se añadió un mecanismo de configuración interna (`forzar_modo_real`) para pruebas concurrentes en un mismo proceso sin interferencia de variables de entorno globales.

2. **Transmisión de Eventos en Tiempo Real (`RunEvent` a `EventoMision`):**
   - Se implementó la función de traducción `run_event_to_evento_mision`, que mapea los eventos internos del `LiveRunner` (`mission_started`, `provider_started`, `candidate_created`, `tests_completed`, `audit_completed`, `castor_consulted`, `run_finished`) a eventos `EventoMision` consumibles por la interfaz Tauri y Svelte.
   - Se configuró el sumidero de eventos en `LiveRunner` (`set_event_listener`), actualizando en tiempo real la memoria de misiones activas (`active_runs`) y emitiendo los eventos a la interfaz de usuario.
   - Se implementó `detalle_from_run_evidence` para transformar la evidencia viva y final (`RunEvidence`) en `DetalleMision`, exponiendo ciclos, recibos, violaciones de alcance, archivos modificados y estado de verificación.

3. **Cancelación Segura y Regla No Negociable:**
   - `cancelar_mision` invoca `LiveRunner::cancel` e interrumpe cualquier proceso en curso.
   - Se mantiene de forma estricta la regla: una corrida cancelada o interrumpida nunca queda `VERIFIED` (`verificado = false`, `estado = "CANCELLED"`, `veredicto = "CANCELLED"`).
   - Se persisten los datos actualizados de cancelación en el directorio de evidencia.

4. **Integración con `listar_misiones` y `detalle_mision`:**
   - Ambos métodos integran las corridas gestionadas en memoria por `LiveRunner` junto con las corridas activas y los archivos de evidencia en disco.

5. **Puente de Castor (`BackendCastorBridge`):**
   - Se enlazó la URL de Castor configurada por el usuario en Weir → Avanzado (`castor_url`, por defecto `http://100.69.82.115:8080`) al `HttpCastorBridge` de `castor.rs`.
   - Se respeta la bandera de activación de `configurar_puente_castor`.
   - Cuando se consulta a Castor tras un fallo de pruebas, la respuesta se refleja en `DetalleMision.castor` con sus consultas y casos, o con el motivo `sin_coincidencia` si no se obtuvieron resultados por encima del umbral.
   - Se mantuvo la regla de arquitectura: los agentes implementadores y auditores no poseen herramientas MCP directas hacia Castor.

6. **Repositorio Desechable de Pruebas en Rust (`create_tickets_project`):**
   - En `live_projects.rs`, se agregó el método `create_tickets_project`, el cual genera en Rust puro (sin invocar Node) una aplicación de gestión de tickets y citas con estructura completa: `src/tickets.js`, `src/citas.js`, `tests/tickets.test.js`, `package.json` (`"scripts": {"test": "node --test"}`), `.orchestor-disposable`, `.gitignore` y commit inicial limpio con SHA de 40 dígitos hexadecimales.

---

## 2. Modelos Verificados y Configuración de Proveedores

Los modelos y parámetros de esfuerzo configurados en `ProviderModelConfig` fueron comprobados:
- **Claude Auditor:** `ORCHESTOR_CLAUDE_AUDITOR_MODEL=claude-sonnet-5-5`, esfuerzo: `ORCHESTOR_CLAUDE_AUDITOR_EFFORT=low`.
- **Codex Implementador:** `ORCHESTOR_CODEX_MODEL=gpt-5.6-terra`, esfuerzo de razonamiento: `ORCHESTOR_CODEX_EFFORT=low` (comprobado en `~/.codex/models_cache.json`).
- **Antigravity (Gemini):** `ORCHESTOR_AGY_MODEL=gemini-3.8-flash-high` (comprobado en el catálogo de `agy models`).

En `providers.rs`, se confirmó que los argumentos se transfieren adecuadamente a cada CLI:
- Claude: `--model <modelo>` y `--effort <esfuerzo>`.
- Codex: `--model <modelo>` y `-c model_reasoning_effort="<esfuerzo>"`.
- Antigravity: `--model <modelo>` en modo `stream-json`.

---

## 3. Comando Exacto para Iniciar Weir en Desarrollo

Para ejecutar Weir en modo desarrollo con el `LiveRunner` real de Rust y los modelos verificados:

```bash
WEIR_EJECUTOR=real \
ORCHESTOR_CLAUDE_AUDITOR_MODEL=claude-sonnet-5-5 \
ORCHESTOR_CLAUDE_AUDITOR_EFFORT=low \
ORCHESTOR_CODEX_MODEL=gpt-5.6-terra \
ORCHESTOR_CODEX_EFFORT=low \
ORCHESTOR_AGY_MODEL=gemini-3.8-flash-high \
bun run --cwd orchestor/desktop tauri dev
```

*(Alternativamente, ejecutando `cargo tauri dev` dentro del directorio `orchestor/desktop`).*

---

## 4. Resultados de las Pruebas

Todas las pruebas se ejecutaron sin consumir cuota real de proveedores ni de Castor:

1. **Formato (`cargo fmt`):**
   ```bash
   cd orchestor && cargo fmt --check -p fiber
   ```
   *Resultado:* Exitoso, 0 diferencias de estilo.

2. **Linter (`cargo clippy`):**
   ```bash
   cd orchestor && cargo clippy -p fiber --all-targets
   ```
   *Resultado:* Exitoso, 0 advertencias.

3. **Pruebas de Rust (`cargo test -p fiber`):**
   ```bash
   cd orchestor && cargo test -p fiber
   ```
   *Resultado:*
   - 176 pruebas unitarias pasadas.
   - 6 pruebas de integración de fin a fin en `mission_e2e.rs` pasadas.
   - 4 pruebas de integración en `weir_liverunner_tests.rs` pasadas:
     - `test_sin_weir_ejecutor_usa_simulacion`: Verificado.
     - `test_modo_real_ejecuta_mision_con_eventos_en_vivo_y_completa_verificado`: Verificado.
     - `test_modo_real_cancelacion_nunca_queda_verified`: Verificado.
     - `test_modo_real_con_castor_reporta_consultas_y_sin_coincidencia`: Verificado.
   - **Total:** 186 pruebas pasadas, 0 fallidas.

4. **Pruebas de la Interfaz (`bun test`):**
   ```bash
   cd orchestor/desktop/ui && bun test
   ```
   *Resultado:* 75 pruebas pasadas en 9 archivos, 0 fallidas.

---

## 5. Limitaciones

1. **Compatibilidad con Windows:**
   - La rama `main` actual no ha sido probada en Windows. Los módulos de gestión de procesos (`setpgid`, grupos de procesos POSIX, señales `SIGTERM`/`SIGKILL`, y perfiles de aislamiento de Seatbelt) están implementados para sistemas macOS / Unix. Se debe documentar que Windows no cuenta con soporte oficial en este momento.

2. **Ejecución de Pruebas del Proyecto del Usuario con Node:**
   - Weir y Fiber están desarrollados 100% en Rust y son completamente autónomos: no ejecutan `node`, `orchestor-api.mjs` ni scripts auxiliares para su propia operación.
   - No obstante, cuando el proyecto del usuario especifica en su contrato S0 `npm test (node --test)`, el aislamiento del ejecutor invoca el binario de Node instalado en el sistema operativo del usuario exclusivamente para correr las pruebas unitarias del código bajo prueba (en este caso, la aplicación de tickets).

---

GRAVITY: LISTO
