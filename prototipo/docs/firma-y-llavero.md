# Firma local y llavero de Quimera

## Crear la identidad de firma

1. Abre **Acceso a Llaveros** en macOS. En la barra de menús, elige **Acceso a Llaveros → Asistente de Certificados → Crear un certificado**.
2. Escribe **Quimera** como nombre. Elige **Raíz autofirmada** como tipo de identidad y **Firma de código** como tipo de certificado. Crea el certificado en tu llavero de inicio de sesión y conserva su clave privada allí.
3. Ejecuta `security find-identity -v -p codesigning`. La lista de identidades válidas debe incluir `"Quimera"`. Si la identidad recién creada aparece como no válida por confianza, revisa el certificado en Acceso a Llaveros y configura la confianza para **Firma de código** en esa cuenta.

[Guía de Apple para crear certificados autofirmados](https://support.apple.com/es-lamr/guide/keychain-access/kyca8916/mac)

## Empaquetar y comprobar la firma

Desde `prototipo/`, ejecuta `bun run build:escritorio`. El script usa `APPLE_SIGNING_IDENTITY` si está definida. En macOS, si no recibe una identidad explícita ni un certificado de CI, busca la identidad local **Quimera** y le pasa su huella al empaquetador de Tauri. Si no existe, usa el certificado **Apple Development** de la Mac. Sin ninguno de los dos, Tauri usa la configuración habitual con `signingIdentity` en `null`.

Para desarrollo, ejecuta `bun run dev:escritorio` en lugar de `tauri dev`. Firma cada compilación con la misma identidad y el mismo identificador que la app instalada. La primera vez, macOS pide la contraseña del llavero: elige **Permitir siempre** para que recuerde el permiso en las siguientes.

Si hay varias identidades llamadas **Quimera**, elige una huella de la lista de `security find-identity` y pásala en `APPLE_SIGNING_IDENTITY`. Con una sola identidad también puedes ejecutar `APPLE_SIGNING_IDENTITY=Quimera bun run build:escritorio`.

Abre la **Quimera.app** empaquetada. Puedes inspeccionar cada build con `codesign -d -r- ruta/a/Quimera.app` y comparar el requisito designado. Con el mismo certificado y el mismo identificador de aplicación, macOS puede reconocer las builds sucesivas como la misma app. Una firma ad hoc identifica una build concreta. El certificado autofirmado está pensado para uso local. [Guía de firma de código de Apple](https://developer.apple.com/library/archive/documentation/Security/Conceptual/CodeSigningGuide/AboutCS/AboutCS.html)

## Primera lectura del token

El servidor embebido arranca sin pedir el token y el latido utiliza la copia en memoria. La primera operación que requiere credenciales, como cargar los proyectos de la sesión, consulta `quimera` con la cuenta `fde`. Si falta esa entrada, Quimera intenta recuperar `castor` y retira la entrada anterior únicamente después de que el llavero confirma la escritura de la nueva. macOS puede pedir autorización una vez para leer la entrada antigua. Si esa operación falla, la entrada anterior se conserva y Quimera puede volver a intentar la migración en otra sesión.

Las builds de depuración y las copias con `CASTOR_DATA_DIR` apuntando a otro directorio funcionan sin token ni credenciales de integración. Para verificar el comportamiento con una firma estable hace falta usar dos builds de producción firmadas con la misma identidad.
