# Weir / Castor

Weir es una aplicación de escritorio (Tauri + Svelte) que gobierna misiones de agentes de programación. Castor es el buscador local de errores que ayuda a esos agentes. Todo corre en la máquina del usuario.

## Componentes

| Componente | Lenguaje | Dónde está | Qué hace |
|---|---|---|---|
| **Fiber** | Rust | `orchestor/fiber` | Motor de misiones: valida el contrato S0, ejecuta implementadores en worktrees aislados, corre las pruebas en sandbox, llama al auditor y escribe la evidencia. |
| **Weir Desktop** | Rust + Svelte 5 | `orchestor/desktop` | App Tauri 2 que usa Fiber como dependencia directa (sin Node en el producto). |
| **ORCHESTOR (legado)** | Node 22 | `orchestor/server`, `orchestor/src`, `orchestor/bin` | Motor original en Node, todavía usado para medir y como referencia de comportamiento. |
| **Castor Search** | Go | rama `castor-engine-search`, carpeta `buscador/` | Búsqueda de errores: SQLite FTS5 + sqlite-vec, embeddings de Ollama y reranker opcional, fusionados con RRF. |

> Castor Search (Go) **no está en `main`**: vive en la rama `castor-engine-search`.

Más detalle: [arquitectura](orchestor/docs/arquitectura.md), [despliegue](orchestor/docs/despliegue.md), [benchmark de RRF](orchestor/docs/benchmark-rrf.md).

## Requisitos (Mac Intel, MacPorts)

- Rust (`cargo`), Bun (`~/.bun/bin/bun`) y Node 22.
- Go (`/opt/local/bin/go`) solo para Castor Search.
- Para misiones reales: las CLI de los proveedores (Claude, Codex, Antigravity) ya autenticadas.

## Pruebas

```sh
cd orchestor
node --test tests/*.test.mjs      # motor Node (usar siempre node --test, no bun test)
node --test server/*.test.mjs     # servidor Node
cargo test --workspace            # Fiber + Weir Desktop
cd desktop/ui && bun test && bun run build   # interfaz Svelte
```

Estado verificado al escribir esto: ver la sección «Verificación» de [despliegue](orchestor/docs/despliegue.md).

## Primeros pasos

- Para correr una misión con el motor Node, sigue [`orchestor/README.md`](orchestor/README.md).
- Para el motor Rust: [`orchestor/fiber/README.md`](orchestor/fiber/README.md).
- Para la app de escritorio: [`orchestor/desktop/README.md`](orchestor/desktop/README.md).

## Comentarios de usuarios y CRM

El portal [Castor · Escucha](crm/README.md) recibe errores, ideas y experiencias. El servicio Rust y la interfaz Svelte incluyen seguimiento privado, adjuntos revisados, cuentas y roles, auditoría, búsqueda global y propuestas de misión importables en Fiber. Conserva los reportes JSON existentes; Node no es necesario en producción.
