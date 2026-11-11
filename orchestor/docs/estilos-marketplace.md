# Castor Estilos: Demostración del Marketplace de Style Packs

## 1. ¿Qué es esta demostración?

Esta implementación corresponde a una **demostración mínima y funcional** de una capacidad estratégica para Castor: un **marketplace de Style Packs** (sistemas visuales de diseño empaquetados) concebidos específicamente para que los agentes de IA los consuman al diseñar y programar interfaces de usuario.

### El problema que resuelve
Pedirle a un agente generador de código que cree una interfaz desde cero suele resultar en páginas genéricas, combinaciones cromáticas discordantes o decisiones tipográficas inconsistentes. En lugar de intentar que el modelo de lenguaje "invente" buen diseño mediante ensayo y error (lo que dispara el consumo de tokens y los ciclos de reparación), Castor le provee un **sistema de diseño cerrado y coherente** creado por diseñadores.

### Componentes entregados en esta fase
1. **Formato estructurado de Style Pack (`src/lib/estilos/schema.js`)**:
   - Metadatos: `id`, `nombre`, `autor`, `licencia` (personal | comercial | agencia), `precio_usd` (0 = gratis), `descripcion`.
   - Tokens formales: paleta de colores semánticos y permitidos, familias tipográficas autorizadas, escala de espaciado en múltiplos de 4/8px, escala de radios de esquina, y ancho máximo de contenedor.
   - Directivas: reglas verificables por pruebas automáticas y lista explícita de cosas que el agente debe evitar.
   - Fragmento de ejemplo representativo en HTML/CSS.
   - Validador estricto con pruebas unitarias en Bun.
2. **Tres Style Packs iniciales de Castor (`src/lib/estilos/packs.js`)**:
   - **Castor Minimal** (gratuito, licencia personal, $0 USD): minimalismo austero para interfaces ligeras.
   - **Castor Áurea** (premium de arquitectura, licencia comercial, $29 USD): estética editorial cálida y solemne con tipografías serif.
   - **Castor Monolito Técnico** (premium técnico, licencia agencia, $49 USD): modo oscuro de alta densidad para telemetría y consolas de agentes.
3. **Vista interactiva en la app Svelte (`EstilosView.svelte`)**:
   - Nuevo acceso en el riel lateral con ícono de paleta, respetando accesibilidad y modo de movimiento reducido.
   - Tarjetas con **vista previa viva** que aplican los tokens del pack en un lienzo en miniatura.
   - Filtros dinámicos por rango de precio (Todos / Gratis / De pago) y por tipo de licencia.
   - Botón «Obtener» (gratuito) y «Comprar (demo)» que registran el pack en la biblioteca local mediante un almacenamiento en `localStorage` tolerante a fallos.
   - Botón «Usar en un proyecto» para marcar el pack activo en el entorno del usuario.
   - Aviso permanente visible: `«Demostración: sin compras reales»`.
4. **Generador del prompt de estilo para agentes (`src/lib/estilos/prompt.js`)**:
   - Función pura en JavaScript que transforma cualquier pack en un bloque de instrucciones compacto (máximo ~1.500 caracteres).
   - Contador de caracteres en tiempo real y estimación aproximada de tokens consumidos en el contexto (~200 a ~280 tokens).
5. **Validador visual estático (`src/lib/estilos/validador.js`)**:
   - Algoritmo que inspecciona fragmentos CSS/HTML y detecta violaciones objetivas:
     - Colores no pertenecientes a la paleta permitida.
     - Radios de borde fuera de la escala establecida.
     - Contenedores que excedan el ancho máximo del pack.
     - Familias tipográficas no autorizadas.
   - Interfaz en vivo con botones de prueba para cargar ejemplos conformes y ejemplos con infracciones.

---

## 2. ¿Qué queda fuera en esta etapa?

