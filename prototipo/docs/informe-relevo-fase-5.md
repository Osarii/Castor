# Informe de relevo entre sesiones

## Cierre automático

El procesador de `codex exec --json` acumula internamente las notificaciones de uso y publica el total al emitir `turn.completed`. `turn.failed` informa el error sin el total. Los eventos de herramientas o del plan sirven para observar progreso, pero su tamaño y su cantidad no indican cuántos tokens lleva la conversación. El motor usa `--ephemeral`. [Esquema JSONL de Codex](https://github.com/openai/codex/blob/main/codex-rs/exec/src/exec_events.rs), [procesador JSONL de Codex](https://github.com/openai/codex/blob/main/codex-rs/exec/src/event_processor_with_jsonl_output.rs).

Con esa interfaz falta una señal fiable para cerrar una sesión por tamaño justo al completar un paso. El cierre automático queda sin implementar. Ante una interrupción se conserva el último `estado.md` legible, con un máximo de 6 KiB antes de redactarlo. El relevo se guarda fuera de la copia de trabajo y su disponibilidad no consume reparaciones ni modifica los presupuestos.

## Medición pendiente

El comparador está preparado en `scripts/medir-relevo.ts`. Para medir el efecto, ejecutar la misma fase de prueba con la versión anterior y con esta versión, partiendo del mismo commit de la tarea en dos repositorios desechables equivalentes. Mantener el modelo, la cuenta, el presupuesto, los archivos autorizados y las pruebas. Usar el mismo punto de interrupción y el mismo hallazgo reproducible que obligue a reparar. Comprobar que ambas ejecuciones llegan al mismo criterio de aceptación. Repetir los pares para observar la variación entre corridas.

Por cada par, pasar el resultado inicial y los resultados de los reintentos en orden cronológico. Los archivos son los JSON de `objetivos-resultados` correspondientes a esa fase. Guardar la salida del comparador como registro del par.

```sh
cd prototipo
bun scripts/medir-relevo.ts inicial-sin.json reintento-sin.json --con inicial-con.json reintento-con.json
```

El comparador cuenta como reparaciones las sesiones con rol `reparación`. Cuenta como reintentos las de rol `implementer` después del intento inicial, incluidas las que empiezan corrigiendo una prueba del intento anterior. Informa por separado la entrada nueva, la lectura y la escritura de caché. La diferencia compara la suma de los tres componentes. Los recibos sin uso medido se cuentan y dejan la comparación incompleta. Registrar también el resultado si la entrada sube o se mantiene.

**Resultado pendiente.** Se comprobó el comparador con recibos sintéticos. Falta ejecutar la medición pareada con agentes reales.
