> Continuación: la sección de correo se amplió en [correo.md](correo.md).
> La configuración vigente del envío y del retorno está en [../correo.md](../correo.md).

# Login GitHub de escritorio

## Entrega

- Portado el login a Svelte 5: dos columnas, marca Quimera, tres curvas SVG
  animadas con CSS y formulario centrado con un único proveedor, GitHub.
  Usa tokens existentes; respeta pantalla angosta, tema, app oculta y movimiento
  reducido del sistema y de Quimera. Conserva el portal público.
- OAuth con Supabase, PKCE, `skipBrowserRedirect` y navegador predeterminado.
  Receptor Rust sin dependencias nuevas: enlaza solo `127.0.0.1:47613`, valida
  GET, Host, ruta exacta, identificador aleatorio y parámetros únicos. Limita
  lectura, espera 180 segundos y cierra tras un retorno válido, cancelación o
  vencimiento. Empieza a vencer desde que abre el puerto, aunque la interfaz
  no llegue a esperar. No registra códigos, tokens ni errores libres remotos.
- Estados de espera cancelable, canje final, error, puerto ocupado y proveedor
  desactivado. La configuración pública de Auth se consulta solo al pulsar
  GitHub, con límite de 15 segundos; no añade consultas al arranque. Los errores
  que llegan en fragmentos se convierten en un error fijo desde el navegador,
  sin reenviar el fragmento a Rust.
- Cualquier sesión autenticada entra. `esFde` deriva exclusivamente del rol
  de su perfil, sin promoción ni cierre forzado de cuentas que no son FDE.
  Trabajos y teléfono y los reportes privados no se montan sin permiso.
  Servicios de trabajos, QR, avisos, lanzamientos y reportes privados impiden
  las consultas de clientes antes de acceder a la nube. Se limpian cachés de
  clientes al salir y se descartan cargas que pertenecían a otra sesión.
- Ajustes → Correo muestra el actual, valida el nuevo y usa `updateUser({ email })`.
  Explica la confirmación y conserva el correo que devuelve Supabase. También
  permite cerrar sesión a quien no es consultor. Un error al salir conserva la
  sesión y permite reintentar. La suscripción de Auth actualiza el correo confirmado.
- Conservadas las sesiones almacenadas, las políticas existentes y el flujo
  móvil de autenticación. No hay cambios en `src/movil` ni `movil-tauri`.

La configuración y las condiciones de unión de cuentas están en
[login-github.md](../login-github.md). Las credenciales las introduce la persona
en GitHub/Supabase y en su configuración local; no se agregaron al repositorio.

## Verificación local

Comandos ejecutados con el prefijo `rtk`, sin descargar ni instalar paquetes:

| Comando | Resultado final |
| --- | --- |
| En `prototipo/`: `bun test src` | 347 aprobadas, 0 fallas, 72 archivos |
| En `prototipo/`: `bun run check` | 0 errores y 0 advertencias; límite de 950 líneas respetado |
| En `prototipo/`: `bun run build` | Correcto, Vite construye las entradas existentes |
| Desde la raíz: `cargo test --offline --manifest-path prototipo/src-tauri/Cargo.toml` | Compila; 57 aprobadas, 2 fallas por permisos del entorno |
| `git diff --check` | Correcto |
| Detector de diseño en login, Correo y App | Sin hallazgos |

Las dos pruebas Rust fallan al hacer `TcpListener::bind`, con `PermissionDenied`,
`Operation not permitted` (error del sistema 1):

- `auth_github::tests::cancelacion_y_plazo_liberan_listener`: prueba nueva de
  cancelación, vencimiento, liberación del puerto y retorno de un solo uso.
- `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`:
  prueba preexistente, con el mismo bloqueo de sockets locales.

No se omitieron ni desactivaron esas pruebas. Las pruebas puras de validación
del retorno Rust y de las URLs de apertura sí pasan. Para completar la
verificación de sockets hay que repetir el comando completo en un entorno que
permita escuchar en loopback; no se cambió `CARGO_TARGET_DIR`.

Las pruebas Bun usan dobles en memoria: acceso con y sin rol FDE, restauración,
espera, intento duplicado, cancelación, canje final, reintento, fallo de
dispositivos, cierre de sesión fallido, correo inválido y pendiente de
confirmación, proveedor apagado y bloqueo de consultas de clientes sin rol.

## Pendientes y decisiones

- **Android pendiente:** no se implementó login GitHub en Android. El cliente
  compartido conserva el flujo previo cuando el HTML tiene `app-movil-body`.
- No se ejecutaron OAuth real, correos de confirmación, migraciones, SQL, RLS,
  triggers, cambios de roles ni operaciones contra cuentas GitHub/Supabase.
  Solo se consultó documentación pública para los pasos de configuración.
- No se ejecutaron Node, Playwright, Electron ni Chromium; tampoco hubo
  instalación de dependencias ni operaciones de escritura de Git.
- Pendiente verificación visual renderizada en ambos temas y tamaños, y prueba
  nativa completa en macOS y Windows con el navegador predeterminado. Este
  entorno bloquea servidores locales; no se lanzó una app conectada a servicios
  reales para obtener capturas. No se verificó la apertura nativa en Windows.
- No se midieron arranque, RSS ni tamaño del instalador frente a una compilación
  anterior. Se eligieron SVG/CSS, dependencias existentes y un solo receptor
  temporal; no se añade un servidor ni sondeos OAuth permanentes al arranque.
- No se suministró un dominio propio para Homepage URL: la guía pide usar el
  real administrado por Quimera. Tampoco se verificaron restricciones de altas,
  SMTP, unión de identidades ni políticas particulares del proyecto remoto.
- Se protegieron también reportes privados porque contienen datos de clientes;
  el portal de envío y seguimiento público sigue disponible sin sesión.

No hay cambios de modelo de datos ni fusiones manuales de cuentas. Si GitHub
devuelve un correo distinto al de una cuenta anterior, la administración debe
revisar el caso por su procedimiento existente; cambiar el correo no transfiere
trabajos ni habilita a un consultor.
