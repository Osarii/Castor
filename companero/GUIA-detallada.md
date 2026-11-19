# Guía de entrega de Castor y Castor Trabajos

## Qué son

Castor reúne una aplicación de escritorio Svelte 5 y Tauri 2 con un servidor y buscador Go. La app del FDE permite consultar casos, trabajar con proyectos y visualizar sesiones, reuniones, propuestas y transcripciones. El servidor almacena cuentas, sesiones, proyectos y dispositivos en SQLite; el buscador combina consultas de texto con funciones semánticas opcionales de Ollama. Las sesiones usan el contrato `castor.sesion/v1` y se reciben por `POST /sesiones` con una cuenta propia. La base de búsqueda se abre en solo lectura durante el servicio, por lo que debe prepararse primero.

Castor Trabajos es el módulo de la app para seguir el trabajo del FDE: tablero, detalle y perfil. Hay maquetas de rediseño y de la experiencia del empresario en `docs/`; son referencias visuales, no la implementación final. La PWA del empresario se entrega también como referencia separada. Los dos repositorios están en commits locales sin publicar. Este paquete captura el historial Git de `main` en la app y de `main` más `integracion-fase2` en ORCHESTOR. La carpeta `empresario-pwa` está en el bundle de la app y se incluye también en `docs/empresario-pwa` para consulta rápida.

No se entregan bases reales, cuentas existentes ni credenciales. El compañero crea una cuenta propia y datos demo aislados. No hace falta ninguna API de pago. `INTEGRACION-FASE2.md` y `ESTADO-castor-trabajos.md` en el directorio de origen contienen el contexto histórico; el estado relevante se resume abajo.

## Importar los bundles

Copie el paquete completo a su equipo. En una terminal, desde `paquete-companero`:

```sh
git clone repos/castor-app-diseno.bundle castor-app-diseno
git clone -b integracion-fase2 repos/orchestor.bundle orchestor
git -C castor-app-diseno branch -a
git -C orchestor branch -a
```

La app queda en `main`. ORCHESTOR queda en `integracion-fase2`; su `main` se conserva como rama del bundle y puede aparecer como `remotes/origin/main`. Para crear una rama local: `git -C orchestor switch -c main origin/main` y vuelva con `git -C orchestor switch integracion-fase2`. El `origin` apunta al archivo bundle local, no a un servidor. No haga push ni mezcle estas ramas con un `main` externo sin acordarlo. La PWA se consulta en `castor-app-diseno/empresario-pwa` o en `docs/empresario-pwa`.

## Requisitos

En Mac: Git, Go con compilador C y SQLite FTS5 (`-tags sqlite_fts5`), Bun, Rust con Cargo, Xcode Command Line Tools y las dependencias de Tauri 2 para macOS. Instale las versiones compatibles con los archivos `go.mod`, `package.json` y `Cargo.toml` del clon. Para compilar `.app` se necesita macOS.

En Windows: Git, Go y una cadena C compatible con `go-sqlite3` (por ejemplo MinGW-w64), Bun, Rust con Cargo y objetivo MSVC, Microsoft C++ Build Tools, Windows SDK y WebView2, requeridos por Tauri 2. Abra una terminal con esas herramientas en PATH. El comando de compilación macOS de esta guía no produce un instalador Windows; use la documentación de Tauri 2 y el objetivo Windows si necesita distribuirlo.

## Servidor y cuenta propia

Desde el clon `orchestor`:

```sh
cd buscador
go test -tags sqlite_fts5 ./...
mkdir -p bin
go build -tags sqlite_fts5 -o bin/castor-servidor ./cmd/servidor
go build -tags sqlite_fts5 -o bin/castor-cuentas ./cmd/castor-cuentas
bin/castor-cuentas --db /ruta/privada/cuentas.db crear <nombre> --rol probador
bin/castor-servidor -db /ruta/privada/busqueda.db -cuentas-db /ruta/privada/cuentas.db -escuchar 127.0.0.1:8080 -ollama http://127.0.0.1:11434 -sin-semantica -vision-modelo ''
```

