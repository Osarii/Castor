# Asistente de Quimera

Actualizado el 29-11-2026 a partir de [auditoria-bot.md](auditoria-bot.md).

## Uso y alcance

En el escritorio, después de entrar, el acceso es un **orbe fijo en la barra
superior**, con una cara original de panda rojo de origami de 48 × 48 px.
La cara usa planos rojos y crema, aristas y pliegues; no es una imagen externa.
El chat se abre inmediatamente debajo del orbe, junto al borde derecho.
El acceso conserva nombre accesible, foco visible y los atajos **Ctrl + Alt + P**
y **⌘ + ⌥ + P**. Escape dentro del chat y Cerrar cierran el panel y devuelven
el foco al acceso. No hay voz, micrófono ni dictado.

1. Comprueba la sesión de Claude Code; el selector muestra su versión.
2. Escribe y envía el mensaje. Usa tu suscripción y puede consumir su cuota.
3. Revisa la respuesta y todas sus acciones antes de **Confirmar y aplicar
   propuesta**. Solo la confirmación las aplica.
4. Mientras aplica, el orbe y el panel muestran la acción real y su posición
   en la lista. No hay porcentajes simulados ni espera por un gesto.
5. Un borrador permite editar título y criterio y pulsar **Revisar en Nueva
   tarea**. El formulario existente sigue pidiendo confirmar su creación.

Permite navegar, abrir paneles y proyectos/tareas cargados, mostrar/minimizar/
cerrar ventanas internas, organizar ventanas, buscar localmente por nombre,
cambiar el tema, preparar un borrador o contar los estados de la captura.
Cerrar ventanas adicionales puede descartar borradores: la propuesta lo avisa;
la principal se minimiza. No controla otras aplicaciones.

No puede buscar repositorios en Internet, clonar, editar archivos, ejecutar
comandos, iniciar agentes, maximizar/restaurar ventanas, publicar ni enviar
mensajes. Para continuar una tarea se usa el flujo existente de Fases. Estas
limitaciones aparecen en el chat y en las instrucciones del modelo.

**Cada mensaje es independiente**: no se envía historial ni se guarda el chat.
Cambiar el foco interno, cambiar de aplicación u ocultar el documento conserva
la consulta. Cancelar y cerrar/desmontar el panel sí cancelan; destruir la
ventana o salir también termina los procesos. Los resultados tardíos se ignoran.

Las propuestas usan una captura. Se validan completas antes de empezar y se
revalida cada destino justo antes de aplicarlo. Una cancelación o un destino
que desaparece detiene lo pendiente, conserva lo aplicado y bloquea repetir
esa propuesta: hay que enviar otro mensaje. No se promete una transacción.
El foco, la geometría, el dibujo y las animaciones no condicionan las acciones.

## Disponibilidad, errores y CLI

Solo se ofrece **Claude Code con suscripción `claude.ai`**, usando el ejecutable
descubierto y la cuenta elegida en los almacenes existentes de Quimera.
Codex sigue excluido: no tiene aquí una barrera equivalente verificada para
deshabilitar todas sus herramientas. Gravity tampoco ofrece ese contrato.
No se agregaron proveedores, claves ni servicios, ni se tocaron los almacenes.

Al abrir, pulsar **Volver a comprobar** y antes de cada consulta se comprueba
la sesión local. Las capacidades se guardan en una única entrada en memoria
por ruta y revisión del ejecutable (tamaño y modificación), junto a la versión;
se invalidan al cambiar el archivo. La sesión nunca se cachea.

La ayuda debe anunciar las barreras necesarias y la salida estructurada.
**`--max-turns` no necesita aparecer en la ayuda:** se verifica con
`--max-turns 1 auth help`. Una segunda prueba con una opción inexistente y
`auth help` debe fallar, para descartar parsers que ignoran opciones desconocidas.
Ambas son locales: no usan `--print`, no consultan al modelo ni comprueban una
sesión. El límite `--max-turns 1` permanece en la consulta real.

La prueba local del Claude Code instalado **2.1.312** confirmó que el argumento
oculto funciona con `auth help` y que la opción inventada falla. `--version`
acepta ambas opciones, por lo que no se usa como prueba del parser.

