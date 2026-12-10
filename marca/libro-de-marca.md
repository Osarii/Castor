# Libro de Marca · Quimera

> Manual oficial de identidad visual, sistema de diseño y voz de producto de **Quimera** (y su motor de ejecución verificada **Fiber**). Todo el contenido de este documento parte de los activos reales y tokens vigentes del repositorio.

---

## 1. Esencia y Propósito de Marca

### Qué es Quimera
**Quimera** es una aplicación de operación en escritorio (**Tauri 2 + Svelte 5**) y móvil (**Android/iOS + PWA**) diseñada para un **FDE** (*Forward Deployed Engineer* / consultor) que atiende a empresarios: recibe reuniones y reportes, los convierte en **trabajos** y orquesta **agentes de código** (Claude Code, Codex, Antigravity/Gravity, Gemini CLI y perfiles personalizados) que construyen producto por **fases verificadas** en worktrees aislados mediante el motor **Fiber** (`fiber-rs`).

### Personalidad de marca
- **Operativa, no decorativa:** herramienta de trabajo real (estilo Finder, Linear, Orca), densa, legible y directa.
- **Verificable y honesta:** nunca inventa estados ni oculta fallos; distingue claramente lo que está corriendo, lo que requiere decisión humana y lo que pasó pruebas reales.
- **Cálida pero sobria:** mezcla neutros de papel marfil y carbón grafito con acentos carmesí/cobre inspirados en el panda rojo de la marca.
- **Soberana en español:** toda la experiencia visible se redacta en español neutro, sin jerga técnica cruda expuesta innecesariamente en la interfaz.

### Arquitectura de nombres (qué es visible y qué es legado)
| Capa | Nombre oficial | Uso |
| --- | --- | --- |
| **Marca visible** | **Quimera** | Títulos de ventanas, escritorio, app móvil, portal público de reportes, notificaciones, instaladores y documentación vigente. |
| **Motor de ejecución** | **Fiber** (`fiber-rs`) | Orquestación de misiones, aislamiento (`sandbox-exec` / AppContainer), worktrees Git y auditoría de fases. |
| **Identificador técnico legado** | `Castor` (`cr.castor.fde`, `cr.castor.movil`) | Conservado únicamente en identificadores de paquete, rutas locales (`CASTOR_DATA_DIR`), claves de almacenamiento (`castor-tema`, `castor-accesibilidad-v1`), `castor.json` y ramas Git para no romper datos ni actualizaciones existentes. **Nunca usar "Castor" en copy visible nuevo.** |

---

## 2. Evolución de la Identidad

El proyecto atravesó tres etapas visuales documentadas:

1. **Castor (identidad fundacional):** emblema circular de un castor entre árboles en tonos bosque (`#0B3D2E`), hoja (`#1E6B43`), lima (`#7CB342`), crema (`#F6F3E8`) y salvia (`#8FA89A`), conservado como referencia histórica en `libro-de-marca.webp`, `modo-claro-oscuro.png`, `icono-app-claro-1024.png` e `icono-app-oscuro-1024.png`.
2. **Transición a Quimera · Paleta C (Grafito y rojo):** sustitución de neutros verdosos por grafito técnico (`#121315` / `#F5F5F6`) y rojo de marca (`#B4232A` / `#E5484D`) con el nuevo emblema del panda rojo.
3. **Identidad vigente de Quimera (`osmar672` · Carbón, Carmesí y Marfil):** adopción del sistema tipográfico **Barlow Condensed + DM Sans + JetBrains Mono**, superficies cálidas de carbón (`#090909` / `#151412`) y marfil (`#F3F0E8` / `#FAF8F2`), rojo carmesí (`#E52E28` / `#D92822`) y oro arena (`#E5CC91`), junto al emblema ilustrado de Quimera y su isotipo vectorial.

---

## 3. Sistema de Logotipos e Imagotipos