Para mantener el alcance acotado y evitar dependencias innecesarias, los siguientes aspectos no forman parte de esta demo:
- **Pasarelas de pago y transacciones financieras**: no hay integración con Stripe, Lemon Squeezy ni cobros bancarios reales; las compras se simulan localmente en la biblioteca del usuario.
- **Cuentas y perfiles de diseñadores externos**: los tres packs actuales son estáticos y propiedad de Castor. No existe portal de registro de autores ni subida pública de packs.
- **Contratos legales y cesión de propiedad intelectual**: no se gestionan contratos jurídicos vinculantes ni liquidaciones de comisiones en red.
- **Peticiones de red y telemetría**: la funcionalidad opera 100% en local y offline, sin emitir eventos hacia servidores externos ni inflar el bundle principal.

---

## 4. Formato compacto `.sp` y compilador determinista

### 4.1. Gramática y sintaxis del formato `.sp`

El formato `.sp` (Style Pack compacto) es una gramática línea a línea de texto plano, sin dependencias externas ni anidación compleja. Está diseñado para que los agentes de IA no tengan que escribir HTML/CSS detallado desde cero, sino únicamente una especificación de bloques e identificadores legibles.

```
sp 1
version 1.0.0
pack castor-minimal "Castor Minimal"
autor "Taller Castor"
licencia personal
precio 0
descripcion "Sistema austero y ligero..."
incluir componentes

token color.fondo #ffffff
token color.texto #111111
token color.acento #2255ff
token fuente.base "Inter, sans-serif"
token espacio.1 4px
token espacio.2 8px
token radio.m 8px
token ancho.max 960px

comp button.primary 103
  prop href url
  prop texto texto
  html <a class="sp-btn sp-btn-primary" href="{href}">{texto}</a>
  css .sp-btn-primary{background:var(--color-primario);color:var(--color-fondo);padding:var(--espacio-2) var(--espacio-4);border-radius:var(--radio-m)}
  variante grande css .sp-btn-primary{padding:var(--espacio-4) var(--espacio-6)}

pagina
  hero titulo="Hola" subtitulo="Presentación"

regla Todo contenedor principal debe respetar un max-width de 1040px y centrarse con margin auto.
evitar Evitar sombras difusas pronunciadas o multicolores (usar solo bordes de 1px con #e5e7eb).
```

#### Reglas de sintaxis
1. **Instrucciones clave-valor por línea**: una directiva por línea (`clave valor`).
2. **Tokens formales**: prefijo `token <nombre> <valor>`. Los nombres de token se transforman automáticamente a variables CSS (`--color-fondo`, `--radio-m`, etc.).
3. **Componentes**: encabezado `comp <id legible> <alias numérico>` seguido de líneas indentadas (`html <plantilla>`, `css <estilos>`, `variante <nombre> css <estilos>`).
4. **Huecos en plantillas**: sintaxis `{nombreHueco}`. Huecos sin cerrar (`{nombre`) lanzan error con número de línea.
5. **Reglas y restricciones**: directivas `regla <texto>` y `evitar <texto>`.
6. **Comentarios**: líneas que inician con `#` (tras espacios en blanco). Los caracteres `#` dentro de valores (como colores `#ffffff`) se preservan intactos.

### 4.2. Compilador determinista de páginas

El compilador (`src/lib/estilos/sp/compilar.js`) recibe una especificación corta de página:

```
pack castor-minimal
nav enlaces="Inicio,Proyectos,Contacto" marca="Castor Estudio"
hero titulo="Diseño y Construcción" subtitulo="Creamos productos coherentes." cta=button.primary("Ver proyectos", href="#proyectos")
grid card.proyecto x3 titulo="Proyecto" descripcion="Interfaz accesible." etiqueta="2026"
form etiqueta_nombre="Nombre" placeholder_nombre="Ana García" etiqueta_mensaje="Mensaje" placeholder_mensaje="Tu mensaje..." boton="Contactar"
footer texto="© 2026 Castor Estilos · Demostración sin compras reales"
raw {
  <p>HTML libre cuando hace falta</p>
}
```