En Windows cambie las barras de ruta, use `.exe` y el equivalente de salida de `go build`. `-db` indica una base de búsqueda ya inicializada; `-cuentas-db` indica la base de cuentas, que crea la herramienta de cuentas. `-escuchar` fija la dirección de red; mantenga loopback para demo. `-ollama` fija la URL de Ollama. Sin Ollama use `-sin-semantica` y `-vision-modelo ''` (cadena vacía) para desactivar búsqueda semántica y visión. Si activa Ollama, descargue los modelos que exige el perfil (`bge-m3` para embeddings y el modelo indicado por `-vision-modelo` para imágenes). Ollama es opcional. Para una base vacía y una sesión ficticia, siga `datos-demo/LEEME.md`.

La creación de cuenta imprime su token **una sola vez**. Guárdelo en el llavero de macOS con servicio `castor` y usuario `fde`; en Windows, use el Administrador de credenciales con esos mismos nombres. No lo pegue en archivos, capturas, commits ni historiales. La app debe configurarse con la dirección del servidor y esa credencial según su flujo de conexión. Nunca use las bases ni cuentas del equipo original.

## App

Desde `castor-app-diseno/prototipo`:

```sh
bun install
bun test
bun run check
bun run dev
```

En Mac, para generar el paquete de escritorio: `bunx tauri build --bundles app`. El servidor Go se arranca aparte. En Windows puede usar el servidor y la vista de desarrollo; el paquete `.app` solo corresponde a Mac.

## Mapa de la app

- `prototipo/src/lib/modulos/panel`: inicio y bloques de actividad.
- `prototipo/src/lib/modulos/castor`: búsqueda y estado sin caso.
- `prototipo/src/lib/modulos/trabajos`: tablero, detalle y perfil del FDE.
- `prototipo/src/lib/modulos/lienzo`: flujo de proyectos, nodos y menú contextual.
- `prototipo/src/lib/modulos/reuniones`, `transcripciones`, `propuesta`: vistas de esas áreas.
- `prototipo/src/lib/ui`: componentes compartidos, entre ellos grabador, ondas, anillo y pasos.
- `prototipo/src/lib/servicios`: tipos, datos de ejemplo y adaptación Tauri; `tauri/__fixtures__` contiene JSON ficticio.
- `prototipo/src-tauri`: backend de escritorio Rust; `docs/rediseno` y `docs/empresario` son maquetas.

## Estado y próximos pasos

Hecho: recepción de sesiones y asociación a dispositivos; corrección de turnos sin pista; menú contextual del lienzo; módulo Trabajos de cinco pantallas; maquetas de rediseño y empresario; componentes visuales Grabador, AnilloPuntuacion y Pasos; PWA instalable del empresario. La rama del servidor conserva `sin_coincidencia` y `hay_caso` como señales distintas. Todo esto está en commits locales.

Pendiente: decidir la entrada del empresario (la PWA en `empresario-pwa/` ya existe; falta probarla en un celular real y conectarla a un servidor); completar chat, aprobación de hitos y calificaciones con los principios simples; revisar en pantalla el módulo Trabajos (claro/móvil); decidir si la web cambia de `sin_coincidencia` a `hay_caso`; reranker en la PC con Windows (bloqueado por política de seguridad). La búsqueda real necesita la base de casos con embeddings, que NO va en este paquete: se genera con `bin/embeddings` contra un Ollama accesible (ver `INTEGRACION-FASE2.md` y los informes). Windows no se probó.

Mantenga los archivos de código en **950 líneas o menos**. Antes de publicar cambios, coordine la integración: estos bundles contienen trabajo local y no implican autorización para push o merge.


## Ejecutables para Windows
La carpeta `windows/` trae `servidor.exe` y `castor-cuentas.exe` ya compilados (cross-compilados desde Mac; ver `windows/LEEME.md`). Con ellos no hace falta instalar Go ni un compilador de C para ejecutar el servidor; solo Bun (y Rust si se toca la app de escritorio). **No se han probado en Windows.**


Nota sobre Node.js: la app (`prototipo/`) usa solo Bun. Node.js es opcional y únicamente sirve para las pruebas de la web antigua del buscador (`node --test buscador/web/tests/ui.test.mjs`).
