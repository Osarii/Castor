# Castor: guía rápida para continuar el trabajo

Rama `entrega-companero`: trae todo junto (servidor, app y maquetas). Léela en este orden:

1. Este archivo.
2. `companero/AUTONOMIA-PERSISTENTE-ARCHIVOS.md` (la tarea que va a construir) y `companero/CONTEXTO-AGENTE.md` (resumen para agentes de IA) y `companero/ESTADO.md`: qué está hecho, qué falta y las reglas del proyecto.
3. `companero/GUIA-detallada.md`: requisitos para Mac y Windows y arranque paso a paso. Ojo: su sección de «bundles de git» ya no aplica, porque aquí todo viene en esta rama y `castor-app/` hace de carpeta de la app.

## Mapa
| Carpeta | Qué es | Lenguaje |
|---|---|---|
| `buscador/` | Servidor y buscador (SQLite FTS5 + vectores), cuentas, sesiones, proyectos y dispositivos | Go |
| `castor-app/prototipo/` | App de escritorio del FDE | Svelte 5 + TypeScript, parte nativa en Rust (Tauri 2) |
| `castor-app/docs/` | Maquetas HTML: `rediseno/` (FDE) y `empresario/` (empresario) | HTML/CSS/JS |
| `castor-app/empresario-pwa/` | PWA del empresario (instalable, sin conexión) | JS |
| `orchestor/` | Código previo de ORCHESTOR, tal como está en `main` | |

## Arranque mínimo (sin búsqueda semántica)
Servidor (Go con compilador C, etiqueta `sqlite_fts5`):
```bash
cd buscador && go build -tags sqlite_fts5 -o bin/servidor ./cmd/servidor && go build -tags sqlite_fts5 -o bin/castor-cuentas ./cmd/castor-cuentas
bin/castor-cuentas crear <tu-nombre> --rol probador     # el token se imprime una sola vez; guárdalo
bin/servidor -db busqueda.db -cuentas-db cuentas.db -escuchar 127.0.0.1:8080 -sin-semantica
```
App (solo Bun; Node no hace falta):
```bash
cd castor-app/prototipo && bun install && bun test && bun run check && bun run dev
```
PWA del empresario: `cd castor-app/empresario-pwa && ./probar.sh` (puerto 5300).

## Reglas
Ningún archivo de código pasa de 950 líneas; commits en español; sin APIs de pago; no subas tokens ni bases reales. Los `.exe` de Windows no van en git: se entregan aparte (`servidor.exe`, `castor-cuentas.exe`, sin probar).
