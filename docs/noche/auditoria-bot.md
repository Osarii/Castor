# Auditoría del asistente y propuesta de orbe

29-11-2026. Solo investigación y bocetos; **no se cambió la app**. No había
entrega parcial de estos dos archivos ni cambios iniciales en Git.

## Diagnóstico: primero arreglar la disponibilidad

Recorrido leído: `App.svelte` → `EntradaAsistente.svelte` → `Asistente.svelte`
→ comandos `asistente_*` → `asistente.rs` → `asistente_proceso.rs` →
`asistente_acciones.rs` → validación en `modelo.ts` → confirmación →
`caminarAplicar` → acciones del escritorio. También: preferencias, geometría,
pruebas, registro/cancelación Tauri, descubrimiento de binarios y almacén de
cuentas. Se contrastó con `asistente.md` y los tres documentos de diseño.

**Comprobado localmente, sin consultar al modelo:** `claude --version` devuelve
**2.1.312**. `claude --help` y `claude auth status --help` terminan con código 0.
La comprobación de ayuda con los mismos argumentos base de Quimera también
termina con 0, pero reproduce `disponiblePorAyuda: false`:

| Argumentos usados por Quimera | Ayuda local | Consecuencia / propuesta |
| --- | --- | --- |
| `--safe-mode`, `--setting-sources ""`, `--settings '{"disableAllHooks":true}'` | Anunciados | Conservar aislamiento. Safe mode conserva autenticación; no confundirlo con `--bare`, que excluye OAuth. |
| `--tools ""`, `--disallowedTools "*"` | Anunciados; lista vacía desactiva herramientas | Conservar; no habilitar herramientas para resolver el fallo. El comodín no se probó en una consulta. |
| `--strict-mcp-config`, `--mcp-config '{"mcpServers":{}}'` | Anunciados | Conservar MCP vacío. |
| `--no-session-persistence`, `--disable-slash-commands`, `--print`, `--system-prompt` | Anunciados | Conservar. |
| `--max-turns 1` | **No anunciado** | `disponible()` exige encontrar ese texto: descarta esta versión antes de mirar la sesión. Ausencia en ayuda no demuestra que el argumento sea inválido: podría ser oculto. Separar barreras de seguridad y límites de ejecución; verificar soporte con prueba local del parser sin inferencia antes de cambiar la invocación. Mantener el plazo y las barreras. |
| `auth status --json` | Admitido; JSON predeterminado | No se ejecutó el estado real ni se leyeron credenciales. |
| Sin `--json-schema` ni formato de salida explícito | Ambos disponibles | El contrato depende solo del prompt; usar esquema estructurado con adaptación del sobre del CLI y pruebas locales. |

La reproducción ejecutó únicamente `--help`, con los argumentos base anteriores,
y comparó los nueve nombres exigidos en `disponible()`: ocho presentes y
`--max-turns` ausente. No se ejecutó `--print` ni `auth status` real.

## Fallos comprobados por lectura y arreglo propuesto

