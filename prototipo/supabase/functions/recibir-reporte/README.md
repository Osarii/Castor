# Edge Function: `recibir-reporte`

Función de borde en Deno/TypeScript para el portal público de reportes de **Castor · Escucha**.

Permite que usuarios externos envíen reportes de errores (`bug`), recomendaciones o mejoras (`recomendacion`) y experiencias de uso (`experiencia`) sin necesidad de contar con una cuenta de usuario o sesión autenticada en el sistema.

La función aplica validaciones estrictas idénticas al módulo de seguridad de Rust (`src-tauri/src/escucha.rs`), ejecuta control de ritmo (rate limiting) por IP y origen, genera de forma criptográfica un identificador y una clave privada de seguimiento, guarda únicamente el hash SHA-256 en la base de datos y asigna el reporte a un consultor FDE destinatario.

---

## 1. Despliegue con Supabase CLI

Usa el CLI desde el checkout para incluir el módulo compartido en el paquete de la función. Configura `CASTOR_ORIGENES_PERMITIDOS` con los orígenes exactos de los clientes antes del despliegue. Consulta [Seguridad de Castor](../../../../docs/README-SEGURIDAD.md#configurar-los-orígenes-de-supabase).

Aplica `cambios-09.sql` y `cambios-10.sql` en orden antes de desplegar. Si el contador persistente no está disponible, los envíos devuelven `503`.

Desde el directorio `prototipo/`:

```bash
supabase login
supabase functions deploy recibir-reporte --no-verify-jwt --project-ref gtfgzdrdlaviiflsxanb
```

> **Importante:** La bandera `--no-verify-jwt` es indispensable para permitir que usuarios anónimos envíen reportes sin un token de sesión de Supabase Auth.

---

## 2. Variables de entorno

| Variable | Tipo | Obligatoria | Descripción |
| :--- | :--- | :--- | :--- |
| `SUPABASE_URL` | URL | Sí (automática) | Inyectada por Supabase al desplegar la función. |
| `SUPABASE_SERVICE_ROLE_KEY` | Secreto | Sí (automática) | Llave de administración para insertar el reporte omitiendo temporalmente RLS. |
| `CASTOR_RECEPTOR_FDE_ID` | UUID | No (opcional) | Identificador (`id` en `public.perfiles`) del consultor FDE al que se le asignarán los reportes públicos. |

### Resolución del FDE receptor
Cuando un reporte público entra, la función determina el destinatario en el siguiente orden de precedencia:
1. Valor de la variable `CASTOR_RECEPTOR_FDE_ID` (o `FDE_RECEPTOR_ID`) si corresponde a un usuario con `rol = 'fde'`.
2. Registro `fde_receptor_predeterminado` en la tabla `public.escucha_configuracion` (si existe la migración `cambios-09.sql`).
3. El primer consultor con rol `fde` registrado en `public.perfiles` ordenado por fecha de creación ascendente.
4. Si no hay ningún FDE configurado o registrado, se asigna `fde_id = null`, permitiendo que cualquier FDE tome el reporte posteriormente desde la bandeja.

---

## 3. Límites y validaciones de entrada

- **Control de ritmo**: hasta 10 intentos por IP cada 10 minutos. La instancia cuenta todos los intentos. El contador persistente comparte el límite entre instancias para solicitudes válidas.
- **Cuerpo JSON**: máximo 5 MiB antes de analizarlo. Un cuerpo mayor devuelve `413`. El límite de adjuntos decodificados sigue siendo 3 MiB.
- **Campos del esquema**:
  - `kind`: `'bug'`, `'recomendacion'` o `'experiencia'` (predeterminado: `'bug'`).
  - `title`: Entre 1 y 160 caracteres (obligatorio).
  - `description`: Entre 1 y 5000 caracteres (obligatorio).
  - `steps`: Hasta 5000 caracteres (opcional).
  - `expected`: Hasta 3000 caracteres (opcional).
  - `version`: Hasta 80 caracteres (opcional).
  - `platform`: Hasta 80 caracteres (opcional).
  - `name`: Hasta 80 caracteres (opcional).
  - `email`: Hasta 120 caracteres (opcional).
  - `consent`: Booleano (autorización de contacto).
  - Sin caracteres de control no imprimibles (excepto saltos de línea y tabulaciones).
- **Adjuntos** (`attachments` o `adjuntos`):
  - Máximo 3 archivos.
  - Tamaño máximo combinado: 3 MiB (3,145,728 bytes).
  - Formatos permitidos: `image/png`, `image/jpeg`, `image/webp` y `text/plain`.
  - Inspección binaria de dimensiones: máximo 4096 × 4096 píxeles y memoria estimada máxima de descompresión de 64 MiB.
  - Texto plano: codificación UTF-8 válida y sin caracteres nulos (`\0`).

---

## 4. Contrato de la API

### Petición
`POST /functions/v1/recibir-reporte`  
`Content-Type: application/json`

```json
{
  "kind": "bug",
  "title": "Cierre al exportar reporte",
  "description": "Al hacer clic en exportar se congela la interfaz.",
  "steps": "1. Abrir menú.\n2. Presionar Exportar.",
  "expected": "El archivo se debe descargar inmediatamente.",
  "version": "0.1.0",
  "platform": "macOS 15.0",
  "name": "María Pérez",
  "email": "maria@ejemplo.com",
  "consent": true,
  "attachments": [
    {
      "id": "e672776c-3fa0-4828-b80c-a6305a46e102",
      "nombre": "error.log",
      "mime": "text/plain",
      "datos": "VHJhemEgZGUgZXJyb3I..."
    }
  ]
}
```

### Respuesta exitosa (`201 Created`)
```json
{
  "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "tracking_token": "a1b2c3d4e5f6...64hex"
}
```

> **Seguridad:** El `tracking_token` generado se entrega **una sola vez**. En la base de datos solo se almacena su hash SHA-256 (`tracking_hash`). Para consultar el seguimiento público posterior, el usuario utiliza la función RPC `consultar_seguimiento_escucha(id, tracking_token)`.
