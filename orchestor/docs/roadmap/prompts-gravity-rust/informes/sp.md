# Informe de implementación: Castor `.sp` (Style Pack compacto con componentes y compilador determinista)

## 1. Lo realizado

Se implementó el sistema completo de especificación compacta `.sp`, componentes compartidos, compilador determinista, validador corregido y la interfaz de experimentación en la vista «Estilos», sin dependencias nuevas, sin telemetría, sin pagos y sin conexión de red:

1. **Formato `.sp` y Parser / Serializador (`orchestor/desktop/ui/src/lib/estilos/sp/parser.js`)**:
   - Gramática textual plana línea a línea (`clave valor`) con directiva de versión `sp 1`.
   - Soporte para metadatos (`pack`, `autor`, `licencia`, `precio`, `descripcion`), directivas de inclusión (`incluir`, `uses`), tokens (`token <nombre> <valor>`), componentes (`comp <id> <alias>`), plantillas `html`, estilos `css`, variantes (`variante <nombre> css <estilos>`), y directivas `regla` y `evitar`.
   - Comentarios con `#` estrictamente al inicio de línea, preservando caracteres `#` en valores cromáticos (como `#ffffff` o `#2563eb`).
   - Validación sintáctica con número de línea (1-indexado): detección de líneas no reconocidas, componentes duplicados, alias numéricos duplicados y huecos sin cerrar en plantillas HTML (`{hueco`).
   - Funciones `parseSp(texto)` y `serializeSp(ast)` con prueba de ida y vuelta (*roundtrip*) determinista.

2. **Juego compartido de componentes (`orchestor/desktop/ui/src/lib/estilos/sp/componentes.sp`)**:
   - 10 componentes reutilizables maquetados una sola vez con semántica y accesibilidad:
     1. `nav` (alias 101): barra de navegación con marca y enlaces.
     2. `hero` (alias 102): encabezado principal con título, subtítulo y llamada a la acción (CTA).
     3. `button.primary` (alias 103): botón principal con variante `grande`.
     4. `button.ghost` (alias 104): botón secundario transparente con borde sutil y variante `grande`.
     5. `card.proyecto` (alias 105): tarjeta de contenido con título, descripción y etiqueta de metadatos.
     6. `grid` (alias 106): retícula responsive autoajustable (`auto-fit, minmax(280px, 1fr)`).
     7. `section` (alias 107): sección genérica delimitada con encabezado y contenedor de contenido.
     8. `badge` (alias 108): indicador en píldora para estados y etiquetas monoespaciadas.
     9. `form` (alias 109): formulario de contacto estructurado con campos y botón de envío.
     10. `footer` (alias 110): pie de página centrado con aviso de derechos.
   - El CSS de todos los componentes utiliza **únicamente variables CSS** (`var(--color-acento)`, `var(--color-fondo)`, `var(--espacio-2)`, `var(--radio-m)`, etc.), permitiendo que cada Style Pack modifique la apariencia completa sin alterar la plantilla.

3. **Conversión de Style Packs JSON a `.sp` (`src/lib/estilos/sp/convertidor.js` y `packs/*.sp`)**:
   - Conversión bidireccional entre los objetos de `packs.js` y el formato `.sp`.
   - Los 3 Style Packs oficiales de Castor se almacenan versionados como `.sp`:
     - `src/lib/estilos/sp/packs/castor-minimal.sp`
     - `src/lib/estilos/sp/packs/castor-aurea.sp`
     - `src/lib/estilos/sp/packs/castor-monolito.sp`
   - Script de sincronización ejecutable con `bun run sp:convertir` (y `scripts/packs-a-sp.js`).
   - Prueba unitaria que valida que los `.sp` coinciden exactamente con los esquemas JSON en tokens y directivas.
   - `packs.js` lee directamente los archivos `.sp` mediante el parser, convirtiéndolos en la fuente única de verdad.

4. **Compilador determinista de especificaciones (`src/lib/estilos/sp/compilar.js` y `cli.js`)**:
   - Entrada: especificación concisa de página línea a línea (ej. `hero titulo="..." cta=button.primary("Ir")`, `grid card.proyecto x3 ...`, `raw { ... }`).
   - Salida: objeto determinista `{ packId, tokensCss, css, html, documentoCompleto }`.
   - Generación de `tokens.css` (:root con variables CSS ordenadas alfabéticamente).
   - Generación del CSS de componentes usados, ordenado alfabéticamente para garantizar determinismo estricto byte a byte.
   - Escapado estricto contra inyecciones HTML en todos los huecos de texto (`<`, `>`, `&`, `"`, `'`), permitiendo inserción literal únicamente dentro de bloques `raw { ... }`.
   - Aceptación indistinta de identificador legible (ej. `button.primary`) o alias numérico (ej. `103`).
   - Validación rigurosa de errores con número de línea y sugerencias por distancia de Levenshtein ante componentes o packs desconocidos, o variantes inexistentes.
   - CLI funcional: `bun run sp:compilar <archivo.sp> --pack <id> --out <dir>` que genera `index.html` y `tokens.css`.
   - 2 páginas de ejemplo en `src/lib/estilos/sp/ejemplos/` (`ejemplo-1.sp` y `ejemplo-2.sp`) compilables sin error con los 3 packs.