Los motivos son mensajes controlados: ejecutable ausente, versión incompatible,
cuenta inválida, sesión ausente/no comprobable, autenticación incompatible,
plazo, cancelación, fallo del CLI, formato inválido o destino inválido. Se
indica la versión cuando se conoce y cómo recuperarse. No se devuelve stdout,
stderr, rutas del almacén ni diagnósticos privados como mensaje de error.
No hay reintentos con gasto oculto ni alternativas con más permisos.

La consulta mantiene carpeta temporal privada y vacía, argumentos separados
sin shell, entorno limpio, modo seguro, configuración de fuentes vacía,
hooks deshabilitados, herramientas vacías y denegadas, MCP vacío y estricto,
skills/comandos deshabilitados y ausencia de persistencia de sesión.

Ahora solicita **`--output-format json --json-schema …`**. El esquema enumera
las doce variantes cerradas y sus campos/límites. Se exige un sobre `result`
con `subtype: success` e `is_error: false`; `structured_output` se pasa por la
misma validación Serde y de destinos. Para compatibilidad se admite `result`
como JSON directo o un único bloque exterior JSON completo. Nunca se extrae
JSON mezclado con prosa ni se usa un resultado alternativo si la salida
estructurada presente es inválida.

Rust y frontend siguen rechazando campos extra, tipos nuevos, controles,
índices no enteros/negativos/fuera de captura, más de ocho acciones, texto de
respuesta mayor de 6.000 bytes o contrato mayor de 24.000 bytes. El esquema
orienta la generación; no sustituye las validaciones de permisos y tamaños.

Cada mensaje comparte solo su texto y nombres acotados de hasta 100 proyectos,
100 tareas con estado y 20 ventanas; los identificadores y rutas quedan locales.
No se leen ni envían archivos. La interfaz explica el envío. Los nombres y las
respuestas son datos no confiables y se muestran como texto.

Cada proceso local tiene plazo de 5 s; el del modelo, 60 s. Solo puede haber
una consulta/comprobación a la vez. Se limitan stdout y stderr a 64 KiB cada
uno. Error, exceso, cancelación, plazo y salida terminan proceso y descendientes.
Los estados distinguen comprobación de sesión y consulta; un evento nativo con
el identificador de consulta marca el comienzo de la inferencia. No hay streaming
ni sondeo. El listener se libera al cerrar y nunca ejecuta acciones.

## Orbe, estados y reacciones

El mismo estado real alimenta el acceso y la cabecera del chat:

| Estado | Señal visible |
| --- | --- |
| Reposo | Cara tranquila y «Disponible». |
| Leyendo | Trazo de escritura y «Leyendo tu mensaje» durante la edición; sin envío previo. |
| Comprobando | Puntos y «Comprobando sesión…». |
| Pensando | Puntos y «Pensando…» mientras consulta. |
| Esperando confirmación | Pausa, borde de aviso y «Revisa la propuesta». |
| Ejecutando | Flecha y `posición/total · nombre real de la acción`. |
| Listo | Verificación, ojos tranquilos y «Respuesta lista» o «Acciones aplicadas». |
| Error | Exclamación, cejas, borde de error y motivo con recuperación. |

**Todos los dibujos son estáticos**, incluso durante actividad: no hay
animación continua, temporizador de mascota, fotogramas, canvas, filtros ni
biblioteca de movimiento. Esto también elimina trabajo animado sin foco,
oculto o con movimiento reducido. Los estados se distinguen por texto y símbolo
además del color. Se usan los tokens vigentes de `app.css`, incluidos los tres
tonos de la cara; las marcas existentes no se modificaron.

Se retiraron el paseo, arrastre, rutas, búsqueda de obstáculos, posturas,
observadores del escritorio y sus selectores/preferencias muertos. La clave
local de preferencias se conserva: las preferencias previas de **Reacciones**
y **Ocultar el panda** siguen funcionando; las antiguas coordenadas y Pasear
se ignoran. No se borra ninguna otra preferencia.

En **Ajustes → Panda asistente**, ocultar reemplaza la cara por un acceso de
texto e icono en el mismo lugar. El atajo permanece operativo. Si no se puede
guardar una preferencia, se conserva durante la sesión y se avisa en Ajustes.

Las reacciones siguen leyendo solo tareas/fases ya cargadas: necesita atención,
verificada, fallida o completada. Como máximo muestran un aviso, con al menos
90 s entre avisos, **Ir a Fases** y **Descartar**. Un mismo estado no se repite;
si desaparece el hecho, se retira. No consultan servicios, no roban foco y no
se muestran al escribir, con un diálogo/menú, sin foco o con el panda oculto.

