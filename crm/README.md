# Castor · Escucha

Portal web para recibir **errores, recomendaciones y experiencias negativas** de los usuarios de Castor. Incluye una bandeja privada de gestión. Es un servicio independiente del motor de agentes: no ejecuta misiones ni necesita Ollama, Git, Tauri o claves de proveedores.

## Ejecutar

Requiere **Node.js 22.13 o superior** (verificado con Node 22.23.5). No tiene dependencias externas ni necesita instalar paquetes.

Desde la raíz del repositorio, en Bash:

```sh
cd crm
export CRM_ADMIN_TOKEN="$(openssl rand -hex 32)"
npm start
```

Conserva la clave en un gestor de secretos si quieres reutilizarla; cambiarla revoca la anterior. No la compartas con usuarios ni la agregues al repositorio. El servidor se niega a iniciar con una clave de menos de 32 caracteres y nunca la imprime.

- Formulario de usuarios: `http://127.0.0.1:4330/`
- Gestión: `http://127.0.0.1:4330/admin` (introduce el valor de `CRM_ADMIN_TOKEN`).
- Salud del servicio y lectura del archivo de reportes: `GET /health`.
- Pruebas: `npm test` desde `crm/`.

En PowerShell puedes configurar `$env:CRM_ADMIN_TOKEN` mediante tu gestor de secretos y ejecutar `npm start` en la misma carpeta.

## Flujo

El usuario elige **Un error**, **Una idea** o **Mi experiencia**, escribe título y descripción, y puede indicar versión y sistema. Los errores permiten añadir pasos de reproducción y resultado esperado. Nombre y correo son opcionales; si incluye correo debe autorizar su uso para seguimiento. Al enviar recibe una referencia única.

El equipo accede a `/admin`, consulta los detalles y clasifica cada reporte por:

- Estado: nuevo, en revisión, planificado, resuelto o cerrado.
- Prioridad: baja, media o alta.
- Notas internas de seguimiento.

La bandeja tiene páginas de 50 reportes, búsqueda y filtros de estado y tipo **sobre la página actual**. Los reportes y las notas persisten en un archivo JSON. Los datos de contacto y las notas nunca se exponen en el portal público. La clave de gestión solo permanece en memoria del navegador: se elimina al salir o recargar. No se guarda en cookies ni en localStorage.

No hay correo automático, subida de archivos, cuentas individuales ni seguimiento público de referencias. El equipo puede contactar manualmente a quienes hayan dejado su correo. Es una primera versión de gestión compartida con una clave de equipo, no un sistema de permisos individuales o un registro de auditoría.

## Configuración

| Variable          | Predeterminado              | Uso                                                                                                |
| ----------------- | --------------------------- | -------------------------------------------------------------------------------------------------- |
| `CRM_ADMIN_TOKEN` | obligatorio                 | Clave aleatoria de al menos 32 caracteres para gestión.                                            |
| `CRM_HOST`        | `127.0.0.1`                 | Interfaz de escucha; usa `0.0.0.0` únicamente detrás de la infraestructura de publicación elegida. |
| `CRM_PORT`        | `4330`                      | Puerto HTTP.                                                                                       |
| `CRM_ORIGIN`      | `http://127.0.0.1:<puerto>` | Origen exacto del portal público, por ejemplo `https://comentarios.example.com`.                   |
| `CRM_DATA_FILE`   | `crm/.data/reports.json`    | Ruta al archivo JSON persistente; usa un volumen durable en producción.                            |

El servidor comprueba el origen de las escrituras. Un origen incorrecto devuelve 403: configura `CRM_ORIGIN` con la dirección que verán los usuarios, sin rutas. No permite CORS entre dominios.

## Publicarlo para los usuarios de Castor

