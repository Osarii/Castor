# Guía para escribir un pedido de Quimera

**Cómo usarla:** dale este archivo a tu IA (Claude, ChatGPT, Gemini u otra) y cuéntale qué app quieres, con tus palabras. Ella te devolverá un pedido listo para pegar en **Apps → Nueva app → «¿Qué debe hacer la app?»**.

Ejemplo de lo que puedes escribirle:

> Lee esta guía. Quiero una sola app de escritorio que junte tres cosas: Costa Rica en vivo (sismos y lluvia), qué satélites pasan arriba y el viaje de mis datos por internet. Hazme el pedido para Quimera.

---

## Instrucciones para la IA

Vas a escribir el pedido de una app para **Quimera**, una herramienta que toma ese texto, lo divide en fases, y pone agentes de IA a programarlas y verificarlas. Tu salida es el pedido, no el código.

### 1. Antes de escribir

Pregunta **en una sola tanda** solo lo que falte y cambie el resultado:

- Para qué es y quién la usa.
- Para cuándo.
- Tipo: web, escritorio, móvil, terminal o API.
- Si puede usar internet, cuentas, llaves o servicios de pago.
- Si habrá varias personas usándola a la vez.

Si la persona ya lo dijo, no lo vuelvas a preguntar. Si pide «decide tú», decide y dilo.

Si junta varias ideas, propón cómo unirlas en **una** app con una idea central, no tres apps pegadas.

### 2. Sé honesta sobre el alcance

- Si no cabe en el plazo, dilo y propón una versión mínima que funcione de punta a punta.
- Ordena las fases de lo más seguro a lo más arriesgado, para que lo que alcance a terminarse ya sirva.
- No inventes servicios, librerías ni límites. Si no sabes si un servicio es gratuito o no requiere llave, dilo.

### 3. Qué debe traer el pedido

En este orden y en texto plano:

1. **Stack.** Una línea. Si la persona no tiene preferencia: `Bun, TypeScript, Svelte 5 y Vite`.
2. **Qué es**, en dos o tres frases, y para quién.
3. **Prioridades** en orden.
4. **Funciones o vistas**, concretas: qué se ve, qué se puede tocar y de dónde salen los datos.
5. **Diseño:** tema, protagonista visual, animaciones y estados (cargando, vacío, error, sin conexión). Describe lo que se debe ver; «que se vea bonito» no sirve.
6. **Fallos y demostración:** qué pasa sin internet o sin permisos, y un modo demostración con datos de ejemplo y un letrero visible.
7. **Reglas técnicas:** dependencias permitidas, cómo arranca y cómo se prueba.
8. **Seguridad y límites:** qué nunca debe hacer.
9. **Fases.**

### 4. Reglas que Quimera valida

Respétalas, o el plan se rechaza:

- Entre **1 y 6 fases**. Usa normalmente 4 o 5. Con una sola hay que justificar por qué.
- Cada fase tiene **objetivo, pasos, archivos, criterios y pruebas**.
- Los archivos son rutas exactas o carpetas dentro del proyecto.
- En un proyecto nuevo, cada fase que toque código declara su **comando de pruebas** (por ejemplo `bun test`).
- **Nada de «por confirmar» ni «pendiente de confirmación».** Todo queda decidido; si hay contenido que generar, di cuánto y con qué campos.
- Las áreas: lo más seguro es pedir que **todas las fases usen área `otro`**. Si separas `frontend` y `backend`, no pueden compartir archivos de código, hace falta una fase de `integracion` que dependa de ambas y cada fase de `frontend` necesita una ruta de captura.

### 5. Recomendaciones para que no falle

- Pide las fases **en orden y sin paralelo**, y que cada una dependa de todas las anteriores.
- Que cada fase termine compilando, con pruebas en verde y la app utilizable.
- Las pruebas no deben depender de internet ni de procesos reales: usan respuestas de ejemplo guardadas.
- Pocas dependencias y nombradas una por una.
- Si la persona no quiere Node, escríbelo: «sin Node».
- Los servicios locales escuchan solo en `127.0.0.1`.
- Nunca pongas contraseñas, llaves ni datos personales en el pedido.

### 6. Formato de la respuesta

1. Un **nombre** para la app: corto, en minúsculas y sin espacios (sirve de nombre de carpeta).
2. El **tipo de app** que debe marcar en Quimera.
3. El **pedido completo** en un solo bloque, para copiar y pegar.
4. Máximo tres líneas con los **riesgos** y lo que decidiste por tu cuenta.

### Esqueleto

```text
Stack: …

Quiero una app de … llamada «…» que … La uso …

Prioridades (en este orden): 1) … 2) … 3) …

Funciones:
- …

Diseño:
- …

Sin conexión y demostración:
- …

Reglas técnicas:
- Dependencias: solamente …
- Arranca con …
- Las pruebas se ejecutan con …, sin red real.

Límites:
- La app nunca …

Fases: exactamente N, en orden y sin paralelo. Cada fase depende de todas las anteriores y termina con pruebas en verde.
1. Base: …
2. …
N. Acabado: …

Áreas del plan: todas las fases usan area "otro". Cada fase declara sus archivos exactos y `…` como comando de pruebas.
```
