# Plan para modularizar `prototipo/src/lib`

> **Estado:** Solo documento de plan. No se movió ni editó código fuente ni `prototipo/src/app.css`. Ejecutar una vez que el rediseño de interfaz en curso tenga commit.

## Alcance y metodología del relevamiento

Este plan parte del diagnóstico de Archify (7 dic 2026) —que reportó **19 511 de 23 886 líneas (82 %)** y **252 archivos** concentrados en `prototipo/src/lib`, más un ciclo `src/lib → src/movil → src/lib`— y de la lectura directa del grafo de `import` real en esta copia del repositorio (configuración, puntos de entrada `src/main.ts`, `src/App.svelte`, `src/correoConfirmado.ts`, `src/movil/**`, `src/lib/**` y `scripts/*.ts`).

**Nota de transparencia sobre conteos:**
- En esta copia no existen `docs/mapa/30-modulos-a-l.md`, `31-modulos-m-z.md` ni `40-interfaz-base.md`; el mapa se obtuvo leyendo el código fuente directamente.
- Las cifras de «archivos y líneas leídas» corresponden a **todos los archivos alcanzables desde el grafo de imports** (`.ts`, `.svelte.ts`, `.svelte`, `.js`, `.d.ts` y `.css`, líneas brutas).
- La diferencia frente a la cifra de Archify (252 archivos / 19 511 líneas) obedece al criterio de filtrado/cómputo de Archify (por ejemplo, exclusión de estilos/marcado o conteo de líneas de código efectivo, o cambios posteriores a la corrida).
- Los archivos fuera del grafo de ejecución —pruebas unitarias `*.test.ts`, posibles archivos huérfanos no importados, activos no referenciados en `src/lib/assets/` y `src/app.css`— quedan marcados explícitamente como **«sin contar»**.

---

## 1. Mapa actual

### 1.1 Distribución de carpetas y tamaños

#### Resumen general de `prototipo/src/`

| Carpeta | Archivos (grafo leído) | Líneas brutas (grafo leído) | Referencia Archify (7 dic 2026) | Notas |
| --- | ---: | ---: | --- | --- |
| `src/` raíz (`main.ts`, `App.svelte`, `correoConfirmado.ts`) | 3 | 244 | sin contar | `src/app.css`: sin contar (no se edita) |
| `src/movil/` | 33 | 4 762 | sin contar | App móvil completa (`vite.movil.config.ts`) |
| `src/lib/` (total código + CSS) | **464** | **55 317** | **252 archivos / 19 511 líneas (82 %)** | + 4 PNG en `src/lib/assets/` (otros activos: sin contar) |
| Pruebas (`*.test.ts`) y archivos huérfanos | sin contar | sin contar | sin contar | Inventariar al ejecutar el Paso 0 con `bun` |

#### Desglose por carpeta dentro de `prototipo/src/lib/`

| Carpeta dentro de `src/lib/` | Archivos | Líneas brutas | % del total bruto de `lib` | Responsabilidad actual |
| --- | ---: | ---: | ---: | --- |
| `lib/` raíz (`supabase.ts`, `tipos.ts`, `iconos.ts`) | 3 | 225 | 0,4 % | Cliente Supabase, tipos base de escritorio y mapa de iconos (+ `assets/`) |
| `lib/util/` | 13 | 747 | 1,4 % | Utilidades puras (QR, plazos, Tauri, sondeo, roles, estados de trabajo) |
| `lib/estado/` | 20 | 2 077 | 3,8 % | Estado reactivo Svelte 5 (auth, proyectos, tareas, navegación, tema, a11y, trabajos, fiber) |
| `lib/servicios/` | 32 | 3 946 | 7,1 % | Acceso a Tauri, Supabase, GitHub, objetivos, chat, avisos, escucha, actualización |
| `lib/layout/` | 2 | 249 | 0,5 % | Modales globales (`NuevaTarea.svelte`, `ModalCrearProyecto.svelte`) |
| `lib/shell/` | 21 | 1 575 | 2,8 % | Armazón de escritorio (`Principal`, `Paleta`, `Recorrido`, `Concentracion`, `Actividad`, cargadores diferidos) |
| `lib/ui/` (total) | 76 | 6 238 | 11,3 % | Componentes visuales, motor de movimiento, voz/dictado, orbe 3D y piezas acopladas al shell/dominios |
| ↳ `lib/ui/` raíz | 38 | 3 015 | 5,5 % | Primitivas (`Icono`, `Logo`, `Portal`, barras) mezcladas con `BarraLateral`, `Actualizacion`, `DiffPrompt`, `ArchivosCambiados` |
| ↳ `lib/ui/movimiento/` | 16 | 1 337 | 2,4 % | Motor de animaciones, FLIP, curvas, medidor de cuadros |
| ↳ `lib/ui/pagina/` | 6 | 205 | 0,4 % | Plantillas de página (`PaginaHerramienta`, `Tarjeta`, `metricasHerramientasModelo`) |
| ↳ `lib/ui/botones/` | 2 | 37 | 0,1 % | `BotonNuevo`, `EtiquetaRodante` |
| ↳ `lib/ui/notificaciones/` | 3 | 67 | 0,1 % | `CentroNotificaciones` y su estado |
| ↳ `lib/ui/voz/` | 6 | 552 | 1,0 % | Dictado por voz + `capturaProcesador.js` (AudioWorklet) |
| ↳ `lib/ui/orbe/` | 5 | 1 025 | 1,9 % | `Orbe.svelte` + motor empaquetado `motor/index-B8WsUNf5.js` (873 líneas) |
| `lib/modulos/` (total: `registro.ts` + 26 dominios) | **297** | **40 260** | **72,8 %** | Módulos funcionales de escritorio (y 2 componentes reutilizados por móvil) |
| **Total `src/lib/` (grafo leído)** | **464** | **55 317** | **100,0 %** | Pruebas y archivos no importados: sin contar |

#### Desglose de los 26 dominios dentro de `prototipo/src/lib/modulos/`

| Dominio | Archivos | Líneas brutas | Peso en `modulos` | Carga actual |
| --- | ---: | ---: | ---: | --- |
| `modulos/registro.ts` | 1 | 33 | 0,1 % | Estático (solo funciones `import()`) |
| `modulos/skills/` | 49 | 10 007 | 24,9 % | Diferida (`registro.ts` + 4 sub-chunks) |
| `modulos/persistente/` | 46 | 7 446 | 18,5 % | Estática vía `estado`/`servicios`/`proyecto`/`hoy` |
| `modulos/design/` | 24 | 3 964 | 9,8 % | Diferida vía `proyecto` + importado por `servicios/capturaFase` |
| `modulos/trabajos/` | 16 | 2 735 | 6,8 % | Diferida (`cargadoresSecciones`), salvo `LoginFdeEscritorio` (estático en `App.svelte`) |
| `modulos/proyecto/` | 19 | 1 941 | 4,8 % | Diferida (`Principal.svelte`), salvo helpers importados por `Principal`/`hoy`/`shell` |
| `modulos/escucha/` | 10 | 1 769 | 4,4 % | Diferida (`cargadoresSecciones`), salvo `focoDialogo.ts` (estático global) |
| `modulos/escucha-publico/` | 4 | 1 482 | 3,7 % | Diferida (`App.svelte:127`) |
| `modulos/asistente/` | 13 | 1 304 | 3,2 % | Diferida (`cargadoresSecciones` + `Coordinador` diferido), salvo `borradorBot` en `Paleta` |
| `modulos/cerebro/` | 19 | 1 292 | 3,2 % | Diferida (`registro.ts` + 3 sub-chunks), salvo `Veredicto` en `persistente` |
| `modulos/chat/` | 8 | 1 292 | 3,2 % | Diferida (`cargaVista.ts` desde `proyecto`) |
| `modulos/ajustes/` | 14 | 1 195 | 3,0 % | Diferida (`cargadoresSecciones`), salvo `AvisoCorreo` (en `App` y `movil`), `Correo` (`movil`) y `FilaAjuste` (`ui`) |
| `modulos/lienzo/` | 5 | 715 | 1,8 % | Estática (`Principal.svelte:26`) |
| `modulos/automatizaciones/` | 8 | 587 | 1,5 % | Diferida (`registro.ts` y `App.svelte:162`) |
| `modulos/hoy/` | 3 | 535 | 1,3 % | Estática (`Principal.svelte:23-25`) |
| `modulos/terminal/` | 7 | 515 | 1,3 % | Diferida (`registro.ts`), salvo `estado.svelte`/`servicio` en `shell` |
| `modulos/notas/` | 6 | 460 | 1,1 % | Diferida (`registro.ts`) |
| `modulos/internet/` | 5 | 403 | 1,0 % | Diferida (`cargadoresSecciones`) |
| `modulos/inspector/` | 5 | 402 | 1,0 % | Diferida (`registro.ts`) |
| `modulos/integraciones/` | 7 | 357 | 0,9 % | Diferida vía `ajustes` |
| `modulos/quimera/` | 3 | 359 | 0,9 % | Diferida (`cargadoresSecciones`) |
| `modulos/tablero/` | 4 | 343 | 0,9 % | Diferida (`cargadoresSecciones`) |
| `modulos/apps/` | 4 | 322 | 0,8 % | Diferida (`registro.ts`) |
| `modulos/cuotas/` | 7 | 293 | 0,7 % | Diferida (`registro.ts`) |
| `modulos/reuniones/` | 2 | 256 | 0,6 % | Diferida (`cargadoresSecciones`) |
| `modulos/permisos/` | 5 | 134 | 0,3 % | Importado por `servicios`, `persistente`, `ajustes` |
| `modulos/propuesta/` | 1 | 70 | 0,2 % | Diferida vía `reuniones` |
| `modulos/transcripciones/` | 2 | 49 | 0,1 % | Diferida vía `reuniones` |
| **Total `src/lib/modulos/`** | **297** | **40 260** | **100,0 %** | |

### 1.2 Matriz actual de dependencias (quién importa a quién)

| Origen ↓ \ Destino → | `lib/` raíz | `util` | `servicios` | `estado` | `ui` | `layout` | `shell` | `modulos/*` | `movil` |
| --- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **`src/App.svelte`** | Sí | Sí | Sí | Sí | Sí | — | Sí | `ajustes`, `trabajos`, `escucha-publico` (lazy), `automatizaciones` (lazy) | — |
| **`src/movil/`** | Sí | Sí | Sí | Sí (incl. barrel `$lib/estado`) | Sí | — | — | `ajustes` (`AvisoCorreo`, `Correo`) ⚠️ | — |
| **`lib/util/`** | — | — | — | — | — | — | — | — | **`movil/datos/tipos` ❌** |
| **`lib/servicios/`** | Sí | Sí | — | **`authEscritorio` ❌** | — | — | — | **`persistente`, `permisos`, `design` ❌** | **`movil/datos/tipos` ❌** |
| **`lib/estado/`** | Sí | Sí | Sí | — | — | — | **`shell/navegacion*` ❌** | **`lienzo`, `persistente` ❌** | **`movil/datos/tipos` ❌** |
| **`lib/ui/`** | Sí | Sí | `vistaCambios`, `actualizacion` ⚠️ | `accesibilidad`, `estado`, `tareasModelo` ⚠️ | — | — | **`shell/navegacionModelo`, `MenuTarea` ❌** | **`ajustes`, `persistente`, `asistente`, `cerebro`, `inspector`, `notas` ❌** | — |
| **`lib/layout/`** | Sí | Sí | Sí | Sí | Sí | — | — | `escucha/focoDialogo`, `persistente` ⚠️ | — |
| **`lib/shell/`** | Sí | Sí | Sí | Sí | Sí | Sí | — | `registro`, `hoy`, `lienzo`, `proyecto`, `terminal`, `asistente`, `escucha/focoDialogo`, `persistente`, + lazy a secciones | — |
| **`lib/modulos/*`** | Sí | Sí | Sí | Sí | Sí | `NuevaTarea` ⚠️ | **`accionesSeccion`, `IconoEstado`, `estadoInternet`, `direccionInternet` ❌** | Múltiples cruces y ciclos (`persistente ↔ proyecto/cerebro/lienzo`, `hoy ↔ proyecto`) ❌ | **`movil/datos/tipos` ❌** |