1. Ejecuta este servicio con Node bajo un supervisor de procesos o tu plataforma de despliegue.
2. Configura la clave por el gestor de secretos de esa plataforma y monta un volumen para `CRM_DATA_FILE`.
3. Publica detrás de un proxy HTTPS y ajusta `CRM_ORIGIN` al dominio real. La clave viaja en un encabezado Bearer; HTTPS es necesario fuera de localhost.
4. Verifica `/health`, envía un reporte y comprueba que aparece en `/admin` y que sigue allí al reiniciar.
5. Comparte la dirección del formulario con los usuarios o añádela al menú de ayuda de tu distribución de Castor. Esta implementación no modifica ni publica una nueva distribución del escritorio.

El formulario permite diez intentos por dirección de conexión cada diez minutos; el límite vive en memoria. Detrás de un proxy, las conexiones pueden compartir ese límite. No se confía en `X-Forwarded-For`: configura límites por cliente en el proxy para un portal público. Las direcciones se usan solo para ese límite temporal, no se guardan en el archivo de reportes. Un despliegue con múltiples instancias necesita límites compartidos y almacenamiento adecuado; esta versión está pensada para una instancia.

No solicites contraseñas, claves API ni datos sensibles en los reportes. Define una política de privacidad y retención acorde al despliegue. Para una copia consistente, detén el servicio antes de copiar su carpeta de datos; protege los respaldos igual que los datos originales. El administrador del almacenamiento puede aplicar su política de borrado; no se incluye una operación de borrado desde la interfaz.

## API

- `POST /api/reports`: crea un reporte. JSON: `kind` (`bug`, `recomendacion`, `experiencia`), `title`, `description`, y opcionalmente `steps`, `expected`, `version`, `platform`, `name`, `email`, `consent`. Devuelve solo `id` y `status`.
- `GET /api/admin/reports?page=1`: listado privado paginado. Requiere `Authorization: Bearer <clave>`.
- `PATCH /api/admin/reports/:id`: seguimiento privado con JSON `status`, `priority`, `notes`. Requiere el mismo encabezado y un `Origin` válido.

El almacenamiento se escribe mediante reemplazo atómico de un archivo JSON; el navegador presenta el contenido como texto, sin interpretar HTML. El servidor limita tamaño de solicitudes, longitudes y valores admitidos, aplica CSP y no registra cuerpos ni claves.

## Validación realizada

La suite de integración cubre creación anónima y con correo, permisos de lectura y actualización, persistencia tras reinicio, estados y notas, validación, consentimiento, origen, límites, paginación y publicación de activos con CSP. Además se verificó con Chromium el envío completo, confirmación, acceso de gestión, guardado y recarga del seguimiento, cierre de sesión y el formulario a 390 px de ancho.

### Repetir la comprobación en navegador

La comprobación opcional usa Playwright del proyecto de escritorio y un Chromium instalado. Desde `orchestor/desktop/ui`, ejecuta `bun install --frozen-lockfile` para preparar Playwright. Luego, desde `crm/`, ejecuta `npm run test:browser`. Por defecto utiliza `/usr/bin/chromium`; puedes cambiarlo con `CRM_CHROMIUM`. Necesita el puerto local 4331 libre, utiliza un archivo JSON temporal y una clave aleatoria temporal, y guarda capturas de comprobación en `/tmp/castor-crm-admin.png` y `/tmp/castor-crm-mobile.png`. No modifica datos reales.

### Almacenamiento en archivos

Ejecuta **un solo proceso del CRM por archivo de datos**, en un disco local o volumen con reemplazo atómico de archivos. Esta versión carga y reescribe el documento completo en cada cambio; está destinada a un volumen moderado de comentarios. Las escrituras de un mismo proceso se serializan y se guarda primero un archivo temporal antes de reemplazar el documento completo. Si el JSON está dañado o tiene un formato desconocido, el servicio rechaza su lectura y no lo sobrescribe. Restaura una copia verificada antes de reiniciar.

Configura `CRM_DATA_FILE` al actualizar un despliegue anterior. Los archivos de almacenamiento de versiones anteriores se conservan intactos, pero no se importan automáticamente al nuevo formato.
