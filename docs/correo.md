# Vincular un correo en Quimera

En escritorio entrás con GitHub. En **Cuenta y ajustes → Cuenta** podés añadir
o cambiar el correo y consultar **Actualizar estado**. En móvil está en **Cuenta**.
Hay un solo correo por usuario en Auth: cambiarlo conserva tus trabajos y tu rol.
El aviso se muestra una vez por cuenta e instalación y se puede descartar.

## Lo mínimo para probar hoy, sin publicar una página

1. Usá la app con Supabase y tu sesión configurados. Podés dejar
   `VITE_URL_CONFIRMACION_CORREO` ausente o vacía: tanto el cambio como el reenvío
   se envían sin `emailRedirectTo`. No necesitás alojar una página.
2. Con el correo por defecto de Supabase, probá solo con direcciones de miembros
   del equipo de la organización del proyecto. Registrarse en Quimera no autoriza
   una dirección. El servicio de prueba tiene un límite publicado de **dos mensajes
   por hora por proyecto**, modificable sin aviso y sin garantía de entrega.
   Un cambio seguro puede consumir varios mensajes. Para destinatarios reales
   necesitás SMTP propio. [Restricciones del envío incluido](https://supabase.com/docs/guides/auth/auth-smtp).
3. Conservá `{{ .ConfirmationURL }}` en Email Templates → **Change Email Address**
   y mantené **Secure Email Change**. Solicitá el cambio desde Cuenta y abrí los
   enlaces recibidos; puede hacer falta confirmar en ambas direcciones.
4. Sin destino explícito, Auth usa su retorno configurado (Site URL). Si esa página
   no existe o el navegador muestra un error al cargarla, volvé a Quimera y pulsá
   **Actualizar estado**. No hace falta que la página final cargue para procesar
   la confirmación en Auth. El error del navegador tampoco demuestra que haya
   funcionado: comprobá el estado en la app. Si sigue pendiente, revisá la otra
   bandeja o reenviá y usá el enlace más reciente.

No hace falta añadir otro acceso, contraseñas, tablas ni SQL. No cambies las URLs
del login GitHub que ya funcionan. [Retornos de Auth](https://supabase.com/docs/guides/auth/redirect-urls).

## Qué está comprobado sobre la confirmación

En el [servidor público de Auth, `verify.go`](https://github.com/supabase/auth/blob/master/internal/api/verify.go),
consultado el 29 de noviembre de 2026, `verifyGet` ejecuta `emailChangeVerify`
dentro de `db.Transaction` antes de `http.Redirect`. La primera confirmación
segura puede guardar solo la aceptación de un enlace; al completar los requisitos
se llama a `ConfirmEmailChange`. Un fallo posterior al cargar la página de destino
no deshace esa transacción. Un enlace inválido o vencido, o un error dentro de la
transacción (incluido un estado PKCE faltante), puede impedir la confirmación.

Esto comprueba el orden en ese código público, no la versión ni la configuración
del proyecto real. No se enviaron correos ni se probaron servicios reales en esta
tarea. La app solo anuncia el estado que devuelve Auth, nunca éxito por abrir un
enlace. Si lo abrís en otro dispositivo, regresá a la app con tu sesión: al volver
actualiza cambios pendientes o podés pulsar **Actualizar estado**. Si la sesión
caducó, entrá de nuevo con GitHub.

## Mejoras para usuarios reales

### SMTP propio

Configurá Authentication → SMTP Settings con servidor, puerto, usuario,
contraseña y remitente de tu proveedor. Esos secretos van solo en Supabase,
nunca en variables `VITE_`. Verificá el dominio y los registros de correo según
el proveedor. Supabase publica un límite inicial de 30 mensajes por hora con
SMTP propio, ajustable en Rate Limits; revisá también las cuotas del proveedor.
[Configuración de SMTP](https://supabase.com/docs/guides/auth/auth-smtp).

Ante un error 429, esperá y revisá los límites; reenviar no los evita. Revisá spam
y desactivá el seguimiento de enlaces del proveedor, que puede alterar enlaces
de un solo uso. [Límites](https://supabase.com/docs/guides/auth/rate-limits),
[plantillas](https://supabase.com/docs/guides/auth/auth-email-templates).

### Una página final publicada (opcional)

1. Publicá `correo-confirmado.html`, generada por `bun run build`, junto con sus
   archivos referenciados de `dist/assets`, en un sitio **HTTPS propio**. Es estática:
   no requiere servidor de aplicación ni secretos. No publiques `.env.local` ni
   añadas analíticas y evitá registrar parámetros de visitas en el alojamiento.
2. Definí `VITE_URL_CONFIRMACION_CORREO` en `.env.local` con la URL completa y
   recompilá las apps que distribuyas. Es pública. Si está configurada, la app exige
   HTTPS sin credenciales, parámetros, fragmentos ni loopback; una URL inválida
   bloquea el envío con una explicación. Para usar el retorno de Auth, quitá la
   variable o dejala vacía.
3. Autorizá la URL exacta en Authentication → URL Configuration → **Redirect URLs**,
   sin comodines amplios. Revisá también la **Site URL**, preferentemente un sitio
   HTTPS que controles. Conservá los retornos GitHub existentes. La app valida el
   formato local, pero no puede comprobar la lista remota; si el destino no está
   permitido, Auth puede usar Site URL.

La página orienta a volver a Cuenta; no anuncia éxito, no guarda sesiones, elimina
códigos y fragmentos de la barra y no canjea PKCE. Es una mejora para que el final
del recorrido sea claro, no un requisito para solicitar el cambio.

Antes de distribuir, probá con una cuenta autorizada la entrega, ambas
confirmaciones si corresponden, regreso a la app, actualización y reenvío.