*(Leyenda: `❌` = ciclo o inversión de capa que hay que corregir; `⚠️` = fuga de frontera o acoplamiento a limpiar.)*

### 1.3 Diagrama de dependencias actual

```mermaid
flowchart LR
  App["src/App.svelte"]
  Movil["src/movil (33 arch.)"]

  subgraph Lib["prototipo/src/lib (464 arch. / 55 317 ln brutas)"]
    Root["lib/ raiz (3)"]
    Util["lib/util (13)"]
    Serv["lib/servicios (32)"]
    Est["lib/estado (20)"]
    UI["lib/ui (76)"]
    Lay["lib/layout (2)"]
    Shell["lib/shell (21)"]
    Mod["lib/modulos/* (297)"]
  end

  App --> Est
  App --> Serv
  App --> UI
  App --> Shell
  App --> Mod

  Movil --> Root
  Movil --> Util
  Movil --> Serv
  Movil --> Est
  Movil --> UI
  Movil -. "fuga ajustes" .-> Mod

  Util -. "CICLO tipos.ts" .-> Movil
  Serv -. "CICLO tipos.ts" .-> Movil
  Est -. "CICLO tipos.ts" .-> Movil
  Mod -. "CICLO tipos.ts" .-> Movil

  Serv --> Util
  Serv --> Root
  Est --> Serv
  Est --> Util
  Serv -. "ciclo authEscritorio" .-> Est

  Est -. "ciclo navegacion" .-> Shell
  Est -. "inversion" .-> Mod
  Serv -. "inversion" .-> Mod

  UI --> Est
  UI --> Serv
  UI -. "ciclo BarraLateral/Progreso" .-> Shell
  UI -. "inversion" .-> Mod

  Lay --> Est
  Lay --> UI
  Lay -. "focoDialogo" .-> Mod

  Shell --> Est
  Shell --> Serv
  Shell --> UI
  Shell --> Lay
  Shell --> Mod

  Mod --> Est
  Mod --> Serv
  Mod --> UI
  Mod -. "ciclo terminal/nav" .-> Shell
  Mod -. "NuevaTarea" .-> Lay
```

---

## 2. Propuesta de módulos

Para eliminar la concentración del 82 % en una carpeta comodín `src/lib/` sin crear dependencias nuevas ni alterar la carga diferida, se propone **promover las capas arquitectónicas al primer nivel de `prototipo/src/`** y retirar `src/lib/` al concluir la migración.

### 2.1 Nuevas carpetas y fronteras

| Carpeta nueva | Alias | Qué contiene | Qué NO puede contener |
| --- | --- | --- | --- |
| `prototipo/src/nucleo/` | `$nucleo` | Núcleo compartido sin UI: `supabase.ts`, `tipos.ts`, `contratos/` (tipos de dominio compartidos), `util/`, `servicios/` (incl. `supabaseTipos.ts`, antes en `movil/datos/tipos.ts`) y `estado/`. | Componentes `.svelte`, imports a `$ui`, `$shell`, `$modulos` o `movil`. |
| `prototipo/src/ui/` | `$ui` | Sistema de diseño puro: `iconos.ts`, `assets/`, primitivas (`Icono`, `Logo`, `NombreMarca`, `Portal`, `BarraPestanas`, `Confirmacion`, `FilaAjuste`, `focoDialogo.ts`, etc.), `movimiento/`, `pagina/`, `botones/`, `notificaciones/`, `voz/`, `orbe/` y `cuenta/` (`AvisoCorreo`, `Correo`). | Imports a `$shell`, `$modulos` ni lógica de navegación de escritorio (`BarraLateral`, `Actualizacion`, etc.). |
| `prototipo/src/shell/` | `$shell` | Armazón exclusivo de escritorio: `Principal`, `Paleta`, `Recorrido`, `Concentracion`, `Actividad`, `MenuTarea`, `TarjetaAprobacion`, `BarraLateral`, `AcordeonLateral`, `ProgresoProyecto`, `Actualizacion`, `NuevaTarea`, `ModalCrearProyecto`, `cargadoresSecciones`, `navegacionModelo`, `accionesSeccion` y estado de navegación/recorrido. | Lógica de negocio pesada de dominios; los módulos deben montarse vía carga diferida (`import()`). |
| `prototipo/src/modulos/` | `$modulos` | `registro.ts` + los 26 dominios funcionales (`skills`, `persistente`, `design`, `trabajos`, `proyecto`, `escucha`, `escucha-publico`, `asistente`, `cerebro`, `chat`, `ajustes`, `lienzo`, `automatizaciones`, `hoy`, `terminal`, `notas`, `internet`, `inspector`, `integraciones`, `quimera`, `tablero`, `apps`, `cuotas`, `reuniones`, `permisos`, `propuesta`, `transcripciones`), cada uno como unidad autocontenida. | Imports desde `movil/` ni ciclos hacia `$nucleo`, `$ui` o `$shell`. |
| `prototipo/src/movil/` | *(sin alias)* | Aplicación móvil intacta en estructura interna (salvo la salida de `datos/tipos.ts` hacia `$nucleo/servicios/supabaseTipos.ts`). | Imports a `$shell`, `$modulos` ni al barrel completo `$nucleo/estado`. |

### 2.2 Reglas de dependencia (DAG estricto)

```mermaid
flowchart TB
  App["src/App.svelte"] --> Shell["src/shell ($shell)"]
  App --> UI["src/ui ($ui)"]
  App --> Nucleo["src/nucleo ($nucleo)"]
  App -. "solo lazy import()" .-> Modulos["src/modulos/* ($modulos)"]

  Movil["src/movil"] --> UI
  Movil --> Nucleo

  Shell --> Modulos
  Shell --> UI
  Shell --> Nucleo

  Modulos --> UI
  Modulos --> Nucleo

  UI --> Nucleo
```

Reglas concretas (verificables por Archify y revisión de PR):

1. **Jerarquía dentro de `src/nucleo/`:**
   `contratos/` y `tipos.ts` (solo tipos) ← `util/` ← `supabase.ts` ← `servicios/` ← `estado/`.
   Ningún archivo de `servicios/` puede importar desde `estado/` (los predicados puros como `esConsultor` y constantes como `AVISO_CONSULTOR` pasan a `nucleo/contratos/auth.ts`).
2. **Pureza de `src/ui/`:**
   `src/ui/` solo puede importar de `$nucleo/contratos/*`, `$nucleo/tipos`, `$nucleo/util/*` y, de forma controlada, `$nucleo/estado/accesibilidad.svelte` (para `movimientoReducido`), `$nucleo/estado/authEscritorio.svelte` (solo en `ui/cuenta/`). **Prohibido** importar desde `$shell`, `$modulos` o `movil`.
3. **Unidireccionalidad de `src/shell/`:**
   `src/shell/` orquesta vistas y puede importar `$nucleo`, `$ui` y `$modulos` (preferiblemente por `import()` diferido). **Ningún módulo ni `ui` ni `nucleo` puede importar desde `$shell`.**
   - Las acciones que hoy viven en `shell/accionesSeccion.ts`, `shell/estadoInternet.svelte.ts`, `shell/direccionInternet.ts`, `shell/navegacionModelo.ts` y `shell/preferenciasNavegacion.svelte.ts` y son consumidas por `estado` o `modulos/*` se dividen en:
     - Estado/contratos de navegación puros → `src/nucleo/estado/` (`navegacionModelo.ts`, `preferenciasNavegacion.svelte.ts`, `accionesNavegacion.ts`, `estadoInternet.svelte.ts`, `direccionInternet.ts`).
     - Componente genérico `IconoEstado.svelte` → `src/ui/IconoEstado.svelte`.
4. **Fronteras entre dominios de `src/modulos/*`:**
   - Los contratos de datos que hoy cruzan muchos dominios (`persistente/contrato.ts`, `persistente/auditoriaModelo.ts`, `persistente/faseModelo.ts`, `persistente/trazaAgente.ts`, `persistente/trazaModelo.ts`, `persistente/corridaDetenida.ts`, `lienzo/orquestacion.ts` tipos, `lienzo/trazaModelo.ts` tipos, `asistente/modelo.ts` tipo `Estado`, `permisos/servicio.ts` contrato) se extraen a **`src/nucleo/contratos/`** o **`src/nucleo/servicios/`** para eliminar todas las inversiones `estado → modulos`, `servicios → modulos`, `ui → modulos` y los ciclos `persistente ↔ proyecto/cerebro/lienzo`.
   - Módulos hoja como `propuesta` y `transcripciones` (consumidos únicamente por `reuniones`) se mantienen como módulos propios en esta fase para no mezclar refactor funcional con el rediseño; quedan documentados como candidatos a consolidarse dentro de `reuniones/` en una fase posterior.
5. **Aislamiento de `src/movil/`:**
   `src/movil/` solo puede importar de `$nucleo/*` (nunca del barrel `$nucleo/estado/index.ts`, sino de subarchivos concretos como `$nucleo/estado/tema.svelte`) y `$ui/*` (`Icono`, `Logo`, `NombreMarca`, `Ondas`, `cuenta/AvisoCorreo`, `cuenta/Correo`, `iconos`).

### 2.3 Cómo se rompe el ciclo `src/lib ↔ src/movil` (imports exactos)

El ciclo reportado por Archify (`src/lib → src/movil → src/lib`) está causado por **6 imports exactos**, todos `import type` apuntando al mismo archivo `src/movil/datos/tipos.ts`:

1. `prototipo/src/lib/estado/trabajos.svelte.ts:7`
   ```ts
   import type { LanzamientoDb, OrigenLanzamientoDb } from '../../movil/datos/tipos';
   ```
2. `prototipo/src/lib/servicios/supabaseRepositorio.ts:4-14`
   ```ts
   import type {
     AudioSubido, AvisoDb, DispositivoDb, EventoTrabajoDb,
     LanzamientoDb, PerfilDb, ServicioMovil, SesionAuth, TrabajoDb,
   } from '../../movil/datos/tipos';
   ```
3. `prototipo/src/lib/servicios/supabaseEscritorio.ts:17`
   ```ts
   import type { AvisoDb, EstadoTrabajoDb, TrabajoDb } from '../../movil/datos/tipos';
   ```
4. `prototipo/src/lib/servicios/fiberLanzamiento.ts:4`
   ```ts
   import type { LanzamientoDb, OrigenLanzamientoDb } from '../../movil/datos/tipos';
   ```
5. `prototipo/src/lib/util/estadosTrabajo.ts:3`
   ```ts
   import type { EstadoTrabajoDb } from '../../movil/datos/tipos';
   ```
6. `prototipo/src/lib/modulos/trabajos/DetalleTrabajo.svelte:30`
   ```ts
   import type { LanzamientoDb } from '../../../movil/datos/tipos';
   ```

**Solución exacta (Paso 0):**
- Mover `prototipo/src/movil/datos/tipos.ts` → `prototipo/src/lib/servicios/supabaseTipos.ts` (que en el Paso 3 pasará a `prototipo/src/nucleo/servicios/supabaseTipos.ts`).
- Actualizar los 6 imports listados arriba para que apunten a `$lib/servicios/supabaseTipos` (cero referencias hacia `movil/`).
- Actualizar los archivos dentro de `prototipo/src/movil/**` que importaban `./tipos` o `../datos/tipos` para que importen desde `$lib/servicios/supabaseTipos` (sin dejar re-export en `movil/datos/tipos.ts` que mantenga viva la ruta vieja).
- **Higiene complementaria en `movil → lib` (Paso 0 y Paso 1):**
  - En `prototipo/src/movil/AppMovil.svelte:4`: cambiar `import { cambiarTema, tema } from '$lib/estado';` por `import { cambiarTema, tema } from '$lib/estado/tema.svelte';` para no arrastrar el barrel de estado de escritorio al bundle móvil.
  - En `prototipo/src/movil/componentes/CuentaCorreoMovil.svelte:6`, `prototipo/src/movil/empresario/YoEmpresario.svelte:2` y `prototipo/src/movil/fde/YoFdeMovil.svelte:2`: dejar de importar `$lib/modulos/ajustes/{AvisoCorreo,Correo}.svelte` moviendo ambos componentes a `ui/cuenta/` (Paso 1).

