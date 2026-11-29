# Cuota restante por cuenta

Entrega: 29-11-2026. Se continúa el diagnóstico de `plan-deska.md`: los recibos
históricos de consumo no permiten deducir saldo ni atribuirlo a la cuenta actual.
La carpeta estaba limpia al empezar; no había una implementación parcial de cuotas.

## Implementado

- Cada tarjeta en Ajustes incorpora cuota de sesión y semana, reinicio y fecha
  de recepción, o «Sin dato» con el motivo. Se mantienen las acciones de cuentas.
- Vista conjunta «Cuotas por cuenta», registrada en `modulos/registro.ts`,
  disponible desde el lanzador, el dock de IA y Consumo. Carga diferida; la lista
  lee únicamente metadatos de cuentas guardados por Quimera, sin comprobar sesiones.
- Codex se consulta expresamente con el botón de cada cuenta. Rust valida el ID,
  resuelve su ruta mediante el almacén existente y fija `CODEX_HOME` para ese
  perfil. No cambia la cuenta elegida. Se eliminan del entorno del proceso las
  posibles claves API `OPENAI_API_KEY` y `CODEX_API_KEY`, sin leer sus valores.
- Se reutiliza `limites_codex` y su protocolo `account/rateLimits/read`.
  La respuesta pública contiene únicamente límites, proveedor, ID local de
  cuenta y hora de recepción; no expone la respuesta cruda, credenciales ni tokens.
  Se acota stdout a 64 KiB, con plazo de 20 segundos y cierre del proceso.
- Una caché nativa en memoria comparte resultados entre tarjetas, vista conjunta
  y comando histórico `limites_codex`: cinco minutos como mínimo por perfil,
  incluyendo fallos. Un cerrojo evita lanzar consultas simultáneas. Las entradas
  vencidas se eliminan al consultar; no hay persistencia ni tarea de limpieza.
- Se retiran del dock el temporizador inicial, el intervalo y la consulta al
  recuperar visibilidad. Abrir la vista conjunta solo carga la lista; cada
  consulta Codex requiere su botón. Claude y Gravity consultan únicamente el
  motivo local de indisponibilidad al montar su tarjeta, sin abrir sus CLI.
- Se conserva la paleta Grafito y rojo y el escritorio actual, sin dependencias,
  recursos, servicios nuevos, imágenes ni animaciones. El panel usa carga diferida
  y no añade trabajo permanente al arranque. No se midió rendimiento en hardware.

## Qué se puede acreditar

| Proveedor integrado | Datos mostrados | Motivo y límite |
| --- | --- | --- |
| Codex | Ventanas devueltas por app-server del perfil explícito | Solo se asigna sesión a 300 minutos y semana a 10080 minutos. Una duración ausente o diferente queda «Sin dato», sin inventar correspondencia. Porcentajes fuera de 0–100 y reinicios nulos/cero no se presentan como válidos. |
| Claude | «Sin dato» | El contrato actual de `uso_ia` analiza porcentajes pero no acredita identidad de cuenta. `CLAUDE_CONFIG_DIR` no asegura aislar la sesión del llavero. No se atribuyen esos porcentajes a ninguna tarjeta ni se lanza `/usage`. |
| Gravity / agy | «Sin dato» | El contrato actual de `uso_ia` no acredita identidad ni aislamiento por cuenta; cambiar HOME no lo garantiza. Sus grupos de modelos no se convierten en cuentas. No se lanza `/usage`. |

Los motivos de Claude y Gravity se definen junto al adaptador existente en
`uso_ia.rs`. Esto describe la integración disponible, no afirma que sus
proveedores nunca puedan ofrecer un contrato mejor. Hasta contar con una fuente
atribuible y pruebas de ese contrato, mostrar porcentajes sería una atribución
no demostrada.

La fecha indica **recepción local**, no medición del proveedor. El porcentaje
es `100 - porcentaje usado` informado; no se calcula a partir de tokens, costos,
número de llamadas ni historial. Si el reinicio ya pasó, se advierte que la
lectura no confirma la cuota actual; no se repone automáticamente al 100 %.
Los perfiles pueden compartir suscripción: la vista no suma cuotas.

## Pruebas y comprobación

Todas las pruebas añadidas usan datos sintéticos y dobles exclusivamente dentro
de pruebas. No se consultaron CLI reales, cuentas, llaveros, Supabase ni GitHub.
El doble de app-server es un proceso de shell local; prueba el intercambio y
el plazo sin invocar Codex. Las pruebas cubren perfil explícito, filtrado de
respuesta, porcentajes inválidos, reinicios pasados, ventanas incompletas,
respuesta de otra cuenta, IDs inválidos, caché por cuenta, intervalo y fallos.

Resultados en `prototipo/`:

- `bun test src`: **463 correctas, 0 fallos**.
- `bun run check`: **0 errores, 0 avisos**. Ningún archivo supera 950 líneas;
  el más largo existente sigue en 941.
- `bun run build`: **correcto**.
- `cargo test --offline` en `src-tauri`: **81 correctas, 2 fallos** ajenos al
  cambio. `auth_github::tests::cancelacion_y_plazo_liberan_listener`
  (`auth_github.rs:220`) y
  `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`
  (`quimera/transporte.rs:122`) fallan al abrir un listener local con
  `Operation not permitted` / `PermissionDenied`. El entorno restringe puertos
  locales. Las pruebas de cuotas y límites pasan dentro de esa misma ejecución.
- `git diff --check`: correcto.

No se modificaron las pruebas de listeners para ocultar el fallo. Falta repetir
la suite completa en un entorno que permita sus puertos locales.

## Decisiones y pendientes

- Se conserva el comando antiguo por compatibilidad, pero pasa por la misma
  caché. Consumo enlaza la vista conjunta en lugar de presentar una lectura
  anónima de la cuenta elegida.
- La identidad es el perfil local resuelto por Quimera. No se inventa una
  correspondencia entre perfiles y personas. Si alguien cambia la sesión del
  CLI fuera de Quimera, una lectura previa puede permanecer en caché hasta cinco
  minutos; su hora de recepción sigue visible. No se inspeccionan credenciales
  para detectar ese cambio.
- No se verificaron respuestas de proveedores reales por instrucción expresa.
  Un cambio del protocolo puede producir «Sin dato»; requiere revisar el
  adaptador con evidencia antes de ampliar formatos admitidos.
- No se agregan consultas CLI a Android: la lista y los comandos nuevos son
  de escritorio. No se promete consulta local de suscripción desde el teléfono.
- Pendientes: verificación visual en Tauri/WebKit, accesibilidad con lector de
  pantalla y medición de arranque, memoria, tamaño nativo y fluidez en hardware.
  No se ejecutó Playwright, Electron, Chromium, Node ni instalación alguna.
  No se realizaron operaciones Git de escritura.
