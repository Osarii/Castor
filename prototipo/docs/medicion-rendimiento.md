# Rendimiento del motor

## Corrida original

La medición del 6 de diciembre de 2026 usó Quimera en debug en una MacBook Pro 2019, i7-9750H, con una corrida real de unos ocho minutos que terminó en `VERIFIED`. Codex implementó y Claude auditó.

| Proceso o escenario | Medición original | Medición posterior de la app |
| --- | ---: | --- |
| Quimera en reposo | 6,6 % de CPU | Pendiente · meta en release < 1 % |
| Quimera durante la corrida | 35 % promedio, 66 % p95, 80 % máximo | Pendiente · meta en release ≤ 10 % promedio |
| Agentes durante la corrida | ~5 % de CPU promedio | Sin medir |

## Reproducción de la lectura de actividad en release

Se reprodujeron 346 líneas y 1.621.910 bytes de una bitácora local real en macOS 14.3.1. El ejemplo escribió el registro por partes durante diez segundos y consultó cuatro veces por segundo. Luego mantuvo el archivo estable durante cinco segundos con la misma frecuencia. Cada consulta avanzó el cursor y evaluó el mismo alcance. El proceso midió la suma de CPU de usuario y sistema con `getrusage(RUSAGE_SELF)`, dividida por el tiempo de la ventana.

| Escenario del lector | Antes | Después |
| --- | ---: | ---: |
| Bitácora con actividad durante 10 s | 1,486 % de CPU | 0,513 % de CPU |
| Bitácora estable durante 5 s, con el sondeo activo | 2,070 % de CPU | 0,444 % de CPU |
| Entradas válidas deserializadas durante las 60 consultas | 13.994 | 346 |

El ejemplo ejecuta el lector anterior y el nuevo por separado. Para repetir la medición desde `prototipo/`, usa una bitácora real y un directorio de salida exclusivo para la prueba.

```sh
cargo build --offline --release --manifest-path fiber-rs/Cargo.toml --example medir_actividad
fiber-rs/target/release/examples/medir_actividad antes /ruta/bitacora.jsonl .medicion/antes
fiber-rs/target/release/examples/medir_actividad despues /ruta/bitacora.jsonl .medicion/despues
```

La comparación aísla el lector, la escritura de la bitácora y su espera en un solo proceso. El trabajo repetido se concentraba en `actividad_corrida::leer_con_alcance`, que volvía a leer y deserializar el historial anterior al cursor. En la ejecución del agente también se rehacía el diff del worktree cada 500 ms. Ahora macOS señala cambios mediante FSEvents, se agrupan por intervalo y se conserva una lectura final. Si el vigilante no está disponible, la vista de cambios consulta cada dos segundos.

El lector de actividad usa el tamaño, la fecha de modificación y el inodo en Unix para validar la caché. Incorpora líneas nuevas y conserva un índice para pedidos de historial. El sondeo de objetivos pide la versión del archivo cada cinco segundos y recibe una respuesta vacía si el archivo no cambió. Hoy y Lienzo conservan las filas de agentes que siguen iguales. La vista de actividad recibe los pasos posteriores al cursor en tandas de un segundo.

La prueba de integración `dos_fases_disjuntas_corren_a_la_vez_en_worktrees_propios` verificó dos fases simuladas en sus worktrees. `sample <pid> 10` no pudo inspeccionar el proceso en este entorno. Los sockets locales y el sandbox anidado de macOS también fueron rechazados con `Operation not permitted`. Queda pendiente el perfil por hilos y la comparación de CPU del proceso completo de Quimera durante una corrida en release y en reposo.

## Datos de consumo

En 61 evidencias locales legibles, el contador del motor superaba los recibos en 16 llamadas. Se pudieron asociar seis con su proveedor a partir de eventos de fin de la bitácora. Las otras diez no tenían un registro que confirmara quién recibió la llamada. Entre ellas había intentos fallidos de planificación y auditorías bloqueadas al preparar el diff.