- **Determinismo estricto**: misma especificación de entrada produce exactamente la misma salida byte a byte (verificado con pruebas unitarias).
- **Escapado automático**: todos los valores inyectados en huecos se escapan (`<`, `>`, `&`, comillas) salvo dentro de bloques `raw { ... }`.
- **Validación rigurosa con sugerencias**: rechaza identificadores desconocidos indicando el número de línea y sugerencias por distancia de Levenshtein.
- **CLI**: ejecutable mediante `bun run sp:compilar <archivo.sp> --pack <id> --out <dir>`.

### 4.3. Medición honesta de eficiencia

Medición reproducible con `bun run sp:medir`. La página de referencia ocupa 872 caracteres (~218 tokens), frente a 2.945 caracteres (~736 tokens) de HTML/CSS manual.

| Pack | Archivo .sp | Pack + base compartida | Firma y reglas por llamada | Tokens aprox./llamada (estimación previa: caracteres/4) |
|---|---:|---:|---:|---:|
| castor-minimal | 2.134 | 11.097 | 1.917 | ~479 |
| castor-aurea | 10.691 | 19.654 | 1.748 | ~437 |
| castor-monolito | 1.883 | 10.846 | 1.734 | ~434 |

El catálogo de firmas propio de cada pack se paga en **cada llamada** del agente. El HTML/CSS de las plantillas solo lo lee el compilador. La estimación divide caracteres entre cuatro; no mide tokens reales ni costo facturado.

La [prueba real de Castor Minimal](../../informes/sp-prueba.md) registró 11 de 18 corridas antes de alcanzar el límite de 1,5 millones de tokens de entrada. Esta tabla usa eventos JSONL de `codex exec` y muestra medias por corrida; C solo tiene tres corridas y no se midió Producto.

| Condición | Corridas | Entrada real | Entrada en caché | Salida real | Intentos medios | Cumplimiento |
|---|---:|---:|---:|---:|---:|---:|
| A `.sp` | 4 | 192.423 | 170.016 | 1.961 | 2,0 | 3/4 |
| B guía en prosa | 4 | 110.412 | 100.096 | 2.081 | 1,0 | 4/4 |
| C JSON completo | 3 | 107.002 | 93.483 | 1.653 | 1,0 | 3/3 |

En esta muestra, `.sp` redujo la salida frente a la guía B solo en Portafolio, pero costó más en el flujo completo y usó `raw` en tres de cuatro corridas A. No hay punto de equilibrio observado con conversaciones efímeras. La medición anterior de caracteres/4 queda como estimación previa, no como ahorro demostrado.

`sp 1` versiona el formato; `version` versiona el pack. `incluir componentes` hereda la base, mientras un `comp` local con el mismo id y alias la sustituye. Un pack también puede contener todos los componentes sin `incluir`, como Áurea. `alias-de <id viejo>` conserva un id legible antiguo. `pagina` contiene una especificación por defecto en líneas indentadas. Cada `comp` declara `prop <nombre> <texto|url|numero|hueco|enum(a|b)>`, más `html`, `css` y variantes. `raw` exige activación explícita y está prohibido en packs.

El siguiente hito natural consiste en evaluar empíricamente el ahorro generado por un Style Pack frente a la generación libre de frontend:

1. **Prueba A/B en la misma tarea**:
   - Definir una especificación de interfaz idéntica (ejemplo: "Página de inicio para un estudio de arquitectura con formulario de contacto y galería de proyectos").
   - **Condición A (Sin Style Pack)**: el agente recibe instrucciones generales de diseño sin tokens fijos.
   - **Condición B (Con Castor Áurea)**: el agente recibe el bloque de directivas generado por `generarPromptEstilo(CASTOR_AUREA)`.
2. **Métricas a registrar**:
   - **Tokens de entrada y salida**: verificar si la directiva compacta previene descripciones prolijas en turnos subsiguientes.
   - **Ciclos de reparación (repair loops)**: comparar el número de iteraciones necesarias para que el código pase el validador visual y las pruebas de accesibilidad.
   - **Fidelidad estética y cumplimiento**: verificar la tasa de éxito en el primer intento (*first-pass acceptance rate*).
