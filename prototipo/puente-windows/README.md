# puente-windows

Prueba en Rust del aislamiento de agentes con AppContainer (base del módulo de Fiber en Windows). Sin Node.

```
puente-windows [--rx CARPETA]... [--rw RUTA]... [--red] [--cwd CARPETA] -- COMANDO ARGS...
```
Crea un AppContainer temporal, concede los permisos, lanza el comando (la salida se captura por tubería), revoca los permisos y borra el perfil.

- `--rw` también sirve para archivos: hace falta en `~\.codex\auth.json`, porque su DACL no hereda y el permiso de la carpeta no le llega.
- Debe lanzarse desde una sesión interactiva de Windows (con escritorio), si no Codex y agy fallan en `user32`.
- Compilar en Windows: `cargo build --release` (crate `windows` 0.58).

## Modo `--token`
`puente-windows --token [--cwd CARPETA] -- COMANDO ...` lanza con el mismo usuario pero con token restringido (sin el grupo Administradores y sin privilegios). Conserva el acceso al Administrador de credenciales, que agy necesita. **No limita carpetas**: es menos aislamiento que el AppContainer.