### 3.1 Emblema ilustrado oficial (Escritorio y Portada)
Representa al panda rojo descansando sobre la placa tipográfica **QUIMERA** (con la diagonal de la `Q` en rojo y una estrella de cuatro puntas al pie), frente a un sol carmesí y una nube estilizada.

- **Variante oscura (`quimera/quimera-logo-oscuro.png`):** fondo carbón texturizado, sol rojo profundo y tipografía marfil. Se usa en escritorio, PWA y como fuente de iconos de Windows/macOS.
- **Variante clara (`quimera/quimera-logo-claro.png`):** fondo pergamino/marfil cálido y tipografía carbón con acento rojo en la `Q`. Se usa cuando el tema activo es claro (`html[data-theme='light']`) salvo en superficies explícitamente oscuras (`sobreOscuro`).

### 3.2 Icono simplificado / Mascota (Móvil y Favicons)
- **`quimera/panda.png`:** rostro del panda rojo envuelto por su cola sobre cuadro oscuro redondeado sin margen.
- **`quimera/app.png`:** misma insignia con margen estándar de macOS/escritorio.
- **`quimera/app-movil.png`:** dibujo a sangre sobre `#241B19` para recortes adaptativos de iOS y Android.

### 3.3 Isotipo vectorial SVG (`quimera/vectores/`)
Para encabezados compactos, sellos monocromáticos, carga y adaptaciones de un solo color:

| Archivo | Color (`fill`) | Uso recomendado |
| --- | --- | --- |
| `quimera-logo.svg` | `#BF4F27` (Cobre) | Uso sobre fondos claros neutros o documentos impresos. |
| `quimera-logo-claro.svg` | `#E56B3F` (Naranja cobre) | Uso sobre fondos oscuros grafito/carbón. |
| `quimera-logo-granate.svg` | `#800303` (Granate profundo) | Sellos institucionales, grabados o papelería clara. |
| `quimera-logo-blanco.svg` | `#FFFFFF` (Blanco puro) | Negativo sobre fondos oscuros o fotografías. |
| `quimera-logo-negro.svg` | `#000000` (Negro puro) | Impresión monocromática a 1 tinta, sellos y facturas. |

### 3.4 Logotipo tipográfico (`NombreMarca.svelte`)
Se compone exclusivamente con **Nunito Variable** en peso **1000**, `letter-spacing: -0.055em`, `line-height: 1.15`, en color de texto principal (`--txt`), acompañado de un trazo curvo en `#B83228` ubicado debajo de la letra `Q` (`left: 0.34em; bottom: -0.025em`).

### 3.5 Reglas de uso del logotipo
- **Área de respeto:** dejar al menos **25% del ancho del isotipo** libre alrededor en piezas gráficas; en iconos de barra compacta mantener el encuadre sin recortar orejas ni cola.
- **Tamaño mínimo:** `20 px` para el isotipo vectorial simplificado; `44 px` para la versión ilustrada con texto interno `QUIMERA` legible.
- **Usos prohibidos:**
  - No estirar, rotar ni aplicar sombras neón o brillos difusos sobre el logotipo.
  - No cambiar el acento rojo de la `Q` por verde, azul o degradados multicolores.
  - No usar la ilustración antigua del castor en piezas nuevas de Quimera (solo en documentación histórica).

---

## 4. Paleta de Color

