My request for Codex: Sí: implementa la tarea «cuentas de usuario y registro de pruebas por persona en Castor (Go)».

## My request for Codex

Sí: implementa la tarea. Si el usuario no está, decide tú y documenta la decisión. Español neutro, sin modismos mexicanos. Commits locales con rutas explícitas; sin push ni merge.

### Dónde trabajar
El código Go de Castor está en `buscador/` de la rama `origin/castor-engine-search` del repo `Osarii/Castor`. Crea un worktree nuevo con rama `claude/castor-cuentas` a partir de `origin/castor-engine-search`. No toques el worktree `castor-remoto` (otro agente trabaja ahí en la parte Rust: URL de Castor configurable). Esta tarea es solo Go; el lado Rust (campo «token» en Avanzado y envío del header) va en una tarea posterior: deja el contrato descrito en el informe.

### Contexto
- Castor y Ollama corren en la PC del dueño como servicio compartido; Fiber corre en cada equipo y consulta Castor por Tailscale. El dueño dará cuentas a amigos para pruebas y quiere saber **quién hizo cada prueba**.
- Hoy Castor no tiene autenticación. Ya usa SQLite (`CASTOR_DB`, `CASTOR_VOTOS_DB`), expone `/health` (con `ollama.url`), y `cmd/servidor/main.go` carga la configuración desde flags y variables `CASTOR_*`.

### Tareas
1. **Base de cuentas** en una SQLite propia (`CASTOR_CUENTAS_DB`, por defecto `castor-cuentas.db`, fuera de git): tablas `usuarios` (id, nombre único, rol `admin|probador`, hash del token, activo, creado, último uso), y `registros` (id, usuario_id, momento UTC, endpoint, método, estado HTTP, latencia_ms, bytes, resumen corto de la consulta sin contenido sensible, `prueba` opcional enviada por el cliente en el header `X-Weir-Prueba`). Migración idempotente.
2. **Autenticación** por `Authorization: Bearer <token>` (tokens aleatorios de ≥128 bits; guardar solo hash SHA-256 o mejor; comparación en tiempo constante). `/health` sin autenticación pero sin datos sensibles; el resto exige token válido y activo. Modo de compatibilidad: si no hay ningún usuario creado y `CASTOR_AUTH=off`, funciona como hoy (por defecto debe ser seguro: exigir cuentas cuando `CASTOR_ESCUCHAR` no sea loopback).
3. **Registro automático** de cada petición autenticada en `registros` mediante un middleware. Que no rompa el rendimiento (escritura asíncrona con búfer, sin bloquear la respuesta) ni guarde el cuerpo completo.
4. **CLI de administración**: `castor-cuentas crear <nombre> [--rol]` (imprime el token una sola vez), `listar`, `revocar <nombre>`, `rotar <nombre>`, `registros [--usuario X] [--desde ...] [--formato tabla|json|csv]`, `resumen` (pruebas por persona, fallos, latencia media).
5. **Pruebas Go** de: hash/verificación, middleware (token válido, inválido, revocado, `/health` abierto), registro con latencia y usuario, CLI, migración idempotente. `gofmt`, `go vet`, `go test ./...` limpios.
6. **Documentación** en `buscador/` (LEEME): cómo crear cuentas, arrancar Castor en la IP de Tailscale con `CASTOR_OLLAMA`, y el contrato para el cliente (header `Authorization`, `X-Weir-Prueba`, códigos 401/403).

### Seguridad
Sin secretos en el repo ni en logs; los tokens nunca se registran. La base de cuentas y los registros en `.gitignore`.

### Entrega
Informe `informes/castor-cuentas.md` (en el repo, junto a los otros) con lo verificado y lo no verificado, y la línea final `CASTOR CUENTAS: TERMINADO` o `INCOMPLETO`. Log en `logs/castor-cuentas.txt`.
