# Benchmark de lectura de capturas

Ejecutá el cliente de visión de Castor sobre un mismo conjunto de capturas y
compará los modelos con el mismo prompt, contexto y límites.

Prepará un manifiesto JSON. Las rutas relativas se resuelven desde el
directorio del manifiesto.

```json
[
  {"imagen": "errores/postgres.png", "esperado": ["ECONNREFUSED", "127.0.0.1:5432"]},
  {"imagen": "errores/python.png", "esperado": ["[Errno 2]", "castor-vision-settings.json"]},
  {"imagen": "errores/compilacion-correcta.png", "sin_error": true}
]
```

Desde `buscador`, con ambos modelos descargados en Ollama:

```sh
go run ./cmd/benchmark-vision \
  -casos /ruta/capturas.json \
  -ollama http://127.0.0.1:11434 \
  -modelos qwen2.5vl:7b,qwen3-vl:4b \
  -repeticiones 2 > resultados-vision.json
```

El informe contiene el tiempo completo de cada lectura, la duración de carga
informada por Ollama y si aparecieron todos los fragmentos esperados. La
coincidencia distingue mayúsculas y conserva la puntuación. Une el texto
partido tras un guion y normaliza espacios. Los casos `sin_error` verifican
el comportamiento que vería el usuario en Castor. El informe guarda nombres de
archivos y métricas. Las imágenes y el texto extraído quedan fuera del informe.

Si querés medir las búsquedas, agregá `-buscador http://127.0.0.1:8080`.
El benchmark toma cinco muestras de `/search` sin una captura simultánea y
hace otra pasada sobre las capturas. En esa pasada intenta una búsqueda 100 ms
después de iniciar cada lectura, siempre que la lectura siga en curso. Usa
`-consulta` para elegir el texto de esas búsquedas. El estado HTTP permite
identificar errores. También se guarda si se usó cada canal, incluido el
semántico, y su motivo cuando quedó fuera de la búsqueda.

La primera solicitud incluye carga en frío cuando el modelo no estaba
residente. Revisá `carga_ms` para distinguirla de las repeticiones y controlá
qué modelos están cargados con `ollama ps`. El benchmark usa
`-keep-alive 1m` por defecto y deja que Ollama gestione la residencia. El
estado previo de Ollama y otros procesos de GPU pueden afectar la comparación.