### 2.4 Resolución de ciclos e inversiones internas detectadas en `src/lib/`

| Ciclo / Inversión actual | Causa exacta | Resolución |
| --- | --- | --- |
| `estado ↔ shell` | `estado/navegacion.svelte.ts:1-2` importa `$lib/shell/navegacionModelo` y `$lib/shell/preferenciasNavegacion.svelte`. | Mover `navegacionModelo.ts` y `preferenciasNavegacion.svelte.ts` al bloque de estado (`nucleo/estado/`). |
| `estado ↔ servicios` | `servicios/supabaseEscritorio.ts:1` y `servicios/escucha.ts:1` importan `esConsultor, AVISO_CONSULTOR` de `$lib/estado/authEscritorio.svelte`. | Extraer `esConsultor` y `AVISO_CONSULTOR` a `nucleo/contratos/auth.ts`; `authEscritorio.svelte.ts` re-exporta desde allí. |
| `estado → modulos` | `estado/fiber.svelte.ts:4-5,90` importa tipos de `modulos/lienzo/{orquestacion,trazaModelo}`; `estado/tareasModelo.ts:4-5` importa `modulos/persistente/{auditoriaModelo,corridaDetenida}`. | Extraer esos tipos/reglas puras a `nucleo/contratos/{traza,persistente}.ts`. |
| `servicios → modulos` | `servicios/objetivos.ts` importa `persistente/{contrato,modelo}` y `permisos/servicio`; `servicios/vistaFases.ts:3` importa `permisos/servicio`; `servicios/avisosSistema.ts:2` y `avisosRemotos.ts:3` importan `persistente/faseModelo`; `servicios/capturaFase.ts:2` importa `design/service`. | Mover contratos/modelos puros de `persistente` a `nucleo/contratos/persistente/`, `permisos/servicio.ts` → `nucleo/servicios/permisos.ts`, e inyectar o mover la función pura de captura de `design/service.ts` usada por `capturaFase.ts` a `nucleo/servicios/capturaDiseno.ts`. |
| `ui ↔ shell` | `ui/BarraLateral.svelte` importa `shell/navegacionModelo`, `shell/MenuTarea.svelte` y `$lib/estado`; `ui/ProgresoProyecto.svelte:2` importa `numeroCR` de `shell/navegacionModelo`; `ui/Actualizacion.svelte` importa `servicios/actualizacion`. | Mover `BarraLateral.svelte`, `AcordeonLateral.svelte`, `barraLateralModelo.ts`, `ProgresoProyecto.svelte` y `Actualizacion.svelte` a `shell/` (y `numeroCR` a `nucleo/util/formato.ts` o `nucleo/estado/navegacionModelo.ts`). |
| `ui → modulos` | `ui/PreferenciasUiNuevo.svelte:5` (`ajustes/FilaAjuste`); `ui/pagina/metricasHerramientasModelo.ts:1-5` (`cerebro`, `inspector`, `notas`); `ui/hazBordeModelo.ts:1-2` (`persistente/contrato`); `ui/EtiquetaAgenteTraza.svelte:2` (`persistente/trazaAgente`); `ui/trazaTiempo.ts:1` (`persistente/trazaModelo`); `ui/orbe/orbeModelo.ts:1` (`asistente/modelo`). | Mover `FilaAjuste.svelte` a `ui/`; mover tipos compartidos a `nucleo/contratos/`; mover `metricasHerramientasModelo.ts` a `shell/` (o parametrizarlo con tipos en `nucleo/contratos/metricas.ts`). |
| `shell/layout/persistente → escucha` | `shell/Recorrido.svelte:4`, `layout/NuevaTarea.svelte:23` y 4 modales de `persistente/` importan `modulos/escucha/focoDialogo.ts`. | Mover `focoDialogo.ts` → `ui/focoDialogo.ts` (utilidad genérica de accesibilidad para diálogos). |
| `shell ↔ modulos/terminal` y `modulos → shell` | `shell/{Principal,Paleta,accionesSeccion}` importan `modulos/terminal/*`, mientras `terminal/{TerminalPanel,servicio}` importan `shell/accionesSeccion`; `ajustes/RegistroAgentes` importa `shell/IconoEstado`; `asistente/coordinador` y `tablero` importan `shell/accionesSeccion`; `internet/Navegador` importa `shell/{estadoInternet,direccionInternet}`. | Mover `IconoEstado.svelte` → `ui/IconoEstado.svelte`; mover `estadoInternet.svelte.ts`, `direccionInternet.ts` y el bus/estado de `accionesSeccion` + `terminal/estado.svelte.ts` a `nucleo/estado/`. |
| `modulos/* → layout` | `apps/HerramientasApps`, `chat/VistaChat`, `asistente/Asistente` (lazy) importan `layout/NuevaTarea.svelte`. | Exponer la apertura de nueva tarea como acción de estado (`nucleo/estado/accionesNavegacion.ts`) montada una sola vez en `shell/Principal.svelte`, o mantener `NuevaTarea.svelte` en `shell/` solo tras esa inversión. |
| Ciclos entre dominios (`persistente ↔ proyecto/cerebro/lienzo`, `hoy ↔ proyecto`) | `persistente` importa `proyecto`, `cerebro/Veredicto` y `lienzo/orquestacion` mientras esos dominios importan `persistente`; `hoy` importa `proyecto/{movimientoProyecto,tareaInterior}` mientras `proyecto` importa `hoy/hoyModelo`. | Extraer modelos puros compartidos (`hoyModelo` → `nucleo/contratos/avanceProyecto.ts`, `movimientoProyecto`/`tareaInterior` → `nucleo/estado/movimientoProyecto.ts` o `ui/movimiento/`, contratos de `persistente` → `nucleo/contratos/persistente/`) e inyectar `Veredicto` por snippet/slot donde haga falta. |

---

## 3. Lista de movimientos (archivo por archivo, en pasos independientes)

Cada paso está diseñado para **compilar, pasar `bun test` y pasar `svelte-check` de forma independiente**, usando alias duales durante la transición para que nunca exista una rama rota.

### Paso 0 — Romper el ciclo `src/lib ↔ src/movil` (sin mover carpetas)

**Objetivo:** Llevar el número de ciclos `lib ↔ movil` de **1 a 0** y limpiar el import del barrel `$lib/estado` en móvil.

| Ruta actual | Ruta nueva | Imports que cambian |
| --- | --- | --- |
| `src/movil/datos/tipos.ts` | `src/lib/servicios/supabaseTipos.ts` | Actualizar los 6 imports en `src/lib/`: `estado/trabajos.svelte.ts:7`, `servicios/supabaseRepositorio.ts:4-14`, `servicios/supabaseEscritorio.ts:17`, `servicios/fiberLanzamiento.ts:4`, `util/estadosTrabajo.ts:3`, `modulos/trabajos/DetalleTrabajo.svelte:30` → `$lib/servicios/supabaseTipos`. Actualizar en `src/movil/**` (`datos/servicio.ts`, `estado/sesion.svelte.ts`, `estado/empresario.svelte.ts`, `estado/fde.svelte.ts`, `estado/resumen.ts`, `servicios/alertas.ts`, `componentes/BannerAvisoReal.svelte`, `empresario/*.svelte`, `fde/*.svelte`, `vistas/*.svelte`) cualquier `./tipos` o `../datos/tipos` → `$lib/servicios/supabaseTipos`. |
| *(edición menor)* `src/movil/AppMovil.svelte` | *(sin mover)* | Línea 4: `from '$lib/estado'` → `from '$lib/estado/tema.svelte'`. |

---

### Paso 1 — Desacoplar utilidades mal ubicadas y romper ciclos internos dentro de `src/lib/`

**Objetivo:** Dejar limpias las fronteras internas antes de renombrar carpetas, eliminando `ui ↔ shell`, `ui → modulos`, `estado ↔ servicios`, `estado ↔ shell`, `servicios → modulos`, `movil → modulos` y `shell ↔ terminal`.

| Ruta actual | Ruta nueva | Imports que cambian |
| --- | --- | --- |
| `src/lib/modulos/escucha/focoDialogo.ts` | `src/lib/ui/focoDialogo.ts` | `shell/Recorrido.svelte`, `layout/NuevaTarea.svelte`, `modulos/escucha/*.svelte`, `modulos/persistente/{ModalDivision,ModalEventos,CrearObjetivo,DetalleObjetivo}.svelte` → `$lib/ui/focoDialogo`. |
| `src/lib/modulos/ajustes/FilaAjuste.svelte` | `src/lib/ui/FilaAjuste.svelte` | `ui/PreferenciasUiNuevo.svelte` y `modulos/ajustes/*.svelte` → `$lib/ui/FilaAjuste.svelte`. |
| `src/lib/modulos/ajustes/AvisoCorreo.svelte` | `src/lib/ui/cuenta/AvisoCorreo.svelte` | `src/App.svelte:10`, `src/movil/componentes/CuentaCorreoMovil.svelte:6`, `modulos/ajustes/Ajustes.svelte` → `$lib/ui/cuenta/AvisoCorreo.svelte`. |
| `src/lib/modulos/ajustes/Correo.svelte` | `src/lib/ui/cuenta/Correo.svelte` | `src/movil/empresario/YoEmpresario.svelte:2`, `src/movil/fde/YoFdeMovil.svelte:2`, `modulos/ajustes/Ajustes.svelte` → `$lib/ui/cuenta/Correo.svelte`. |
| `src/lib/shell/IconoEstado.svelte` | `src/lib/ui/IconoEstado.svelte` | `shell/*.svelte`, `modulos/ajustes/RegistroAgentes.svelte` → `$lib/ui/IconoEstado.svelte`. |
| `src/lib/ui/BarraLateral.svelte` | `src/lib/shell/BarraLateral.svelte` | `shell/Principal.svelte:22` → `./BarraLateral.svelte`; imports internos ajustados a `./AcordeonLateral.svelte`, `./ProgresoProyecto.svelte`, `./barraLateralModelo`, `./MenuTarea.svelte`. |
| `src/lib/ui/AcordeonLateral.svelte` | `src/lib/shell/AcordeonLateral.svelte` | `shell/BarraLateral.svelte` → `./AcordeonLateral.svelte`. |
| `src/lib/ui/barraLateralModelo.ts` | `src/lib/shell/barraLateralModelo.ts` | `shell/BarraLateral.svelte` → `./barraLateralModelo`. |
| `src/lib/ui/ProgresoProyecto.svelte` | `src/lib/shell/ProgresoProyecto.svelte` | `shell/BarraLateral.svelte`, `modulos/hoy/Hoy.svelte` (si aplica, o mantener primitiva pura en `ui/` pasando `numeroCR` por `util/`) → ruta correspondiente. |
| `src/lib/ui/Actualizacion.svelte` | `src/lib/shell/Actualizacion.svelte` | `src/App.svelte:17` → `$lib/shell/Actualizacion.svelte`. |
| `src/lib/shell/navegacionModelo.ts` | `src/lib/estado/navegacionModelo.ts` | `estado/navegacion.svelte.ts:1`, `shell/{Principal,Paleta,cargadoresSecciones,BarraLateral,ProgresoProyecto,preferenciasNavegacion.svelte}` → `$lib/estado/navegacionModelo`. |
| `src/lib/shell/preferenciasNavegacion.svelte.ts` | `src/lib/estado/preferenciasNavegacion.svelte.ts` | `estado/navegacion.svelte.ts:2`, `shell/Principal.svelte:14` → `$lib/estado/preferenciasNavegacion.svelte`. |
| `src/lib/shell/estadoInternet.svelte.ts` | `src/lib/estado/estadoInternet.svelte.ts` | `shell/Paleta.svelte`, `modulos/internet/Navegador.svelte` → `$lib/estado/estadoInternet.svelte`. |
| `src/lib/shell/direccionInternet.ts` | `src/lib/estado/direccionInternet.ts` | `modulos/internet/Navegador.svelte` → `$lib/estado/direccionInternet`. |
| `src/lib/modulos/terminal/estado.svelte.ts` | `src/lib/estado/terminales.svelte.ts` | `shell/{Principal,accionesSeccion}`, `modulos/terminal/*` → `$lib/estado/terminales.svelte`. |
| `src/lib/shell/accionesSeccion.ts` | `src/lib/estado/accionesSeccion.ts` | `shell/{Principal,Paleta}`, `modulos/terminal/{TerminalPanel,servicio}`, `modulos/tablero/Tablero.svelte`, `modulos/asistente/coordinador/SeguimientoCoordinador.svelte` → `$lib/estado/accionesSeccion`. |
| `src/lib/modulos/permisos/servicio.ts` | `src/lib/servicios/permisos.ts` | `servicios/{objetivos,vistaFases}`, `modulos/permisos/*`, `modulos/persistente/*`, `modulos/ajustes/*` → `$lib/servicios/permisos`. |
| `src/lib/modulos/permisos/modelo.ts` | `src/lib/servicios/permisosModelo.ts` | `servicios/permisos.ts`, `modulos/permisos/*` → `$lib/servicios/permisosModelo`. |
| *(nuevo archivo puro)* | `src/lib/contratos/auth.ts` | Extraer `esConsultor` y `AVISO_CONSULTOR` de `estado/authEscritorio.svelte.ts`; importar desde aquí en `servicios/supabaseEscritorio.ts:1`, `servicios/escucha.ts:1` y re-exportar en `estado/authEscritorio.svelte.ts`. |
| *(nuevo archivo puro)* | `src/lib/contratos/traza.ts` | Extraer tipos puros de `modulos/lienzo/{orquestacion,trazaModelo}` y `modulos/persistente/{trazaAgente,trazaModelo}` usados por `estado/fiber.svelte.ts`, `ui/EtiquetaAgenteTraza.svelte` y `ui/trazaTiempo.ts`. |
| *(nuevo archivo puro)* | `src/lib/contratos/persistente.ts` | Mover o extraer tipos/contratos puros de `modulos/persistente/{contrato,auditoriaModelo,corridaDetenida,faseModelo}` usados por `estado/tareasModelo.ts`, `servicios/{objetivos,avisosSistema,avisosRemotos}` y `ui/hazBordeModelo.ts`. |
| *(nuevo archivo puro)* | `src/lib/contratos/asistente.ts` | Extraer `type Estado` de `modulos/asistente/modelo.ts` para que `ui/orbe/orbeModelo.ts` deje de importar `modulos/asistente`. |
| `src/lib/ui/pagina/metricasHerramientasModelo.ts` | `src/lib/shell/metricasHerramientasModelo.ts` *(o usar tipos en `contratos/metricas.ts`)* | Rompe la dependencia directa `ui/pagina → modulos/{cerebro,inspector,notas}`. Actualizar consumidores en `modulos/{cerebro,inspector,notas,escucha}`. |
| *(extracción puntual)* `src/lib/modulos/design/service.ts` | `src/lib/servicios/capturaDiseno.ts` | Mover las funciones de captura usadas por `servicios/capturaFase.ts:2` fuera de `modulos/design/` y re-exportarlas en `modulos/design/service.ts`. |

