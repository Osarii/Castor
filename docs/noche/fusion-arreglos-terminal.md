# Fusión de arreglos y terminal

29 de noviembre de 2026. Resolución en el árbol de trabajo, sin modificar el
índice, cambiar de rama ni ejecutar operaciones Git de escritura.

## Resolución y decisión

`UsoIa.svelte` conserva un único botón compacto «Uso de IA», sin porcentajes
exteriores. Abre un diálogo en el Portal existente, con scroll limitado al
espacio entre barras, Cerrar, Escape, confinamiento y devolución del foco.
Se conservan superficies y tokens Grafito y rojo del diseño existente.

El detalle carga `PanelCuotas` mediante el cargador diferido del registro.
Reutiliza sus tarjetas por proveedor y cuenta, cuota restante, reinicio,
recepción, errores y motivos de «Sin dato». «Abrir panel» conserva el acceso
a la ventana de cuotas. No se duplican presentación, modelo ni servicio.
La lista se lee al abrir; Codex requiere «Consultar cuota» en cada cuenta y
conserva la caché nativa de cinco minutos. No hay temporizadores ni consultas
de cuotas desde el dock, ni cambios en las dependencias.

Ante la incompatibilidad entre el detalle global de arreglos y la atribución
por cuenta de cuota.md, prevalece el contrato por cuenta. Los dos grupos de
Antigravity no se presentan como cuentas ni se recuperan las llamadas globales
`uso_claude`/`uso_antigravity`: no acreditan identidad. Claude y Gravity conservan
la explicación local de indisponibilidad del módulo Cuotas. No se inventan
porcentajes ni se lanzan agentes para obtenerlos.

## Revisión de la fusión automática

- Chat: se conserva `asegurarBorrador`, la separación de borradores por tarea,
  la carga diferida con plazo, frontera de errores y Reintentar. El contenedor
  existente se identifica por proyecto y tarea, por lo que reinicializa la
  vista al cambiar de destino. No hay otra implementación del cargador.
- Sesiones: se conserva el estado aditivo `estado_sesion` y la distinción entre
  sesión ausente, CLI ausente y comprobación imposible. La comprobación de
  Claude predeterminado coincide con el entorno del motor; las cuentas propias
  mantienen su directorio. Las tarjetas conservan `CuotaCuenta` y sus acciones.
- Dock/proyectos: se conservan Organizar y Escritorio con acciones y rótulos,
  el único acceso permanente a Proyectos con retorno de foco, el panda,
  la cuadrícula adaptable y el registro de paneles.
- Actividad: permanecen los tokens verdes `--ok`/`--okf`, iconos y textos;
  error conserva rojo. No se alteran ejecución, cancelación ni sondeos.

La regresión de arreglos ahora comprueba el desplegable compacto, carga al
abrir, reutilización por cuenta, scroll y ausencia de llamadas globales.
Se mantienen las pruebas funcionales de cuotas, borradores y sesiones.

## Verificación

Desde `prototipo/`:

- `bun test src`: **514 pasan, 0 fallan**, 97 archivos.
- `bun run check`: **0 errores, 0 avisos**; máximo frontend 941 líneas, bajo 950.
- `bun run build`: **correcto**; Cuotas y VistaChat conservan chunks separados.
- `bun scripts/contraste.ts`: **94 pares correctos, 0 fallos**.
- `git diff --check`: correcto; sin marcadores de conflicto en fuentes o docs.

Desde `prototipo/src-tauri/`, con `CARGO_TARGET_DIR` intacto:

- `cargo test --offline`: **86 pasan y 2 fallan** por `PermissionDenied:
  Operation not permitted` al abrir listeners locales. Afecta a
  `auth_github::tests::cancelacion_y_plazo_liberan_listener` y
  `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.
  La suite completa **no está verde** en este sandbox; requiere repetición
  donde se permita loopback. No se modificaron ni ignoraron pruebas en código.
- Repetición con `--skip` únicamente para esas dos pruebas: **86 pasan,
  2 filtradas**, tres suites correctas.

## Pendientes y límites

Falta inspección visual y de teclado en WebKit/Tauri, texto al 150 %, lector de
pantalla y Android real. No se midieron arranque, memoria, tamaño nativo ni
fluidez en hardware. Las verificaciones de estructura no sustituyen esas
mediciones. No se comprobaron sesiones o cuotas reales ni se accedió a llaveros
o servicios remotos. No se instalaron recursos ni se ejecutaron Node,
Playwright, Electron o Chromium.

El contenido del conflicto está resuelto. `git status` seguirá mostrando `UU`
en `UsoIa.svelte` porque, por instrucción, el índice conserva sus tres etapas
hasta que el script registre la resolución. No se hizo `git add` ni commit.
