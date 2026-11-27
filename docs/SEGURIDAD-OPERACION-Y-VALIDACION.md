# Seguridad de Quimera: funcionamiento, operación y validación

Fecha: 24 de noviembre de 2026.
Código de referencia: `integrado`, commit `903a7bf`. Los cambios de documentación incorporados después no modifican ese código de referencia.

## 1. Objetivo y lectura recomendada

Esta guía explica cómo se conectan los controles de Quimera, qué configuración necesitan y cómo comprobarlos. Complementa el [inventario de seguridad](SEGURIDAD.md), el [registro de integraciones](INTEGRACIONES-SEGURIDAD-Y-PROYECTO.md), el [mapa OWASP 2025](OWASP-TOP-10-2025.md) y el [registro del trabajo realizado](REGISTRO-TRABAJO-REALIZADO.md).

Se utilizan cinco estados:

| Estado | Qué significa |
| --- | --- |
| Presente en código | Existe una implementación identificable en los archivos citados. |
| Configurado en repositorio | Existe una regla, migración o workflow versionado. No confirma su aplicación externa. |
| Verificado localmente | Una comprobación concreta terminó correctamente en el entorno registrado. |
| Pendiente de despliegue o prueba real | Falta comprobar el control en el servicio, equipo o sistema operativo de destino. |
| Corrección fuera de la base | Existe un commit con el cambio, pero no pertenece al código de referencia del informe. |

Los estados pueden coexistir: una política RLS está definida en SQL y necesita verificarse en Supabase. Ninguno equivale a certificación ISO o a ausencia de vulnerabilidades.

## 2. Arquitectura y límites de confianza

```mermaid
flowchart LR
    U[Operador] --> UI[Tauri y Svelte]
    UI --> SDK[Cliente Supabase]
    SDK --> AUTH[Supabase Auth]
    SDK --> DB[Postgres y Storage con políticas]
    UI --> IPC[Comandos Rust autorizados]
    IPC --> LOCAL[API local y SQLite]
    IPC --> FIBER[Fiber y agentes]
    IPC --> DESIGN[Inspector del proyecto]
    DESIGN --> DEV[Servidor local del proyecto]
    CI[GitHub Actions] --> RELEASE[Instaladores y manifiesto públicos]
    RELEASE --> UPDATE[Actualizador con llave pública]
```

Cada conexión requiere su propio control. Un inicio de sesión correcto no autoriza a leer cualquier trabajo; una URL de loopback no identifica por sí misma un proceso confiable; un instalador descargado necesita verificación de firma antes de instalarse.

### Flujo de identidad y autorización

1. La aplicación obtiene una sesión de Supabase y consulta el perfil y rol.
2. El acceso a datos debe quedar restringido también en el servidor o mediante RLS, incluso si la interfaz oculta una acción.
3. Las rutas locales autenticadas validan el token Bearer y la cuenta.
4. Las mutaciones de Fiber añaden sus controles de Host, Origin, cookie y token CSRF.
5. Continuar o aprobar misiones requiere confirmación explícita en las rutas correspondientes.

Referencias: [autenticación de escritorio](../prototipo/src/lib/estado/authEscritorio.svelte.ts), [RLS](../prototipo/supabase/esquema.sql), [API local](../prototipo/servidor-rs/src/lib.rs), [seguridad Fiber](../prototipo/fiber-rs/src/security.rs), [confirmaciones](../prototipo/src-tauri/src/objetivos.rs).

### Qué se protege y dónde

| Información | Protección identificada | Comprobación pendiente |
| --- | --- | --- |
| Token de la API local | Llavero del sistema; hash SHA-256 en el servidor. | Comportamiento real del llavero y revocación en cada plataforma. |
| Sesión Supabase | Autenticación y renovación mediante el SDK. | Almacenamiento efectivo, expiración, revocación y política del proveedor. |
| Datos SQLite | Autorización por cuenta y permisos Unix `0600`/`0700`. | Permisos en otros sistemas y política de cifrado/respaldo del equipo. |
| Trabajos, perfiles y audios | Roles, políticas RLS y reglas de almacenamiento definidas en el proyecto. | Aplicación de migraciones y pruebas con usuarios distintos. |
| Clave privada de actualizaciones | Referenciada como secreto de GitHub Actions. | Protección, rotación, permisos y respaldo de esa clave fuera del repositorio. |
| Llave pública del updater | Configurada en Tauri para verificar firmas. | Descarga e instalación firmadas de extremo a extremo. |
| Registros de auditoría | Actor, acción, tiempo, hash y restricciones de modificación definidas por SQL. | Despliegue, permisos administrativos, retención y alertas. |

El llavero del token local no describe el almacenamiento de todas las sesiones. SHA-256 y HMAC no cifran la base. Base64 permite transportar datos; no aporta confidencialidad. El cifrado de disco depende del equipo y no se acredita solo con el código de Quimera.

