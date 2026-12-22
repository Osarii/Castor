# Diagrama del motor de Quimera

Cómo avanza un proyecto desde que se crea hasta que se cierra, según el código del 22 de diciembre de 2026, con los arreglos de `docs/motor-hallazgos.md`. Si este documento y el código no coinciden, manda el código.

El motor vive en `prototipo/fiber-rs/src`; las rutas sin prefijo son de ahí. Las que empiezan con `app/` son de `prototipo/src-tauri/src`.

**Palabras que se repiten**

- **Objetivo:** el proyecto con su plan. **Tarea:** una fase de ese plan.
- **Misión:** un intento de ejecutar una fase. Tiene un identificador propio (`run_id`).
- **Copia de la fase:** una carpeta aparte (worktree de Git) donde trabaja el agente sin tocar tu proyecto.
- **Punto de control:** el trabajo a medias que se guarda para seguir después.

## 1. El camino completo

```mermaid
flowchart TD
    A["Crear el plan por fases<br/>objetivo_fases.rs:72"] --> B["Guardar el objetivo"]
    B --> C{"¿Aprobado?"}
    C -->|"continuar con plan_aprobado<br/>autonomia/mutaciones.rs:46"| D["Despertar un trabajador por objetivo<br/>app/objetivos/despacho.rs:67"]
    D --> E["Despachar<br/>autonomia/concurrente.rs:70"]
    E --> F{"¿Hay una fase lista?<br/>objetivos.rs:456"}
    F -->|sí| G["Crear o retomar la copia<br/>fases_git.rs:42, fase_silencio.rs:229"]
    G --> H["Reservar el intento: En curso<br/>autonomia/intento.rs:43"]
    H --> I["Supervisor prepara el trabajo<br/>mission_orchestration.rs:476"]
    I --> J["Agente implementa<br/>mission_orchestration.rs:615"]
    J --> K["Revisar que no tocó archivos ajenos<br/>mission_orchestration.rs:727"]
    K --> L["Correr las pruebas<br/>mission_orchestration.rs:794"]
    L -->|"fallan y queda margen"| J
    L -->|pasan| M["Auditar<br/>mission_orchestration.rs:893"]
    M -->|"pide arreglos<br/>:993"| J
    M -->|aprueba| N["Guardar resultado y commit en la rama de la fase<br/>autonomia/concurrente.rs:431"]
    M -->|"bloquea o no alcanza"| X["Fallo: ver sección 3"]
    L -->|"se acaba el margen"| X
    N --> O["Verificada"]
    O --> P["Integrar la rama en el proyecto<br/>fases_integracion.rs:134"]
    P --> Q["Mover la base de las fases que faltan<br/>fases_integracion.rs:261"]
    Q --> E
    F -->|"todas verificadas e integradas"| R["Cierre del proyecto<br/>cierre_proyecto.rs:292"]
    R -->|"el recorrido falla"| S["Agregar una fase de reparación<br/>cierre_proyecto/reparacion.rs"]
    S --> E
    R -->|bien| T["Terminado"]
```

**Aprobación.** Los planes actuales se aprueban una sola vez, al empezar; después cada fase corre e integra sola (`ejecucion_automatica`, `objetivos.rs:389`). Los objetivos antiguos, sin permisos guardados, sí piden aprobar tarea por tarea y confirmar cada integración. Esos pueden usar el despacho de una en una (`autonomia/despacho.rs:26`).

**Varias fases a la vez.** Se lanzan hasta 4 si no dependen entre sí ni comparten archivos (`limite_efectivo`, `autonomia/concurrente.rs:37`). Cada una corre en su hilo. Solo el hilo del trabajador escribe el almacén; los demás le mandan su resultado.

## 2. Los estados de una fase

Los diez estados están en `objetivos.rs:136`.

