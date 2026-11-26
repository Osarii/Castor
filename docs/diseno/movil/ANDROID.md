# Castor móvil en Android (macOS Intel)

El crate `prototipo/movil-tauri/` es independiente del escritorio. La app carga `movil.html` compilado como `dist-movil/index.html`. Usa los datos reales de Supabase configurados en `prototipo/.env.local` (`VITE_SUPABASE_URL` y `VITE_SUPABASE_ANON_KEY`).

## Preparar la Mac

1. Descargá **Android Studio para Mac con procesador Intel** desde [Android Developers](https://developer.android.com/studio) e instalalo en `/Applications`. Incluye el JDK (JetBrains Runtime); no hace falta otro Java. Reservá aproximadamente 2 GB para la descarga y 3–4 GB instalado.
2. En Android Studio, abrí **Settings → Languages & Frameworks → Android SDK → SDK Platforms** e instalá una plataforma Android estable (API 24 o superior). En **SDK Tools**, marcá **Android SDK Platform-Tools**, **Android SDK Build-Tools**, **Android SDK Command-line Tools (latest)** y **NDK (Side by side)**. Elegí NDK r28 o superior. El SDK básico ocupa aproximadamente 1 GB y el NDK otros 1–2 GB; Gradle y Cargo pueden sumar varios GB de caché.
3. En una terminal zsh, configurá el entorno para esta sesión:

   ```sh
   export JAVA_HOME="/Applications/Android Studio.app/Contents/jbr/Contents/Home"
   export ANDROID_HOME="$HOME/Library/Android/sdk"
   export NDK_HOME="$(find "$ANDROID_HOME/ndk" -mindepth 1 -maxdepth 1 -type d | sort | tail -n 1)"
   export PATH="$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$PATH"
   java -version
   test -d "$NDK_HOME"
   rustup target add aarch64-linux-android
   ```

   Guardá los `export` en `~/.zshrc` si querés repetir compilaciones. `rustup target add` descarga aproximadamente 100–200 MB. No se instaló ningún componente Android al preparar este repositorio.

## Inicializar y compilar

Desde `prototipo/`:

```sh
bun install
bun run android:init:movil
bun run android:build:movil
```

`android:init:movil` genera `movil-tauri/gen/android/`; ejecutalo una vez. El build agrega `android.permission.CAMERA` al manifiesto generado para `getUserMedia` del lector QR. La app solicita el permiso al abrir el escáner. El comando compila únicamente `aarch64` y produce un APK de release sin firmar en `movil-tauri/gen/android/app/build/outputs/apk/`.

## Firmar el APK arm64

Creá una clave privada fuera del repositorio; conservá el archivo y su contraseña para las siguientes versiones:

```sh
mkdir -p "$HOME/.android"
keytool -genkeypair -v -keystore "$HOME/.android/castor-upload.jks" -keyalg RSA -keysize 2048 -validity 10000 -alias castor
```

Luego, desde `prototipo/`, alineá y firmá el APK. `apksigner` solicita la contraseña sin dejarla en el historial:

```sh
BUILD_TOOLS="$(find "$ANDROID_HOME/build-tools" -mindepth 1 -maxdepth 1 -type d | sort | tail -n 1)"
APK="$(find movil-tauri/gen/android/app/build/outputs/apk -type f -name '*release-unsigned.apk' -print -quit)"
test -n "$APK" && test -d "$BUILD_TOOLS"
"$BUILD_TOOLS/zipalign" -f -p 4 "$APK" /tmp/castor-arm64-alineado.apk
"$BUILD_TOOLS/apksigner" sign --ks "$HOME/.android/castor-upload.jks" --ks-key-alias castor --out ./castor-arm64-firmado.apk /tmp/castor-arm64-alineado.apk
"$BUILD_TOOLS/apksigner" verify --verbose ./castor-arm64-firmado.apk
```

El resultado es `prototipo/castor-arm64-firmado.apk`. Guardalo o movelo fuera del repositorio después de verificarlo. La [guía de Tauri sobre Android](https://v2.tauri.app/start/prerequisites/) detalla los requisitos y la [referencia de la CLI](https://v2.tauri.app/reference/cli/) documenta `android init` y `android build`.
