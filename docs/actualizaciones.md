# Guía de Actualizaciones Automáticas de Quimera

Este documento detalla el funcionamiento, configuración y procedimiento de lanzamiento para las actualizaciones automáticas de **Quimera** (Tauri 2, Windows y macOS), utilizando el plugin oficial `@tauri-apps/plugin-updater`.

---

## 1. Arquitectura y Decisiones Técnicas

1. **Repositorio Privado vs. Público:**
   - El código fuente de Quimera reside en el repositorio privado `Osarii/Castor`. Debido a esto, la aplicación instalada en las máquinas de los usuarios no puede consultar ni descargar directamente desde los Releases de ese repositorio sin credenciales.
   - Para resolverlo, los artefactos de actualización (`.exe`, `.dmg`/`.app.tar.gz`, archivos de firma `.sig` y el manifiesto `latest.json`) se publican en un repositorio **público** dedicado: **`Osarii/releases`**.
   - El endpoint configurado en la app es:
     ```
     https://github.com/Osarii/releases/releases/latest/download/latest.json
     ```

2. **Seguridad y Firmas Criptográficas:**
   - Toda actualización descargada por Quimera es validada criptográficamente con `minisign` antes de instalarse.
   - La **llave pública** se incluye en el código de la app (`prototipo/src-tauri/tauri.conf.json` en `plugins.updater.pubkey`).
   - La **llave privada** se resguarda exclusivamente en los secretos de GitHub Actions y **NUNCA** se sube al control de versiones.

3. **Consentimiento del Usuario (Sin Descargas Silenciosas):**
   - La aplicación **no** descarga ni instala actualizaciones en segundo plano a espaldas del usuario.
   - Al iniciar, la app consulta discretamente si existe una versión más reciente.
   - Si hay una actualización disponible, muestra el aviso:  
     `Hay una versión nueva (x.y.z) · Actualizar`
   - Solo cuando el usuario presiona **«Actualizar»**, la app descarga el paquete con reporte de progreso en tiempo real, lo instala y reinicia la aplicación.
   - Si la comprobación o descarga falla por problemas de red o firma, se reporta el error real en pantalla y el usuario puede descartarlo para continuar trabajando sin interrupciones.

4. **Modo de Instalación en Windows:**
   - En Windows se utiliza el modo `passive` (`plugins.updater.windows.installMode: "passive"`), que muestra una barra de progreso nativa del instalador NSIS sin requerir que el usuario haga clic en múltiples ventanas de confirmación.

---

## 2. Instrucciones para Codex: Montar el Componente en la Interfaz

Para integrar el aviso de actualización en la pantalla principal o barra de navegación, basta con importar y colocar el componente `Actualizacion` en una sola línea dentro del layout o vista deseada:

```svelte
<script>
  import Actualizacion from '$lib/ui/Actualizacion.svelte';
</script>

<!-- Colocar preferiblemente en la parte superior o en el encabezado de la app -->
<Actualizacion />
```

El componente es autónomo:
- Al montarse consulta la existencia de versiones nuevas (configurable mediante la prop `autoConsultar={false}` si se prefiere invocar manualmente).
- Muestra los estados: *buscando*, *al día* (oculto por defecto para no hacer ruido visual, activable con `mostrarCuandoAlDia={true}`), *disponible*, *descargando* (con porcentaje y megabytes reales), *instalando* y *error* (con botón de reintentar y descartar).

---

## 3. Pasos EXACTOS para el Dueño de la Aplicación

Para dejar el sistema de actualización operativo, el dueño debe ejecutar los siguientes pasos una única vez:

### Paso 1: Crear el repositorio público de lanzamientos
1. Entrar a GitHub y crear un nuevo repositorio con el nombre **`releases`** bajo la cuenta `Osarii` (`https://github.com/Osarii/releases`).
2. Configurar el repositorio como **Público** (esto permite que los usuarios descarguen los instaladores y el archivo `latest.json` sin autenticación).
3. Puede inicializarse vacío o con un archivo `README.md` básico.

### Paso 2: Generar el par de llaves criptográficas
En la terminal de desarrollo (en la raíz de `prototipo/` o del proyecto), ejecutar el comando oficial de Tauri:

```bash
cd prototipo
bunx tauri signer generate -w ~/.tauri/castor.key
```

El asistente solicitará una contraseña para proteger la llave privada:
- Ingrese una contraseña segura y anótela (se usará como `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`).
- Si prefiere no usar contraseña, presione `Enter` dejándola vacía.

El comando creará dos archivos:
- Clave privada: `~/.tauri/castor.key`
- Clave pública: `~/.tauri/castor.key.pub` (también se imprimirá en la terminal con un formato como `dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk...`).

