# Servidor Castor en Rust: fase 1

## Contrato HTTP

El servidor escucha solo en `127.0.0.1:8080`. Todas las rutas de datos exigen `Authorization: Bearer <token>` y separan las filas por cuenta. `GET /health` responde `{"status":"ok"}`. Las respuestas de error tienen la forma `{"error":"mensaje en español"}`.

| Ruta | Comportamiento |
| --- | --- |
| `POST /sesiones` | Valida `castor.sesion/v1`, persiste la sesión pendiente, responde 201; el reenvío idéntico responde 200 y el contenido distinto con el mismo ID responde 409. |
| `GET /sesiones?estado=` | Lista resúmenes, opcionalmente por `pendiente`, `aceptada` o `descartada`. |
| `GET /sesiones/{id}` | Devuelve el documento, estado, recepción e ID de proyecto. |
| `POST /sesiones/{id}/aceptar` | Acepta de forma idempotente y crea el proyecto asociado. Una sesión descartada responde 409. |
| `POST /sesiones/{id}/descartar` | Descarta de forma idempotente. Una sesión aceptada responde 409. |
| `GET /proyectos`, `GET /proyectos/{id}` | Listan u obtienen proyectos de la cuenta. |
| `POST /proyectos` | Crea un proyecto propio con `nombre` y los textos opcionales `repo`, `base_commit`; responde 201 con el mismo objeto que queda en `GET`. |
| `GET /dispositivos`, `POST /dispositivos/latido` | Listan equipos y registran un latido; un equipo está en línea durante 120 segundos. |

El comando Tauri `crear_proyecto(nombre, repo, base_commit)` llama a `POST /proyectos`. La base se guarda en la carpeta de datos de la app como `castor.db`. En el primer inicio local se crea la cuenta `fde`, se genera un token aleatorio y se guarda en el llavero que ya usa `token.rs`; la base conserva solamente su hash SHA-256. Si `servidor.txt` contiene una URL distinta de la local predeterminada, el servidor embebido no se inicia. Si el puerto está ocupado, se registra el problema y la app continúa.

## Decisiones y límites

Se usaron Axum y SQLite con `rusqlite` bundled. La estructura de los proyectos provenientes de sesiones sigue la respuesta Go; los proyectos directos usan las mismas claves principales, sin inventar una entrevista. Sus campos `repo` y `base_commit` se conservan en el JSON del proyecto. No se portaron búsqueda, embeddings, Ollama ni visión. `buscar_casos` conserva la llamada al servidor configurado, por lo que en modo embebido `/search` no está disponible.

La validación Rust cubre los campos, estados y tipos principales de `castor.sesion/v1`, pero aún no reproduce todas las restricciones de propiedades desconocidas, valores nulos y campos opcionales del validador Go. Por ello esta fase no debe considerarse paridad completa de entrada malformada. El esquema SQLite creado es nuevo; no se hizo una migración de archivos de la base Go existente.

## Pruebas

Desde el worktree:

```sh
cd prototipo/servidor-rs && cargo test && cargo clippy -- -D warnings
cd ../src-tauri && cargo test && cargo clippy -- -D warnings
```

`tests/http.rs` arranca un servidor real en un puerto efímero, crea una cuenta/token, sube y acepta una sesión, verifica el proyecto, y prueba `POST /proyectos` con lectura posterior y autenticación. En este entorno no se pudieron ejecutar Cargo test ni Clippy: `index.crates.io` no resuelve y la caché local no contiene `rusqlite`.
