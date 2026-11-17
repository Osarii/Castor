# Contrato de respuestas HTTP (`castor.sesion/v1` · Fase 2)

Este documento define las estructuras JSON que el servidor de Castor devolverá en la fase 2 para sesiones de entrevista, proyectos, dispositivos, la ampliación de `/search` y el formato estándar de errores.

> **Autenticación y cuenta del FDE:** la identidad del FDE no se envía en el cuerpo JSON de las solicitudes; el servidor la extrae del encabezado `Authorization: Bearer <token>` y filtra sesiones, proyectos y dispositivos por esa cuenta.

---

## 1. Sesiones (`Sesion` resumida, `GET /sesiones` y `GET /sesiones/{id}`)

### 1.1 `Sesion` resumida

Se devuelve al registrar una sesión (`POST /sesiones`), como elemento del listado (`GET /sesiones`) o al actualizar su estado (`POST /sesiones/{id}/aceptar`, `POST /sesiones/{id}/descartar`).

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "cliente": {
    "nombre": "Panadería La Espiga",
    "rubro": "Panadería y pastelería"
  },
  "creada": "2026-11-17T08:27:00Z",
  "estado": "pendiente",
  "hallazgos": 7,
  "por_tipo": {
    "requisito": 1,
    "proceso": 1,
    "dolor": 1,
    "supuesto": 1,
    "contradiccion": 1,
    "pregunta_pendiente": 1,
    "fuera_de_alcance": 1
  },
  "contradicciones": 1
}
```

#### Campos de `Sesion` resumida

| Campo | Tipo JSON | Requerido | Descripción |
| --- | --- | --- | --- |
| `id` | `string` (UUID) | Sí | Identificador único generado por el bot (`sesion.id`). |
| `cliente` | `object` (`{nombre, rubro?}`) | Sí | Datos del cliente entrevistado. |
| `creada` | `string` (ISO 8601) | Sí | Fecha y hora de creación de la sesión. |
| `estado` | `"pendiente" \| "aceptada" \| "descartada"` | Sí | Estado de revisión de la sesión en Castor. |
| `hallazgos` | `integer` (`>= 0`) | Sí | Total de `items` en `requisitos.items`. |
| `por_tipo` | `object` (`{tipo: integer}`) | Sí | Objeto `{tipo: número}` con el conteo de cada uno de los 7 tipos (`requisito`, `proceso`, `dolor`, `supuesto`, `contradiccion`, `pregunta_pendiente`, `fuera_de_alcance`). |
| `contradicciones` | `integer` (`>= 0`) | Sí | Número de ítems con `tipo == "contradiccion"` en `requisitos.items`. |

### 1.2 Listado de sesiones (`GET /sesiones`)

- **Formato de listado:** `GET /sesiones` → `{"sesiones": [...]}`

```json
{
  "sesiones": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "cliente": {
        "nombre": "Panadería La Espiga",
        "rubro": "Panadería y pastelería"
      },
      "creada": "2026-11-17T08:27:00Z",
      "estado": "pendiente",
      "hallazgos": 7,
      "por_tipo": {
        "requisito": 1,
        "proceso": 1,
        "dolor": 1,
        "supuesto": 1,
        "contradiccion": 1,
        "pregunta_pendiente": 1,
        "fuera_de_alcance": 1
      },
      "contradicciones": 1
    }
  ]
}
```

### 1.3 Detalle de sesión (`GET /sesiones/{id}`)

`GET /sesiones/{id}` devuelve `{"sesion": <documento castor.sesion/v1 tal cual>, "estado": "pendiente|aceptada|descartada", "recibida": ISO 8601, "proyecto_id": string|null}`.

> **Por qué `estado` va fuera de `sesion`:** el esquema `castor.sesion/v1` es cerrado (`additionalProperties: false`). Por ello, el documento `sesion` se devuelve exactamente tal cual fue enviado por el bot, y los metadatos del servidor (`estado`, `recibida`, `proyecto_id`) se sitúan en el objeto envolvente de primer nivel.

```json
{
  "sesion": {
    "formato": "castor.sesion/v1",
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "creada": "2026-11-17T08:27:00Z",
    "cliente": {
      "nombre": "Panadería La Espiga",
      "rubro": "Panadería y pastelería"
    },
    "dispositivo": {
      "id": "pc",
      "nombre": "PC Windows",
      "sistema": "windows"
    },
    "transcripcion": {
      "turnos": [
        {
          "quien": "sin_pista",
          "t": null,
          "texto": "Necesitamos que cada pedido quede registrado con el nombre del cliente y la fecha de entrega."
        }
      ],
      "descartados_eco": 0
    },
    "requisitos": {
      "formato": "weir.requirements/v1",
      "items": []
    },
    "origen": {
      "bot_version": "0.1.0",
      "modo": "demo"
    }
  },
  "estado": "pendiente",
  "recibida": "2026-11-17T08:27:05Z",
  "proyecto_id": null
}
```

| Campo | Tipo JSON | Requerido | Descripción |
| --- | --- | --- | --- |
| `sesion` | `object` (`castor.sesion/v1`) | Sí | Documento `castor.sesion/v1` tal cual fue recibido, sin modificaciones ni campos añadidos. |
| `estado` | `"pendiente" \| "aceptada" \| "descartada"` | Sí | Estado de revisión de la sesión (fuera del documento porque el esquema es cerrado). |
| `recibida` | `string` (ISO 8601) | Sí | Fecha y hora en que el servidor recibió la sesión. |
| `proyecto_id` | `string \| null` | Sí | Identificador del `Proyecto` generado al aceptar la sesión, o `null` si aún no se ha aceptado. |

---

## 2. `Proyecto` (ligado a una sesión)

Cuando una sesión pasa a estado `"aceptada"` (o se consulta en `GET /proyectos`), el servidor expone el `Proyecto` vinculado a la sesión origen mediante `sesion_id`.

- **Formato de listado:** `GET /proyectos` → `{"proyectos": [...]}`

```json
{
  "proyectos": [
    {
      "id": "proy-panaderia",
      "sesion_id": "550e8400-e29b-41d4-a716-446655440000",
      "nombre": "Panadería La Espiga",
      "iniciales": "PE",
      "color": "#7CB342",
      "estado": "nuevo",
      "estado_texto": "Requisitos listos",
      "subtitulo": "Requisitos listos",
      "dispositivo": "pc",
      "creado": "2026-11-17T08:30:00Z",
      "resumen": {
        "texto": "Implementar 1 requisito: Registrar el cliente y la fecha de entrega de cada pedido",
        "pasos": 2,
        "filas": [
          { "dt": "Etapa", "dd": "2 de 4 · requisitos" },
          { "dt": "Ojo", "dd": "1 contradicción", "alerta": true }
        ]
      },
      "etapas": [
        {
          "id": "e1",
          "tipo": "ENTREVISTA",
          "estado": "ok",
          "titulo": "Entrevista con Panadería La Espiga",
          "meta": "17 nov · demo",
          "resumen": {
            "texto": "Sesión importada desde el bot de reuniones.",
            "filas": [
              { "dt": "Resultado", "dd": "1 requisito" },
              { "dt": "Ojo", "dd": "1 contradicción", "alerta": true }
            ]
          }
        },
        {
          "id": "e2",
          "tipo": "REQUISITOS",
          "estado": "curso",
          "mono": "1",
          "titulo": "Lo que necesita Panadería La Espiga",
          "meta": "1 contradicción abierta",
          "arista": "ok",
          "resumen": {
            "texto": "Registrar el cliente y la fecha de entrega de cada pedido.",
            "filas": [
              { "dt": "Por aclarar", "dd": "¿Qué clientes o tipos de pedido quedan exentos del adelanto?", "alerta": true }
            ]
          }
        }
      ],
      "tareas": [
        {
          "id": "t1",
          "texto": "Transcripción de la entrevista",
          "estado": "hecha",
          "cuando": "ahora"
        }
      ]
    }
  ]
}
```

### Campos principales de `Proyecto`

| Campo | Tipo JSON | Requerido | Descripción |
| --- | --- | --- | --- |
| `id` | `string` | Sí | Identificador único del proyecto. |
| `sesion_id` | `string` (UUID) | Sí | Identificador de la sesión (`Sesion.id`) que originó el proyecto. |
| `nombre` | `string` | Sí | Nombre visible del proyecto (por defecto `cliente.nombre`). |
| `iniciales` | `string` | Sí | Dos letras iniciales del nombre del cliente. |
| `color` | `string` | Sí | Color hexadecimal asignado al nodo del proyecto. |
| `estado` | `"curso" \| "ok" \| "borr" \| "ent" \| "nuevo"` | Sí | Código de estado del proyecto en el lienzo. |
| `estado_texto` | `string` | Sí | Etiqueta legible del estado. |
| `subtitulo` | `string` | Sí | Texto secundario para la barra lateral. |
| `dispositivo` | `string` | Sí | `id` del dispositivo donde corre el trabajo del proyecto (`dispositivo.id`). |
| `creado` | `string` (ISO 8601) | Sí | Fecha y hora de creación del proyecto. |
| `resumen` | `object` (`{texto, pasos, filas}`) | Sí | Resumen general del proyecto. |
| `etapas` | `array` de `Etapa` | Sí | Etapas del flujo del proyecto (`ENTREVISTA`, `REQUISITOS`, etc.). |
| `tareas` | `array` de `Tarea` | Sí | Tareas recientes o en ejecución asociadas al proyecto. |

---

## 3. `Dispositivo`

Representa un equipo vinculado a la cuenta del FDE (`GET /dispositivos`, `POST /dispositivos/latido`).

- **Formato de listado:** `GET /dispositivos` → `{"dispositivos": [...]}`

```json
{
  "dispositivos": [
    {
      "id": "pc",
      "nombre": "PC Windows",
      "sistema": "windows",
      "ultimo_latido": "2026-11-17T08:29:45Z",
      "en_linea": true
    }
  ]
}
```

### Campos de `Dispositivo`

| Campo | Tipo JSON | Requerido | Descripción |
| --- | --- | --- | --- |
| `id` | `string` | Sí | Identificador del dispositivo en la cuenta del FDE. |
| `nombre` | `string` | Sí | Nombre legible del equipo (p. ej. `"PC Windows"`, `"Esta Mac"`). |
| `sistema` | `"windows" \| "mac"` | Sí | Sistema operativo del dispositivo. |
| `ultimo_latido` | `string` (ISO 8601) | Sí | Marca temporal del último latido o envío recibido desde ese equipo. |
| `en_linea` | `boolean` | Sí | `true` si `ultimo_latido` está dentro de la ventana de actividad vigente. |

---

## 4. Ampliación de `/search`

La respuesta `Resultado` de `POST /search` incorpora la similitud semántica por caso y el indicador booleano `hay_caso` calibrado con el umbral `CASTOR_SIMILITUD_MIN` (por defecto `0,62`, es decir `0.62` en JSON):

- `casos[].similitud`: `number | null` (entre `-1` y `1`). Similitud coseno asignada por el canal semántico a ese caso individual (`1 - d²/2`), o `null` si el caso provino únicamente de los canales exacto o léxico.
- `similitud_top1`: `number | null` (entre `-1` y `1`). Mayor similitud coseno obtenida en el canal semántico, o `null` si el canal semántico no aportó resultados.
- `hay_caso`: `boolean`. Vale `true` cuando existe al menos un resultado semántico con similitud igual o superior a `CASTOR_SIMILITUD_MIN` (`similitud_top1 != null && similitud_top1 >= 0.62`, o el valor numérico configurado en la variable de entorno `CASTOR_SIMILITUD_MIN`); vale `false` en caso contrario.

```json
{
  "casos": [
    {
      "id": 9,
      "fingerprint": "fp-inventario-excel",
      "tool": "castor",
      "error_class": "sincronizacion",
      "error_code": "E0009",
      "mensaje": "Inventario en Excel desincronizado entre sucursales",
      "ejemplo": "Dos sucursales editan la misma planilla sin bloqueo.",
      "score": 0.03278688524590164,
      "similitud": 0.78,
      "puntaje_reranker": null,
      "rangos": {
        "exacto": 0,
        "lexico": 1,
        "semantico": 1
      },
      "soluciones": [],
      "fuentes": []
    }
  ],
  "canales": {
    "exacto": {
      "usado": false,
      "resultados": 0,
      "motivo": "sin códigos en la consulta",
      "duracion": 12000,
      "duracion_ms": 0.012
    },
    "lexico": {
      "usado": true,
      "resultados": 1,
      "motivo": "",
      "duracion": 340000,
      "duracion_ms": 0.34
    },
    "semantico": {
      "usado": true,
      "resultados": 1,
      "motivo": "",
      "duracion": 890000,
      "duracion_ms": 0.89
    }
  },
  "duracion": 1250000,
  "duracion_ms": 1.25,
  "orden": "rrf",
  "confianza": {
    "nivel": "baja",
    "motivo": "sin puntaje de reranker calibrado",
    "margen": null
  },
  "similitud_top1": 0.78,
  "hay_caso": true
}
```

---

## 5. Errores (`{error}`)

Todas las respuestas de error (`4xx` y `5xx`) devuelven `Content-Type: application/json; charset=utf-8` con un único campo `error` no vacío:

```json
{
  "error": "Descripción legible del problema"
}
```

| Código HTTP | Cuándo se devuelve |
| --- | --- |
| `400 Bad Request` | JSON mal formado, campos desconocidos, campos requeridos faltantes o valores fuera del esquema `castor.sesion/v1`. |
| `401 Unauthorized` | Falta el encabezado `Authorization: Bearer <token>` o el token es inválido. |
| `404 Not Found` | Ruta, sesión o proyecto inexistente (o perteneciente a otra cuenta). |
| `405 Method Not Allowed` | Método HTTP no admitido en la ruta solicitada (incluye encabezado `Allow`). |
| `409 Conflict` | Conflicto de estado (p. ej. intentar aceptar una sesión ya descartada o enviar el mismo `id` con contenido distinto). |
| `413 Content Too Large` | El cuerpo supera el límite máximo permitido por el endpoint. |
| `415 Unsupported Media Type` | Falta `Content-Type: application/json`. |
| `500 Internal Server Error` | Fallo interno no recuperable sin exponer rutas ni trazas internas. |
| `503 Service Unavailable` | Base de datos no disponible o límite de concurrencia alcanzado. |

---

## 6. Equivalencias hacia los tipos de la app (`prototipo/src/lib/tipos.ts`)

| Tipo en la app (`tipos.ts`) | Campo en la app | Origen en el contrato HTTP / JSON (`castor.sesion/v1` y respuestas v1) | Regla de transformación |
| --- | --- | --- | --- |
| `Turno` | `quien: 'fde' \| 'emp'` | `transcripcion.turnos[].quien` (`"fde" \| "emp" \| "sin_pista"`) | `"fde"` → `'fde'`, `"emp"` → `'emp'`. **`"sin_pista"` se muestra como `'emp'` hasta que la app tenga una vista propia para transcripciones de una sola pista.** |
| `Turno` | `t: string` | `sesion.transcripcion.turnos[].t` (`"mm:ss" \| "h:mm:ss" \| null`, patrón `^(\d{1,2}:)?[0-5]?\d:[0-5]\d$`) | Admite minutos (`mm:ss`) y horas (`h:mm:ss`, p. ej. `"01:02:10"`). Si es `null` (una sola pista sin marcas SRT), se entrega `""` (o índice formateado) a la vista. |
| `Turno` | `texto: string` | `sesion.transcripcion.turnos[].texto` | Copia directa del texto del turno. |
| `Turno` | `choque?: boolean` | `sesion.requisitos.items[]` con `tipo == "contradiccion"` (en `GET /sesiones/{id}`) | **Lo calcula la app (fase 4)** comparando el texto del turno (`turno.texto`) con `cita` y `cita2` de los ítems `contradiccion`, que ya vienen en `GET /sesiones/{id}`. |
| `Dispositivo` | `id: string` | `Dispositivo.id` | Copia directa. |
| `Dispositivo` | `nombre: string` | `Dispositivo.nombre` | Copia directa. |
| `Dispositivo` | `sistema: 'mac' \| 'windows'` | `Dispositivo.sistema` (`"windows" \| "mac"`) | Copia directa (`"windows"` o `"mac"`). |
| `Dispositivo` | `enLinea: boolean` | `Dispositivo.en_linea` | Renombrado de `snake_case` (`en_linea`) a `camelCase` (`enLinea`). |
| `Dispositivo` | `detalle: string` | `Dispositivo.ultimo_latido` + `Dispositivo.sistema` | Formateado en cliente (p. ej. rol del equipo o tiempo desde `ultimo_latido`). |
| `Proyecto` | `id`, `nombre`, `iniciales`, `color`, `estado`, `subtitulo`, `dispositivo`, `resumen`, `etapas`, `tareas` | `Proyecto.*` (ligado a `Proyecto.sesion_id`) | Copia directa; `estado_texto` pasa a `estadoTexto`, y `x`/`y` se asignan en el lienzo del cliente si no están fijados. |
| `Caso` | `sim: number` | `Resultado.casos[].similitud` (con filtro `Resultado.hay_caso` / `similitud >= 0.62`) | `Caso.sim` toma `casos[].similitud`; solo se muestran como casos parecidos los que cumplen `similitud >= CASTOR_SIMILITUD_MIN` (`0,62`). |
| `Caso` | `k`, `titulo`, `meta` | `Resultado.casos[].fingerprint` / `mensaje` / `tool` + `error_class` | `titulo` ← `mensaje`, `k` ← `fingerprint` (o términos clave), `meta` ← resumen de origen del caso. |
