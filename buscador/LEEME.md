# Cuentas de usuario y registro de pruebas en Castor

Castor incluye autenticación basada en tokens Bearer y registro automático por persona para entornos compartidos donde varios colaboradores o amigos realizan pruebas a través de la red (por ejemplo, mediante Tailscale).

---

## 1. Gestión de cuentas (`castor-cuentas`)

El ejecutable `castor-cuentas` administra la base de datos de usuarios (`castor-cuentas.db` por defecto) de forma local.

### Compilación

```sh
cd buscador
make castor-cuentas
# o compilar todo:
make build
```

El binario queda disponible en `bin/castor-cuentas`.

### Crear un usuario

```sh
bin/castor-cuentas crear carlos --rol probador
bin/castor-cuentas crear ana --rol admin
```

El comando genera un token aleatorio criptográficamente seguro de 256 bits (32 bytes) e imprime el token en texto plano **una sola vez**. En la base de datos únicamente se almacena el hash SHA-256.

```text
Usuario creado exitosamente.
ID:      1
Nombre:  carlos
Rol:     probador
Token:   a3f9e8027419bc306c58905b4fa7848039641775f0a20cb6e344e1d9fa490a12

IMPORTANTE: Guarde este token ahora. Por motivos de seguridad no se almacena en texto plano y no podrá volver a consultarse.
```

### Listar usuarios

Muestra todas las cuentas registradas sin exponer secretos:

```sh
bin/castor-cuentas listar
```

Salida de ejemplo:

```text
ID    NOMBRE    ROL         ACTIVO    CREADO (UTC)            ÚLTIMO USO (UTC)
1     carlos    probador    sí        2026-11-10T19:30:00Z    2026-11-10T20:15:22Z
2     ana       admin       sí        2026-11-10T19:35:10Z    nunca
```

### Revocar un usuario

Desactiva inmediatamente el acceso para esa persona (devolviendo HTTP 403 en peticiones posteriores):

```sh
bin/castor-cuentas revocar carlos
```

### Rotar el token

Genera un nuevo token para el usuario, invalida el token anterior y reactiva la cuenta:

```sh
bin/castor-cuentas rotar carlos
```

### Consultar registros de pruebas

```sh
# Ver últimos registros en formato tabla
bin/castor-cuentas registros

# Filtrar por usuario y fecha desde (duración relativa o fecha ISO)
bin/castor-cuentas registros --usuario carlos --desde 24h
bin/castor-cuentas registros --usuario carlos --desde 2026-11-10

# Exportar en formato JSON o CSV
bin/castor-cuentas registros --formato json > registros.json
bin/castor-cuentas registros --formato csv > registros.csv
```

### Resumen de actividad por persona

Calcula el total de pruebas, fallos (códigos HTTP ≥ 400), latencia media y fecha de última prueba:

```sh
bin/castor-cuentas resumen
bin/castor-cuentas resumen --desde 7d --formato tabla
```

Salida de ejemplo:

```text
USUARIO    ROL         PRUEBAS    FALLOS    LAT MEDIA (MS)    ÚLTIMA PRUEBA (UTC)
carlos     probador    45         2         18.40             2026-11-10T20:15:22Z
ana        admin       10         0         12.10             2026-11-10T19:50:00Z
                                                              
TOTAL      -           55         2         17.25             -
```

---

## 2. Puesta en marcha en Tailscale

Cuando Castor y Ollama se ejecutan en la máquina del anfitrión para dar servicio a clientes remotos (como Fiber en los equipos de los probadores a través de Tailscale):

1. **Obtener la IP de Tailscale del anfitrión**:
   Por ejemplo, `100.64.0.20`.

2. **Arrancar Castor escuchando en la IP de Tailscale**:

   ```sh
   cd buscador
   CASTOR_OLLAMA="http://100.64.0.20:11434" \
   CASTOR_ESCUCHAR="100.64.0.20:8080" \
   CASTOR_CUENTAS_DB="$PWD/castor-cuentas.db" \
   bin/servidor
   ```

3. **Política de seguridad por defecto**:
   - Cuando `CASTOR_ESCUCHAR` no es loopback (`localhost`, `127.0.0.1`, `::1`), el servidor **exige obligatoriamente** la existencia de al menos una cuenta activa. Si no hay usuarios en la base, el servidor rehúsa arrancar para evitar exponer el servicio sin protección.
   - La opción `CASTOR_AUTH=off` está estrictamente prohibida en interfaces que no sean loopback.

### Modo de compatibilidad local

Si el usuario trabaja exclusivamente en local (`127.0.0.1`), no tiene ninguna cuenta creada y desea prescindir de la autenticación:

```sh
CASTOR_AUTH="off" bin/servidor
```

En este modo, las consultas funcionan sin encabezado `Authorization`. En cuanto se cree el primer usuario o se configure una IP externa, se exigirá token.

---

## 3. Contrato para el cliente (Weir / Fiber / Rust)

Cualquier cliente HTTP que consulte a Castor debe seguir este contrato:

### Encabezados de solicitud

1. **Autenticación (obligatorio salvo en `/health` y `OPTIONS`)**:
   ```http
   Authorization: Bearer <token-hex-de-64-caracteres>
   ```

2. **Identificador de prueba (opcional)**:
   ```http
   X-Weir-Prueba: suite-calidad-01
   ```
   Permite etiquetar la prueba o lote que se está ejecutando desde Fiber. Este valor queda guardado en la columna `prueba` de la tabla `registros` para facilitar auditorías y reportes.

### Códigos de respuesta HTTP

| Código | Significado | Causa |
|---|---|---|
| `200 OK` | Petición exitosa | Token válido y activo. |
| `401 Unauthorized` | No autorizado | Encabezado `Authorization` ausente, malformado o token no encontrado en la base de cuentas. |
| `403 Forbidden` | Prohibido | Token existente en la base pero perteneciente a un usuario revocado (`activo = 0`). |
| `503 Service Unavailable` | Servicio no disponible | Modelo no descargado o base inaccesible. |

### Endpoint `/health`

- `GET /health` permanece **público y sin autenticación**.
- No requiere encabezado `Authorization`.
- No expone datos sensibles (no muestra usuarios, tokens ni contraseñas).
- Expone el estado del motor (`ok`, `degradado`, `error`), la versión y la URL informada de Ollama para que Fiber compruebe la conectividad.
