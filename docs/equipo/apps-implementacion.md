# Apps de Persona B: implementación y uso

Este documento resume las funciones de Apps añadidas en la rama `apps/funciones-apps`, cómo usarlas y qué comprobaciones se ejecutaron.

## Manifiesto y ejecución aprobada

Los proyectos usan un `quimera-app.json` independiente de `castor.json`. Quimera lee el archivo desde `HEAD`, limita el tamaño a 16 KiB, rechaza campos desconocidos, valida las listas de argumentos y solo admite URL locales en `127.0.0.1`.

En el panel **Apps**:

1. Selecciona una carpeta vacía y el tipo de plantilla para crear un proyecto. La copia de archivos no instala ni ejecuta nada.
2. Selecciona la carpeta del proyecto y pulsa **Leer manifiesto**. El panel muestra los comandos de preparación, prueba y arranque, el commit base y el permiso de red.
3. Marca la aprobación correspondiente antes de preparar dependencias, ejecutar pruebas o arrancar la app. La preparación solo acepta `bun install --frozen-lockfile --ignore-scripts`; usa caché temporal y aislamiento nativo. Las pruebas y el arranque también usan aislamiento nativo.
4. El botón **Abrir app en el navegador** solo acepta HTTP(S) en `127.0.0.1`. **Detener** cancela la corrida; cerrar la ventana principal también la cancela.

Las pruebas declaradas y `quimera-app.json` quedan protegidos contra cambios de una tarea. Una app no es aprobada si no define pruebas; los errores de lectura producen `revisar`.

## Plantillas

`prototipo/plantillas/apps/` contiene:

- `web-servidor`: servidor Bun vinculado a `127.0.0.1:3000`.
- `web-estatica`: servidor Bun sencillo y HTML local.
- `consola`: programa TypeScript con Bun.
- `escritorio`: esqueleto Tauri, Vite y Bun.
- `android`: esqueleto Tauri para Android, Vite y Bun.

Las cinco plantillas incluyen pruebas de inicio. Web estática, web-servidor y consola no tienen paquetes externos. Escritorio y Android incluyen `bun.lock`. El manifiesto para web local y Tauri declara red para que se puedan abrir las vistas y obtener dependencias; el panel presenta ese permiso antes de ejecutar.

El doctor comprueba Bun, Rust/Cargo, Java y Android Platform Tools según el tipo y explica cómo instalar lo que falta. Android requiere además Android Studio, SDK, NDK y configurar el proyecto Android generado.

## Herramientas MCP de solo lectura

El registro central ya distribuye herramientas por prefijo `apps_`. Apps publica:

- `apps_tipos`: lista los tipos de plantilla.
- `apps_doctor`: diagnóstico por tipo.
- `apps_manifiesto`: lee y valida el manifiesto del `HEAD` indicado.
- `apps_explicar`: resume estadísticas y nombres de archivos modificados sin leer el contenido.

No se exponen por MCP creación de archivos, instalación ni ejecución de comandos. Esas funciones requieren la confirmación visible del panel Apps.

## GitHub y resumen de cambios

La exploración consulta GitHub desde Tauri con `reqwest`; obtiene el árbol de un repositorio público y permite leer archivos de texto UTF-8 de hasta 64 KiB. No clona el repositorio ni ejecuta su contenido. El resumen de cambios usa estadísticas y rutas de Git, no lee código fuente.

## Comprobaciones

Se completaron estas verificaciones en Windows:

- `bun install --frozen-lockfile --ignore-scripts` y `bun test` en las plantillas. También pasó `bun run check` en `prototipo/`; la suite de plantillas registró 7 pruebas correctas en los cinco tipos.
- `cargo check --manifest-path prototipo/fiber-rs/Cargo.toml`: correcto.
- `cargo test --manifest-path prototipo/fiber-rs/Cargo.toml --lib apps::tests::crear_tauri_incluye_icono_de_windows`: correcto. Verifica que las plantillas de escritorio y Android devuelven y escriben el icono Windows.
- `cargo test --manifest-path prototipo/fiber-rs/Cargo.toml --lib contratos::tests::registro_vacio_es_identidad_y_no_crea_archivos`: correcto. Verifica el registro y despacho central MCP de Apps.
- `cargo check --manifest-path prototipo/src-tauri/Cargo.toml`: correcto, con advertencias de código preexistente.
- `bun run tauri dev` en `prototipo/`: Quimera compiló, arrancó y Windows enumeró su ventana `Quimera` como receptiva.
- Plantilla `escritorio`: instalación congelada y prueba correctas; `bun run tauri dev` compiló y abrió `mi-app.exe`. La ventana quedó en `http://127.0.0.1:1420/` y su árbol de accesibilidad mostró “Mi app” y “Interfaz de escritorio inicial con Tauri.”
- `bun run tauri dev` mostró una advertencia de configuración de Vite sobre ESM con el cargador nativo futuro; no bloqueó compilación ni arranque.
- La corrida completa `cargo test --manifest-path prototipo/fiber-rs/Cargo.toml`, anterior a añadir la prueba de iconos, quedó en **264 aprobadas y 8 fallidas**. Entre las fallas ajenas a Apps están llamadas a `gh.exe` que terminan con error de Win32 193 y pruebas existentes de proveedor/preparación/concurrencia. La prueba de contratos que falló al principio por fixtures inválidos pasó después de corregir `Apps::comprobar` y ejecutarla aisladamente.
- No se pudo compilar ni iniciar Android: en esta PC no están `java`, `adb` ni `sdkmanager`. El doctor de Android muestra que hacen falta JDK 17 y Android Studio con SDK, NDK y Platform Tools; el README de la plantilla documenta esa preparación.

La primera compilación de la plantilla de escritorio reveló que faltaba `src-tauri/icons/icon.ico`, requisito de Tauri en Windows. Se añadió un icono a las plantillas Android y escritorio, y la creación de ambas ahora lo escribe en el destino generado. La validación de la plantilla de escritorio se repitió con el icono y completó el arranque. Al salir de Quimera también se cancelan los procesos de Apps activos.

## Integración MCP

El registro compartido distribuye `apps_*` y el módulo Apps implementa `apps_tipos`, `apps_doctor`, `apps_manifiesto` y `apps_explicar`. Se comprobó la enumeración y el despacho mediante la prueba del registro central. MCP solo ofrece lectura; creación, preparación y ejecución continúan bajo aprobación del panel Apps.
