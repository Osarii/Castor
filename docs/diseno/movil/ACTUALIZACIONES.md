# Actualizaciones de Quimera Android

La app consulta `movil.json` del bucket público `actualizaciones` al abrir y al volver a primer plano, como máximo una vez cada 15 minutos. Si hay una versión mayor, ofrece abrir el APK en el navegador del sistema. Android le pide a la persona confirmar la instalación.

## Preparación única

1. En Supabase Storage, creá el bucket `actualizaciones` y marcá **Público**. Usá el panel de Supabase para subir archivos con una cuenta dueña del proyecto; no agregues políticas de escritura para `anon` ni `authenticated`. El manifiesto y el APK serán legibles por cualquiera que tenga el enlace.
2. Creá una clave propia fuera del repositorio. La persona que la administra elige la contraseña y conserva el archivo y la contraseña para todas las versiones:

   ```sh
   keytool -genkeypair -v -keystore "$HOME/.android/castor-upload.jks" -keyalg RSA -keysize 2048 -validity 10000 -alias castor
   ```

3. Configurá `ANDROID_HOME` según [ANDROID.md](ANDROID.md). La capacidad de Tauri permite abrir solo APK del bucket en `gtfgzdrdlaviiflsxanb.supabase.co`; si cambia `VITE_SUPABASE_URL`, actualizá también `movil-tauri/capabilities/default.json` antes de compilar.

## Publicar una versión

Desde `prototipo/`:

```sh
bun movil-tauri/preparar-version.ts 0.2.0 "Cambios visibles para quien usa Quimera"
bun run android:build:movil
CASTOR_KEYSTORE="$HOME/.android/castor-upload.jks" zsh movil-tauri/firmar-apk.sh
```

`firmar-apk.sh` pide la contraseña al ejecutar `apksigner`; no se guarda en el repositorio. Si falta `CASTOR_KEYSTORE`, usa `~/.android/debug.keystore` y avisa que el APK resultante es **solo de prueba**. Si la clave propia usa otro alias, configurá `CASTOR_KEY_ALIAS`.

Revisá `movil-tauri/gen/publicar/`: debe contener `quimera-0.2.0.apk` y `movil.json` con el mismo nombre. Desde el panel de Storage, subí **primero el APK** al bucket `actualizaciones` y comprobá que su URL pública descarga el archivo. **Después** subí `movil.json` al mismo bucket; este último paso activa el aviso en las apps instaladas. Conservá la misma clave para permitir la actualización sobre una instalación anterior.