```mermaid
stateDiagram-v2
    [*] --> Pendiente
    Pendiente --> EnCurso: se reserva el intento
    Pendiente --> EsperandoAprobacion: no se puede preparar la copia, la base o el ajuste
    Pendiente --> Fallida: presupuesto agotado

    EnCurso --> Verificada: pruebas y auditoría pasan
    EnCurso --> Pendiente: fallo con intentos disponibles, o espera de cuota
    EnCurso --> Fallida: sin intentos, mismo fallo repetido o sin presupuesto
    EnCurso --> FallidaAuditoria: el auditor bloquea o se agotan las reparaciones
    EnCurso --> AuditoriaIncompleta: la auditoría no terminó
    EnCurso --> EsperandoAprobacion: pregunta, corte, cancelación o trabajo a medias
    EnCurso --> Parcial: silencio
    EnCurso --> Bloqueada: silencio sin cierre confirmado o base cambiada
    EnCurso --> Descartada: objetivo cancelado

    AuditoriaIncompleta --> Verificada: volver a auditar
    AuditoriaIncompleta --> FallidaAuditoria: volver a auditar
    AuditoriaIncompleta --> EsperandoAprobacion: volver a auditar, con trabajo guardado

    Fallida --> Pendiente: reintentar
    Parcial --> Pendiente: continuar o reintentar
    FallidaAuditoria --> Pendiente: reintentar
    EsperandoAprobacion --> Pendiente: aprobar, responder, reanudar o reintentar
    Fallida --> Parcial: recuperar la última, con reparos
    Fallida --> Verificada: recuperar la última
    Parcial --> Verificada: recuperar la última

    Verificada --> Pendiente: conflicto al integrar, se repite
    Verificada --> Bloqueada: no se pudo integrar
    Verificada --> EsperandoAprobacion: la copia se perdió o Git no pudo guardar la entrega
    EsperandoAprobacion --> Verificada: se guardó la entrega pendiente
    Bloqueada --> EsperandoAprobacion: revisar recuperación
    Bloqueada --> Pendiente: reintentar sin intentos, o destrabador

    Pendiente --> Descartada: descartar o cancelar
    EsperandoAprobacion --> Descartada: descartar o cancelar
    Fallida --> Descartada: descartar o cancelar
    Parcial --> Descartada: descartar o cancelar
    AuditoriaIncompleta --> Descartada: cancelar
    FallidaAuditoria --> Descartada: cancelar
    Verificada --> [*]: integrada
    Descartada --> [*]
```

`Verificada` no es el final. La fase termina cuando además tiene `integrada_en`; hasta entonces su trabajo está solo en la rama `castor/fase/<run_id>`.

### Quién produce cada cambio

| Hacia | Desde | Quién y dónde |
|---|---|---|
| `EnCurso` | `Pendiente` | Reserva del intento: `autonomia/intento.rs:112` |
| `Verificada` | `EnCurso` | Resultado aprobado: `autonomia/intento.rs:341` |
| `Verificada` | `EnCurso` | Resultado encontrado al reiniciar: `objetivo_reinicio.rs:232` |
| `Verificada` | `AuditoriaIncompleta` | Volver a auditar: `autonomia/reauditoria.rs:133` |
| `Verificada` | `Fallida`, `Parcial` | Recuperar la última entrega: `autonomia/mutaciones.rs:199` |
| `Pendiente` | `EnCurso` | Otro intento o cambio de agente: `objetivos.rs:606`, `objetivos.rs:628` |
| `Pendiente` | `EnCurso` | Espera de cuota u otra cuenta: `cuota_espera.rs:283`, `cuota_espera.rs:297` |
| `Pendiente` | `Verificada` o detenida | Repetir tras un conflicto o un fallo: `fases_integracion.rs:483` |
| `Pendiente` | detenida | Continuar, reanudar, aprobar: `autonomia/mutaciones.rs:76`, `:132`, `:288` |
| `Pendiente` | `EsperandoAprobacion` | Respuesta a una pregunta: `cerebro/preguntas.rs:121` |
| `Pendiente` | `EsperandoAprobacion` | Dependencia instalada: `app/instalador_faltante.rs:39` |
| `Fallida` | `EnCurso` | Intentos agotados o fallo repetido: `objetivos.rs:585`, `:590`, `:620` |
| `Fallida` | `Pendiente`, `EnCurso` | Presupuesto agotado: `objetivo_presupuesto.rs:42` |
| `FallidaAuditoria`, `AuditoriaIncompleta` | `EnCurso` | Veredicto del auditor: `autonomia/intento.rs:458` |
| `Parcial`, `Bloqueada` | `EnCurso` | Silencio: `corrida_silencio.rs:52` |
| `Bloqueada` | `Verificada` | Fallo al integrar: `fases_integracion.rs:74` |
| `EsperandoAprobacion` | `Pendiente` | No se pudo preparar la fase: `autonomia/concurrente.rs:49` |
| `EsperandoAprobacion` | `EnCurso` | Corte sin resultado: `objetivo_reinicio.rs:257` |
| `EsperandoAprobacion` | `EnCurso` | No se pudo guardar el trabajo: `autonomia/concurrente.rs:508` |
| `EsperandoAprobacion` | `EnCurso` | Pregunta del agente: `cerebro/preguntas.rs:55` |
| `EsperandoAprobacion` | `EnCurso` | Falta memoria de Cerebro: `cerebro/cupos/mod.rs:154` |
| `EsperandoAprobacion` | `EnCurso` | Plan guardado ilegible al reiniciar: `objetivo_reinicio.rs:181` |
| `EsperandoAprobacion` | `Verificada` | La copia se perdió: `fases_reconciliar.rs:204` |
| `EsperandoAprobacion` | `Verificada` | Git no pudo guardar la entrega; se reintenta al abrir la app: `fases_reconciliar.rs:185` |
| `Verificada` | `EsperandoAprobacion` | Entrega pendiente que ya se pudo guardar: `fases_reconciliar.rs:167` |
| `EsperandoAprobacion` | `Bloqueada` | Revisión de la persona: `autonomia/mutaciones.rs:350` |
| `Descartada` | casi todas | Cancelar o descartar: `autonomia/mutaciones.rs:222`, `:310` |