| Prioridad | Evidencia | Arreglo acotado propuesto |
| --- | --- | --- |
| Alta: mensaje engañoso | `disponible()` reduce cualquier fallo a `false`; `asistente_proveedores()` también oculta errores de binario/cuenta. La interfaz acaba en «Sin sesión compatible», incluso por la ayuda anterior. | Devolver motivo cerrado: no instalado, versión incompatible, sesión ausente, cuenta inválida, plazo o cancelación. Mostrar versión y siguiente paso; nunca stdout/stderr privados completos. |
| Alta: Codex no funciona aquí | `comando()` rechaza Codex y `IA::Codex` no admite deserialización. `asistente.md` aún dice que se ofrece. | Corregir documentación y mantener la exclusión hasta verificar aislamiento equivalente. No presentarlo como alternativa operativa. |
| Alta: el adorno gobierna acciones | `caminarAplicar()` exige que `acompanar()` tenga éxito. Sin ruta, una acción válida no ocurre. Puede dejar una propuesta parcialmente aplicada. | Aplicar acciones confirmadas con sus validaciones, independientemente del gesto. Mostrar progreso real por acción; conservar cancelación y bloqueo de repetición. |
| Media: cancelación demasiado amplia | `Asistente.svelte` cancela al enfocar cualquier elemento fuera del panel; Tauri también al perder foco nativo. Desmontar pierde el chat; cada consulta carece de historial. | Conservar cancelar/cerrar explícitos. Revisar si solo el cambio de foco interno debe conservar la consulta. Explicar «Cada mensaje es independiente» mientras no haya historial acotado. |
| Media: latencia y ausencia de progreso | Se consulta ayuda y sesión al abrir y otra vez antes de cada mensaje: hasta 5 + 5 s, después hasta 60 s de modelo. No hay streaming. Pasear añade hasta 1,1 s + 350 ms por acción (8: hasta 11,6 s nominales). | Cachear capacidades por binario/versión, refrescar sesión antes de enviar, distinguir comprobando/pensando/ejecutando. No elevar plazos como primer arreglo. |
| Media: formato frágil | Serde exige JSON directo y rechaza Markdown, campos extra o una sola acción inválida; todo se descarta. Límites: 8 acciones, 24.000 bytes de JSON, 6.000 de texto. | Mantener lista cerrada, destinos y límites. Pedir salida estructurada, validar su sobre y clasificar error de formato. Como compatibilidad, quitar solo un bloque JSON exterior completo; nunca extraer o ejecutar JSON mezclado con prosa. No reintentar con gasto oculto. |
| Media: estado visual incompleto | `estadoAsistente` solo tiene reposo/pensando/respondiendo. `Panda.svelte` solo cambia la boca al responder; pensando no tiene gesto propio. El panda exterior no recibe el estado de consulta. Error, aplicación y confirmación no se distinguen. | Un estado compartido derivado del ciclo real; etiqueta y símbolo además del color. «Listo» solo tras aplicar, no al recibir una propuesta. |
| Media: funciones que la persona espera | Acciones limitadas a navegación, paneles, ventanas, proyectos/tareas cargados, búsqueda de nombres, tema, borrador y conteos. No hay buscar repos en Internet, clonar, editar archivos, iniciar agentes, maximizar/restaurar ventanas ni coordinar trabajo. `resumir` solo cuenta la captura. | Mostrar alcance y explicar solicitudes imposibles. Ofrecer pasar un borrador al flujo existente; estudiar nuevas acciones por separado, con confirmación propia. No conceder shell al avatar. |
| Baja: captura limitada | Solo 100 proyectos/tareas, nombres de 70 unidades JS; ventanas no se recortan aunque Rust admite 20. No se envía vista actual ni relaciones tarea/proyecto. La selección puede ser ambigua. | Avisar truncamiento, acotar ventanas antes del envío y añadir relación/vista solo si aporta desambiguación. Mantener índices locales y revisión humana. |

**Sospechado, no reproducido con sesión real:** cuenta elegida distinta de la
terminal (`CLAUDE_CONFIG_DIR` sale del almacén); autenticación corporativa u
otro `authMethod` rechazado por igualdad con `claude.ai`; CLI frío que tarda más
de 5 s; respuestas en Markdown o prosa frecuentes; interrupciones del recorrido
por mutaciones de estilo/clase ajenas al panda; bloqueos de red por limpiar el
entorno (incluidos proxy/certificados). Comprobar con fixtures y después en
Tauri con autorización de prueba real. No leer tokens ni llaveros para diagnosticar.

El observador sobre `document.body` y las mediciones de muchos controles pueden
costar en escritorios poblados: es una **hipótesis de rendimiento**, no una
medición. Ya existen pausas al escribir, sin foco, oculto o con movimiento
reducido; no hay bucle por fotograma del paseo. No atribuirle toda la lentitud.

## Bases existentes, sin descargar ni incorporar

Fuentes primarias consultadas en web el 29-11-2026. Tamaños de archivos tal
como los publica la fuente, **no tamaños de integración ni memoria medida**.
No se clonaron repos ni se guardaron recursos. MIT requiere conservar avisos.