5. **Correcciones del validador visual (`src/lib/estilos/validador.js`)**:
   - Detección de colores con nombre no autorizados (`red`, `blue`, `crimson`, etc.), mapeándolos a su valor hexadecimal estándar y validándolos contra la paleta permitida, tratando `transparent`, `inherit`, `currentColor`, `initial`, `unset` y `none` como palabras clave válidas.
   - Detección y conversión matemática de colores funcionales `hsl()` y `hsla()` a hexadecimal, contrastándolos con la paleta permitida.
   - Detección de familias tipográficas no autorizadas dentro de la abreviatura `font:` (ej. `font: 14px Comic Sans` o `font: italic 600 16px/1.5 "Papyrus", cursive`).
   - Pruebas unitarias dedicadas en `src/lib/estilos/validador.test.js` que verifican cada uno de los casos antes ignorados.

6. **Vista interactiva «Estilos» (`src/lib/estilos/EstilosView.svelte`)**:
   - Nueva pestaña: «Compilador de páginas .sp».
   - Área de edición de especificación .sp con conteo de caracteres en tiempo real.
   - Botón «Compilar» con procesamiento reactivo inmediato.
   - Botones de acción rápida: «Cargar ejemplo válido», «Probar error de ID» y «Probar CSS fuera de norma».
   - Manejo seguro de errores: si la especificación contiene un error tipográfico de id o sintaxis, se muestra un aviso de alerta en español con la sugerencia sin romper la vista.
   - Visualización del veredicto del validador: «Cumple tokens» o «No cumple (n infracciones)» evaluado automáticamente sobre el CSS compilado.
   - Muestra viva de la página compilada dentro de un `<iframe sandbox="allow-same-origin">` aislado sin scripts, con subpestañas para inspeccionar el HTML generado y el CSS con sus tokens.
   - Indicador de reducción y compresión frente al código expandido.

7. **Medición honesta de eficiencia (`src/lib/estilos/sp/scripts/medir.js`)**:
   - Script reproducible mediante `bun run sp:medir`.
   - Comparación transparente entre la especificación `.sp` de la página principal (`ejemplo-1.sp`), el HTML/CSS equivalente escrito a mano y el pack JSON.
   - Análisis del costo de inversión inicial (*one-time cost*) del pack frente al costo por página y punto de amortización.

---

## 2. Comandos y resultados

### Pruebas unitarias (`bun test`)
Ejecutado en `orchestor/desktop/ui`:
```
bun test v1.4.4 (38afee6c8)

 73 pass
 0 fail
 376 expect() calls
Ran 73 tests across 9 files. [358.00ms]
```
- Las 47 pruebas originales siguen pasando al 100%.
- Se añadieron 26 pruebas nuevas cubriendo parser `.sp`, serializador, componentes compartidos, compilador determinista, CLI, ejemplos y las correcciones de validación (`validador.test.js`).

### Compilación de producción (`bun run build`)
Ejecutado en `orchestor/desktop/ui`:
```
dist/index.html                                       0.41 kB │ gzip:  0.28 kB
dist/assets/inter-latin-wght-normal-Dx4kXJAl.woff2   48.26 kB
dist/assets/Login-B8l_WTnf.css                        0.62 kB │ gzip:  0.33 kB
dist/assets/ReadOnlyTerminal-CIwMdwZd.css             5.20 kB │ gzip:  1.91 kB
dist/assets/EstilosView-oaRlq4mN.css                 16.70 kB │ gzip:  3.33 kB
dist/assets/UniverseCanvas-DZg-IA-4.css              16.81 kB │ gzip:  2.87 kB
dist/assets/index-C1GkGYJj.css                       47.21 kB │ gzip: 10.12 kB
dist/assets/Login-4ijvnFfh.js                         1.26 kB │ gzip:  0.76 kB
dist/assets/dialog-DQ1BBVGS.js                       53.07 kB │ gzip: 16.55 kB
dist/assets/MissionControl-BZRbz-Od.js               61.71 kB │ gzip: 18.78 kB
dist/assets/EstilosView-Desat-5e.js                  71.28 kB │ gzip: 23.41 kB
dist/assets/index-O9gmFHOF.js                       161.00 kB │ gzip: 50.08 kB
dist/assets/UniverseCanvas-BNXKmNcu.js              186.50 kB │ gzip: 61.70 kB
dist/assets/ReadOnlyTerminal-eKKxuVsh.js            331.04 kB │ gzip: 83.99 kB
✓ built in 5.67s
```
- **Tamaño de la entrada JS principal (`index-*.js`)**:
  - Antes de la tarea: **50.08 kB gzip** (161.00 kB sin comprimir).
  - Después de la tarea: **50.08 kB gzip** (161.00 kB sin comprimir).
  - Incremento en el bundle principal: **0 bytes** (todo el compilador, parser y componentes se cargan diferidos dentro del chunk de `EstilosView`).
  - Límite de ~60 kB gzip respetado con un margen holgado de 9.92 kB.

