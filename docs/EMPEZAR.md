# Cómo correr Quimera (escritorio) con Supabase

Guía para quien reciba la rama `castor-v0.0.1`. Lo que no está verificado se marca como tal.

## Qué necesitas
- **bun** (frontend Svelte 5), **Rust** (1.90 o más, edición 2024) y el CLI de Tauri 2 (viene en `devDependencies`: `bunx tauri` o `cargo tauri`).
- macOS (verificado) o Windows (el aislamiento de agentes está portado pero sin probar de punta a punta).
- Acceso al **Supabase** de Osarii (ver abajo); la llave `anon` no se versiona.

## Supabase: se usa el de Osarii
No hace falta crear otro proyecto ni aplicar SQL: el proyecto de Osarii ya tiene el esquema y todos los cambios. Pídele por un canal privado (no por git):
- la llave `anon` del proyecto (va en `.env.local`; nunca se sube al repositorio), y
- una cuenta de FDE propia (correo y contraseña). Es Osarii quien convierte la cuenta en FDE; tú no puedes hacerlo desde la app.

## 1. Variables del frontend
En `prototipo/.env.local` (no se sube a git):
```
VITE_SUPABASE_URL=https://gtfgzdrdlaviiflsxanb.supabase.co
VITE_SUPABASE_ANON_KEY=<llave anon que te dé Osarii>
```
Sin ellas la app arranca pero sin conexión a Supabase.

## 2. Login de FDE
Al abrir Quimera, la pantalla «Quimera de escritorio · FDE» pide el correo y la contraseña de la cuenta que te dio Osarii. Con la sesión iniciada se activan trabajos, «Lanzar» y el QR para vincular el celular. Como es una base compartida, no borres ni edites trabajos de otras personas, y no lances misiones reales sin avisar (gastan cuota).

## 3. Solo si usas tu propio Supabase
En el SQL Editor, desde `prototipo/supabase/`: `esquema.sql`, `cambios-01.sql`, `cambios-03.sql`, `cambios-04.sql`, `cambios-05.sql`, `cambios-06.sql`, `cambios-07.sql`, y la función `functions/canjear-codigo`. Regístrate y vuélvete FDE a mano: `update public.perfiles set rol = 'fde' where id = '<uuid>';`

## Instalador de Windows (sin compilar)
Osarii lo genera en GitHub: pestaña **Actions → «Instalador de Windows» → Run workflow** (rama `castor-v0.0.2`). Al terminar, el archivo `quimera-windows` se descarga desde esa corrida (es un zip con el `.exe`). Se instala y se abre «Quimera»; la llave de Supabase ya va incrustada, así que solo hay que iniciar sesión con la cuenta de FDE. Windows puede avisar de «editor desconocido» porque el instalador no está firmado: «Más información → Ejecutar de todos modos».

## 4. Arrancar la app desde el código
```bash
cd prototipo
bun install
bun --bun vite            # solo la interfaz en el navegador (127.0.0.1:5199); sin comandos de Tauri
cargo tauri dev           # app de escritorio completa (compila src-tauri y fiber-rs)
```
`cargo tauri dev` ejecuta `bun run dev` como `beforeDevCommand`. Las pruebas: `bun test`, `bunx --bun svelte-check --tsconfig ./tsconfig.json`, y en `prototipo/fiber-rs` y `prototipo/src-tauri`: `cargo test --offline` / `cargo test --lib --offline`.

## 5. Servidor Quimera y Fiber
- La app arranca el **servidor Quimera** en Rust en `http://127.0.0.1:8080` por defecto. Para usar otro servidor, configura su URL final en `servidor.txt` dentro de la carpeta de configuración de la app. Los servidores fuera del equipo requieren HTTPS, incluso en la red local. La URL puede incluir un prefijo de ruta y debe quedar libre de credenciales, parámetros y fragmentos. El cliente no sigue redirecciones.
- **Fiber** ya va dentro de la app (`prototipo/fiber-rs`, Rust). Para «Lanzar» una misión real hacen falta estas variables en el entorno de `cargo tauri dev`: `ORCHESTOR_SUPABASE_URL`, `ORCHESTOR_SUPABASE_ANON_KEY`, `ORCHESTOR_MISSION_MANIFEST` (manifiesto de un repositorio desechable con su `test_command`), `ORCHESTOR_MISSION_CODEX_HOME=$HOME/.codex`, `ORCHESTOR_CLAUDE_BIN`, `ORCHESTOR_CODEX_BIN` y `ORCHESTOR_AGY_BIN`. Si Claude necesita la sesión de Keychain, actívalo en Ajustes > Agentes; para Antigravity se conserva la opción heredada `ORCHESTOR_AGY_KEYCHAIN_CLI=1`. **Una misión real gasta cuota de los agentes.** Detalle y estado en `docs/ESTADO.md`.
- Plantillas: `prototipo/plantillas/` (`ORCHESTOR_PLANTILLAS_DIR` para otra carpeta). En «Lanzar» se elige plantilla y se ven los huecos.

## Qué no está verificado en esta guía
Arranque en Windows, la interfaz de plantillas dentro de la app (pide sesión de FDE) y cualquier misión real con plantilla.

## Arrancar la app en desarrollo
`bunx tauri dev --config '{"build":{"beforeDevCommand":"bun --bun vite --config vite.tauri.config.ts"}}'` (desde `prototipo/`). `vite.tauri.config.ts` existe porque el plugin de Cloudflare de la configuración de despliegue deja colgada la ruta `/` dentro de Tauri; esta rama no lo incluye, pero conserva la configuración por si Osarii lo añade al desplegar.

Para abrir el acceso OAuth de GitHub, Rust exige que la URL pertenezca al origen
Supabase configurado mediante `ORCHESTOR_SUPABASE_URL` en ejecución o
`VITE_SUPABASE_URL` en el entorno de compilación de Cargo. Si falta esa
configuración, se rechaza la apertura del navegador.