---

### Paso 2 — Configurar nuevos alias en paralelo (sin romper `$lib`)

**Objetivo:** Habilitar `$nucleo`, `$ui`, `$shell` y `$modulos` manteniendo `$lib` activo durante los Pasos 3 a 9.

| Archivo a editar | Cambio exacto |
| --- | --- |
| `prototipo/vite.config.ts` | En `resolve.alias`: mantener `$lib` y agregar `$nucleo: ./src/nucleo`, `$ui: ./src/ui`, `$shell: ./src/shell`, `$modulos: ./src/modulos` con `fileURLToPath(new URL(..., import.meta.url))`. |
| `prototipo/vite.movil.config.ts` | En `resolve.alias`: mantener `$lib` y agregar solo `$nucleo: ruta('./src/nucleo')` y `$ui: ruta('./src/ui')` *(no exponer `$shell` ni `$modulos` en móvil para reforzar la frontera en build)*. |
| `prototipo/tsconfig.json` | En `compilerOptions.paths`: mantener `$lib` / `$lib/*` y agregar `$nucleo`, `$nucleo/*`, `$ui`, `$ui/*`, `$shell`, `$shell/*`, `$modulos`, `$modulos/*`. |

---

### Paso 3 — Promover `util`, `contratos`, `tipos`, `supabase` y `servicios` a `src/nucleo/`

**Objetivo:** Sacar toda la capa de datos, contratos y servicios (48+ archivos, ~4 918 líneas brutas) fuera de `src/lib/`.

| Ruta actual | Ruta nueva | Imports que cambian |
| --- | --- | --- |
| `src/lib/supabase.ts` | `src/nucleo/supabase.ts` | Todo `$lib/supabase` → `$nucleo/supabase` (`App.svelte`, `estado/*`, `servicios/*`, `movil/*`, `modulos/*`). |
| `src/lib/tipos.ts` | `src/nucleo/tipos.ts` | Todo `$lib/tipos` → `$nucleo/tipos`. |
| `src/lib/contratos/*` *(creados en Paso 1: `auth.ts`, `traza.ts`, `persistente.ts`, `asistente.ts`)* | `src/nucleo/contratos/*` | Todo `$lib/contratos/*` → `$nucleo/contratos/*`. |
| `src/lib/util/urlSupabase.ts` | `src/nucleo/util/urlSupabase.ts` | Todo `$lib/util/urlSupabase` → `$nucleo/util/urlSupabase`. |
| `src/lib/util/codigoQr.ts` | `src/nucleo/util/codigoQr.ts` | Todo `$lib/util/codigoQr` → `$nucleo/util/codigoQr` (incl. `movil/`). |
| `src/lib/util/conPlazo.ts` | `src/nucleo/util/conPlazo.ts` | Todo `$lib/util/conPlazo` → `$nucleo/util/conPlazo`. |
| `src/lib/util/tauri.ts` | `src/nucleo/util/tauri.ts` | Todo `$lib/util/tauri` → `$nucleo/util/tauri`. |
| `src/lib/util/sondeo.ts` | `src/nucleo/util/sondeo.ts` | Todo `$lib/util/sondeo` → `$nucleo/util/sondeo`. |
| `src/lib/util/sondeo.svelte.ts` | `src/nucleo/util/sondeo.svelte.ts` | Todo `$lib/util/sondeo.svelte` → `$nucleo/util/sondeo.svelte`. |
| `src/lib/util/tituloSolicitud.ts` | `src/nucleo/util/tituloSolicitud.ts` | Todo `$lib/util/tituloSolicitud` → `$nucleo/util/tituloSolicitud` (incl. `movil/`). |
| `src/lib/util/estadosTrabajo.ts` | `src/nucleo/util/estadosTrabajo.ts` | Todo `$lib/util/estadosTrabajo` → `$nucleo/util/estadosTrabajo` (incl. `movil/`). |
| `src/lib/util/rolesAgentes.ts` | `src/nucleo/util/rolesAgentes.ts` | Todo `$lib/util/rolesAgentes` → `$nucleo/util/rolesAgentes`. |
| `src/lib/util/tituloCorto.ts` | `src/nucleo/util/tituloCorto.ts` | Todo `$lib/util/tituloCorto` → `$nucleo/util/tituloCorto` (incl. `movil/`). |
| `src/lib/util/ondas.ts` | `src/nucleo/util/ondas.ts` | Todo `$lib/util/ondas` → `$nucleo/util/ondas`. |
| `src/lib/util/cuentas.ts` | `src/nucleo/util/cuentas.ts` | Todo `$lib/util/cuentas` → `$nucleo/util/cuentas`. |
| `src/lib/util/qr.ts` | `src/nucleo/util/qr.ts` | Todo `$lib/util/qr` → `$nucleo/util/qr`. |
| `src/lib/servicios/index.ts` | `src/nucleo/servicios/index.ts` | Todo `$lib/servicios` → `$nucleo/servicios`. |
| `src/lib/servicios/tipos.ts` | `src/nucleo/servicios/tipos.ts` | Todo `$lib/servicios/tipos` → `$nucleo/servicios/tipos`. |
| `src/lib/servicios/supabaseTipos.ts` *(del Paso 0)* | `src/nucleo/servicios/supabaseTipos.ts` | Todo `$lib/servicios/supabaseTipos` → `$nucleo/servicios/supabaseTipos` (incl. `movil/`). |
| `src/lib/servicios/supabaseRepositorio.ts` | `src/nucleo/servicios/supabaseRepositorio.ts` | Todo `$lib/servicios/supabaseRepositorio` → `$nucleo/servicios/supabaseRepositorio` (incl. `movil/`). |
| `src/lib/servicios/supabaseEscritorio.ts` | `src/nucleo/servicios/supabaseEscritorio.ts` | Todo `$lib/servicios/supabaseEscritorio` → `$nucleo/servicios/supabaseEscritorio`. |
| `src/lib/servicios/tauri/index.ts` | `src/nucleo/servicios/tauri/index.ts` | Todo `$lib/servicios/tauri` → `$nucleo/servicios/tauri`. |
| `src/lib/servicios/tauri/mapeo.ts` | `src/nucleo/servicios/tauri/mapeo.ts` | Relativo `./mapeo` en `tauri/index.ts` intacto. |
| `src/lib/servicios/githubEscritorio.ts` | `src/nucleo/servicios/githubEscritorio.ts` | Todo `$lib/servicios/githubEscritorio` → `$nucleo/servicios/githubEscritorio`. |
| `src/lib/servicios/enlaceProyecto.ts` | `src/nucleo/servicios/enlaceProyecto.ts` | Todo `$lib/servicios/enlaceProyecto` → `$nucleo/servicios/enlaceProyecto`. |
| `src/lib/servicios/objetivos.ts` | `src/nucleo/servicios/objetivos.ts` | Todo `$lib/servicios/objetivos` → `$nucleo/servicios/objetivos` (incl. `import()` dinámico en `automatizaciones/estado.ts:18`). |
| `src/lib/servicios/chatQuimera.ts` | `src/nucleo/servicios/chatQuimera.ts` | Todo `$lib/servicios/chatQuimera` → `$nucleo/servicios/chatQuimera`. |
| `src/lib/servicios/vigilanteAvisos.ts` | `src/nucleo/servicios/vigilanteAvisos.ts` | `App.svelte:19` y demás → `$nucleo/servicios/vigilanteAvisos`. |
| `src/lib/servicios/avisosSistema.ts` | `src/nucleo/servicios/avisosSistema.ts` | Todo `$lib/servicios/avisosSistema` → `$nucleo/servicios/avisosSistema`. |
| `src/lib/servicios/avisosRemotos.ts` | `src/nucleo/servicios/avisosRemotos.ts` | `App.svelte:20` y demás → `$nucleo/servicios/avisosRemotos`. |
| `src/lib/servicios/vistaFases.ts` | `src/nucleo/servicios/vistaFases.ts` | Todo `$lib/servicios/vistaFases` → `$nucleo/servicios/vistaFases`. |
| `src/lib/servicios/vistaCambios.ts` | `src/nucleo/servicios/vistaCambios.ts` | Todo `$lib/servicios/vistaCambios` → `$nucleo/servicios/vistaCambios`. |
| `src/lib/servicios/actualizacion.ts` | `src/nucleo/servicios/actualizacion.ts` | Todo `$lib/servicios/actualizacion` → `$nucleo/servicios/actualizacion`. |
| `src/lib/servicios/cuentasCodex.ts` | `src/nucleo/servicios/cuentasCodex.ts` | Todo `$lib/servicios/cuentasCodex` → `$nucleo/servicios/cuentasCodex`. |
| `src/lib/servicios/registroAgentes.ts` | `src/nucleo/servicios/registroAgentes.ts` | Todo `$lib/servicios/registroAgentes` → `$nucleo/servicios/registroAgentes`. |
| `src/lib/servicios/escuchaComun.ts` | `src/nucleo/servicios/escuchaComun.ts` | Todo `$lib/servicios/escuchaComun` → `$nucleo/servicios/escuchaComun`. |
| `src/lib/servicios/consumo.ts` | `src/nucleo/servicios/consumo.ts` | Todo `$lib/servicios/consumo` → `$nucleo/servicios/consumo`. |
| `src/lib/servicios/atribucionConsumoModelo.ts` | `src/nucleo/servicios/atribucionConsumoModelo.ts` | Todo `$lib/servicios/atribucionConsumoModelo` → `$nucleo/servicios/atribucionConsumoModelo`. |
| `src/lib/servicios/preparacion.ts` | `src/nucleo/servicios/preparacion.ts` | Todo `$lib/servicios/preparacion` → `$nucleo/servicios/preparacion`. |
| `src/lib/servicios/capturaFase.ts` | `src/nucleo/servicios/capturaFase.ts` | Todo `$lib/servicios/capturaFase` → `$nucleo/servicios/capturaFase`. |
| `src/lib/servicios/capturaDiseno.ts` *(del Paso 1)* | `src/nucleo/servicios/capturaDiseno.ts` | `capturaFase.ts` y `modulos/design/service.ts` → `$nucleo/servicios/capturaDiseno`. |
| `src/lib/servicios/entregaPr.ts` | `src/nucleo/servicios/entregaPr.ts` | Todo `$lib/servicios/entregaPr` → `$nucleo/servicios/entregaPr`. |
| `src/lib/servicios/secretos.ts` | `src/nucleo/servicios/secretos.ts` | Todo `$lib/servicios/secretos` → `$nucleo/servicios/secretos`. |
| `src/lib/servicios/apps.ts` | `src/nucleo/servicios/apps.ts` | Todo `$lib/servicios/apps` → `$nucleo/servicios/apps`. |
| `src/lib/servicios/cerebro.ts` | `src/nucleo/servicios/cerebro.ts` | Todo `$lib/servicios/cerebro` → `$nucleo/servicios/cerebro`. |
| `src/lib/servicios/escucha.ts` | `src/nucleo/servicios/escucha.ts` | Todo `$lib/servicios/escucha` → `$nucleo/servicios/escucha`. |
| `src/lib/servicios/escuchaPublico.ts` | `src/nucleo/servicios/escuchaPublico.ts` | Todo `$lib/servicios/escuchaPublico` → `$nucleo/servicios/escuchaPublico`. |
| `src/lib/servicios/fiberLanzamiento.ts` | `src/nucleo/servicios/fiberLanzamiento.ts` | Todo `$lib/servicios/fiberLanzamiento` → `$nucleo/servicios/fiberLanzamiento`. |
| `src/lib/servicios/plantillas.ts` | `src/nucleo/servicios/plantillas.ts` | Todo `$lib/servicios/plantillas` → `$nucleo/servicios/plantillas`. |
| `src/lib/servicios/mensajesCola.ts` | `src/nucleo/servicios/mensajesCola.ts` | Todo `$lib/servicios/mensajesCola` → `$nucleo/servicios/mensajesCola`. |
| `src/lib/servicios/permisos.ts` *(del Paso 1)* | `src/nucleo/servicios/permisos.ts` | Todo `$lib/servicios/permisos` → `$nucleo/servicios/permisos`. |
| `src/lib/servicios/permisosModelo.ts` *(del Paso 1)* | `src/nucleo/servicios/permisosModelo.ts` | Todo `$lib/servicios/permisosModelo` → `$nucleo/servicios/permisosModelo`. |

