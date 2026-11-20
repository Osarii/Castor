# Arquitectura

Basada en el código de `main`; los archivos citados se pueden abrir directamente.

```mermaid
flowchart LR
    UI[Weir Desktop: Svelte en Tauri] -->|comandos Tauri| RB[real_backend.rs]
    RB --> F[Fiber: crate fiber]
    F --> W[Worktrees desechables]
    F --> P[Proveedores: Claude, Codex, Antigravity]
    F --> T[Pruebas en sandbox Seatbelt]
    F -.opcional.-> C[Castor Search :8080]
    C --> O[Ollama + reranker en la PC]
    F --> E[(evidence/run_id.json)]
```

## Flujo de una misión

1. **S0** (`fiber/src/contracts.rs`, `orchestor/server/mission-orchestration.mjs`): un manifiesto fija quién escribe qué archivos, los límites y el comando de pruebas. Lo calcula el motor, nunca un modelo. Su hash es el SHA-256 de los bytes del manifiesto.
2. **Supervisor**: un modelo da instrucciones por asignación; no cambia el contrato.
3. **Implementadores**: cada agente escribe solo su `write_scope` en un worktree propio (`worktrees.rs`). Si toca otros archivos, `scope_audit.rs` falla cerrado (`SCOPE_VIOLATION`).
4. **Candidato inmutable**: el motor integra los cambios en un commit `ORCHESTOR Engine <run_id>` y corre las pruebas en sandbox (`sandbox.rs`).
5. **Auditor**: un modelo distinto revisa el candidato en solo lectura y responde `PASS`, `REPAIR` o `BLOCK`.
6. **Reparación**: ante `REPAIR` se llama solo al dueño del archivo (`routeRepairs`), hasta `max_repairs`.
7. **Evidencia**: se escribe `evidence/<run_id>.json` de forma atómica con recibos, tokens y veredicto.

Presupuesto de invocaciones: `1 + N + 1 + R·(N+1)` (Supervisor, N implementadores, auditor y R reparaciones).

## Ahorro de tokens (rama `claude/ahorro-tokens-medicion`)

Mide tokens por rol en la evidencia. Omitir el auditor con pruebas en rojo (`mission.skipAuditOnRedTests`) y el límite de diff del auditor (`mission.auditDiffLimit`) existen pero están **apagados por omisión**: 4 corridas reales no mostraron ahorro distinguible del ruido.

## Aislamiento y seguridad

- Procesos hijos en grupo propio, con timeout y terminación en dos fases (`processes.rs`).
- Git con lista cerrada de subcomandos e identidad fijada (`safe_git.rs`).
- Binario de `agy` fijado por SHA-256 (`providers.rs`, `server/agy-provider.mjs`).
- Cada proveedor corre con su `CODEX_HOME` aislado; el servidor Node exige código de operador salvo `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1` en loopback.

## Castor Search (rama `castor-engine-search`)

Tres canales (exacto por códigos y huella, léxico FTS5 con stopwords y AND primero, semántico con `bge-m3` y sqlite-vec) se fusionan con RRF con pesos 10/2/1 y un reranker opcional reordena los primeros 30. Fiber lo consulta solo si el puente está activo (`fiber/src/castor.rs`); apagado por omisión. Fiber, y nunca los agentes, es quien llama a Castor.

## Dirección: plantillas en lugar de generar páginas

La prueba del formato `.sp` mostró que no ahorra tokens (US$0,126 frente a 0,063 con guía en prosa). La ruta elegida es una plantilla empaquetada en zip, con marcadores (`{{nombre}}`), que el agente solo rellena con un JSON pequeño; el validador de la rama `claude/castor-estilos` (`pack.js`, `validarHtmlLibre`) se conserva como candado de seguridad. Pendiente de implementar.

## Objetivos persistentes

Fiber incorpora una capa opcional de objetivos sobre el ejecutor de misiones:
`objetivos.rs` define contratos y políticas, `objetivos_store.rs` conserva estado
más diario transaccional en SQLite y `autonomia.rs` despacha y observa misiones.
Web y Tauri comparten los mismos comandos de backend. El alcance implementado,
los controles y las fases pendientes están en
[Trabajo persistente](roadmap/autonomia-persistente.md).
