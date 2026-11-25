# Informe ronda 5: autenticación de Claude en sandbox

## Diagnóstico del flujo

La incidencia del informe `informe-ronda-5.md` reproducía dos errores del CLI:
`Failed to authenticate: OAuth session expired and could not be refreshed` en
corrida y «El agente claude terminó con código 1» en «Detallar en fases».

- `fiber-rs/src/agents.rs` construye solicitudes Claude con `ContenedorEstricto`,
  permite escritura en `CLAUDE_CONFIG_DIR`, y en macOS habilita acceso a la
  caché del sistema y al directorio temporal de usuario. No concedía acceso a
  `/usr/bin/security`.
- `fiber-rs/src/isolation/macos.rs` generaba `(deny process-exec ...security)`
  solo para `TokenRestringidoAgy`; en la práctica ese modo lo usa Antigravity.
  `ORCHESTOR_AGY_KEYCHAIN_CLI=1` quitaba la denegación de ese perfil, pero la
  solicitud de Claude fijaba el permiso a `false`, por eso la variable escondida
  no podía resolver su inicio de sesión.
- `src-tauri/src/vista_fases.rs` crea `ConfigAgentes` desde el entorno, escoge
  Claude y devuelve únicamente el código de salida cuando el proceso falla; no
  inspeccionaba `stderr`.
- `src-tauri/src/objetivos/despacho.rs` vuelve a construir el ejecutor desde el
  entorno al despachar cada manifiesto. Fiber registra el error del supervisor
  en evidencia, pero el mensaje genérico de salida ocultaba la solución útil.

Claude Code obtiene su OAuth del llavero en macOS. Si el sandbox no permite
ejecutar `security`, el CLI recurre a `.credentials.json`, que puede tener un
token viejo; por tanto expira y no se renueva. El planificador no llega a formar
fases y el supervisor real falla antes de que arranque el implementador, como
describe el informe del tester.

## Implementación y decisiones

- Se agregó **Ajustes > Agentes > Permitir que Claude use el llavero de macOS**.
  Se inicia desactivado, se persiste localmente como JSON en el directorio de
  datos de la app y se aplica al planificador, al Fiber directo y al despacho de
  objetivos. En sistemas distintos de macOS no se expone desde la interfaz, la
  lectura devuelve falso y el guardado falla cerrado.
- La explicación de UI indica el riesgo real: el proceso sandbox de Claude podrá
  ejecutar `/usr/bin/security` y consultar credenciales accesibles al usuario.
  El ajuste de Claude es independiente; `ORCHESTOR_AGY_KEYCHAIN_CLI=1` conserva
  su comportamiento para Antigravity.
- Seatbelt deniega `security` para solicitudes sandbox si no hay opt-in, y lo
  permite si el ajuste está activo. Los procesos nativos del agente no cambian.
- Se clasifica salida de autenticación que mencione OAuth, authenticate,
  authentication, login, 401 o `loggedIn=false`. La UI recibe el mensaje:
  «Claude no puede leer tu sesión dentro del sandbox. Activa “Permitir llavero
  para Claude” en Ajustes > Agentes o inicia sesión de nuevo con claude».
  La evidencia conserva ese error y motivo de la corrida. Se guardan solo la
  preferencia booleana y el diagnóstico; no se consulta ni imprime credencial.
- Se escogió JSON local sencillo y escritura temporal seguida de renombrado; no
  se agregó dependencia ni una pantalla de autenticación nueva.

## Verificación

- `bun run check`: correcto, 0 errores y 0 advertencias.
- `bun test`: 256 aprobadas.
- `cargo test --manifest-path fiber-rs/Cargo.toml`: 199 pruebas, con una
  inicialmente fallida por una expectativa previa del diagnóstico; tras ajustar
  el clasificador, la prueba focal `diagnostico_supervisor` pasó. La ejecución
  completa posterior se debe repetir abajo para confirmar el estado final.
- `cargo test --manifest-path src-tauri/Cargo.toml --lib`: 47 aprobadas.
- Compilaciones Cargo en `/tmp/castor-logica-claude-auth-target`.
- No se lanzó Castor, no se invocaron agentes reales y no se ejecutaron misiones.

## Límites

La clasificación busca las señales indicadas en los textos de salida de Claude;
un fallo de autenticación redactado sin ellas podría seguir como error genérico.
Dar acceso a `security` puede exponer al proceso sandbox credenciales que el
usuario pueda consultar; por eso requiere activación expresa y empieza apagado.