---

### Paso 4 — Promover `estado` a `src/nucleo/estado/`

**Objetivo:** Completar `src/nucleo/` trasladando los 20 archivos originales de `estado/` más los 6 archivos de estado de navegación/terminales reubicados en el Paso 1 (~2 330 líneas brutas).

| Ruta actual | Ruta nueva | Imports que cambian |
| --- | --- | --- |
| `src/lib/estado/index.ts` | `src/nucleo/estado/index.ts` | Todo `$lib/estado` → `$nucleo/estado` (incl. `import('$lib/estado')` en `automatizaciones/estado.ts:17`). |
| `src/lib/estado/accesibilidad.ts` | `src/nucleo/estado/accesibilidad.ts` | `$lib/estado/accesibilidad` → `$nucleo/estado/accesibilidad`. |
| `src/lib/estado/accesibilidad.svelte.ts` | `src/nucleo/estado/accesibilidad.svelte.ts` | `$lib/estado/accesibilidad.svelte` → `$nucleo/estado/accesibilidad.svelte` (incl. `App.svelte`, `movil/`, `ui/`). |
| `src/lib/estado/authEscritorio.svelte.ts` | `src/nucleo/estado/authEscritorio.svelte.ts` | `$lib/estado/authEscritorio.svelte` → `$nucleo/estado/authEscritorio.svelte` (incl. `movil/`). |
| `src/lib/estado/avisos.svelte.ts` | `src/nucleo/estado/avisos.svelte.ts` | `$lib/estado/avisos.svelte` → `$nucleo/estado/avisos.svelte`. |
| `src/lib/estado/chats.svelte.ts` | `src/nucleo/estado/chats.svelte.ts` | `$lib/estado/chats.svelte` → `$nucleo/estado/chats.svelte`. |
| `src/lib/estado/conexion.svelte.ts` | `src/nucleo/estado/conexion.svelte.ts` | `$lib/estado/conexion.svelte` → `$nucleo/estado/conexion.svelte` (incl. `movil/`). |
| `src/lib/estado/correo.ts` | `src/nucleo/estado/correo.ts` | `$lib/estado/correo` → `$nucleo/estado/correo` (incl. `App.svelte`, `movil/`). |
| `src/lib/estado/dispositivos.svelte.ts` | `src/nucleo/estado/dispositivos.svelte.ts` | `$lib/estado/dispositivos.svelte` → `$nucleo/estado/dispositivos.svelte`. |
| `src/lib/estado/fiber.svelte.ts` | `src/nucleo/estado/fiber.svelte.ts` | `$lib/estado/fiber.svelte` → `$nucleo/estado/fiber.svelte`. |
| `src/lib/estado/gitProyecto.svelte.ts` | `src/nucleo/estado/gitProyecto.svelte.ts` | `$lib/estado/gitProyecto.svelte` → `$nucleo/estado/gitProyecto.svelte`. |
| `src/lib/estado/navegacion.svelte.ts` | `src/nucleo/estado/navegacion.svelte.ts` | `$lib/estado/navegacion.svelte` → `$nucleo/estado/navegacion.svelte`. |
| `src/lib/estado/objetivosListaModelo.ts` | `src/nucleo/estado/objetivosListaModelo.ts` | `$lib/estado/objetivosListaModelo` → `$nucleo/estado/objetivosListaModelo`. |
| `src/lib/estado/proyectos.svelte.ts` | `src/nucleo/estado/proyectos.svelte.ts` | `$lib/estado/proyectos.svelte` → `$nucleo/estado/proyectos.svelte`. |
| `src/lib/estado/reuniones.svelte.ts` | `src/nucleo/estado/reuniones.svelte.ts` | `$lib/estado/reuniones.svelte` → `$nucleo/estado/reuniones.svelte`. |
| `src/lib/estado/servidor.ts` | `src/nucleo/estado/servidor.ts` | `$lib/estado/servidor` → `$nucleo/estado/servidor`. |
| `src/lib/estado/tareas.svelte.ts` | `src/nucleo/estado/tareas.svelte.ts` | `$lib/estado/tareas.svelte` → `$nucleo/estado/tareas.svelte`. |
| `src/lib/estado/tareasModelo.ts` | `src/nucleo/estado/tareasModelo.ts` | `$lib/estado/tareasModelo` → `$nucleo/estado/tareasModelo`. |
| `src/lib/estado/tema.svelte.ts` | `src/nucleo/estado/tema.svelte.ts` | `$lib/estado/tema.svelte` → `$nucleo/estado/tema.svelte` (incl. `movil/AppMovil.svelte`). |
| `src/lib/estado/trabajos.svelte.ts` | `src/nucleo/estado/trabajos.svelte.ts` | `$lib/estado/trabajos.svelte` → `$nucleo/estado/trabajos.svelte`. |
| `src/lib/estado/navegacionModelo.ts` *(del Paso 1)* | `src/nucleo/estado/navegacionModelo.ts` | `$lib/estado/navegacionModelo` → `$nucleo/estado/navegacionModelo`. |
| `src/lib/estado/preferenciasNavegacion.svelte.ts` *(del Paso 1)* | `src/nucleo/estado/preferenciasNavegacion.svelte.ts` | `$lib/estado/preferenciasNavegacion.svelte` → `$nucleo/estado/preferenciasNavegacion.svelte`. |
| `src/lib/estado/estadoInternet.svelte.ts` *(del Paso 1)* | `src/nucleo/estado/estadoInternet.svelte.ts` | `$lib/estado/estadoInternet.svelte` → `$nucleo/estado/estadoInternet.svelte`. |
| `src/lib/estado/direccionInternet.ts` *(del Paso 1)* | `src/nucleo/estado/direccionInternet.ts` | `$lib/estado/direccionInternet` → `$nucleo/estado/direccionInternet`. |
| `src/lib/estado/terminales.svelte.ts` *(del Paso 1)* | `src/nucleo/estado/terminales.svelte.ts` | `$lib/estado/terminales.svelte` → `$nucleo/estado/terminales.svelte`. |
| `src/lib/estado/accionesSeccion.ts` *(del Paso 1)* | `src/nucleo/estado/accionesSeccion.ts` | `$lib/estado/accionesSeccion` → `$nucleo/estado/accionesSeccion`. |

---

### Paso 5 — Promover `ui`, `iconos.ts` y `assets` a `src/ui/`

**Objetivo:** Mover el sistema de diseño puro (~75 archivos de código + 4 activos PNG) a `src/ui/` con alias `$ui`.

