# Errores encontrados en el motor

Revisión del 22 de diciembre de 2026 sobre `878c0905`. El recorrido completo está en [motor-diagrama.md](motor-diagrama.md). Las rutas sin prefijo son de `prototipo/fiber-rs/src`; `app/` es `prototipo/src-tauri/src`.

**Confirmado** significa que una prueba automática reproduce el error, salvo donde se indica que solo se siguió el camino en el código. Los cortes se simularon con carpetas temporales y agentes de prueba; no se usaron proyectos reales ni cuota.

## Resumen

| # | Gravedad | Qué pasaba | Estado |
|---|---|---|---|
| 1 | Grave | Una fase aprobada antes de un corte quedaba sin integrar para siempre | Arreglado en `9587841b` |
| 2 | Grave | Si Git fallaba al recuperar una fase aprobada, se borraba su trabajo | Arreglado en `92f13ebd` |
| 3 | Grave | Un registro dañado escondía el trabajo de una fase | Arreglado en `51db2ab6` |
| 4 | Medio | Un candado vacío bloqueaba el proyecto para siempre | Arreglado en `dc3e4ccb` |
| 5 | Medio | Un tropiezo del destrabador detenía todas las fases | Arreglado en `8295e87b` |
| 6 | Medio | Un plan dañado detenía el despacho de las demás fases | Arreglado en `4abe9f45` |
| 7 | Medio | Un plan dañado impedía recuperar los demás proyectos | Arreglado en `c0bee6c9` |
| 8 | Medio | Un error interno dejaba el proyecto «trabajando» hasta reiniciar | Arreglado en `80302f82` |
| 9 | Medio | En Windows, el candado de una sesión que se cerró mal no se liberaba | Arreglado en `002f606b` |
| 10 | Medio | Un corte entre dos guardados deja un cambio sin su línea en el historial | Decide Jared: cambia los datos guardados |
| 11 | Menor | Archivos temporales que nadie borraba | Arreglado en `6b1c3d00` |
| 12 | Menor | El historial crece sin límite | Decide Jared: cambia los datos guardados |
| 13 | Grave | El motor no compilaba en Windows | Arreglado en `83392cd9` |
| 14 | Medio | En Windows, el registro de fallos no se guardaba y el destrabador no actuaba | Arreglado en `d15d10f7` |
| 15 | Medio | En Windows, fallaban clonar un proyecto y limpiar una fase | Arreglado en `bf5b117b` |
| 16 | Medio | En Windows, la vista previa de una fase queda sin los paquetes de `node_modules` | Sin arreglar |

## Graves

### 1. Una fase aprobada quedaba sin integrar

- **Cuándo:** la app se cerraba después de aprobar la fase y antes de guardar su trabajo en Git.
- **Por qué:** al volver, la fase pasaba a `Verificada` pero conservaba el punto de control de la reserva. La reconciliación miraba primero ese punto y nunca hacía el commit que faltaba.
- **Efecto:** la fase decía «verificada», no se integraba y las siguientes no arrancaban.
- **Arreglo:** se atiende primero la fase verificada sin rama (`fases_reconciliar.rs:92`) y se limpia el punto de control. La app también lo hace cuando un trabajador se detiene por error, sin esperar a reiniciar.

### 2. Un fallo de Git borraba trabajo aprobado

- **Cuándo:** al recuperar una fase aprobada, Git no podía hacer el commit; por ejemplo, por un `index.lock` que dejó el mismo corte.
- **Por qué:** se ignoraba el error y se borraban la copia y la rama, lo único que tenía ese trabajo.
- **Arreglo:** la copia y la rama se conservan, la fase muestra el motivo y se reintenta cada vez que se abre Quimera. Un `index.lock` de esa copia con más de 60 segundos se quita. El commit recuperado pasa por las mismas revisiones que uno normal: secretos y contenido auditado (`fases_reconciliar.rs:138`).

### 3. Un registro dañado escondía el trabajo

- **Cuándo:** un apagón dejaba a medias `<data>/fases-meta/<run_id>.json`.
- **Por qué:** el archivo ilegible se saltaba en silencio y el motor dejaba de ver la copia de esa fase.
- **Arreglo:** el registro se escribe completo o no se escribe, y antes de crear la copia. Al arrancar se rehacen los registros ilegibles (`fases_git.rs:160`).

## Medios

### 4. Candado de proyecto vacío

Un corte entre crear el candado y escribir su dueño lo dejaba vacío, y eso se leía como «ocupado» siempre. Ahora usa el mismo candado que el almacén de objetivos, que ya sabía recuperarse (`misiones_activas.rs:245`).

### 5. Tropiezo del destrabador

El destrabador es una ayuda opcional. Si fallaba al leer o guardar, el error detenía el despacho entero. Ahora solo se registra (`autonomia/concurrente.rs:98`).

### 6 y 7. Plan guardado ilegible

Una sola fase con el plan dañado detenía a las demás al despachar y, al arrancar, dejaba sin recuperar los otros proyectos. Ahora esa fase queda esperando con el motivo a la vista, su copia no se borra y el resto sigue (`autonomia/concurrente.rs:283`, `objetivo_reinicio.rs:181`).

### 8. Error interno del trabajador

Si el hilo del trabajador se rompía, el objetivo seguía marcado como activo y pulsar «Continuar» no hacía nada. Ahora se recupera lo que estaba en curso, el proyecto queda en pausa con un aviso y se puede continuar (`app/objetivos/despacho.rs:89`).

### 9. Candados en Windows

