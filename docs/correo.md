# Vincular un correo en Quimera

El acceso de escritorio sigue siendo con GitHub. En **Cuenta y ajustes → Cuenta**
se ve el usuario de GitHub y el correo actual. Podés añadir o cambiar ese correo,
confirmarlo desde tu bandeja y consultar el resultado con **Actualizar estado**.
En móvil está en **Cuenta**, debajo de los datos del perfil.

Hay un solo correo por usuario en Supabase Auth. El correo de GitHub puede aparecer
desde el primer acceso; cambiarlo no cambia tu usuario, tus trabajos ni tu rol.
El aviso de correo se muestra una vez por cuenta en esta instalación y se puede
descartar. Si se bloquea el almacenamiento, se recuerda durante esa ejecución.

## Preparación por quien administra el proyecto

1. Publicá la página `correo-confirmado.html` generada por `bun run build`, con
   sus archivos referenciados de `dist/assets`, en un sitio **HTTPS propio**.
   La página es estática: no necesita servidor de aplicación, secretos ni base
   de datos. No publiques `.env.local`. No agregues analíticas ni scripts externos
   a esta página y evitá registrar los parámetros de las visitas en el alojamiento.
2. En `.env.local` de la app definí `VITE_URL_CONFIRMACION_CORREO` con la dirección
   completa de esa página publicada. No uses localhost, parámetros ni fragmentos.
   Volvé a compilar las aplicaciones que vayas a distribuir. Esa variable es pública.
3. En Supabase → Authentication → URL Configuration agregá esa misma URL en
   **Redirect URLs**, sin comodines amplios. Cambiá también la **Site URL** de
   `http://localhost:3000` por un sitio HTTPS que realmente controles. Conservá
   las URLs de retorno de GitHub que ya funcionan.
4. En Email Templates → **Change Email Address**, conservá el enlace
   `{{ .ConfirmationURL }}`. Ese enlace verifica en Supabase y luego vuelve al
   destino que la app pasa como `emailRedirectTo`. No lo sustituyas por SiteURL.
   Mantené **Secure Email Change**: normalmente hay que confirmar en la dirección
   anterior y en la nueva. No desactives la confirmación para evitar configurar el envío.
5. Configurá **SMTP propio** en Authentication → SMTP Settings: servidor,
   puerto, usuario, contraseña, dirección remitente y nombre. Esos secretos van
   solo en Supabase, nunca en variables `VITE_`. Seguí las instrucciones del
   proveedor para verificar el dominio y sus registros de correo.
6. Revisá Authentication → Rate Limits y los límites de tu proveedor. Probá con
   una cuenta de prueba autorizada: cambio, ambas confirmaciones, regreso a la
   app, actualización y reenvío. No hace falta añadir contraseñas, magic links,
   otro botón de login, tablas ni SQL.

La URL de retorno debe estar permitida en Supabase; si no lo está, Supabase puede
usar la Site URL. La app valida el formato antes de enviar, pero no puede comprobar
la configuración del panel. [Documentación de redirecciones](https://supabase.com/docs/guides/auth/redirect-urls).

## Por qué puede no llegar el mensaje

El envío incluido por defecto es para pruebas: solo acepta direcciones de miembros
del equipo de la organización del proyecto. Tener una cuenta en tu app no autoriza
esa dirección. La documentación consultada el 29 de noviembre de 2026 indica
**dos mensajes por hora para todo el proyecto**, sin garantía de entrega. Para
usuarios reales hace falta SMTP propio. Al configurarlo, Supabase indica un límite
inicial de 30 mensajes por hora, ajustable; el proveedor también puede restringir
destinatarios o volumen. [SMTP de Supabase](https://supabase.com/docs/guides/auth/auth-smtp).

Un cambio seguro puede necesitar varios mensajes y consumir la cuota rápidamente.
Un error 429 significa que se alcanzó un límite: esperá antes de reintentar y
consultá los valores del panel. El reenvío no evita los límites. Revisá también
spam y desactivá el seguimiento de enlaces del proveedor: puede alterar los
enlaces de un solo uso. [Límites](https://supabase.com/docs/guides/auth/rate-limits),
[plantillas y enlaces](https://supabase.com/docs/guides/auth/auth-email-templates).

## Qué pasa al abrir el enlace

Supabase comprueba el enlace antes de enviar el navegador a nuestra página.
La página pide volver a Cuenta y actualizar el estado: no anuncia éxito sin
consultar Auth, no guarda sesiones y elimina códigos y fragmentos de la barra
de direcciones. Una primera confirmación puede dejar el cambio todavía pendiente.
Si hubo un error, explica cómo revisar y reenviar sin mostrar respuestas privadas.

Se puede abrir el enlace en otro dispositivo: la verificación la realiza Supabase;
la página no intenta iniciar sesión allí ni canjear el código PKCE, que pertenece
al flujo original. Volvé a la app que ya tiene tu sesión: al recuperar el foco
actualiza los cambios pendientes, o podés pulsar **Actualizar estado**. Si tu sesión
caducó, volvé a entrar con GitHub. Esta decisión se apoya en el orden de
[verificación del servidor de Auth](https://github.com/supabase/auth/blob/master/internal/api/verify.go)
(confirma el cambio antes del retorno); requiere validación con la configuración
real del proyecto. Si el enlace venció, reenviá desde la app y usá el más reciente.

Sin publicar y autorizar la página, la configuración está incompleta. La app
rechaza los envíos si falta `VITE_URL_CONFIRMACION_CORREO`, en lugar de enviarlos
con el retorno inexistente. No se modificó ningún servicio remoto en esta tarea.
