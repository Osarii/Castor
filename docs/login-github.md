# GitHub en Quimera de escritorio

La app usa GitHub → Supabase → retorno local con PKCE. No hace falta crear
una contraseña de Quimera. La configuración siguiente la hace la persona
administradora; esta entrega no modifica servicios reales.

## Configuración manual

1. Abrí el proyecto correcto en el Dashboard de Supabase. En **Authentication →
   Sign In / Providers → GitHub**, copiá **Callback URL**. Habitualmente es
   `https://<project-ref>.supabase.co/auth/v1/callback`; usá el valor mostrado
   por tu proyecto, especialmente si tiene un dominio personalizado.
2. En GitHub abrí **Settings → Developer settings → OAuth Apps → New OAuth App**
   ([formulario oficial](https://github.com/settings/applications/new)).
3. **Application name**: `Quimera`. **Homepage URL**: la URL HTTPS real del sitio
   de Quimera que administres. No uses deska.dev. **Authorization callback URL**:
   pegá la Callback URL de Supabase del paso 1, no el retorno local. Dejá
   **Enable Device Flow** sin marcar y pulsá **Register application**.
4. Copiá **Client ID** y pulsá **Generate a new client secret**. Pegalos únicamente
   en los campos de GitHub de Supabase. Activá **GitHub Enabled** y guardá.
   Nunca pongas el Client Secret en archivos, variables VITE, capturas o commits.
5. En Supabase, **Authentication → URL Configuration → Redirect URLs → Add URL**,
   añadí `http://127.0.0.1:47613/auth/callback` y guardá. Añadí también
   `http://127.0.0.1:47613/auth/callback?intento=*`: la app incorpora un
   identificador aleatorio por intento y esa entrada admite su query en
   versiones de Auth que comparan toda la URL. La ruta y el puerto permanecen
   fijos. No cambies Site URL ni elimines las URLs existentes del móvil.
6. Conservá la configuración local existente de `VITE_SUPABASE_URL` y
   `VITE_SUPABASE_ANON_KEY`. La persona escribe sus valores fuera del repositorio.
   La clave pública/anon no es el Client Secret ni una clave service_role.
7. Para admitir usuarios nuevos, comprobá que **Allow new users to sign up**
   esté habilitado en Authentication. No cambies SQL, RLS, triggers ni roles.

El procedimiento de OAuth sigue la [guía oficial de GitHub en Supabase](https://supabase.com/docs/guides/auth/social-sign-in/auth-github).
La query permitida sigue la [configuración de Redirect URLs](https://supabase.com/docs/guides/auth/redirect-urls).

## Cuentas existentes y correo

Las sesiones guardadas siguen funcionando. Al volver a entrar se ofrece solo
GitHub. Supabase puede unir automáticamente la identidad GitHub con un usuario
de correo existente si coincide el correo que recibe del proveedor; requiere
correos únicos y aplica sus verificaciones de identidad. Al vincular puede
eliminar identidades de correo no confirmadas para prevenir apropiaciones.
No prometas una unión si los correos son distintos, no están verificados o son
de SAML. No hay migración ni reasignación de trabajos implementada aquí.
Ver [identidades y unión automática](https://supabase.com/docs/guides/auth/identities).

En **Ajustes → Correo** se muestra el correo actual, incluido el proporcionado
por GitHub. Añadir o cambiar llama `supabase.auth.updateUser({ email })`.
Hay que confirmar el mensaje recibido; con Secure Email Change también puede
exigirse confirmar en la dirección anterior. La app muestra el correo que
Supabase devuelve y actualiza la sesión al recibir el cambio confirmado.
Cambiar el correo no fusiona dos usuarios ni concede rol FDE.
Ver [updateUser](https://supabase.com/docs/reference/javascript/auth-updateuser).

## Comprobación manual pendiente

Desde la app nativa, probar una cuenta GitHub nueva y otra ya vinculada; el
navegador predeterminado debe devolver a `127.0.0.1:47613`. El receptor solo
existe durante ese intento, dura hasta 180 segundos y admite un retorno válido.
Cancelar libera el puerto; una petición inválida no consume el intento.
El canje final muestra «Completando tu sesión…» y termina sin interrupciones.

Probar proveedor apagado, denegación, puerto ocupado, cancelación y vencimiento.
Una cuenta sin `perfiles.rol = 'fde'` entra al escritorio, pero ve un aviso en
Trabajos y teléfono y en reportes privados, sin consultas de clientes. Solo la
administración habilita consultores por el procedimiento existente. Las
políticas de nube siguen siendo la autoridad de acceso.

Probar confirmación de correo, cerrar/reabrir la app y cerrar sesión. El portal
público de reportes permanece accesible sin iniciar sesión. Android no cambia;
su incorporación a GitHub queda pendiente.
