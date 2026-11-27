# Puente Quimera → Fiber

Servicio local que conecta Quimera con el motor de misiones de Fiber. Consulta de forma saliente la base de datos de Supabase, toma lanzamientos solicitados por los FDE en la aplicación y orquesta la ejecución de la misión en Fiber en loopback (`127.0.0.1`).

## Cómo arrancar

1. Copia el archivo de variables de entorno:
   ```bash
   cp puente/.env.example puente/.env
   ```
2. Rellena las credenciales en `puente/.env`.
3. Inicia el puente con Bun:
   ```bash
   bun run puente
   ```

## Variables de entorno (`puente/.env`)

- `SUPABASE_URL`: URL del proyecto de Supabase (ej. `https://tu-proyecto.supabase.co`).
- `SUPABASE_SERVICE_ROLE_KEY`: Clave secreta con rol de servicio para leer y actualizar la tabla `lanzamientos` y `eventos_trabajo`. **Nunca se comparte ni se sube a control de versiones**.
- `FIBER_URL`: Dirección de la API local de Fiber (por defecto `http://127.0.0.1:4327`). **Debe ser estrictamente loopback** (`127.0.0.1`, `localhost` o `::1`); cualquier otra dirección es rechazada.
- `FIBER_DIR`: Ruta base del repositorio donde reside Fiber / Orchestor (para ubicar archivos de evidencia).
- `MANIFEST_PLANTILLA`: Ruta al archivo base de manifiesto (`E2E_MANIFEST_006.json`).
- `PUENTE_INTERVALO_MS`: Frecuencia de sondeo en milisegundos (por defecto `5000`).

## Qué autoriza el usuario

1. **Ejecución local en Fiber**: Cada lanzamiento tomado provisiona un proyecto desechable en la Mac del operador y ejecuta los agentes configurados en el manifiesto (Codex, Antigravity, Claude Supervisor/Auditor).
2. **Conexión exclusivamente local (loopback)**: El puente solo se comunica con la API de Fiber en `127.0.0.1:4327` con cookies `orch_cid` y cabeceras HMAC CSRF `x-orchestor-csrf`.
3. **Escritura en bitácora de Supabase**: El puente utiliza la clave de servicio únicamente para actualizar el estado del lanzamiento (`tomado`, `en_curso`, `verificado`, `fallido`), registrar el resultado/evidencia y escribir los eventos correspondientes en `eventos_trabajo`.