El motor daba por vivo cualquier proceso, así que el candado de una sesión que se cerró mal no se soltaba nunca. Ahora le pregunta al sistema (`proceso.rs:7`). La prueba fallaba en la PC antes del cambio y pasa después.

### 10. Dos guardados separados (decide Jared)

`guardar_cambio` (`objetivos_store.rs`) reemplaza primero el estado y después el historial. Un corte justo entre los dos deja el estado correcto, pero falta la línea que lo explica. No se pierde trabajo de las fases. Se siguió en el código, que ya lo advierte en un comentario. Arreglarlo exige un archivo de diario nuevo.

## Solo en Windows

Confirmados el 22 de diciembre de 2026 en la PC de Jared, con una copia del código en una carpeta aparte.

- **13. No compilaba.** `agents.rs` exportaba para todos los sistemas un módulo del token de Claude que solo existía en Mac.
- **14. Registro de fallos.** Windows no permite poner un candado en un archivo abierto solo para agregar. El registro quedaba vacío y el destrabador, que decide a partir de él, no hacía nada.
- **15. Rutas.** Rust escribe las rutas como `\\?\C:\…` y Git para Windows no las acepta al clonar. Además, Git las muestra como `C:/…` y el motor creía que eran otras, así que se negaba a borrar la copia y la rama de una fase descartada o repetida.

### Pruebas que siguen fallando en Windows

Quedan 14. Todas fallaban ya antes de los arreglos de Windows.

- **Por herramientas o rutas propias de Mac, según su mensaje:** 5. Esperan `/usr/sbin`, `node` sin `.exe`, Python instalado o programas de prueba que Windows no puede abrir.
- **Sin confirmar si falla el motor o la prueba:** 8. Tocan la vista previa del proyecto (3; una es el error 16, confirmado), los scripts del registro (2), la preparación de dependencias (2) y una fase completa con Node (1).
- **Corte por salida excesiva:** la prueba `captura_y_respeta_timeout_cancelacion_y_tope` no recibe el error esperado. También sin confirmar.

### La app en Windows

Con LLVM instalado, `src-tauri` compila y pasan 256 de sus 259 pruebas. No se abrió la ventana de la app. Las tres que fallan:

- `filtra_identidad_y_agota_tiempo` usa `/bin/sh`, que Windows no tiene.
- `las_pruebas_reutilizan_la_cache…` compara una ruta escrita con `/`.
- `fase_bun_autorizada_con_canarios…`: sin confirmar si falla el motor o la prueba.

El programa de pruebas no arranca con `cargo test` a secas: Windows responde `STATUS_ENTRYPOINT_NOT_FOUND`. Arrancó al ponerle al lado un manifiesto que pide `Microsoft.Windows.Common-Controls` 6.0. `verificar-pc.yml` corre ese mismo comando, así que probablemente falle igual.

### 16. Vista previa sin paquetes (sin arreglar)

Para mostrar una fase, el motor hace una copia y enlaza en ella los paquetes de `node_modules`. Ese enlace solo está escrito para Mac y Linux (`arranque_proyecto.rs:907`), así que en Windows la copia queda sin paquetes. Lo confirma `la_copia_visual_conserva_la_cache_local…` en la PC. Afecta a los proyectos con dependencias, como los de React. Falta decidir cómo enlazar sin pedir permisos especiales, y `arranque_proyecto.rs` ya pasa de 950 líneas: hay que extraer un módulo.

## Menores

### 11. Temporales

Al arrancar se borran los `.tmp.*` con más de un día. Los recientes se respetan porque otro proceso puede estar usándolos. Los `.respaldo.*` también: pueden ser la única copia buena.

### 12. Historial sin límite (decide Jared)

`objetivos_eventos.json` solo crece. El guardado rápido evita reescribirlo entero, así que el costo principal es espacio en disco; no se midió con un historial muy grande. Recortarlo borraría historia.

## Revisado y descartado

- **Corte al retomar una fase.** Parecía que se perdía la carpeta nueva. El trabajo se reconstruye desde los parches guardados; queda una prueba que lo protege.
- **Corte después de integrar.** Repetir el merge responde que ya está hecho y se registra bien.
- **Guardado rápido del historial y candado vacío del almacén (`878c0905`).** Sin errores confirmados; no se tocaron, salvo la limpieza de temporales.

## Sin confirmar

- **Corte durante el merge.** Dejaría el proyecto a medio mezclar. El motor avisa de cambios sin guardar y espera. La ventana es muy corta y no se reprodujo.
- **«Volver a auditar» junto con otras fases.** Usa su propio contador, así que puede pasar el máximo de fases simultáneas. No se encontró daño: cada una trabaja en su copia.

## Pruebas que ya fallaban

Las cuatro estaban desactualizadas; el motor hacía lo correcto.

| Prueba | Por qué fallaba | Qué se hizo |
|---|---|---|
| `fases_exigen_aprobacion…` y `chat_flujo` | Desde `f615ca6a` las fases corren solas. Las pruebas esperaban aprobación manual y usaban un repositorio inexistente | Ahora comprueban los planes antiguos, y una prueba nueva cubre las fases automáticas en orden sobre un repositorio real |
| `simulacion_runs` | `ec3ae1c0` subió el lote del auditor de 40 000 a 100 000 caracteres y el cambio de prueba ya no llenaba cuatro lotes | Se agrandó el cambio de prueba; se siguen exigiendo cuatro auditorías |
| `no_propone_node…` | Contradecía el comportamiento actual | Jared decidió que «nada de Node» vale solo para Quimera por dentro. Los proyectos aceptan `node --test` y `npm test`; se siguen rechazando `npx` y los comandos vacíos |

