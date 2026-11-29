# Correo de la cuenta — 29 de noviembre de 2026

Implementado en esta carpeta de trabajo. El login GitHub de escritorio conserva
su flujo; no se añadió ningún método de entrada ni se modificó el asistente de IA.

## Cambios

- **Cuenta y ajustes** visible en el riel. **Cuenta** es la primera sección de
  Ajustes: nombre, usuario GitHub, correo actual, formulario y cierre de sesión.
  El resumen de cuenta de Vincular también lleva a Ajustes.
- Aviso pequeño, descartable y sin bloqueo para quien no tiene correo o conserva
  el de GitHub. Se registra una sola presentación por usuario e instalación;
  sin acceso al almacenamiento, una por ejecución.
- Estados tomados de Supabase Auth: sin correo, correo de GitHub, confirmado,
  sin confirmar y `new_email` pendiente. No se infiere confirmación por haber
  enviado el mensaje. Reenvío con `resend(type: 'email_change')`; errores de
  destinatario no autorizado, dirección ocupada, envío limitado y conexión.
- `getUser()` solo al pulsar **Actualizar estado** o al volver con un cambio
  pendiente. Sin intervalos, sondeos ni nuevas suscripciones de red. El escritorio
  reutiliza la suscripción Auth existente. Se impiden peticiones simultáneas y
  se descartan resultados que llegan después de salir o cambiar de sesión.
- La misma sección se reutiliza en **Cuenta** del móvil, tanto para FDE como
  para empresario. Se conserva el cierre de sesión y limpieza propios de cada
  vista. No se cambió el acceso móvil previo (correo/QR), ni se implementó otro
  login para Android. La identidad GitHub se muestra solo si Auth la entrega;
  no se inventa a partir del nombre del perfil.

## Retorno de confirmación

`updateUser` y `resend` pasan `emailRedirectTo` con la variable pública
`VITE_URL_CONFIRMACION_CORREO`. Se rechazan destinos sin HTTPS, credenciales,
parámetros, fragmentos y loopback. Sin esa configuración no se envía nada.
La app no puede inspeccionar la lista remota de URLs permitidas: hay que
configurarla y reemplazar la Site URL inexistente como explica la guía.

Se entrega `prototipo/correo-confirmado.html`, incluida en `bun run build`.
Es una página estática propia con los tokens de `app.css`, CSP restrictiva,
sin referer, sin Supabase SDK, sin analíticas y sin llamadas de autenticación.
El script elimina query y fragmento, descarta tokens/códigos y muestra un error
genérico si Supabase devolvió uno. Nunca anuncia confirmación basándose solo en
haber recibido un retorno ni convierte el enlace en un nuevo método de entrada.

Supabase verifica antes de redirigir. En otro dispositivo se puede confirmar el
enlace, pero esta página no abre una sesión allí ni canjea PKCE. Hay que volver
a la app con sesión y actualizar; con cambio seguro puede faltar el enlace de
la otra bandeja. El orden del servidor público de Auth fue revisado; falta probar
el recorrido real con la configuración del proyecto. Si el enlace caducó o falta
su estado de flujo, se reenvía y se comprueba el estado desde la app.

Guía para la persona: [docs/correo.md](../correo.md), con fuentes públicas de
Supabase, SMTP propio, destinatarios admitidos, límites y publicación del retorno.
Solo existe un correo por usuario: no hay correos secundarios, tablas, SQL,
migraciones ni cambios de roles. Admitir varios correos requeriría un diseño
adicional y verificación propia; no forma parte de esta implementación.

## Verificación

| Comando en `prototipo/` | Resultado |
| --- | --- |
| `bun test src` | 356 aprobadas, 0 fallidas, 74 archivos |
| `bun run check` | 0 errores, 0 advertencias; ningún archivo de código supera 950 líneas |
| `bun run build` | Correcto; incluye escritorio, móvil y página de retorno |
| `bun run build:movil` | Correcto; compilación móvil independiente |
| `git diff --check` | Correcto |
| Detector de diseño sobre las superficies de Cuenta modificadas | Sin hallazgos |

Las pruebas cubren interpretación de Auth, pendiente restaurado, correo actual
conservado, reenvío al destino pendiente, confirmación consultada, validación de
direcciones y retorno HTTPS, límites y errores, aviso persistente o almacenamiento
bloqueado, solicitudes duplicadas, respuestas tardías y limpieza de URL sin
persistir sesiones ni reflejar texto remoto. Se mantienen las pruebas del login.

## Pendiente y límites

- La administración debe elegir el alojamiento HTTPS, publicar el retorno,
  configurar la variable, autorizar la URL y configurar SMTP. No se inventó un
  dominio ni se desplegó nada. La página se distribuye desde la compilación
  general; la compilación Android separada no necesita alojarla localmente.
- No se enviaron correos, no se inició OAuth ni se usaron cuentas o servicios
  reales. Falta probar entrega, ambas confirmaciones, apertura en otro dispositivo
  y expiración con el proyecto configurado. La aplicación informa los errores;
  no puede evitar las cuotas del proveedor.
- No hubo verificación visual renderizada ni prueba en un dispositivo Android.
  Las comprobaciones estáticas de accesibilidad y compilación pasan; faltan las
  comprobaciones manuales con teclado, tamaños y ambos temas.
- No se midieron arranque, RSS ni instalador frente a una versión anterior.
  No hay dependencias nuevas, servidores, intervalos ni trabajo periódico para
  correo. El formulario sigue en las vistas de ajustes/perfil y la página de
  retorno es una entrada independiente; comparte el CSS base para no duplicarlo.
- No se tocó Rust: `cargo test --offline` no aplica. No se ejecutaron Node,
  Playwright, Electron, Chromium, instalaciones, migraciones ni escrituras de Git.

Decisiones sin consulta nocturna: reutilizar Auth con un único correo; conservar
la confirmación segura; exigir un retorno HTTPS propio; no intentar iniciar sesión
en el dispositivo que abre el enlace. Las instrucciones operativas están completas;
los valores y la entrega reales requieren la configuración de la administración.