### 4.1 Escritorio — Modo Oscuro (predeterminado en `app.css`)
| Rol | Variable CSS | Hex | Uso |
| --- | --- | --- | --- |
| Fondo principal / Riel | `--bg`, `--riel`, `--workspace` | `#090909` | Lienzo base de la ventana y barra superior. |
| Barra lateral / Campo | `--lado`, `--campo`, `--workspace-nav` | `#111110` | Riel izquierdo, navegación e inputs en reposo. |
| Panel / Tarjeta | `--panel`, `--lane-surface` | `#151412` | Tarjetas, modales y superficies elevadas. |
| Superficie 2 / Hover / Selección | `--panel-2`, `--hover`, `--sel`, `--secundario` | `#282623` | Estados hover, fila seleccionada y botones secundarios. |
| Borde sutil | `--linea`, `--ticket-line` | `#34312D` | Divisores de tarjetas, filas y paneles. |
| Borde activo / Controles | `--linea2` | `#777168` | Contorno de inputs, `<kbd>` y scrollbars. |
| Texto principal | `--txt`, `--marca-crema` | `#F3F0E8` | Títulos, cuerpo principal y etiquetas clave. |
| Texto secundario | `--txt2` | `#D0CBC1` | Subtítulos, descripciones y navegación lateral. |
| Texto terciario | `--txt3`, `--marca-salvia` | `#A19B90` | Placeholders, marcas de tiempo, `.lbl`. |
| Acento principal (Carmesí) | `--pri`, `--inspeccion`, `--marca-hoja` | `#E52E28` | Marca, avisos activos, indicadores primarios. |
| Texto de acento | `--pri-t` | `#FF5148` | Enlaces y texto de acento con alto contraste sobre oscuro. |
| Botón primario (Cobre) | `--boton-pri` / hover `--boton-pri-hover` | `#BF4F27` / `#AD4521` | Acción principal de la vista (con texto `#FFFFFF`). |
| Atención / Éxito / Foco | `--atn`, `--ok`, `--focus-line` | `#E5CC91` | Estado trabajando/éxito cálido, foco de teclado y pestaña activa. |
| Fondo de atención | `--atnf` | `#302919` | Tinte suave tras píldoras de aviso. |
| Error | `--rojo` | `#FF786E` | Mensajes y píldoras de fallo (siempre acompañado de texto e icono). |

### 4.2 Escritorio — Modo Claro (`data-theme="light"`)
| Rol | Variable CSS | Hex | Uso |
| --- | --- | --- | --- |
| Fondo principal / Riel | `--bg`, `--riel`, `--workspace` | `#F3F0E8` | Papel marfil cálido de base. |
| Barra lateral / Halo | `--lado`, `--workspace-nav` | `#E9E6DE` | Navegación lateral y contraste suave. |
| Panel / Campo / Tarjeta | `--panel`, `--campo`, `--lane-surface` | `#FAF8F2` | Tarjetas y cajas de texto limpias. |
| Superficie 2 / Hover / Selección | `--panel-2`, `--hover`, `--sel`, `--secundario` | `#DEDBD2` | Interacción y selección en claro. |
| Borde sutil / Borde fuerte | `--linea` / `--linea2` | `#C8C3B8` / `#777168` | Separadores nítidos sobre marfil. |
| Texto principal / 2 / 3 | `--txt` / `--txt2` / `--txt3` | `#171614` / `#45423C` / `#706B62` | Jerarquía tipográfica de lectura. |
| Acento principal | `--pri` / texto `--pri-t` | `#D92822` / `#B51E19` | Rojo carmesí calibrado para contraste AA en claro. |
| Atención / Fondo atención | `--atn` / `--atnf` | `#795D1D` / `#F0E5C6` | Avisos y decisiones pendientes. |
| Éxito | `--ok` | `#315B3C` | Confirmaciones y fases verificadas. |
| Error | `--rojo` | `#A72420` | Alertas de error en modo claro. |

### 4.3 Móvil (`movil.css`) y Metadatos de Plataforma
- **Móvil Oscuro:** fondo `#080808`, panel `#101010`, texto marfil `#F5F1E8`, secundario `#C4CBD2`, rojo `#F12D24`, radios `0px`.
- **Móvil Claro:** fondo `#F1F1EF`, panel `#FFFFFF`, línea `#17191B`, texto `#090A0B`, rojo `#F12D24` / texto acento `#C51E17`.
- **Android Adaptive Icon (`iconos-quimera.ts`):** fondo `#121315`.
- **Manifiesto PWA (`manifest.webmanifest`):** `theme_color: #b4232a`, `background_color: #f5f5f6`.
- **Colores internos del panda (`:root`):** `--panda-claro: #FFF2DF`, `--panda-oscuro: #292124`, `--panda-pliegue: #872B30`.