## 3. Contratos de seguridad de las entradas

Los siguientes valores se leyeron del código de referencia. Al cambiar una constante deben actualizarse documentación y pruebas.

| Entrada | Límite o regla | Implementación |
| --- | --- | --- |
| Canje de código | Cuerpo de hasta 4096 bytes; 5 intentos por origen en 60 segundos, por instancia. | [canjear-codigo](../prototipo/supabase/functions/canjear-codigo/index.ts) |
| Reporte público | Cuerpo de hasta 5 MiB; 10 intentos por origen en 10 minutos, con controles por instancia y persistente. | [recibir-reporte](../prototipo/supabase/functions/recibir-reporte/index.ts) |
| Adjuntos de un reporte | Hasta 3 archivos y 3 MiB combinados; tipos admitidos comprobados por el endpoint. | [Validación de adjuntos](../prototipo/supabase/functions/recibir-reporte/index.ts) |
| Imágenes de un reporte | Dimensión máxima de 4096 por eje y estimación máxima de memoria de 64 MiB. | [Validación de imágenes](../prototipo/supabase/functions/recibir-reporte/index.ts) |
| Exportación de PNG | Hasta 36 MiB en el escritor, cabecera PNG, creación sin sobrescritura y limpieza tras errores de escritura. | [capture_export.rs](../prototipo/src-tauri/src/capture_export.rs) |
| Cuerpo HTTP | Conteo de bytes recibidos, UTF-8 válido, objeto JSON y cancelación al exceder límites. | [limites.ts](../prototipo/supabase/functions/_shared/limites.ts) |
| Origen del navegador | Lista de orígenes exactos, POST y preflight permitido; no se habilita cualquier origen. | [seguridad-http.ts](../prototipo/supabase/functions/_shared/seguridad-http.ts) |

El endpoint es responsable de validar sus datos. La limitación por origen depende de que el proxy entregue información de IP confiable; el código no demuestra por sí solo esa configuración del despliegue. Una cabecera de tipo de archivo tampoco sustituye la validación de contenido.

### Respuestas esperadas de la política HTTP

| Situación | Respuesta del contrato | Qué verificar |
| --- | --- | --- |
| Preflight autorizado | `204` | Coincidencia exacta de origen, método y encabezados permitidos. |
| Origen rechazado | `403` | No entregar un encabezado CORS que autorice ese origen. |
| Método no permitido | `405` | Respetar el contrato POST/OPTIONS del endpoint. |
| Cuerpo sin tipo JSON requerido | `415` | No procesar formularios como si fueran solicitudes JSON autorizadas. |
| Tamaño excedido | `413` | Rechazar también cuando no hay `Content-Length`. |
| JSON inválido | `400` | No iniciar operaciones con un cuerpo incompleto o de tipo incorrecto. |
| Límite de intentos superado | `429` | Registrar el intento antes de comenzar trabajo asíncrono. |
| Contador persistente de reportes no disponible | `503` | Detener el reporte en lugar de omitir el control. |

Estos resultados pertenecen a los endpoints y condiciones indicados. No son una promesa de códigos idénticos para toda la API ni equivalen a autorización de usuario.

## 4. Verificación reproducible

### Preparación

Usar cuentas, datos y un proyecto de Supabase de prueba. Registrar el commit y las versiones de herramientas. Seguir el orden de migraciones descrito por el proyecto; no deducir el despliegue de una migración solo porque el archivo exista en Git.

Variables a revisar por nombre y presencia, sin imprimir valores:

- `VITE_SUPABASE_URL` y `VITE_SUPABASE_ANON_KEY` para el cliente.
- `CASTOR_ORIGENES_PERMITIDOS` para los orígenes autorizados de las Edge Functions.
- Variables automáticas del backend de Supabase, incluida su clave de servicio; esa clave no pertenece al frontend.
- Secretos de publicación y firma en GitHub Actions, sin copiarlos a archivos de documentación.

Las variables `VITE_*` pueden incorporarse al frontend compilado: no son un almacén para claves de servicio ni claves privadas. La clave pública del actualizador puede distribuirse; su clave privada debe mantenerse fuera del repositorio.

### Comprobaciones automáticas

Desde `prototipo/`, en un entorno con dependencias instaladas:

```bash
bun test
bun --bun svelte-check --tsconfig ./tsconfig.json
bun run lineas
bun run build
bun run test:design
cargo test --locked --manifest-path servidor-rs/Cargo.toml
cargo test --locked --manifest-path fiber-rs/Cargo.toml
```

Playwright necesita un navegador instalado; la ruta utilizada en el entorno anterior fue `CASTOR_TEST_CHROMIUM_BIN=/usr/bin/chromium`. Una suite debe terminar con pruebas ejecutadas y código de salida correcto. Las pruebas con fixtures o IPC simulado no validan una ventana Tauri ni un servicio de producción.

