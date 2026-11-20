# Cómo correr Castor (escritorio) con Supabase

Guía para quien reciba la rama `castor-v0.0.1`. Lo que no está verificado se marca como tal.

## Qué necesitas
- **bun** (frontend Svelte 5), **Rust** (1.90 o más, edición 2024) y el CLI de Tauri 2 (viene en `devDependencies`: `bunx tauri` o `cargo tauri`).
- macOS (verificado) o Windows (el aislamiento de agentes está portado pero sin probar de punta a punta).
- Un proyecto de **Supabase**. La URL del proyecto está en `prototipo/.env.example`; **la llave `anon` no se versiona**: pídesela a Osarii o usa la de tu propio proyecto.

## 1. Variables del frontend
En `prototipo/.env.local` (no se sube a git):
```
VITE_SUPABASE_URL=https://gtfgzdrdlaviiflsxanb.supabase.co
VITE_SUPABASE_ANON_KEY=<llave anon>
```
Sin ellas la app arranca pero sin conexión a Supabase.

## 2. Base de datos
En el SQL Editor de Supabase, en este orden, desde `prototipo/supabase/`: `esquema.sql`, `cambios-01.sql`, `cambios-03.sql`, `cambios-04.sql`, **`cambios-05.sql`**, `cambios-06.sql`, `cambios-07.sql`. Edge function de vinculación por QR: `functions/canjear-codigo` (ver su README).
Nota: `cambios-05.sql` (renombrar el título del trabajo) puede faltar en esta rama; si no está, pídelo antes de aplicar 06 y 07.

## 3. Cuenta de FDE (login)
1. Regístrate en Supabase Auth con correo y contraseña (por defecto el perfil queda como `empresario`).
2. Conviértete en FDE a mano en el SQL Editor (la app nunca lo hace):
   `update public.perfiles set rol = 'fde' where id = '<uuid del usuario>';`
3. Al abrir Castor, la pantalla «Castor de escritorio · FDE» pide ese correo y contraseña. Con la sesión iniciada se activan trabajos, «Lanzar» y el QR para vincular el celular.

## 4. Arrancar la app
```bash
cd prototipo
bun install
bun --bun vite            # solo la interfaz en el navegador (127.0.0.1:5199); sin comandos de Tauri
cargo tauri dev           # app de escritorio completa (compila src-tauri y fiber-rs)
```
`cargo tauri dev` ejecuta `bun run dev` como `beforeDevCommand`. Las pruebas: `bun test`, `bunx --bun svelte-check --tsconfig ./tsconfig.json`, y en `prototipo/fiber-rs` y `prototipo/src-tauri`: `cargo test --offline` / `cargo test --lib --offline`.

## 5. Servidor Castor y Fiber
- La app habla con el **servidor Castor** local (por defecto `http://127.0.0.1:8080`; se cambia en `servidor.txt` dentro de la carpeta de configuración de la app). Ese servidor (Go) **no está en este repositorio**. Sin él, proyectos, reuniones y propuestas salen vacíos.
- **Fiber** ya va dentro de la app (`prototipo/fiber-rs`, Rust). Para «Lanzar» una misión real hacen falta estas variables en el entorno de `cargo tauri dev`: `ORCHESTOR_SUPABASE_URL`, `ORCHESTOR_SUPABASE_ANON_KEY`, `ORCHESTOR_MISSION_MANIFEST` (manifiesto de un repositorio desechable con su `test_command`), `ORCHESTOR_MISSION_CODEX_HOME=$HOME/.codex`, `ORCHESTOR_CLAUDE_BIN`, `ORCHESTOR_CODEX_BIN`, `ORCHESTOR_AGY_BIN` y, para agy, `ORCHESTOR_AGY_KEYCHAIN_CLI=1`. **Una misión real gasta cuota de los agentes.** Detalle y estado en `docs/ESTADO.md`.
- Plantillas: `prototipo/plantillas/` (`ORCHESTOR_PLANTILLAS_DIR` para otra carpeta). En «Lanzar» se elige plantilla y se ven los huecos.

## Qué no está verificado en esta guía
Arranque en Windows, la interfaz de plantillas dentro de la app (pide sesión de FDE) y cualquier misión real con plantilla.