### Conversión de packs (`bun run sp:convertir`)
```
$ bun run scripts/packs-a-sp.js
Conversión de Style Packs a formato .sp:
  ✓ castor-minimal -> /.../src/lib/estilos/sp/packs/castor-minimal.sp
  ✓ castor-aurea -> /.../src/lib/estilos/sp/packs/castor-aurea.sp
  ✓ castor-monolito -> /.../src/lib/estilos/sp/packs/castor-monolito.sp

Conversión finalizada con éxito.
```

### Compilación por CLI (`bun run sp:compilar`)
```
$ bun run src/lib/estilos/sp/cli.js "src/lib/estilos/sp/ejemplos/ejemplo-1.sp" --pack castor-minimal --out dist-sp/
Compilación exitosa (.sp -> HTML/CSS):
  Pack utilizado: castor-minimal
  HTML:           /.../dist-sp/index.html (6645 caracteres)
  Tokens CSS:     /.../dist-sp/tokens.css (752 caracteres)
```

### Servidor de desarrollo (`bun run dev`)
- Servidor Vite inicializado en `http://127.0.0.1:1420/` en 560 ms con respuesta HTTP 200 OK.

---

## 3. Tabla de medición honesta

Medición ejecutada sobre la página de ejemplo principal (`ejemplo-1.sp`) mediante `bun run sp:medir`:

| Representación | Caracteres | Tokens aprox. (caracteres/4) |
|---|---|---|
| Especificación `.sp` de la página | 570 | ~143 |
| HTML/CSS equivalente escrito a mano (completo, con su CSS) | 2,945 | ~736 |
| Pack JSON equivalente | 3,033 | ~758 |

> **Nota de honestidad metodológica**: la estimación de tokens (`caracteres / 4`) es una aproximación estándar para modelos de lenguaje en contexto técnico mixto (código/español), no un tokenizador específico de un proveedor particular.

### Análisis de amortización y retorno de inversión
- **Costo de una sola vez del Style Pack (`.sp` tokens + componentes compartidos)**: 8,959 caracteres (~2,240 tokens).
- **Ahorro neto por cada página generada**: 2,375 caracteres (~594 tokens por página), representando un **81% de reducción** en la cantidad de texto que el agente debe emitir.
- **Punto de amortización**:
  $$\text{Páginas para amortizar} = \frac{8.959}{2.375} \approx 3,8 \text{ páginas}$$
  A partir de la **4ª página generada**, la inversión inicial de haber cargado el Style Pack se recupera por completo. En un proyecto típico de 10 páginas, el ahorro neto supera los ~3,500 tokens y elimina virtualmente los ciclos de reparación por inconsistencias de CSS.

---

## 4. Decisiones de sintaxis y arquitectura

1. **Instrucciones unilínea sin anidación profunda**:
   La sintaxis `.sp` adopta una estructura plana `clave valor`. Esto reduce drásticamente el riesgo de errores de sintaxis que suelen cometer los LLM cuando cierran etiquetas anidadas en HTML/CSS prolijo.
2. **Componentes con alias numérico e id legible**:
   El compilador acepta indistintamente `button.primary` o su alias `103`. Esto permite que un agente que opera bajo presupuestos extremos de contexto pueda emitir tokens numéricos ultra-cortos, o usar identificadores legibles cuando se prioriza la claridad.
3. **Escapado seguro estricto y bloque `raw { ... }`**:
   Todo valor provisto a los huecos `{hueco}` es escapado automáticamente (`<`, `>`, `&`, comillas) mediante la clase `HtmlSeguro` en el compilador. Si el desarrollador o agente requiere HTML libre (por ejemplo para un SVG o fragmento externo), se utiliza el bloque explícito `raw { ... }`.
4. **CSS de componentes exclusivamente basado en variables**:
   Los 10 componentes estándar no contienen colores o fuentes fijas; usan exclusivamente `var(--color-primario)`, `var(--fuente-principal)`, etc. Esto garantiza que el mismo componente cambie de identidad estética al alternar entre `castor-minimal` (claro, Inter), `castor-aurea` (cálido, Newsreader serif) y `castor-monolito` (oscuro instrumental, JetBrains Mono).
5. **Cero impacto en el bundle principal**:
   El compilador, el parser y los archivos `.sp` se cargan dentro del chunk diferido de `EstilosView.svelte` mediante importaciones estáticas locales con la directiva `?raw`, soportada de forma nativa por Vite y Bun sin plugins externos adicionales.

---

## 5. Lo no verificado

- No se ejecutó la compilación del binario empaquetado Tauri macOS nativo (`cargo tauri build`), ya que el alcance está restringido a la interfaz Svelte, las pruebas de Bun y la CLI de compilación frontend.
- No se midieron páginas con más de 50 repeticiones simultáneas de retícula en navegadores móviles de baja gama, aunque el HTML/CSS producido es estándar y determinista.

SP: TERMINADO
