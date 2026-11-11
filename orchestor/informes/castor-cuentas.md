# Cuentas de usuario y registro de pruebas por persona en Castor

Implementación del sistema de autenticación por cuentas de usuario y registro de auditoría de pruebas en Castor (Go). Permite al anfitrión compartir Castor y Ollama como servicio centralizado a través de la red (por ejemplo, mediante Tailscale) y saber con exactitud quién realizó cada prueba, qué endpoint invocó, con qué latencia y el resultado obtenido.

---

## Decisiones de arquitectura y seguridad

1. **Base de datos independiente (`CASTOR_CUENTAS_DB`)**:
   - Se utiliza una base SQLite propia (`castor-cuentas.db` por defecto, excluida en `.gitignore`), con modo WAL y pragmas de concurrencia y claves foráneas.
   - Las migraciones son completamente idempotentes (`CREATE TABLE IF NOT EXISTS` e índices condicionales).
   - Tablas creadas:
     - `usuarios`: `id`, `nombre` (único), `rol` (`admin` o `probador`), `token_hash` (único), `activo` (1/0), `creado` (UTC) y `ultimo_uso` (UTC).
     - `registros`: `id`, `usuario_id`, `momento` (UTC), `endpoint`, `metodo`, `estado`, `latencia_ms`, `bytes`, `resumen` (texto corto sanitizado sin contenido sensible) y `prueba` (etiqueta opcional enviada en `X-Weir-Prueba`).

2. **Seguridad y tokens**:
   - Cada token generado consta de 256 bits aleatorios (32 bytes vía `crypto/rand`, superando el requisito mínimo de 128 bits), codificados como cadena hexadecimal de 64 caracteres.
   - Los tokens nunca se guardan en claro ni se imprimen en logs. En disco sólo se persiste el hash SHA-256.
   - La comprobación de autenticación utiliza `subtle.ConstantTimeCompare` para prevenir ataques de canal lateral por análisis de tiempos.
   - Si el token no se suministra o no existe en la base, se responde con código HTTP 401. Si el usuario existe pero ha sido desactivado (`activo = 0`), se responde con código HTTP 403.
   - El endpoint `/health` permanece accesible sin autenticación y no divulga información de usuarios ni credenciales.

3. **Política de seguridad en red y modo de compatibilidad**:
   - Si `CASTOR_ESCUCHAR` apunta a una dirección fuera de loopback (como una IP de Tailscale o interfaces externas), el servidor exige obligatoriamente la existencia de al menos una cuenta de usuario activa. Si no existen cuentas creadas, el servidor rehúsa arrancar.
   - `CASTOR_AUTH=off` está prohibido fuera de loopback.
   - Modo de compatibilidad local: si no hay ningún usuario creado, `CASTOR_AUTH=off` y se escucha en loopback (`localhost`, `127.0.0.1`, `::1`), el servidor funciona sin exigir token para pruebas locales individuales.

4. **Registro asíncrono de alto rendimiento**:
   - El middleware registra cada petición autenticada de forma desacoplada mediante un canal en memoria con búfer (capacidad 2048 registros). Un trabajador en segundo plano drena la cola e inserta en la base SQLite sin bloquear ni añadir latencia a la respuesta HTTP del cliente.
   - Si la cola llegase a saturarse bajo carga extrema, el middleware descarta el registro de métricas y registra una advertencia en el log, garantizando que el flujo HTTP nunca se degrade.
   - El resumen almacena como máximo 60 caracteres del texto de búsqueda o metadatos de imagen/feedback, limpiando saltos de línea y evitando retener cuerpos extensos o datos confidenciales.

5. **Herramienta CLI de administración (`castor-cuentas`)**:
   - Subcomandos disponibles:
     - `crear <nombre> [--rol admin|probador]`: imprime el token una sola vez con aviso explícito para guardarlo.
     - `listar`: tabla con ID, nombre, rol, estado activo y marcas temporales (sin mostrar tokens).
     - `revocar <nombre>`: desactiva la cuenta inmediatamente.
     - `rotar <nombre>`: invalida el token actual, asigna uno nuevo y lo imprime una única vez.
     - `registros [--usuario X] [--desde ...] [--formato tabla|json|csv]`: visualización y exportación de trazas con soporte para duraciones relativas (`24h`, `7d`) o fechas ISO.
     - `resumen [--usuario X] [--desde ...] [--formato tabla|json|csv]`: agregación de pruebas por usuario, fallos (HTTP ≥ 400), latencia media ponderada y última actividad.

---

## Contrato para el cliente (Weir / Fiber / Rust)

Para la tarea posterior en Rust (Fiber):

