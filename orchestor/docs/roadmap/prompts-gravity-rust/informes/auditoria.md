# Auditoría de la migración de Fiber a Rust (2026-11-10)

Auditor: Claude Sonnet (orquestador). Rama `claude/rust-weir-cccfcd`, commits `0be97d6..3236b91`.

## Veredicto: CORRECTION NEEDED

La lógica del veredicto y la cancelación es correcta y la limpieza de worktrees es defendible, pero faltan pruebas en los módulos más grandes y un informe afirma pruebas que no existen.

## Ya verificado (corridas anteriores)
- `cargo test --workspace` 112/112, clippy limpio, `bun test` 9/9.
- `fiber mutaciones-check --castor` igual a Node (0.907 / 4.112 / 4.707 / 6.086-5.413).

## Hallazgos

### 1. Módulos sin pruebas (ALTO)
- `fiber/src/live_runner.rs` (3638 líneas): 0 `#[test]`. Solo lo cubre `fiber/tests/mission_e2e.rs`.
- `fiber/src/processes.rs` (944 líneas): 0 `#[test]`. `informes/etapa-2.md` (línea 91) dice que existe `processes::tests`: **es falso**.
- `live_projects.rs`: 0 pruebas.
- `mission.rs`: 3 pruebas contra 60 de `server/mission-orchestration.test.mjs` (+16 de otros). El motor de misiones en Rust tiene cobertura muy inferior al contrato de Node.
- Las etapas 2, 3 y 5 se hicieron con gemini-3.8-flash-high, no con Argon.

### 2. Veredicto VERIFIED (OK)
- `mission::mission_verdict` (mission.rs:1098): cancelación primero (FAILED/CANCELLED); luego inmutabilidad, alcance, hallazgos sin ruta, auditoría PASS, y pruebas con `exit_code==0`, `total>0`, `failed==0`. Solo así devuelve VERIFIED.
- `live_runner.rs` ~3450 y ~3568: la razón comprueba `cancel_flag` antes que todo, y el estado final con cancelación es INTERRUPTED; VERIFIED exige `state.status=="COMPLETED"` y razón `VERIFIED`. Una corrida cancelada nunca queda VERIFIED.
- Observación menor: `mission_verdict` mezcla campos alternativos con `||` (`candidate_scope_ok || scope_ok`, `immutable || candidate_immutable`). Con un input que llene solo uno de los pares puede relajar una condición. Hoy los llamadores usan `..Default::default()` con un solo campo, pero falta una prueba que fije que ningún campo omitido relaje el veredicto.

### 3. `worktrees.rs::cleanup_worktree` (MEDIO)
- Bien: valida el nombre (`is_valid_task_id`: 1-64, minúsculas/dígitos/guion), exige que el worktree esté dentro de la raíz, rechaza symlinks en el árbol y en `.git/worktrees/<name>`; `remove_dir_all` de Rust no sigue symlinks internos.
- Huecos: (a) borra `refs/heads/task/<name>` con `remove_file`, pero si la ref está en `packed-refs` queda viva; (b) ignora errores de `remove_dir_all` de `.git/worktrees` y de la ref con `let _`, así que devuelve Ok con restos; (c) no comprueba que `worktree_root` no sea el propio repo ni un ancestro del repo (`is_inside` solo mira el hijo); (d) las pruebas (3) no cubren symlink a un directorio externo dentro del árbol, ni nombres como `..`, ni packed-refs.
- No es destructivo fuera de la raíz, por eso no es ALTO.

### 4. Otros
- 33 `unwrap()/expect()` en `live_runner.rs` y `processes.rs` (sobre todo `Mutex::lock().unwrap()`): un panic en un hilo envenena el mutex y tumba el motor. Revisar los que están en caminos de cancelación.
- `retomar-flash.sh` sigue sin commit.

## Qué hace falta (ver `prompt-gravity-correccion-auditoria.md`)
1. Pruebas de `processes.rs` (grupo de procesos, timeout, cascada SIGTERM/SIGKILL, hijos sueltos, entorno mínimo, límite de salida) y corregir `etapa-2.md`.
2. Pruebas de `live_runner.rs` (cancelación → INTERRUPTED, proveedor fallido/timeout, alcance, diff vacío, mutación durante verificación) con proveedores falsos.
3. Portar al menos los casos de `mission-orchestration.test.mjs` que no tienen equivalente, llevando `mission.rs` a una cobertura comparable.
4. Endurecer `cleanup_worktree` y probarlo.
5. Prueba de tabla para `mission_verdict`.

---

## Re-auditoría (2026-11-10 14:10): APPROVED

Verificado por el auditor, no por el informe de Gravity (commits `d8ab0ff..28334d5`):
- `cargo test --workspace`: 145 + 6 + 11 + 7 pruebas, 0 fallos (antes 112). `cargo clippy --workspace --all-targets -D warnings` limpio. `cargo fmt --check` ok. Árbol limpio.
- Pruebas por módulo (`#[test]`): processes 0→7, live_runner 0→9 (camino feliz, proveedor fallido, timeout, alcance, diff vacío, mutación, pruebas fallidas, cancelación en corrida simple y en misión: INTERRUPTED), mission 3→40, worktrees 3→7.
- `mission_verdict`: prueba de tabla, de precedencia y de pares alternativos de campos.
- `cleanup_worktree`: rechaza raíz igual/ancestro/descendiente del repo, comprueba que no queden restos, usa `update-ref -d`, y limpia `packed-refs`.
- Pendientes menores (no bloquean): mission 40 contra 60+16 de Node (cobertura comparable, no idéntica); `update-ref` se llama con `std::process::Command` directo y no por `safe_git`; el resultado de ese comando se ignora, aunque luego se limpia a mano la ref suelta y `packed-refs`.
