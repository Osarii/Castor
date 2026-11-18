# B12 — Confianza y trazabilidad de `/search`

**Repositorio:** `ORCHESTOR_BUSCADOR_INT/buscador`, rama `orch/buscador-integracion`.
**Fecha de trabajo:** 2026-11-09. **Sin commit.** La instalación `~/castor-buscador` no se leyó ni modificó.

## Cambios

- `/search` agrega `puntaje_reranker` por caso (`null` si el canal no se ejecutó), `orden` y `confianza`. Se conservan los campos existentes; `score` mantiene su valor actual.
- `orden` refleja quién cambió realmente la secuencia final: `reranker`, `rrf` o `votos`. Una consulta con votos habilitados pero sin cambio conserva el criterio previo.
- `confianza` usa logits de bge-reranker-v2-m3. Umbrales iniciales: alta con puntaje ≥ 4.22 y margen ≥ 1.0; media con puntaje > 1.56 y margen ≥ 0.1; baja en otro caso; ninguna sin casos. Sin puntaje de reranker la confianza es baja. El margen es primer puntaje menos segundo y es `null` cuando no se puede calcular.
- Los cuatro límites se configuran con `CASTOR_CONFIANZA_ALTA`, `CASTOR_CONFIANZA_MEDIA`, `CASTOR_CONFIANZA_MARGEN_ALTA` y `CASTOR_CONFIANZA_MARGEN_MEDIA`. Las variables con valor inválido usan el valor inicial.
- `CASTOR_NORMALIZAR_CONSULTA=1` quita `file://`, rutas absolutas/relativas y ubicaciones `:línea:columna` antes de los canales. Queda apagada por defecto, porque no fue posible medir su efecto sobre el acierto real.
- Se actualizó OpenAPI/README. Las pruebas incluyen un reranker HTTP falso local, sin red, serialización nula, confianza y normalización activada.

## Medición antes/después

| Medida | Antes | Después | Variación |
|---|---:|---:|---:|
| Consultas etiquetadas de la corrida solicitada | 67 indicadas en el contexto; no se encontró el resultado crudo | No ejecutable: esta copia no contiene `castor-busqueda.db` | N/D |
| Acierto y MRR de la colección real | Sin archivo de resultados en el repositorio | No medido | N/D |
| Normalización activada | No aplica | No medida contra la biblioteca real; queda apagada | N/D |
| Compilación `make benchmark` | Correcta antes de editar | Correcta después de editar | Sin cambio |

`make benchmark` solo compila `cmd/benchmark`; las métricas requieren la base Castor, Ollama y el reranker configurados. No usé `~/castor-buscador` ni consulté el servicio que corre allí para respetar la instrucción de no tocar esa instalación. Tampoco hay artefactos de la corrida de 67 consultas en la copia. Por eso no afirmo una mejora de acierto ni enumero resultados inventados. Las latencias locales de las pruebas no son una medición de producción.

La corrida offline intentada con `bin/benchmark -db castor-busqueda.db -consultas benchmark/consultas-v2.yaml -solo-lexico` terminó antes de medir: `unable to open database file: no such file or directory`.

Los valores de calibración compartidos para el 2026-11-09 fueron biblioteca: mínimo 1.04, mediana 4.22; fuera de biblioteca: máximo 1.56, mediana -2.65. El umbral media usa estrictamente `> 1.56`, y alta queda separado del máximo externo observado. Son umbrales heurísticos de una muestra, no probabilidades calibradas; conviene revisarlos con resultados etiquetados de una corrida completa.

## Duplicados: solo propuestas

El archivo [b12-casos.json](b12-casos.json) contiene 232 grupos por fingerprint (607 miembros) y 2,390 pares candidatos derivados de vecinos nomic. Para proponer una retención se favoreció el registro marcado coherente, completo, con fuente válida y no peligroso en `calidad-biblioteca.jsonl`; los empates mantienen el orden original del grupo. No se borró ni corrigió ningún caso.

Los dos insumos solicitados tienen fingerprint/error_code y similitudes, pero no incluyen el mensaje original. Se enlazaron los JSONL completos disponibles en ORCHESTOR_F8; donde no existe texto, el campo `mensaje` queda `null` y `descripcion_es` se incluye solo como pista, no como mensaje. El informe reporta esa limitación para que la propuesta no se tome como decisión de limpieza.

## Caso comodín de pruebas de lógica

La observación aportada indica que consultas con `AssertionError` y discrepancias como `expected 3, got 2` suelen recuperar «Las pruebas del backend pasan con valores incorrectos…». No se pudo enumerar qué consultas exactas lo devuelven porque no está disponible la base de búsqueda ni el resultado de las 67 consultas, y no se consultó la instalación activa.

Propuesta para revisión: conservarlo, pero estrechar el texto a la causa (`aserción demasiado amplia; la prueba acepta valores incorrectos en vez de comparar el resultado esperado`) y reducir su peso si sigue desplazando casos específicos. No se cambió el caso ni su peso. Conviene decidir el cambio tras revisar la lista de consultas/rangos de una corrida reproducible.

## Etiquetas inconsistentes

En los JSONL completos accesibles de ORCHESTOR_F8 se pudieron auditar 1,813 fingerprints: 1,109 sin `error_code` y 372 con código ausente tanto del mensaje como del ejemplo. El detalle está en `b12-casos.json`. Hay 3,641 fingerprints para los que los insumos de referencia no proporcionan mensaje/ejemplo y quedan pendientes; no se clasifican como inconsistentes por falta de evidencia.

Ejemplo observado en el origen: `ReferenceError: require is not defined in ES module scope` aparece asociado a `ERR_REQUIRE_ESM`, pero ese identificador no está en el mensaje ni ejemplo. El caso `TypeError: fs.existsSync is not a function` sin `error_code`, reportado en el contexto, queda para verificar contra la base íntegra porque no está en los JSONL disponibles.

## Verificación y entrega

- `make test`: pasó con `-race` y `sqlite_fts5`.
- `make vet`: pasó.
- `make benchmark`: compilación correcta, antes y después; no se pudo medir calidad real por falta de la base y los resultados.
- `make release`: artefactos Darwin amd64 en `dist/castor-buscador-1d64163-dirty-darwin-amd64/` y su `.tar.gz`, listos para copiar. No se copiaron sobre la instalación activa.