1. **Configuración de cliente**:
   - La pantalla de configuración «Avanzado» en Fiber dispondrá del campo de texto «Token de Castor».
   - Al configurar una URL remota de Castor (vía IP de Tailscale), Fiber debe incluir dicho token en todas las peticiones a endpoints de motor (`/search`, `/imagen/texto`, `/feedback`).

2. **Encabezados HTTP obligatorios**:
   - Autenticación:
     ```http
     Authorization: Bearer <token-hexadecimal-de-64-caracteres>
     ```
   - Etiqueta de prueba opcional:
     ```http
     X-Weir-Prueba: <identificador-de-prueba>
     ```
     Fiber puede remitir aquí el identificador de la suite o sesión de prueba para asociar las búsquedas a un lote específico.

3. **Manejo de respuestas y errores en el cliente**:
   - `HTTP 200`: Petición atendida satisfactoriamente.
   - `HTTP 401`: Token no provisto o inválido. Fiber debe informar al usuario: «El token de Castor es incorrecto o no ha sido proporcionado».
   - `HTTP 403`: Usuario revocado. Fiber debe informar: «La cuenta de Castor asociada a este token está inactiva o ha sido revocada».
   - `GET /health`: No requiere encabezado `Authorization`. Fiber puede consultar `/health` para comprobar si el anfitrión y Ollama están activos sin necesidad de validar credenciales.

---

## Verificación

### Lo verificado

1. **Pruebas de Go (`make test` y suites dedicadas)**:
   - `internal/cuentas`:
     - Generación de tokens de 256 bits aleatorios y hash SHA-256.
     - Verificación y comparación en tiempo constante (`subtle.ConstantTimeCompare`).
     - Extracción insensible a mayúsculas de `Authorization: Bearer <token>`.
     - Migración idempotente en apertura simple y reaperturas sucesivas sin pérdida de datos.
     - Operaciones CRUD de usuarios (creación con roles `admin`/`probador`, prevención de duplicados, validación de nombres, revocación, rotación de token).
     - Middleware de autenticación: paso libre de `/health`, rechazo con 401 ante token ausente o inválido, rechazo con 403 ante usuario revocado, aprobación con 200 y propagación de usuario en contexto ante token válido.
     - Registro asíncrono: verificación de escritura en `registros` con `usuario_id`, `latencia_ms` positiva, resumen sanitizado y campo `prueba` desde `X-Weir-Prueba`.
     - Actualización automática de `ultimo_uso` en la tabla `usuarios`.
     - Modo de compatibilidad en loopback con base vacía y `CASTOR_AUTH=off`.
     - Métricas de resumen (conteo total, fallos HTTP ≥ 400, latencia media y filtros temporales y por usuario).
   - `cmd/castor-cuentas`:
     - Flujo completo de la CLI: `crear` (imprime token una sola vez), `listar` (sin secretos), `revocar`, `rotar`, `registros` en formatos `tabla`, `json` y `csv`, `resumen` con cálculo de totales y latencias.
     - Manejo de errores de entrada, fechas relativas (`24h`, `7d`), subcomandos desconocidos y bandera `--version`.
   - `cmd/servidor`:
     - Validación de configuración de red y host.
     - Rechazo de configuraciones inseguras (`CASTOR_AUTH=off` fuera de loopback).
     - Aceptación de direcciones Tailscale en `CASTOR_ESCUCHAR` con autenticación.
     - Exigencia de cuentas de usuario activas para iniciar el servidor fuera de loopback.
     - Pruebas de integración HTTP completa del servidor: `/health` abierto, `/search` autenticado, 401, 403 y compatibilidad local.
   - **Toda la suite del repositorio pasa limpiamente**: `orchestor/buscador/...` (18 paquetes) con `-race` y `-tags sqlite_fts5`.
2. **Análisis estático y formato**:
   - `gofmt -l .`: limpio, sin diferencias.
   - `make vet` (`CGO_ENABLED=1 go vet -tags sqlite_fts5 ./...`): limpio, cero advertencias.
3. **Compilación de binarios**:
   - `make build` compila con éxito los 7 ejecutables en `buscador/bin/`: `buscar`, `castor-cuentas`, `embeddings`, `enriquecer`, `exportar`, `servidor`, `votos`.
4. **Seguridad y secretos**:
   - `.gitignore` en la raíz y en `buscador/` ignora `castor-cuentas.db*`, `*.db` y archivos de exportación de registros.
   - `logs/castor-cuentas.txt` generado sin secretos ni tokens.

### Lo no verificado

- La integración del lado de Rust en Fiber (campo en interfaz visual Avanzado y envío de los encabezados HTTP `Authorization` y `X-Weir-Prueba`), reservada formalmente para la tarea posterior según las instrucciones.
- Pruebas con múltiples clientes físicos concurrentes sobre la red Tailscale real (simuladas en suite automatizada con interfaces TCP locales).

---

CASTOR CUENTAS: TERMINADO