| Ruta actual | Ruta nueva | Imports / rutas que cambian |
| --- | --- | --- |
| `src/lib/iconos.ts` | `src/ui/iconos.ts` | Todo `$lib/iconos` → `$ui/iconos` (incl. `movil/` y `ui/Icono.svelte`). |
| `src/lib/assets/quimera-logo-oscuro.png` | `src/ui/assets/quimera-logo-oscuro.png` | `ui/Logo.svelte:2` → `$ui/assets/quimera-logo-oscuro.png`; **`scripts/iconos-quimera.ts:18`** → `./src/ui/assets/quimera-logo-oscuro.png`. |
| `src/lib/assets/quimera-logo-claro.png` | `src/ui/assets/quimera-logo-claro.png` | `ui/Logo.svelte:3` → `$ui/assets/quimera-logo-claro.png`; **`scripts/iconos-quimera.ts:22,36`** → `./src/ui/assets/quimera-logo-claro.png`. |
| `src/lib/assets/quimera-panda.png` | `src/ui/assets/quimera-panda.png` | **`scripts/iconos-quimera.ts:38`** → `src/ui/assets/quimera-panda.png`. |
| `src/lib/assets/quimera-panda-recortado.png` | `src/ui/assets/quimera-panda-recortado.png` | `ui/DiagramaAgentes.svelte:4` → `$ui/assets/quimera-panda-recortado.png`. *(Otros archivos no referenciados en `src/lib/assets/`: mover junto con la carpeta).* |
| `src/lib/ui/Icono.svelte`, `Logo.svelte`, `NombreMarca.svelte`, `Ondas.svelte`, `Portal.svelte`, `BarraPestanas.svelte`, `BarraHerramientas.svelte`, `BarraAcciones.svelte`, `PestanasSeccion.svelte`, `CargaEscritorio.svelte`, `Confirmacion.svelte`, `EstadoVacio.svelte`, `GrupoFilas.svelte`, `listaEscritorio.ts`, `listaEscritorioModelo.ts`, `panelEscritorio.css`, `paginaPanel.css`, `transicion.ts`, `PreferenciasUiNuevo.svelte`, `estiloNuevo.svelte.ts`, `BarraUso.svelte`, `IconoIa.svelte`, `HazBorde.svelte`, `hazBordeModelo.ts`, `PortadaApp.svelte`, `EtiquetaAgenteTraza.svelte`, `trazaTiempo.ts`, `ArchivosCambiados.svelte`, `DiffPrompt.svelte`, `DiagramaAgentes.svelte`, `diagramaAgentesModelo.ts`, `AnilloPuntuacion.svelte`, `Grabador.svelte` (33 archivos) | `src/ui/<mismo-archivo>` | Todo `$lib/ui/<archivo>` → `$ui/<archivo>` (incl. `import('$lib/ui/DiagramaAgentes.svelte')` en `trabajos/LoginFdeEscritorio.svelte:13`, y `movil/` para `Icono`, `Logo`, `NombreMarca`, `Ondas`). |
| `src/lib/ui/focoDialogo.ts`, `FilaAjuste.svelte`, `IconoEstado.svelte`, `cuenta/AvisoCorreo.svelte`, `cuenta/Correo.svelte` *(del Paso 1, 5 archivos)* | `src/ui/<mismo-subcamino>` | Todo `$lib/ui/...` → `$ui/...` (incl. `App.svelte` y `movil/`). |
| `src/lib/ui/movimiento/{index,cuadro,curvas,motor,linea,flip,svelte,segmentado,detalles,momento,cifra,acordeon,movimientoModelo,medidorCuadros,medidorCuadrosModelo,lienzoVisible}.ts` (16 archivos) | `src/ui/movimiento/<mismo-archivo>` | Todo `$lib/ui/movimiento` y `$lib/ui/movimiento/*` → `$ui/movimiento` y `$ui/movimiento/*` (incl. `App.svelte:5`). |
| `src/lib/ui/pagina/{PaginaHerramienta,Tarjeta,TarjetaMetrica,ComoFunciona,TarjetaEstado}.svelte` (5 archivos) | `src/ui/pagina/<mismo-archivo>` | Todo `$lib/ui/pagina/*` → `$ui/pagina/*`. |
| `src/lib/ui/botones/{EtiquetaRodante,BotonNuevo}.svelte` (2 archivos) | `src/ui/botones/<mismo-archivo>` | Todo `$lib/ui/botones/*` → `$ui/botones/*`. |
| `src/lib/ui/notificaciones/{CentroNotificaciones.svelte,estado.svelte.ts,modelo.ts}` (3 archivos) | `src/ui/notificaciones/<mismo-archivo>` | Todo `$lib/ui/notificaciones/*` → `$ui/notificaciones/*`. |
| `src/lib/ui/voz/{servicioVoz.ts,dictadoModelo.ts,ControlDictado.svelte,DictadoMonticulo.svelte,captura.ts,capturaProcesador.js}` (6 archivos) | `src/ui/voz/<mismo-archivo>` | Todo `$lib/ui/voz/*` → `$ui/voz/*`. Verificar que `./capturaProcesador.js?url&no-inline` en `captura.ts:1` siga co-ubicado en `src/ui/voz/`. |
| `src/lib/ui/orbe/{Orbe.svelte,orbeModelo.ts,motor/engine.es.js,motor/types.d.ts,motor/index-B8WsUNf5.js}` (5 archivos) | `src/ui/orbe/<mismo-subcamino>` | Todo `$lib/ui/orbe/*` → `$ui/orbe/*`. Mantener `motor/engine.es.js` y `motor/index-B8WsUNf5.js` juntos sin modificar el bundle. |

---

### Paso 6 — Promover `shell` y `layout` a `src/shell/`

**Objetivo:** Unificar el armazón de escritorio y los modales globales (~25 archivos, ~2 500 líneas brutas) en `src/shell/` con alias `$shell`.

| Ruta actual | Ruta nueva | Imports que cambian |
| --- | --- | --- |
| `src/lib/shell/Principal.svelte`, `Paleta.svelte`, `Recorrido.svelte`, `estadoRecorrido.svelte.ts`, `cargadoresSecciones.ts`, `SuperficieSeccion.svelte`, `SeccionDiferida.svelte`, `bitacora.svelte.ts`, `actividadModelo.ts`, `Concentracion.svelte`, `concentracionModelo.ts`, `concentracionPaginaModelo.ts`, `Actividad.svelte`, `MenuTarea.svelte`, `TarjetaAprobacion.svelte` (15 archivos) | `src/shell/<mismo-archivo>` | `App.svelte:13-16` → `$shell/{Principal,Paleta,Recorrido,estadoRecorrido.svelte}`. Imports relativos dentro de `shell/` intactos (incl. `./Concentracion.svelte` y `./Actividad.svelte` en `cargadoresSecciones.ts`). |
| `src/lib/shell/BarraLateral.svelte`, `AcordeonLateral.svelte`, `barraLateralModelo.ts`, `ProgresoProyecto.svelte`, `Actualizacion.svelte`, `metricasHerramientasModelo.ts` *(del Paso 1, 6 archivos)* | `src/shell/<mismo-archivo>` | `App.svelte:17` → `$shell/Actualizacion.svelte`; resto de `$lib/shell/*` → `$shell/*`. |
| `src/lib/layout/NuevaTarea.svelte` | `src/shell/NuevaTarea.svelte` | `shell/Principal.svelte:17` → `./NuevaTarea.svelte`. Si aún existiera algún consumidor directo en módulos (`apps`, `chat`, `asistente` lazy), sustituirlo por la acción en `$nucleo/estado/accionesSeccion` o temporalmente `$shell/NuevaTarea.svelte` (sin dejar ciclo `shell ↔ modulo`). |
| `src/lib/layout/ModalCrearProyecto.svelte` | `src/shell/ModalCrearProyecto.svelte` | `shell/Principal.svelte:21` → `./ModalCrearProyecto.svelte`. Eliminar carpeta vacía `src/lib/layout/`. |

---

### Paso 7 — Migrar `modulos/*` (Oleada A: dominios aislados y de bajo choque con el rediseño)

**Objetivo:** Mover 11 dominios autocontenidos (**131 archivos**, **19 950 líneas brutas**) a `src/modulos/`. Son las vistas más independientes del rediseño visual central.

| Dominio y archivos (ruta actual `src/lib/modulos/...`) | Ruta nueva (`src/modulos/...`) | Imports que cambian |
| --- | --- | --- |
| **`skills/` (49 arch., 10 007 ln):** `Skills.svelte`, `biblioteca.css`, `CabeceraBiblioteca.svelte`, `InstaladosBiblioteca.svelte`, `ModalActivarReforzado.svelte`, `ModalAprobacionInstalacion.svelte`, `ModalAprobacionReforzada.svelte`, `SkillsLocalesBiblioteca.svelte`, `ReforzadosBiblioteca.svelte`, `catalogoServicio.ts`, `instalacionModelo.ts`, `instalacionServicio.ts`, `proyectoRespuesta.ts`, `reforzadoModelo.ts`, `reforzadoServicio.ts`, `EstadoPapeleraBiblioteca.svelte`, `papeleraBiblioteca.svelte.ts`, `seguridadBibliotecaModelo.ts`, `PortadaBiblioteca.svelte`, `CatalogoBiblioteca.svelte`, `RankingsBiblioteca.svelte`, `EmpresasBiblioteca.svelte`, `ExploradorGithub.svelte`, `catalogoModelo.ts`, `AvisoCopiaBiblioteca.svelte`, `MenuBiblioteca.svelte`, `InspectorBiblioteca.svelte`, `DetalleInstalado.svelte`, `UsoAgentesBiblioteca.svelte`, `ResumenAnalisisReforzado.svelte`, `DetalleReforzado.svelte`, `DetalleElemento.svelte`, `FilaRanking.svelte`, `BannerFuenteRankings.svelte`, `DetalleEmpresa.svelte`, `TarjetaEmpresa.svelte`, `TarjetaCatalogo.svelte`, `MostrarBloqueadas.svelte`, `skillsLocalesModelo.ts`, `usoAgentesModelo.ts`, `rankingsModelo.ts`, `rankingsServicio.ts`, `rankingsUi.ts`, `gruposModelo.ts`, `catalogoPaginaModelo.ts`, `modelo.ts`, `servicio.ts`, `AccionInstalacionDetalle.svelte`, `AccionReforzadaDetalle.svelte` | `src/modulos/skills/<mismo-archivo>` | `modulos/registro.ts:18` → `$modulos/skills/Skills.svelte`. Todos los internos son relativos (`./*`) y los 4 `import()` dinámicos de `Skills.svelte` siguen intactos. |
| **`design/` (24 arch., 3 964 ln):** `DesignMode.svelte`, `CaptureView.svelte`, `service.ts`, `design-mode.css`, `InspectorDiseno.svelte`, `BrowserHub.svelte`, `previewOwner.ts`, `previewVisibility.svelte.ts`, `exportPreview.ts`, `eventosAgente.ts`, `DynamicPreview.svelte`, `ScreenshotEditor.svelte`, `LandingNotice.svelte`, `landing.ts`, `DrawingLayer.svelte`, `transport.ts`, `VisualStyles.svelte`, `CaptureGallery.svelte`, `HistoryPanel.svelte`, `BrowserStart.svelte`, `browserPrivacy.ts`, `inputQueue.ts`, `previewGeometry.ts`, `visualStyles.ts` | `src/modulos/design/<mismo-archivo>` | Consumidores en `proyecto/` y `persistente/` → `$modulos/design/*`. |
| **`escucha/` (9 arch. restantes tras sacar `focoDialogo`, 1 748 ln):** `Escucha.svelte`, `escucha.css`, `DetalleReporte.svelte`, `ModalAuditoria.svelte`, `FiltrosReportes.svelte`, `BandejaReportes.svelte`, `filtrarReportes.ts`, `ModalNuevoReporte.svelte`, `ModalSeguimiento.svelte` | `src/modulos/escucha/<mismo-archivo>` | `shell/cargadoresSecciones.ts:30` → `$modulos/escucha/Escucha.svelte`. |
| **`escucha-publico/` (4 arch., 1 482 ln):** `EscuchaPublico.svelte`, `ConsultaSeguimiento.svelte`, `presentacion.ts`, `escucha-publico.css` | `src/modulos/escucha-publico/<mismo-archivo>` | `src/App.svelte:127` (lazy) → `$modulos/escucha-publico/EscuchaPublico.svelte`. |
| **`integraciones/` (7 arch., 357 ln):** `IntegracionesPanel.svelte`, `trello/TrelloPanel.svelte`, `gmail/GmailPanel.svelte`, `spotify/SpotifyPanel.svelte`, `comun/servicio.ts`, `comun/tipos.ts`, `oauth-pkce/index.ts` | `src/modulos/integraciones/<mismo-subcamino>` | Consumidor en `ajustes/` → `$modulos/integraciones/IntegracionesPanel.svelte`. |
| **`notas/` (6 arch., 460 ln):** `Notas.svelte`, `coleccionNotasModelo.ts`, `servicio.ts`, `notasVersiones.ts`, `modelo.ts`, `VersionesLocales.svelte` | `src/modulos/notas/<mismo-archivo>` | `modulos/registro.ts:17` → `$modulos/notas/Notas.svelte`. |
| **`cuotas/` (7 arch., 293 ln):** `PanelCuotas.svelte`, `CuotaCuenta.svelte`, `estado.ts`, `modelo.ts`, `cuotasVistaModelo.ts`, `servicio.ts`, `usoLocalModelo.ts` | `src/modulos/cuotas/<mismo-archivo>` | `modulos/registro.ts:19` y consumidores en `cerebro/`, `asistente/coordinador/`, `persistente/` → `$modulos/cuotas/*`. |
| **`apps/` (4 arch., 322 ln):** `Panel.svelte`, `appsVistaModelo.ts`, `preview.svelte.ts`, `HerramientasApps.svelte` | `src/modulos/apps/<mismo-archivo>` | `modulos/registro.ts:13` e `internet/Navegador.svelte` → `$modulos/apps/*`. |
| **`internet/` (5 arch., 403 ln):** `Navegador.svelte`, `servicio.ts`, `Pestanas.svelte`, `ciclo.ts`, `geometria.ts` | `src/modulos/internet/<mismo-archivo>` | `shell/cargadoresSecciones.ts:18` y `design/` (`Pestanas.svelte`) → `$modulos/internet/*`. |
| **`inspector/` (5 arch., 402 ln):** `PanelInspector.svelte`, `Inspector.svelte`, `servicio.ts`, `Carpeta.svelte`, `estadoGit.ts` | `src/modulos/inspector/<mismo-archivo>` | `modulos/registro.ts:16` y `proyecto/` → `$modulos/inspector/*`. |
| **`permisos/` (3 arch. restantes tras Paso 1, 96 ln):** `AjustePermisos.svelte`, `SelectorPermisos.svelte`, `PermisosTarea.svelte` | `src/modulos/permisos/<mismo-archivo>` | Consumidores en `ajustes/` y `persistente/` → `$modulos/permisos/*`. |