### Paso 3: Pegar la llave pública en `tauri.conf.json`
Abra el archivo `prototipo/src-tauri/tauri.conf.json` y reemplace el marcador `PEGAR_AQUI_LA_LLAVE_PUBLICA` con el contenido exacto de su llave pública:

```json
"plugins": {
  "updater": {
    "pubkey": "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDY4NTQy... (su llave real)",
    "endpoints": [
      "https://github.com/Osarii/releases/releases/latest/download/latest.json"
    ],
    "windows": {
      "installMode": "passive"
    }
  }
}
```

Haga commit de este cambio en la rama correspondiente.

### Paso 4: Crear el Personal Access Token (PAT)
El flujo de GitHub Actions en el repositorio privado `Osarii/Castor` necesita permisos para crear releases y subir archivos en el repositorio público `Osarii/releases`.

1. En GitHub, vaya a su perfil: **Settings** → **Developer Settings** → **Personal access tokens** → **Tokens (classic)** (o Fine-grained tokens con acceso a `Osarii/releases`).
2. Genere un nuevo token con el nombre `Quimera Releases Deployer`.
3. Asigne el alcance (scope) **`repo`** (acceso completo a repositorios).
4. Copie el token generado.

### Paso 5: Configurar los Secretos en `Osarii/Castor`
En el repositorio principal privado `Osarii/Castor`, vaya a:  
**Settings** → **Secrets and variables** → **Actions** → **New repository secret**.

Agregue los siguientes tres secretos:

1. **`RELEASES_TOKEN`**:
   - Valor: El PAT creado en el Paso 4.
2. **`TAURI_SIGNING_PRIVATE_KEY`**:
   - Valor: El contenido completo del archivo `~/.tauri/castor.key` generado en el Paso 2 (incluyendo las líneas de comentario si las tiene).
3. **`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`**:
   - Valor: La contraseña que definió al generar la llave en el Paso 2 (si la dejó vacía, cree el secreto con valor vacío o un espacio).

*(Asegúrese de que los secretos `VITE_SUPABASE_URL` y `VITE_SUPABASE_ANON_KEY` también estén presentes, tal como se usan en la compilación de Windows).*

---

## 4. Cómo Realizar un Lanzamiento Oficial

Cuando desee publicar una nueva versión:

1. **Actualizar la versión en el código (recomendado):**
   - En `prototipo/package.json`: `"version": "0.1.1"`
   - En `prototipo/src-tauri/tauri.conf.json`: `"version": "0.1.1"`
   - En `prototipo/src-tauri/Cargo.toml`: `version = "0.1.1"`
   - Realizar commit de los cambios.
2. **Disparar el flujo de lanzamiento:**
   - En GitHub (`Osarii/Castor`), vaya a la pestaña **Actions**.
   - Seleccione el flujo **Lanzamiento oficial**.
   - Presione el botón **Run workflow**.
   - Ingrese la versión que va a publicar (ejemplo: `0.1.1`).
   - Presione **Run workflow**.

El flujo automatizado realizará lo siguiente:
- Creará un borrador de release en `Osarii/releases` con el tag `v0.1.1`.
- Compilará en paralelo los paquetes en 3 plataformas:
  1. Windows x64 (`.exe` NSIS y artefacto zip/sig).
  2. macOS Apple Silicon (`aarch64-apple-darwin`, `.dmg` y `.app.tar.gz`/sig).
  3. macOS Intel (`x86_64-apple-darwin`, `.dmg` y `.app.tar.gz`/sig).
- Firmará cada artefacto con la llave privada y generará el manifiesto `latest.json`.
- Al finalizar las 3 plataformas, cambiará el release de borrador a **publicado** (`draft: false`), dejándolo disponible de inmediato para todos los clientes.

---

## 5. Cómo Probar una Actualización de Punta a Punta (2 Versiones)

Para verificar el ciclo de vida completo del updater antes de distribuirlo a clientes:

1. **Instalador Inicial (v0.1.0):**
   - Asegúrese de tener la llave pública configurada en `tauri.conf.json`.
   - Lance el workflow indicando la versión `0.1.0` (o compile localmente con firma).
   - Instale el binario resultante en su equipo (Windows o Mac).
   - Abra la aplicación v0.1.0: debería indicar que está al día o no mostrar avisos de actualización.
2. **Publicar la Versión Nueva (v0.1.1):**
   - Realice un pequeño cambio cosmético o suba la versión en el workflow a `0.1.1`.
   - Ejecute el workflow de GitHub Actions **Lanzamiento oficial** con versión `0.1.1`.
   - Espere a que el release se publique en `Osarii/releases`.
   - Compruebe en su navegador que el enlace `https://github.com/Osarii/releases/releases/latest/download/latest.json` devuelva un JSON válido con la versión `0.1.1` y las plataformas correspondientes.