### 4.4 Reglas de contraste y daltonismo
- Todo par sólido texto/fondo cumple **AA (≥ 4.5:1 en texto normal y estados; ≥ 3:1 en controles y foco)**.
- En **Ajustes → Accesibilidad** existen modos para dificultad rojo/verde, azul/amarillo y estados sin color: **ningún estado se comunica solo con color**; siempre se acompaña de palabra + icono + forma.

---

## 5. Tipografía y Jerarquía

Todas las fuentes se sirven **localmente** (sin dependencias externas en runtime):

| Rol | Familia | Pesos cargados | Uso |
| --- | --- | --- | --- |
| **Display / Títulos** | `Barlow Condensed` (respaldo `DM Sans`) | `600`, `700`, `800`, `900` | Encabezados fuertes, vistas destacadas y piezas de marca. |
| **Interfaz (UI)** | `DM Sans` (respaldo `Inter Variable`) | `400`, `500`, `600`, `700`, `800` | Todo texto de interfaz, botones, menús, listas y formularios. |
| **Monoespaciada** | `JetBrains Mono` | `400`, `500`, `600` | Exclusiva para datos técnicos: ramas Git, SHAs, rutas, horas, atajos `<kbd>` y etiquetas `.lbl` en mayúsculas. Siempre con `font-variant-numeric: tabular-nums`. |
| **Wordmark** | `Nunito Variable` | `1000` (`-0.055em`) | Reservada únicamente para el logotipo tipográfico `Quimera` (`NombreMarca.svelte`). |

### Escala tipográfica fija (`app.css`)
- **Etiqueta (`.lbl` / micro):** `0.6875rem` (`11 px`) — `0.65625rem` (`10.5 px`) en `.lbl` con `letter-spacing: 0.08em` y `text-transform: uppercase`.
- **Secundario (`--f-sec`):** `0.75rem` (`12 px`) — metadatos, ayudas de campo, botones chicos.
- **Base (`--f-base`):** `0.8125rem` (`13 px`) con interlineado `1.45` — lectura principal, filas, mensajes y controles estándar.
- **Título de vista (`--f-vista`) y diálogo (`--f-dialogo`):** `1.125rem` (`18 px`), `letter-spacing: -0.01em`.
- El tamaño global es escalable en accesibilidad al **75%, 90%, 100%, 110%, 125% y 150%** porque todos los tokens de escala usan `rem`.

---

## 6. Sistema Visual, Geometría, Iconografía y Movimiento

### 6.1 Geometría y espaciado
- **Retícula base:** múltiplos de `4 px` (`4, 8, 12, 16, 24, 32, 40, 48 px`).
- **Alturas estándar:** barra de herramientas `40 px` (`2.5rem`), fila de lista `36 px`, control estándar `32–36 px`, botón compacto principal `28 px` (`32 px` en `.grande`), barra inferior / dock `52 px`.
- **Radios:** `6 px` en botón primario estilo Linear, `8 px` en controles e inputs, `10 px` en tarjetas, `11 px` en paneles, `12 px` en diálogos/modales, `999px` en píldoras de estado (y `0 px` en la app móvil).
- **Elevación:** separación principal por contraste tonal y borde (`--linea`), nunca sombras difusas de color tipo web; `--shadow-raised` se reserva para menús contextuales y modales.

### 6.2 Componentes clave (`src/lib/ui/base.css`)
- **Botones (`.b`):** `primario` (relleno cobre `#BF4F27` / texto blanco), secundario suave (`--control-suave`), `fantasma` (transparente con hover sutil) y `peligro` (tinte `--rojof` con texto `--rojo`). Un solo botón primario por vista.
- **Píldoras de estado (`.pil`):** cápsulas compactas de texto + icono de `12 px` en cinco variantes: `necesita` (atención), `trabajando` (activo), `hecha` (completada), `error` (fallida) y `dormida` (borde punteado en reposo).
- **Bandas de aviso y error (`.banda`):** mensajes accionables integrados en la vista; el error técnico crudo nunca flota suelto sino oculto bajo `<details>`.