| Base y licencia verificada | Reutilización y tamaño | Dependencias y encaje |
| --- | --- | --- |
| [oneko.js](https://github.com/adryd325/oneko.js), [licencia MIT, © 2022 adryd](https://github.com/adryd325/oneko.js/blob/main/LICENSE) | Tabla de estados/fotogramas; JS 269 líneas / 6,52 KB; GIF de gato 3,24 KB, celdas 32×32. No contiene panda rojo. | DOM y JS, sin paquetes de ejecución. Encaja adaptando tabla a Svelte y CSS; **no** importar su seguimiento del ratón, intervalo de 100 ms ni z-index extremo. Arte del gato no resuelve la identidad. |
| [vscode-pets](https://github.com/tonybaloney/vscode-pets), [MIT, © 2022 Anthony Shaw](https://github.com/tonybaloney/vscode-pets/blob/main/LICENSE) | Modelo de comportamientos en `src/panel` y recursos por mascota. Peso total/atlas no verificado; no se encontró panda rojo listo (hay solicitudes). | Extensión VS Code, TypeScript y herramientas de build; usar completa requiere el host VS Code, inadecuado. Solo estudiar estados/código aislable; no traer host, Electron ni personajes de terceros por asumir que MIT cubre sus marcas. |
| [CoPet](https://github.com/ChanceYu/CoPet), [MIT, © 2026 ChanceYu](https://github.com/ChanceYu/CoPet/blob/main/LICENSE) | Referencia de estados por actividad real, espera y fin; paquetes con atlas. Peso de binario/arte no verificado; no se selecciona arte. | [React 18 y Tauri 2; scripts Node](https://github.com/ChanceYu/CoPet/blob/main/package.json), plugins shell/dialog y capa nativa adicional. No adoptar app, hooks ni runtime. Estudiar mapeo de eventos para reutilizar nuestros estados locales; no necesita otra ventana nativa. |
| [VoiceOrbs](https://github.com/amunozdev/voiceorbs), [MIT, © 2026 Alexis Munoz](https://github.com/amunozdev/voiceorbs/blob/main/LICENSE) | [Pulse Orb y Minimal Orb: CSS; contrato de estados](https://github.com/amunozdev/voiceorbs/blob/main/README.md). Tamaño de esos componentes/integración no verificado; tamaño predeterminado visual del contrato: 168 px. | [Galería Next/React, Three y shaders](https://github.com/amunozdev/voiceorbs/blob/main/package.json): descartada completa. Adaptar únicamente CSS sencillo y contrato a Svelte; sin audio, shaders, filtros, React ni actualizaciones por fotograma. No tiene cara de panda. |

**Sprites de panda rojo: encontrados, pero ninguno habilitado como recurso open
source con licencia verificable en un repositorio.** No confundir gratis con MIT:

| Recurso | Condiciones exactas comprobadas / tamaño | Encaje y decisión |
| --- | --- | --- |
| [Elthen: Red Panda](https://elthen.itch.io/2d-pixel-art-red-panda-sprites) | [Elthen’s Common Sense License 1.0](https://www.patreon.com/elthen/posts/licensing-27430241), vigente para adquisiciones desde 1-11-2025: uso personal/comercial y modificación; prohíbe redistribuir/revender arte incluso modificado, blockchain y entrenamiento generativo. Crédito opcional. 32×32; PNG 7 kB + JSON 15 kB; precio libre. | Arte, sin runtime. Buen repertorio (reposo, sueño, movimiento); no garantiza siete estados de asistente. **No incorporar a repo público** sin resolver permiso de redistribución. No es licencia open source verificada en repo. |
| [SharkusMK: Red Panda Player Sprite](https://sharkusmk.itch.io/red-panda-player-sprite) | Términos propios de la ficha, sin nombre/versionado ni licencia de repo: uso comercial con compra, crédito opcional. 32×32, ocho direcciones, PNG 15 kB; USD 1 mínimo al consultar. | Solo arte, cero dependencias. Humanoide, pensado para juego; adaptación de cara y permisos de modificación/redistribución pendientes. No elegible todavía. |
| [Tmecat: Red Panda Top-Down](https://tmecat.itch.io/red-panda-top-down-character-pack-32x32-pixel-art) | Términos propios sin versión: proyectos personales/comerciales; no redistribución ni reventa de originales. No licencia en repo. 32×32, ZIP 68 kB; USD 0,10 en oferta (base USD 1) al consultar. | Solo PNG y fotogramas, sin dependencias. Reposo/caminar, faltan estados expresivos. No incluir originales en repo público; permiso para derivación por aclarar. |

No se eligió ningún pack. Si la condición sigue siendo licencia abierta
verificada **en repo**, conservar arte propio de Quimera es la opción disponible;
los tres packs son pistas para elección/consulta, no aprobaciones de uso.
[Deska](https://deska.dev) se consultó solo como dirección funcional: actividad
comprensible junto al trabajo. Ningún código, texto, logo o recurso suyo se usó.

## Propuesta: cara de panda rojo en un orbe fijo

Conservar escritorio, panel del chat, atajo, confirmaciones, ocultar, reacciones
y tokens vigentes. Acceso fijo de 48–56 px en la barra, sin cubrir controles;
el panel sigue diferido. Proponer retirar el paseo como comportamiento inicial
y como requisito de acciones. Si se conserva por preferencia, será opcional y
solo decorativo. No borrar preferencias ni silenciar avisos útiles.

| Estado real | Señal común a ambas variantes |
| --- | --- |
| Reposo | Cara relajada, aro quieto, «Disponible». Sin animación continua. |
| Escuchando lo que escribís | Ojos atentos y trazo corto, «Leyendo tu mensaje». Solo foco/entrada local; **sin micrófono ni envío antes de Enviar**. |
| Pensando | Tres puntos y arco incompleto; «Pensando…» solo durante la consulta. Comprobación de sesión tiene texto propio. |
| Ejecutando | Flecha y segmentos; nombre real de la acción y posición en la lista, sin porcentaje inventado. |
| Esperando confirmación | Pausa visible y aro doble, «Revisa la propuesta». Sin aplicar ni palpitar eternamente. |
| Listo | Marca de verificación y cara tranquila; «Acciones aplicadas». Si solo respondió texto: «Respuesta lista». |
| Error | Exclamación y cejas bajas, motivo concreto y recuperación. No volver a reposo ocultando el fallo. |

**Pixel art:** reutilizar tabla de fotogramas de oneko.js (MIT) si se elige esa
base; la cara sería una adaptación pixelada de nuestra identidad, no un gato
recoloreado ni un pack de licencia dudosa. 32×32, escala entera y 2–3 cuadros
solo en actividad. Un atlas de siete caras estáticas RGBA ocuparía 28 KiB
decodificado (7×32×32×4), antes de compresión; con tres cuadros cada una, 84 KiB.
PNG final no medido. Licencia externa USD 0 para código MIT; estimación de trabajo
1–2 días para arte, conexión y verificación, sin tarifa económica asumida.

**Vector — recomendada por menor cambio:** reutilizar cabeza/antifaz de
`Panda.svelte` y estudiar el arco CSS de Pulse/Minimal Orb (MIT) si se aprueba
adaptarlo. Un SVG pequeño, un estado Svelte y etiquetas; sin canvas, biblioteca,
textura, blur, fuentes nuevas ni consultas extra. Costo externo USD 0; estimación
0,5–1 día para adaptación y conexión, más prueba en hardware. Objetivo de código
visual ≤5 KiB sin comprimir, **presupuesto propuesto, no resultado medido**.

En ambas: pausa al ocultar/sin foco; movimiento reducido estático, estado por
texto e icono y acceso de teclado ≥44 px. Android podría usar el mismo dibujo,
pero hoy no tiene este asistente ni sus comandos: no prometer funcionalidad allí.
Medir arranque, memoria y fluidez en Tauri antes/después; rechazar una variante
que empeore esas métricas. Menos observación geométrica es una ventaja esperada,
no una garantía sin medir. Prioridad: disponibilidad → errores → acciones sin
recorrido → avatar; cambiar solo el dibujo no arregla el bot.

## Entrega y verificación

`orbe-bocetos.html` es una lámina autocontenida con 14 muestras originales:
dos variantes × siete estados. No consulta servicios ni simula tareas reales.
Se abre como archivo local; no selecciona ni guarda una variante en Quimera.

- `bun test src` en `prototipo/`: **390 pasan, 0 fallan**, 79 archivos.
- `bun run check`: **0 errores y 0 avisos**; máximo de código existente 941 líneas.
- No se tocó Rust; no se ejecutó `cargo test`. No se instaló ni descargó nada.
- Boceto comprobado estructuralmente: estados, referencias SVG locales, ausencia
  de scripts/recursos externos y archivos por debajo de 950 líneas.
- Pendiente: elección de variante/base, prueba visual en WebKit/Tauri y Android,
  parser real de `--max-turns`, sesión/cuota y rendimiento en hardware. No se
  ejecutaron Node, Playwright, Chromium, modelos ni servicios reales.