Cancelar el objetivo no cambia las fases `EnCurso`, `Verificada` ni `Bloqueada`. La que está en curso pasa a `Descartada` cuando su agente se detiene.

## 3. Qué pasa cuando algo sale mal

```mermaid
flowchart TD
    F["Termina un intento<br/>autonomia/intento.rs:253"] --> C1{"¿Cancelado?"}
    C1 -->|"el objetivo"| DES["Descartada"]
    C1 -->|"solo la fase"| ESP["Esperando aprobación"]
    C1 -->|no| C2{"¿Se quedó en silencio?"}
    C2 -->|sí| SIL["Parcial o Bloqueada, objetivo en pausa<br/>corrida_silencio.rs:42"]
    C2 -->|no| C3{"¿Hizo una pregunta?"}
    C3 -->|sí| PRE["Esperando respuesta<br/>cerebro/preguntas.rs:49"]
    C3 -->|no| C4{"¿Sin cuota?"}
    C4 -->|sí| CUO["Devolver el intento<br/>cuota_espera.rs:246"]
    CUO --> ROT["Pasar a otra cuenta<br/>rotacion_cuentas.rs:46"]
    ROT --> PEN["Pendiente"]
    C4 -->|no| C5{"¿Éxito?"}
    C5 -->|sí| VER["Verificada"]
    C5 -->|no| C6{"¿Queda presupuesto?"}
    C6 -->|no| FAL["Fallida"]
    C6 -->|sí| C7["Clasificar el fallo<br/>objetivos.rs:560"]
    C7 -->|"queda intento"| PEN
    C7 -->|"sin intentos o fallo repetido"| FAL
    FAL --> DST["Destrabador: otra IA propone un ajuste<br/>destrabador/despacho.rs:80"]
    ESP --> DST
    DST -->|"propuesta válida"| PEN
    DST -->|"2 intervenciones o 4 rondas"| HUM["Espera a la persona"]
```

El orden importa: la primera pregunta que se cumple decide el estado.

| Desvío | Qué hace el motor | Dónde |
|---|---|---|
| Cuota agotada | No cuenta el intento. Usa otro agente u otra cuenta si hay; si no, espera la hora de renovación o 15 minutos. La app revisa cada 15 segundos | `cuota_espera.rs:246`, `rotacion_cuentas.rs:46`, `app/objetivos/despacho.rs:276` |
| Silencio | Si el agente no escribe nada durante el límite, lo detiene, guarda el trabajo y pausa el objetivo | `isolation/silencio.rs:23`, `corrida_silencio.rs:42` |
| Pausa | No lanza fases nuevas. Las que ya corren terminan y guardan su resultado | `autonomia/mutaciones.rs:42` |
| Cancelar una fase | Avisa al agente que pare y guarda el trabajo a medias | `despacho_real.rs:61`, `app/objetivos/despacho.rs:394` |
| Cancelar el objetivo | Detiene los agentes y descarta lo que no estaba verificado | `autonomia/mutaciones.rs:214` |
| Fase dividida | Reparte una fase grande en 2 a 8. La huella del plan evita aplicar una propuesta vieja | `objetivo_division.rs:151`, `autonomia/mutaciones.rs:486` |
| Reversión | Prepara un commit que deshace la fase y lo guarda aparte; no lo aplica | `objetivo_reversion.rs:26` |
| Mensaje a la fase | Queda en cola y se entrega en el próximo intento. Vuelve a la cola si el agente no llegó a arrancar | `mensajes_cola.rs:45`, `:80`, `:96` |
| Vencimiento | Pausa el objetivo y no lanza más | `autonomia/concurrente.rs:159` |

### Integrar una fase

Las integraciones van de una en una (`INTEGRACION`, `fases_integracion.rs:22`).

```mermaid
flowchart TD
    I["Fase verificada con rama"] --> R1{"¿La rama es la misma que se verificó?"}
    R1 -->|no| B["Bloqueada"]
    R1 -->|sí| R2{"¿Tenés cambios sin guardar que chocan?"}
    R2 -->|sí| W["Sigue verificada y se reintenta cada 2 segundos"]
    R2 -->|no| M["git merge<br/>fases_integracion.rs:226"]
    M -->|limpio| OK["Se registra la nueva base y se borra la rama"]
    M -->|conflicto| AB["Se deshace el merge"]
    AB --> RE["La fase se repite sobre la base nueva<br/>fases_integracion.rs:382"]
    RE -->|"no quedan intentos"| B
```