---

### Paso 8 — Migrar `modulos/*` (Oleada B: dominios operativos y conversacionales)

**Objetivo:** Mover 10 dominios (**77 archivos**, **8 640 líneas brutas**) a `src/modulos/`.

| Dominio y archivos (ruta actual `src/lib/modulos/...`) | Ruta nueva (`src/modulos/...`) | Imports que cambian |
| --- | --- | --- |
| **`cerebro/` (19 arch., 1 292 ln):** `Panel.svelte`, `Veredicto.svelte`, `modelo.ts`, `preguntas.ts`, `cerebro.css`, `ColeccionesCerebro.svelte`, `Cupos.svelte`, `SeleccionVeredicto.svelte`, `servicio.ts`, `veredicto.ts`, `casosVerificados.ts`, `cerebroVistaModelo.ts`, `cupos.ts`, `gasto.ts`, `Gasto.svelte`, `herramientasModelo.ts`, `directorio.ts`, `impacto.ts`, `seguridad.ts` | `src/modulos/cerebro/<mismo-archivo>` | `modulos/registro.ts:12`, `quimera/`, `persistente/` → `$modulos/cerebro/*`. Los 3 `import()` internos de `Panel.svelte` siguen relativos. |
| **`quimera/` (3 arch., 359 ln):** `Biblioteca.svelte`, `busqueda.ts`, `bibliotecaModelo.ts` | `src/modulos/quimera/<mismo-archivo>` | `shell/cargadoresSecciones.ts:52` → `$modulos/quimera/Biblioteca.svelte`. |
| **`reuniones/` (2 arch., 256 ln):** `Reuniones.svelte`, `reunionesModelo.ts` | `src/modulos/reuniones/<mismo-archivo>` | `shell/cargadoresSecciones.ts:26` → `$modulos/reuniones/Reuniones.svelte`. |
| **`propuesta/` (1 arch., 70 ln):** `Propuesta.svelte` | `src/modulos/propuesta/Propuesta.svelte` | `reuniones/Reuniones.svelte` → `$modulos/propuesta/Propuesta.svelte`. |
| **`transcripciones/` (2 arch., 49 ln):** `Conversacion.svelte`, `contradicciones.ts` | `src/modulos/transcripciones/<mismo-archivo>` | `reuniones/Reuniones.svelte` → `$modulos/transcripciones/*`. |
| **`trabajos/` (16 arch., 2 735 ln):** `Trabajos.svelte`, `LoginFdeEscritorio.svelte`, `trabajosPaginaModelo.ts`, `trabajos.css`, `BandejaAvisos.svelte`, `BannerAviso.svelte`, `DetalleTrabajo.svelte`, `HojaNuevoTrabajo.svelte`, `InicioFde.svelte`, `PerfilFde.svelte`, `PrivacidadFde.svelte`, `TableroTrabajos.svelte`, `VincularQr.svelte`, `CajaInstruccion.svelte`, `SelectorPlantilla.svelte`, `trabajosVistaModelo.ts` | `src/modulos/trabajos/<mismo-archivo>` | `src/App.svelte:12` → `$modulos/trabajos/LoginFdeEscritorio.svelte`; `shell/cargadoresSecciones.ts:35` → `$modulos/trabajos/Trabajos.svelte`. |
| **`automatizaciones/` (8 arch., 587 ln):** `Automatizaciones.svelte`, `AvisoAutomatizaciones.svelte`, `automatizacionesPaginaModelo.ts`, `automatizacionesVistaModelo.ts`, `estado.ts`, `modelo.ts`, `servicio.ts`, `trabajos.ts` | `src/modulos/automatizaciones/<mismo-archivo>` | `src/App.svelte:162` (lazy) → `$modulos/automatizaciones/AvisoAutomatizaciones.svelte`; `modulos/registro.ts:14` → `$modulos/automatizaciones/Automatizaciones.svelte`. |
| **`terminal/` (6 arch. restantes tras Paso 1, 506 ln):** `TerminalPanel.svelte`, `modelo.ts`, `servicio.ts`, `terminalVistaModelo.ts`, `TerminalSesion.svelte`, `sesion.ts` | `src/modulos/terminal/<mismo-archivo>` | `modulos/registro.ts:15`, `ajustes/`, `proyecto/`, `persistente/`, `inspector/` → `$modulos/terminal/*`. El `import('./TerminalSesion.svelte')` en `TerminalPanel.svelte:37` sigue relativo. |
| **`asistente/` (13 arch., 1 304 ln):** `BotQuimera.svelte`, `borradorBot.svelte.ts`, `Asistente.svelte`, `modelo.ts`, `conversarPaginaModelo.ts`, `conversacionModelo.ts`, `TextoRespuesta.svelte`, `orbe.ts`, `coordinador/Coordinador.svelte`, `coordinador/servicio.ts`, `coordinador/modelo.ts`, `coordinador/SeguimientoCoordinador.svelte`, `coordinador/coordinadorVistaModelo.ts` | `src/modulos/asistente/<mismo-subcamino>` | `shell/cargadoresSecciones.ts:10`, `shell/Paleta.svelte:22`, `modulos/registro.ts:32` → `$modulos/asistente/*`. |
| **`chat/` (8 arch., 1 292 ln):** `ChatTarea.svelte`, `cargaVista.ts`, `VistaChat.svelte`, `ContextoChat.svelte`, `ListaMensajes.svelte`, `CompositorChat.svelte`, `TarjetaPlan.svelte`, `MensajesEnCola.svelte` | `src/modulos/chat/<mismo-archivo>` | `proyecto/` → `$modulos/chat/*`. El `import('./VistaChat.svelte')` en `cargaVista.ts:3` sigue relativo. |

---

### Paso 9 — Migrar `modulos/*` (Oleada C: dominios centrales de alto contacto con el rediseño + `registro.ts`)

**Objetivo:** Mover los últimos 6 dominios y `registro.ts` (**89 archivos**, **12 060 líneas brutas**) a `src/modulos/`, vaciando `src/lib/modulos/`.

| Dominio y archivos (ruta actual `src/lib/modulos/...`) | Ruta nueva (`src/modulos/...`) | Imports que cambian |
| --- | --- | --- |
| **`persistente/` (46 arch., 7 446 ln):** `contrato.ts`, `modelo.ts`, `auditoriaModelo.ts`, `corridaDetenida.ts`, `corridaDetenidaServicio.ts`, `faseModelo.ts`, `accionesFaseModelo.ts`, `alcance.ts`, `detectarRoles.ts`, `rolesDisponiblesModelo.ts`, `trazaAgente.ts`, `cuentaEstado.ts`, `planFasesModelo.ts`, `cuentasFaseModelo.ts`, `crearModelo.ts`, `horarioPresentacion.ts`, `presentacionFaseModelo.ts`, `resumenFases.ts`, `SelectorRoles.svelte`, `SelectorCuentaAgente.svelte`, `SelectorCuentaFase.svelte`, `PastillaAreaFase.svelte`, `FasesPrevistas.svelte`, `ReauditarFase.svelte`, `CuentasCodex.svelte`, `TrabajoPersistente.svelte`, `CorridaDetenida.svelte`, `EvidenciaPortadaFase.svelte`, `EvidenciaVisibleFase.svelte`, `ListaObjetivos.svelte`, `FiltrosObjetivos.svelte`, `CrearObjetivo.svelte`, `DetalleObjetivo.svelte`, `FasesResumen.svelte`, `ModalDivision.svelte`, `ModalEventos.svelte`, `DiagnosticoProveedores.svelte`, `MemoriaSemantica.svelte`, `TarjetaSecretos.svelte`, `ActividadEnVivo.svelte`, `AccionesFase.svelte`, `trazaModelo.ts`, `trazaFase.ts`, `actividadModelo.ts`, `trazaEventos.ts`, `trazaResumen.ts` | `src/modulos/persistente/<mismo-archivo>` | Consumidores en `proyecto/`, `hoy/`, `lienzo/`, `chat/`, `trabajos/`, `asistente/`, `automatizaciones/`, `ajustes/`, `cerebro/`, `shell/` → `$modulos/persistente/*`. |
| **`proyecto/` (19 arch., 1 941 ln):** `Proyecto.svelte`, `Lista.svelte`, `listaPaginaModelo.ts`, `movimientoProyecto.ts`, `tareaInterior.ts`, `MenuProyecto.svelte`, `menuProyecto.ts`, `AvisoHuellaTarea.svelte`, `huellaModelo.ts`, `TableroProyecto.svelte`, `tableroModelo.ts`, `ActividadFila.svelte`, `PreparacionProyecto.svelte`, `DiffTarea.svelte`, `diffModelo.ts`, `diffServicio.ts`, `diff.worker.ts`, `ArchivoDiff.svelte`, `EntregaPR.svelte` | `src/modulos/proyecto/<mismo-archivo>` | `shell/Principal.svelte:20,171,186` (incl. 2 `import()` lazy), `shell/TarjetaAprobacion.svelte`, `hoy/`, `lienzo/`, `persistente/` → `$modulos/proyecto/*`. Mantener `diff.worker.ts` junto a `diffServicio.ts` para preservar `new URL('./diff.worker.ts', import.meta.url)`. |
| **`hoy/` (3 arch., 535 ln):** `Hoy.svelte`, `hoyModelo.ts`, `agentesActivos.svelte.ts` | `src/modulos/hoy/<mismo-archivo>` | `shell/Principal.svelte:23-25`, `proyecto/`, `lienzo/` → `$modulos/hoy/*`. |
| **`lienzo/` (5 arch., 715 ln):** `Lienzo.svelte`, `lienzoModelo.ts`, `orquestacion.ts`, `trazaModelo.ts`, `TrazaAgente.svelte` | `src/modulos/lienzo/<mismo-archivo>` | `shell/Principal.svelte:26`, `trabajos/`, `persistente/` → `$modulos/lienzo/*`. |
| **`tablero/` (4 arch., 343 ln):** `ResumenTablero.svelte`, `resumenTableroModelo.ts`, `Tablero.svelte`, `tableroModelo.ts` | `src/modulos/tablero/<mismo-archivo>` | `shell/cargadoresSecciones.ts:14` → `$modulos/tablero/ResumenTablero.svelte`. |
| **`ajustes/` (11 arch. restantes tras Paso 1, 1 051 ln):** `Ajustes.svelte`, `ApiKeys.svelte`, `RegistroAgentes.svelte`, `AgentePersonalizado.svelte`, `ajustesVistaModelo.ts`, `Accesibilidad.svelte`, `Voz.svelte`, `PanelConsumo.svelte`, `CostosApi.svelte`, `costosApiModelo.ts`, `consumoVistaModelo.ts` | `src/modulos/ajustes/<mismo-archivo>` | `shell/cargadoresSecciones.ts:22,48` → `$modulos/ajustes/{Ajustes,PanelConsumo}.svelte`. |
| **`registro.ts` (1 arch., 33 ln):** `src/lib/modulos/registro.ts` | `src/modulos/registro.ts` | `shell/cargadoresSecciones.ts:2` y `asistente/` → `$modulos/registro`. Actualizar las 9 rutas internas del registro a `./...` (siguen relativas al estar ya todos los dominios en `src/modulos/`). |