3. **Verificar la Actualización en la App:**
   - Abra la aplicación Quimera v0.1.0 instalada previamente.
   - En pocos segundos aparecerá el aviso:
     `Hay una versión nueva (0.1.1) · Actualizar`
   - Haga clic en **«Actualizar»**.
   - Observe la barra de progreso de descarga y el estado *Instalando actualización...*.
   - La aplicación se cerrará y se reiniciará sola en la versión 0.1.1.
   - Al abrirse nuevamente, Quimera ya estará en la versión 0.1.1.

---

## 6. Consideraciones Críticas y Preguntas Frecuentes

### ¿Qué pasa con los usuarios que ya tienen Quimera instalado?
> [!IMPORTANT]
> Los usuarios que ya tienen la aplicación instalada **necesitan instalar manualmente una última vez** un instalador que contenga el plugin del updater y la llave pública configurada. Versiones antiguas que no incluían el plugin `tauri-plugin-updater` no tienen la capacidad de buscar ni recibir actualizaciones remotas.

### ¿Qué ocurre si se pierde la llave privada (`castor.key`)?
> [!WARNING]
> Si la llave privada se pierde o se borra, **es imposible firmar actualizaciones compatibles con las aplicaciones ya instaladas**.
> En este escenario:
> 1. Tendrá que generar un nuevo par de llaves (`tauri signer generate`).
> 2. Poner la nueva llave pública en el código fuente.
> 3. **Todos los usuarios deberán descargar e instalar manualmente la nueva versión una vez más**. El updater de las apps existentes rechazará cualquier actualización firmada con una llave distinta a la que tienen incrustada.
> **Recomendación:** Guarde un respaldo cifrado y seguro del archivo `castor.key` y su contraseña en un gestor de contraseñas de confianza.

---

## 7. Alcance de Verificaciones Realizadas y Pendientes

### Lo que quedó verificado en este entorno:
- Compilación e integración de Rust (`cargo check` y `cargo clippy -- -D warnings` pasaron con 0 errores y 0 advertencias).
- Registro de plugins `tauri-plugin-updater` y `tauri-plugin-process` en `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs` y `src-tauri/capabilities/default.json`.
- Configuración de `tauri.conf.json` con `createUpdaterArtifacts: true`, endpoints correctos y modo pasivo para Windows.
- Sintaxis y estructura del workflow `.github/workflows/lanzamiento.yml` validada.
- Servicio `actualizacion.ts` con manejo completo de estados, desacoplamiento del cliente e inyección de dependencias.
- Pruebas unitarias completas en Bun (`bun test` con 187 pruebas pasando al 100%).
- Chequeo de tipos y componentes Svelte (`svelte-check` con 0 errores y 0 advertencias).
- Respeto estricto a las reglas de alcance: ningún archivo de `prototipo/src` preexistente fue modificado.

### Lo que quedó pendiente de verificación física:
- **No se pudo probar una actualización real de punta a punta (descarga e instalación en el sistema operativo):**
  Esta prueba requiere que el dueño del proyecto genere un par de llaves criptográficas reales, configure los secretos en GitHub (`RELEASES_TOKEN`, `TAURI_SIGNING_PRIVATE_KEY`), y ejecute el primer release oficial en el repositorio público `Osarii/releases`.

## 8. Procedimiento de lanzamiento

Antes de lanzar, ejecutar desde `prototipo` `bun test`,
`bun --bun svelte-check --tsconfig ./tsconfig.json`, `bun run lineas`,
`bun run build` y `cargo test --locked --manifest-path fiber-rs/Cargo.toml`.
Consultar la versión publicada en el manifiesto
`https://github.com/Osarii/releases/releases/latest/download/latest.json` y
elegir la siguiente versión `0.1.N`. El dueño debe autorizar la publicación.

Con acceso a la API de GitHub, iniciar el workflow con:

```bash
gh workflow run lanzamiento.yml -R Osarii/Castor --ref RAMA -f version=0.1.N
```

Si la API está bloqueada pero el acceso Git funciona, después de subir y validar
los cambios se puede iniciar el mismo workflow con una etiqueta nueva:

```bash
git tag v0.1.N
git push origin v0.1.N
```

No usar ambos métodos para una misma versión ni borrar o mover una etiqueta ya
subida. El workflow obtiene la versión del parámetro manual o de la etiqueta;
no es necesario editar a mano las versiones de la aplicación.

Al terminar, comprobar que el manifiesto público tiene la versión esperada, las
firmas y las entradas `windows-x86_64`, `darwin-aarch64` y `darwin-x86_64`. Subir
la etiqueta solo solicita el lanzamiento; no confirma que la compilación o
publicación haya terminado. Los secretos de firma y publicación permanecen en
GitHub Actions.