### Al volver a abrir la app

```mermaid
flowchart TD
    S["Arranque<br/>app/objetivos.rs:236"] --> T["Buscar fases que quedaron En curso<br/>objetivo_reinicio.rs:139"]
    T --> U{"¿Hay resultado guardado?"}
    U -->|sí| V["Aplicarlo como si hubiera terminado"]
    U -->|no| Y["Guardar lo que haya y esperar aprobación"]
    V --> Z["Revisar las copias en disco<br/>fases_reconciliar.rs:32"]
    Y --> Z
    Z -->|"verificada sin commit"| K["Hacer el commit que faltó<br/>fases_reconciliar.rs:151"]
    K -->|"Git falla"| KE["Conservar la copia y esperar;<br/>se reintenta al próximo arranque"]
    Z -->|"tiene trabajo a medias"| G["Conservar el punto de control"]
    Z -->|"no pertenece a nadie"| D["Borrar la copia y su rama"]
    K --> W["Despertar lo que estaba pendiente"]
    G --> W
    D --> W
```

Mientras esto corre, los comandos sobre objetivos esperan (`esperar_recuperacion`, `app/objetivos.rs:229`).

### Cierre del proyecto

`Pendiente → Resumen → Recorrido → Terminado`, con `EsperaCuota` y `Fallido` como desvíos (`cierre_proyecto.rs:327`). Una IA redacta el resumen y luego la app recorre el proyecto y toma capturas. Si el recorrido falla, puede agregar una fase de reparación al plan (`app/objetivos/despacho.rs:201`).

## 4. Archivos, candados y procesos

`<data>` es la carpeta de datos de la app.

| Paso | Archivos | Candado | Proceso o hilo |
|---|---|---|---|
| Leer y guardar objetivos | `<data>/objetivos.json`, `<data>/objetivos_eventos.json` | `objetivos.worker.lock` con PID y `.guard` del sistema (`objetivos_store.rs:63`) | El que hace la operación |
| Trabajador del objetivo | — | `OBJETIVOS_ACTIVOS`: uno por objetivo; `CERROJO` (`app/objetivos.rs:216`) | Hilo `quimera-objetivo-autorizado` |
| Reservar un lugar | — | `MisionesActivas`, de 1 a 4 (`misiones_activas.rs`) | `caffeinate`, para que la Mac no se duerma (`vigilia.rs:24`) |
| Tarea única por proyecto | `<data>/locks-misiones/<huella>/.castor-mision.lock` | Ese mismo archivo, con PID (`misiones_activas.rs:245`) | — |
| Copia de la fase | `<data>/fases-worktrees/<run_id>` y rama `castor/fase/<run_id>` | Los de Git | `git` |
| Registro de la copia | `<data>/fases-meta/<run_id>.json` | Ninguno; se escribe aparte y se renombra (`fases_git.rs:73`) | — |
| Agente, pruebas y auditoría | `<data>/objetivos-actividad/<run_id>.jsonl` | — | Hilo `quimera-fase` y procesos aislados (`isolation/mod.rs:102`) |
| Resultado del intento | `<data>/objetivos-resultados/<run_id>.json` | Ninguno (`objetivo_resultado.rs:25`) | Hilo de la fase |
| Integrar | El repositorio del proyecto | `INTEGRACION`, solo dentro del mismo proceso (`fases_integracion.rs:22`) | `git merge` |
| Esperar cuota | `<data>/cuentas_agotadas.json` | — | Hilo `quimera-cuotas-timer` |
| Cierre | `<data>/objetivos-resultados/<id>-cierre.json` | Reserva del proyecto | Hilo del trabajador |

**Orden al terminar una fase:** resultado en disco → commit en su rama → objetivo guardado → se quita la copia (`autonomia/concurrente.rs:408`, `:439`, `:492`, `:529`). Un corte entre dos de esos pasos es lo que arregla el arranque.

## 5. Límites que evitan repetir sin fin

| Límite | Dónde |
|---|---|
| Intentos por fase y por agente; fallo repetido | `objetivos.rs:560` |
| Invocaciones de IA por objetivo | `objetivo_presupuesto.rs:36` |
| Reparaciones dentro de un intento | `mission_orchestration.rs:993` |
| Intervenciones del destrabador (2) y rondas (4) | `destrabador.rs` |
| Pasos por autorización (100) | `app/objetivos/despacho.rs:119` |
| Fases por plan (50) | `objetivo_fases.rs:72` |