### 6.3 Iconografía
- Set **Lucide** (`lucide-svelte` en `Icono.svelte`): trazo uniforme **`1.75`**, tamaño base **`18 px`** (`16 px` inline con texto, `15 px` dentro de botones, `12 px` dentro de píldoras).
- Siempre acompaña al texto o cuenta con `aria-label` y tooltip accesible.

### 6.4 Movimiento y estados vivos
- Transiciones breves y funcionales (sin rebotes ni destellos ornamentales).
- El indicador giratorio (`.gira`, `1s linear infinite`) solo aparece cuando un proceso real está ejecutándose.
- En el escritorio, el borde de actividad usa `--pri` a muy baja opacidad y transición suave únicamente cuando la ventana tiene foco y el documento está visible.
- `prefers-reduced-motion: reduce` y el ajuste interno desactivan animaciones, rotaciones y transiciones circulares de tema.

---

## 7. Voz, Tono y Microcopy

1. **Español neutro, claro y directo:** hablar como una herramienta profesional («Crear objetivo», «Enviar al orquestador», «Reintentar»), evitando anglicismos innecesarios y traducciones literales.
2. **Transparencia de costo y acción:** cualquier botón que inicie agentes externos o consuma cuota lo indica de forma explícita (por ejemplo, «Continuar fase 1 · Codex»).
3. **Estados reales sin inventar:** nunca mostrar estados optimistas falsos ni inventar nombres de rama (si solo existe referencia base, se etiqueta «Base»).
4. **Errores útiles:** explicar qué pasó en lenguaje humano y qué puede hacer el usuario para recuperarse; el detalle técnico queda accesible de forma secundaria.

---

## 8. Activos en `marca/` y Regeneración

```text
marca/
├── libro-de-marca.md                ← Manual oficial en Markdown (este documento)
├── libro-de-marca.html              ← Libro de marca visual interactivo (abrir en navegador)
├── tokens-marca.css                 ← Variables CSS de diseño (claro/oscuro)
├── tokens-marca.json                ← Tokens estructurados para Figma / herramientas
├── libro-de-marca.webp              ← Referencia histórica (etapa Castor)
├── modo-claro-oscuro.png            ← Comparativa histórica claro/oscuro (Castor)
├── icono-app-claro-1024.png         ← Icono histórico claro 1024px (Castor)
├── icono-app-oscuro-1024.png        ← Icono histórico oscuro 1024px (Castor)
└── quimera/
    ├── README.md                    ← Notas de integración de iconos y fuentes
    ├── quimera-logo-oscuro.png      ← Emblema ilustrado oficial (modo oscuro / escritorio)
    ├── quimera-logo-claro.png       ← Emblema ilustrado oficial (modo claro)
    ├── panda.png                    ← Mascota panda rojo en cuadro oscuro sin margen
    ├── app.png                      ← Icono con margen macOS/escritorio/Windows
    ├── app-movil.png                ← Arte a sangre sobre #241B19 para iOS/Android
    └── vectores/
        ├── quimera-logo.svg         ← Isotipo vectorial cobre (#BF4F27)
        ├── quimera-logo-claro.svg   ← Isotipo vectorial naranja cobre (#E56B3F)
        ├── quimera-logo-granate.svg ← Isotipo vectorial granate (#800303)
        ├── quimera-logo-blanco.svg  ← Isotipo vectorial negativo (#FFFFFF)
        └── quimera-logo-negro.svg   ← Isotipo vectorial 1 tinta (#000000)
```

Para regenerar todos los iconos nativos de escritorio (Windows `.ico`, macOS `.icns`), Android, iOS, PWA y favicon desde los originales de la app, ejecutar dentro de `prototipo/`:

```sh
bun run iconos
```
