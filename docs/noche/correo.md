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

`VITE_URL_CONFIRMACION_CORREO` es opcional: ausente o vacía, `updateUser` y
`resend` envían sin `emailRedirectTo`, usando el retorno configurado en Auth.
Si se define, se valida y se pasa como destino; se rechazan URLs sin HTTPS,
con credenciales, parámetros, fragmentos o loopback. La ayuda compartida por
escritorio y móvil explica volver a Quimera y pulsar **Actualizar estado** aunque
la página final no cargue. No interpreta el error del navegador como éxito.
La app no puede inspeccionar la lista remota de URLs permitidas.

Se entrega `prototipo/correo-confirmado.html`, incluida en `bun run build`.
Es una página estática propia con los tokens de `app.css`, CSP restrictiva,
sin referer, sin Supabase SDK, sin analíticas y sin llamadas de autenticación.
El script elimina query y fragmento, descarta tokens/códigos y muestra un error
genérico si Supabase devolvió uno. Nunca anuncia confirmación basándose solo en
haber recibido un retorno ni convierte el enlace en un nuevo método de entrada.

Se revisó nuevamente el servidor público de Auth: `verifyGet` procesa
`emailChangeVerify` en una transacción antes de redirigir. Un fallo al cargar el
destino no revierte una confirmación ya guardada; un error dentro de la transacción
sí puede impedirla. Con cambio seguro puede faltar la otra confirmación.
La página no abre sesión ni canjea PKCE; hay que volver a la app y actualizar.
La fuente y los límites de lo comprobado están en la guía. Falta probar el
recorrido real y conocer la versión/configuración desplegada del proyecto.

Guía para la persona: [docs/correo.md](../correo.md), con fuentes públicas de
Supabase, SMTP propio, destinatarios admitidos, límites y publicación del retorno.
Solo existe un correo por usuario: no hay correos secundarios, tablas, SQL,
migraciones ni cambios de roles. Admitir varios correos requeriría un diseño
adicional y verificación propia; no forma parte de esta implementación.

## Verificación

| Comando en `prototipo/` | Resultado |
| --- | --- |
| `bun test src` | 357 aprobadas, 0 fallidas, 74 archivos |
| `bun run check` | 0 errores, 0 advertencias; ningún archivo de código supera 950 líneas |
| `bun run build` | Correcto; incluye escritorio, móvil y página de retorno |
| `git diff --check` | Correcto |

Las pruebas cubren interpretación de Auth, pendiente restaurado, correo actual
conservado, reenvío al destino pendiente, confirmación consultada, validación de
direcciones, retorno opcional vacío y rechazo de URLs configuradas inválidas,
límites y errores, aviso persistente o almacenamiento
bloqueado, solicitudes duplicadas, respuestas tardías y limpieza de URL sin
persistir sesiones ni reflejar texto remoto. Se mantienen las pruebas del login.

## Pendiente y límites

- Para probar hoy no se necesita alojamiento ni la variable: el correo incluido
  solo permite destinatarios del equipo y tiene una cuota publicada de dos
  mensajes por hora por proyecto. Para usuarios reales se necesita SMTP propio;
  publicar y autorizar la página es una mejora opcional. No se inventó un dominio
  ni se desplegó nada. La página se distribuye desde la compilación general;
  la compilación Android separada no necesita alojarla localmente.
- No se enviaron correos, no se inició OAuth ni se usaron cuentas o servicios
  reales. Falta probar entrega, ambas confirmaciones, apertura en otro dispositivo
  y expiración con el proyecto configurado. La aplicación informa los errores;
  no puede evitar las cuotas del proveedor.
- No hubo verificación visual renderizada ni prueba en un dispositivo Android.
  Las comprobaciones estáticas de accesibilidad y compilación pasan; faltan las
  comprobaciones manuales con teclado, tamaños y ambos temas. En esta corrección
  no se repitieron la compilación móvil independiente ni el detector de diseño
  registrados en la implementación anterior.
- No se midieron arranque, RSS ni instalador frente a una versión anterior.
  No hay dependencias nuevas, servidores, intervalos ni trabajo periódico para
  correo. El formulario sigue en las vistas de ajustes/perfil y la página de
  retorno es una entrada independiente; comparte el CSS base para no duplicarlo.
- No se tocó Rust: `cargo test --offline` no aplica. No se ejecutaron Node,
  Playwright, Electron, Chromium, instalaciones, migraciones ni escrituras de Git.

Decisiones sin consulta nocturna: reutilizar Auth con un único correo; conservar
la confirmación segura; permitir omitir el retorno propio y seguir rechazando uno
configurado pero inválido; no intentar iniciar sesión en el dispositivo que abre
el enlace. Los valores y la entrega reales requieren la configuración de la
administración. Duda pendiente: versión y configuración de Auth desplegadas.