La auditoría de dependencias y el escaneo de secretos son comprobaciones adicionales. Su configuración está en [seguridad.yml](../.github/workflows/seguridad.yml); registrar fecha, alcance, base de avisos y resultados. Comprobar sus filtros de ramas antes de asumir que protegen cada push a `integrado`.

### Matriz de pruebas en un entorno real

| Caso | Procedimiento | Resultado exigido | Estado de esta documentación |
| --- | --- | --- | --- |
| Separación de cuentas | Crear recursos con dos cuentas de prueba y operar sobre el recurso ajeno. | Rechazo en backend/RLS, no solo en la interfaz. | Pendiente de comprobar en el despliegue real. |
| Cambio de rol o propiedad | Intentar cambios no autorizados mediante los clientes de prueba. | Rechazo por políticas y triggers aplicados. | Pendiente de despliegue. |
| QR y sesión | Canjear un código, repetirlo y probar uno expirado. | Solo el uso autorizado produce la sesión prevista. | Pendiente de prueba real. |
| Token local revocado | Revocar una cuenta/token de prueba y repetir la operación. | Se rechaza la solicitud y no se envía el token a otro destino. | Pendiente en la aplicación empaquetada. |
| CORS y CSRF | Probar origen autorizado/ajeno y mutación sin token CSRF. | Solo pasa la combinación autorizada del protocolo. | Hay pruebas locales; repetir en destino. |
| Límites y caídas | Probar entradas inválidas y simular la indisponibilidad del contador en un entorno controlado. | Rechazo sin omitir controles, con recursos liberados. | Hay pruebas locales; falta prueba operacional. |
| Alcance del agente | Usar un repositorio desechable y una misión expresamente autorizada. | La ejecución y la auditoría respetan archivos, permisos y confirmaciones. | Pendiente en Windows/macOS; puede consumir cuota. |
| Actualización | Probar manifiesto completo, firma válida y archivo alterado en un entorno de prueba. | La versión prevista se instala; la alterada se rechaza. | Pendiente de extremo a extremo. |
| Auditoría y alertas | Producir eventos de prueba y comprobar registro, acceso y recepción de alertas. | Actor y acción trazables, datos mínimos y responsables notificados. | Registros presentes; alertas operativas por comprobar. |
| Restauración y privacidad | Restaurar una copia de prueba y ejercitar purga/anonimización. | Recuperación y tratamiento de datos acordes al procedimiento documentado. | Pendiente de validación operativa. |

## 5. Gestión de incidentes y evidencia

Propuesta de procedimiento operacional, todavía sujeta a validación con el equipo que administra el despliegue:

1. Registrar fecha, commit/versión, componente, entorno e impacto observado.
2. Conservar evidencia mínima y redactada: operación, resultado esperado/real, estados y mensajes pertinentes.
3. Contener el incidente según su naturaleza: revocar la credencial afectada, detener una misión o suspender una publicación incompleta.
4. Asignar al responsable del componente; el operador de despliegue comprueba configuración y el desarrollador identifica el cambio de código necesario.
5. Aplicar la corrección y repetir tanto la prueba que fallaba como el comportamiento autorizado.
6. Registrar la resolución y revisar si hacen falta alertas o controles adicionales.

No adjuntar contraseñas, claves privadas, tokens Bearer ni volcados de variables de entorno. Revisar especialmente las salidas crudas de los agentes antes de conservarlas como evidencia. La información de un incidente debe estar disponible para quienes lo resuelven, con acceso y retención definidos.

### Plantilla de evidencia

| Campo | Información a registrar |
| --- | --- |
| Identificación | Código del caso y categoría OWASP, si corresponde. |
| Versión | Rama, commit y versión instalada/desplegada. |
| Entorno | Plataforma, herramientas y servicio de prueba. |
| Condición | Entrada u operación descrita sin credenciales. |
| Resultado | Esperado, observado, aprobado/fallido/no ejecutado. |
| Evidencia | Registro redactado, captura o nombre del resultado de la suite. |
| Corrección | Commit o cambio de configuración y responsable del seguimiento. |
| Cierre | Fecha y repetición satisfactoria de la comprobación pertinente. |

## 6. Límites y mantenimiento

- El código de aislamiento nativo de Fiber está disponible para Windows/macOS; Linux no tiene esa implementación.
- La alineación documental con ISO no acredita certificación, operación de respaldos ni un sistema completo de alertas.
- Los conteos de pruebas y auditorías anteriores se conservan como resultados históricos en el registro de integraciones.
- La corrección de publicación `8dbb0d7` se documenta por separado porque está fuera de la base de código de este informe.
- Cambios de autenticación, políticas SQL, constantes, destinos de red, firma, workflows o almacenamiento requieren revisar este documento y su evidencia.