---

### Paso 10 — Retirar `src/lib/` y el alias obsoleto `$lib`

**Objetivo:** Confirmar cero referencias a `$lib` en todo el repositorio (incluidas pruebas `*.test.ts` y `scripts/`), eliminar cualquier archivo residual o huérfano que quedara en `src/lib/` (evaluar cada uno antes de borrar) y retirar `$lib` de la configuración.

| Archivo / carpeta | Acción exacta |
| --- | --- |
| `prototipo/src/lib/` | Verificar con búsqueda global que no quedan archivos ni imports a `$lib` (incl. `*.test.ts` y `scripts/`). Eliminar carpeta vacía `src/lib/`. |
| `prototipo/vite.config.ts` | Quitar `$lib` de `resolve.alias` (quedan `$nucleo`, `$ui`, `$shell`, `$modulos`). |
| `prototipo/vite.movil.config.ts` | Quitar `$lib` de `resolve.alias` (quedan solo `$nucleo` y `$ui`). |
| `prototipo/tsconfig.json` | Quitar `$lib` y `$lib/*` de `compilerOptions.paths`. |

---

## 4. Orden y riesgos

### 4.1 Orden recomendado para chocar lo menos posible con el rediseño

El rediseño de interfaz en curso concentra sus cambios en `src/lib/ui/**`, `src/lib/shell/**`, `src/lib/layout/**` y las vistas principales (`hoy`, `lienzo`, `proyecto`, `ajustes`). Por eso conviene dividir la ejecución en **dos ventanas**:

1. **Si hace falta avanzar antes del commit final del rediseño (opcional, riesgo muy bajo):**
   - **Paso 0** (rompe `lib ↔ movil`): toca solo 1 archivo de tipos y 7 imports de una línea; cero impacto en markup o CSS.
   - **Paso 2** (alias en paralelo): solo agrega rutas en `vite.config.ts`, `vite.movil.config.ts` y `tsconfig.json`.
   - **Paso 3** (`util` + `servicios` → `src/nucleo/`) y **Paso 4** (`estado` → `src/nucleo/estado/`): capas lógicas sin `.svelte`.
2. **Solo después de que el rediseño tenga commit en la rama base (obligatorio para evitar conflictos masivos de merge):**
   - **Paso 1** (desacoplamiento de componentes `ui`/`shell`/`ajustes` y extracción de contratos).
   - **Paso 5** (`src/ui/`) y **Paso 6** (`src/shell/`).
   - **Paso 7** (Oleada A: módulos aislados), **Paso 8** (Oleada B: módulos operativos) y **Paso 9** (Oleada C: `persistente`, `proyecto`, `hoy`, `lienzo`, `tablero`, `ajustes`, `registro.ts`).
   - **Paso 10** (retiro de `src/lib/` y del alias `$lib`).

> **Regla operativa:** Usar siempre `git mv` (sin mezclar ediciones cosméticas en el mismo commit que el traslado) para que Git detecte renombres al 100 % y reduzca conflictos en caso de rebase.

### 4.2 Riesgos técnicos y mitigaciones

| Riesgo | Dónde ocurre exactamente | Mitigación |
| --- | --- | --- |
| **Desincronización de alias** | Hay **3 archivos** de configuración independientes: `vite.config.ts`, `vite.movil.config.ts` y `tsconfig.json` (usado también por `svelte-check` y `bun test`). | Actualizar los 3 juntos en el Paso 2; mantener `$lib` vivo hasta el Paso 10. En `vite.movil.config.ts` no exponer `$shell` ni `$modulos` para que cualquier fuga falle en compilación. |
| **Romper cargas diferidas (`import()`) y penalizar arranque** | Hay 12 sitios críticos de carga diferida: `App.svelte` (líneas 127, 162), `Principal.svelte` (171, 186), `cargadoresSecciones.ts` (10, 14, 18, 22, 26, 30, 35, 40, 44, 48, 52), `registro.ts` (12–19, 32), `Asistente.svelte` (496), `automatizaciones/estado.ts` (16–18), `cerebro/Panel.svelte` (72, 87, 95), `chat/cargaVista.ts` (3), `skills/Skills.svelte` (327, 335, 341, 382), `terminal/TerminalPanel.svelte` (37), `terminal/servicio.ts` (11), `trabajos/LoginFdeEscritorio.svelte` (13). | Nunca convertir ningún `import()` en `import` estático. Tras cada paso comparar el tamaño del chunk principal en `dist/assets/` y `dist-movil/assets/`. |
| **Pruebas `bun:test` rotas por rutas relativas** | Los archivos `*.test.ts` (sin contar en este relevamiento) pueden usar `../` o `$lib/...`, o hacer `mock.module('$lib/...')` con cadenas literales que TypeScript no valida. | Antes de cada paso buscar con ripgrep todas las ocurrencias de la ruta vieja en `*.test.ts` (incluidos strings dentro de `mock.module`) y correr `bun test` tras cada movimiento. |
| **Web Worker y AudioWorklet** | `modulos/proyecto/diffServicio.ts` usa `new Worker(new URL('./diff.worker.ts', import.meta.url), { type: 'module' })`; `ui/voz/captura.ts:1` usa `import procesador from './capturaProcesador.js?url&no-inline'`. | Mantener cada worker/worklet en la misma carpeta que su cargador y verificar en `dist/` que Vite sigue emitiendo ambos archivos sin inlinear el AudioWorklet. |
| **Scripts y activos fuera de `src/`** | `scripts/iconos-quimera.ts` (líneas 18, 22, 36, 38) hardcodea `./src/lib/assets/quimera-*.png`. | Actualizar `scripts/iconos-quimera.ts` en el mismo Paso 5 en que se mueve `src/lib/assets/` a `src/ui/assets/`. |
| **Bundle interno del Orbe cerca del tope de líneas** | `src/lib/ui/orbe/motor/index-B8WsUNf5.js` tiene **873 líneas** (límite del repo: **950**, verificado por `scripts/lineas.ts`). | Mover `orbe/motor/` íntegro sin reformatearlo ni añadir código. |
| **Fuga de código de escritorio al bundle móvil** | `src/movil/AppMovil.svelte:4` importaba el barrel `$lib/estado`, y `CuentaCorreoMovil`/`YoEmpresario`/`YoFdeMovil` importaban `modulos/ajustes`. | Corregir en Pasos 0 y 1 y verificar que `bun run build:movil` no crezca ni falle al restringir `vite.movil.config.ts` a `$nucleo` + `$ui`. |
| **No tocar `src/app.css`** | Los estilos globales y tokens viven en `prototipo/src/app.css`. | Ningún paso requiere editar `app.css`; los CSS modulares (`escucha.css`, `biblioteca.css`, `design-mode.css`, `trabajos.css`, `cerebro.css`, `panelEscritorio.css`, `paginaPanel.css`) se mueven junto a sus componentes manteniendo imports relativos. |

---

## 5. Cómo verificar cada paso

Todos los comandos se ejecutan dentro de `prototipo/`:

### 5.1 Puerta obligatoria al cerrar cada paso (Pasos 0 al 10)

1. **Pruebas unitarias:**
   ```bash
   bun test
   ```
   Debe pasar al 100 % sin pruebas omitidas ni errores de resolución de módulos o `mock.module`.
2. **Límite de líneas por archivo (≤ 950) y chequeo de tipos Svelte/TS:**
   ```bash
   bun run check
   ```
   *(Ejecuta `bun scripts/lineas.ts && bunx --bun svelte-check --tsconfig ./tsconfig.json`.)*
   Debe terminar con **0 errores** de `svelte-check` y **0 archivos** sobre 950 líneas.
3. **Compilación de escritorio y móvil (verifica alias, workers, worklets y chunks diferidos):**
   ```bash
   bun run build
   bun run build:movil
   ```
   Registrar el tamaño del chunk de entrada en `dist/assets/` y `dist-movil/assets/` antes del Paso 0 y confirmar en cada paso que **no aumenta** (nada nuevo entra en el arranque).
4. **Verificación de frontera sin referencias huérfanas:**
   - Al terminar el **Paso 0**: comprobar que `src/lib/` tiene **0** coincidencias de `movil/datos/tipos`.
   - Al terminar el **Paso 1**: comprobar que `src/movil/` tiene **0** coincidencias de `modulos/` y `0` imports al barrel `$lib/estado`.
   - Al terminar el **Paso 10**: comprobar **0** coincidencias de `$lib` y `src/lib` en `prototipo/src/` y `prototipo/scripts/`.
5. **Re-corrida de Archify:**
   Ejecutar Archify después del **Paso 0**, del **Paso 1**, del **Paso 6** y del **Paso 10** para confirmar la evolución real de las métricas.

### 5.2 Qué números deben bajar (metas medibles)

| Métrica | Línea base actual | Paso en que baja | Meta al terminar |
| --- | --- | --- | --- |
| **Ciclos de carpetas en Archify (`src/lib ↔ src/movil`)** | **1 ciclo** (6 imports en `lib` → `movil/datos/tipos.ts`) | **Paso 0** | **0 ciclos** |
| **Ciclos internos entre capas (`estado↔shell`, `estado↔servicios`, `ui↔shell`, `shell↔terminal`, etc.)** | **≥ 8 ciclos/inversiones entre capas** | **Paso 1** | **0 ciclos entre capas** |
| **Imports de `src/movil` hacia `modulos/*`** | **3 archivos** (`CuentaCorreoMovil`, `YoEmpresario`, `YoFdeMovil`) | **Paso 1** | **0** |
| **Imports de `src/movil` al barrel completo de estado** | **1** (`AppMovil.svelte:4`) | **Paso 0** | **0** |
| **Concentración en `prototipo/src/lib` (Archify)** | **82 %** (**19 511 / 23 886 líneas**, **252 archivos**; grafo leído: 464 arch. / 55 317 ln brutas) | **Pasos 3 → 10** (descenso progresivo por paso) | **0 %** (**0 archivos**, carpeta eliminada en Paso 10) |
| **Peso máximo de una carpeta raíz de `src/`** | **82 %** en `src/lib` | **Pasos 3 → 10** | Ninguna capa de infraestructura supera ~15 % (`nucleo` ~7 000 ln brutas, `ui` ~5 500, `shell` ~2 500, `movil` ~4 600); cada dominio en `src/modulos/*` queda medible por separado (máximo individual: `skills` con 10 007 ln brutas y `persistente` con 7 446 ln brutas) |
| **Archivos > 950 líneas (`bun run lineas`)** | **0** (máximo leído: `orbe/motor/index-B8WsUNf5.js` con 873 líneas) | Todos los pasos | **0** (sin regresiones) |
| **Peso del chunk inicial de arranque (`dist/` y `dist-movil/`)** | Medir antes del Paso 0 *(sin contar aquí)* | Todos los pasos | **≤ línea base** (0 kB nuevos en arranque; leve baja esperada en `dist-movil/` tras Paso 0) |

> **Nota para fase posterior (fuera de este plan):** Una vez eliminada `src/lib/`, los dos dominios más grandes bajo `src/modulos/` serán `skills/` (49 archivos, 10 007 líneas brutas) y `persistente/` (46 archivos, 7 446 líneas brutas). Si la siguiente corrida de Archify sugiere subdividirlos, ya podrán tratarse de forma aislada sin tocar el resto de la aplicación.