### Regresión del clic derecho

Se eliminaron los dos mecanismos sospechados de la desaparición:

- No hay `pointerdown` global, estado `interactuando` ni `visibility:hidden`.
  Un menú contextual que omite `pointerup` ya no puede dejar oculto el acceso.
- El acceso vive en la barra superior, fuera de las ventanas de trabajo.
  No existe `.pausado .panda{z-index:9}` ni cambio de capa por foco o reducción
  de movimiento. La barra mantiene su capa existente; no se agregó una superior
  a los diálogos de la aplicación.

`orbe.test.ts` cubre estructuralmente ambos mecanismos retirados y su ubicación
real en la barra; no equivale a una reproducción manual del menú nativo.

## Optimización y verificación

El chat sigue siendo un chunk diferido; el formulario de tarea se carga solo
al pedirlo. No se añadieron dependencias, imágenes raster, fuentes, procesos
residentes, descargas ni servicios. Se retiraron el observador de `body`, las
mediciones de controles y el temporizador del paseo.

Las pruebas de Bun cubren preferencias antiguas/corruptas, hechos reales,
aplicación en orden sin gesto, cancelación antes/entre acciones, errores de
destino, estados reales, atajo, ausencia de cancelación por foco y los dos
mecanismos de desaparición. Los tests Rust usan un ejecutable de prueba local
para el parser oculto, control negativo, cache/invalidez, sesión fresca,
cancelación y mensajes que no filtran diagnósticos. También cubren esquema,
sobres del CLI, límites, prosa/Markdown y destinos, además de la suite existente
de cancelación, plazos y terminación de descendientes.

- `bun test src`: **389 pasan, 0 fallan**, 79 archivos.
- `bun run check`: **0 errores y 0 avisos**. Máximo de código frontend:
  941 líneas; archivos Rust modificados también por debajo de 950.
- `bun run build`: **en verde**; el chat conserva su chunk diferido
  (15,04 kB de JS; 5,90 kB gzip, más su importación diferida de eventos Tauri).
- `cargo test --offline asistente` en `src-tauri`: **13 pasan**.
- `cargo test --offline` completo: **70 pasan, 2 fallan** por el sandbox,
  que rechaza `TcpListener::bind` con `Operation not permitted` en
  `auth_github::tests::cancelacion_y_plazo_liberan_listener` y
  `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.
  No son fallos del bot; no se modificaron ni omitieron esas pruebas.
- Detector mecánico de diseño: sin hallazgos en acceso, cara y chat.
- `git diff --check`: sin problemas.

Se compiló también la revisión anterior (`HEAD`) en una copia temporal dentro
  del árbol de trabajo, con las mismas dependencias instaladas y entorno de
  build; luego se retiró esa copia. Comparación de todos los assets JS y CSS
  (gzip por archivo con la misma herramienta):

| Medida | Antes | Después |
| --- | ---: | ---: |
| JS + CSS, bytes | 1315924 | 1305073 |
| JS + CSS gzip, bytes | 417927 | 414530 |
| JS principal, bytes | 131470 | 121659 |
| JS principal gzip, bytes | 42555 | 39245 |

Son tamaños de build, no mediciones de memoria, arranque ni fluidez en Tauri.

### Decisiones y dudas de esta entrega

- Se eligió el orbe completamente estático: es la opción con menor trabajo de
  renderizado y evita los dos fallos del acceso flotante.
- Se mantiene la igualdad de autenticación `claude.ai`; otros métodos no se
  habilitan sin comprobar garantías equivalentes.
- No se añadieron historial, nuevas acciones, shell, voz ni asistente móvil.
  Android conserva su flujo propio; no tiene estos comandos de escritorio.
- Falta verificar sesión/cuota e inferencia real, incluido el comportamiento
  conjunto de esquema y límite de turnos, sin gastar cuota durante esta tarea.
- Falta revisión visual/interacción en WebKit/Tauri y Android y medición de
  arranque, memoria y fluidez en hardware. El build no demuestra esas métricas.
  Se generó una lámina local desde el SVG compilado, pero Quick Look no pudo
  renderizar dentro del sandbox; los conversores instalados no soportaron SVG.
- No se ejecutaron Node, Playwright, Chromium, modelos, migraciones ni servicios
  reales. No se hicieron operaciones de escritura de Git.
