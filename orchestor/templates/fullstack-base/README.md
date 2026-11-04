# Plantilla Base Full-Stack para Castor / ORCHESTOR

Este repositorio contiene la plantilla base mínima full-stack que el **operador** utiliza como commit inicial para crear un proyecto desechable gestionado por Castor (ORCHESTOR).

## Versiones del Stack (Auditadas con 0 vulnerabilidades)

- **Backend:** Express `5.3.0` (pruebas con `node:test` nativo).
- **Frontend:** React `19.3.1`, React DOM `19.3.1`, React Router DOM `7.18.4`, Vite `8.3.5`, @vitejs/plugin-react `6.1.2`, Vitest `5.0.5`, JSDOM `30.1.3`, @testing-library/react `16.3.3`.
- **Base de datos:** node:sqlite (incluido en Node 22, sin dependencias).
- **Auditoría de seguridad:** 0 vulnerabilidades reportadas por `npm audit` en backend y frontend.

## Estructura del proyecto

```text
.
├── .gitignore
├── README.md
├── package.json                  # Scripts raíz para orquestar pruebas conjuntas
├── planner-policy.example.json   # Política del planificador para misiones por fases
├── backend/                      # Servicio API con Express 5 y pruebas nativas (node:test)
│   ├── package.json
│   ├── package-lock.json
│   ├── src/
│   │   ├── app.js
│   │   ├── db.js
│   │   ├── schema.sql
│   │   ├── server.js
│   │   └── services/
│   │       └── productos.js
│   └── tests/
│       ├── app.test.js
│       └── productos.test.js
└── frontend/                     # Aplicación SPA con React 19, Vite 8 y React Router 7
    ├── index.html
    ├── vite.config.js
    ├── package.json
    ├── package-lock.json
    ├── src/
    │   ├── main.jsx
    │   ├── App.jsx
    │   ├── services/
    │   │   └── api.js
    │   └── hooks/
    │       └── useFetch.js
    └── tests/
        └── App.test.jsx
```

## Sistema de Diseño (CSS)

La plantilla incluye un sistema de diseño propio acompañado de **Tailwind CSS** (`4.3.3`) conectado a los tokens de la plantilla. La apariencia sigue la composición de Tabler y la sobriedad de shadcn/ui: neutros fríos, acento índigo (`#4f46e5`), tarjetas con borde fino, tablas limpias e insignias con punto de estado, en modo claro y oscuro.

Los estilos residen en `frontend/src/styles/` (`tokens.css`, `base.css`, `components.css`, `theme.css` y `tailwind.css`, sin preflight) y se importan en `frontend/src/main.jsx`. Puedes ver todos los componentes en acción en la ruta `/estilo`.

### Tailwind

`frontend/src/styles/tailwind.css` importa únicamente `tailwindcss/theme.css` y `tailwindcss/utilities.css` (sin preflight, para respetar `base.css`) y expone los tokens de `tokens.css` y `theme.css` mediante `@theme reference inline`. Todas las utilidades de tokens apuntan a `var(--color-*)`, por lo que cambian en vivo con `data-paleta` en `<html>` y con el modo claro u oscuro sin recompilar:

- **Superficies y bordes:** `bg-fondo`, `bg-superficie`, `bg-superficie-2`, `bg-superficie-hover`, `bg-lateral`, `border-borde`, `border-borde-suave`, `border-borde-fuerte`.
- **Texto y acento:** `text-texto`, `text-texto-secundario`, `text-texto-atenuado`, `bg-acento`, `bg-acento-hover`, `bg-acento-suave`, `text-acento`, `text-acento-texto`, `text-sobre-acento`, `text-secundario`, `text-apoyo`.
- **Estados semánticos:** `text-exito`, `bg-exito`, `bg-exito-bg`, `border-exito-borde`, `text-aviso`, `bg-aviso`, `bg-aviso-bg`, `border-aviso-borde`, `text-error`, `bg-error`, `bg-error-bg`, `border-error-borde`, `text-info`, `bg-info`, `bg-info-bg`, `border-info-borde`.
- **Escalas del sistema:** radios (`rounded-sm`, `rounded-md`, `rounded-lg`, `rounded-full`), sombras (`shadow-sm`, `shadow-md`, `shadow-lg`), tipografía (`font-sans`, `font-mono`, `text-xs`…`text-3xl`, `font-normal`, `font-medium`, `font-semibold`) y espaciado (`p-1`…`p-16`, `gap-1`…`gap-16`).

- **Animaciones del tema (`@theme`):** `animate-efecto-pulso`, `animate-efecto-borde` (`-lento`, `-rapido`), `animate-efecto-entrada` (`-rapida`, `-lenta`), `animate-efecto-marquesina` (`-lenta`, `-rapida`), `animate-efecto-destello` (`-lento`, `-rapido`) y `animate-efecto-halo` (`-lento`, `-rapido`), combinables con `motion-reduce:animate-none`.

```jsx
<div className="rounded-lg border border-borde bg-superficie p-6 shadow-sm">
  <h3 className="text-lg font-semibold text-texto">Resumen operativo</h3>
  <p className="mt-1 text-sm text-texto-secundario">Los colores siguen a data-paleta y al modo.</p>
  <button type="button" className="mt-4 inline-flex items-center gap-2 rounded-sm bg-acento px-4 py-2 text-sm font-medium text-sobre-acento hover:bg-acento-hover">
    Confirmar
  </button>
</div>
```

### Estructura de la app y navegación

- La app se dibuja dentro de `Shell` (`frontend/src/components/app/Shell.jsx`): barra lateral fija en escritorio con la marca, los grupos de navegación y el cambio de tema, y menú desplegable en móvil.
- **Cada página nueva se registra en `frontend/src/app/navegacion.js`** con `{ to, etiqueta, icono }` dentro de un grupo, y su ruta en `App.jsx`. El nombre de la app (`APP.nombre`) y su descripción también van ahí. No escribas otra barra de navegación.
- `/estilo` y `/patrones/...` son referencias de la plantilla: no van en la barra lateral de la app.
- Íconos: `<Icono nombre="libro" />` (`frontend/src/components/icons/Icono.jsx`). Nombres disponibles: inicio, libro, usuarios, usuario, intercambio, grafico, paquete, lista, calendario, dinero, documento, carpeta, etiqueta, tienda, ajustes, paleta, plantilla, info, alerta, check, mas, buscar, menu, cerrar, sol, luna, flecha, bandeja. Úsalos en la navegación, en las métricas (`icono`) y junto al texto de botones; nunca emojis.

### Clases reutilizables principales

| Componente | Clases | Propósito |
|---|---|---|
| **Estructura** | `.contenedor`, `.tarjeta`, `.tarjeta-cabecera`, `.tarjeta-titulo`, `.tarjeta-cuerpo`, `.tarjeta-pie` | Layout principal y tarjetas de superficie |
| **Navegación** | `Shell` + `app/navegacion.js` (`.app-nav-enlace`, `.activo`) | Barra lateral con grupos, íconos y enlace activo |
| **Botones** | `.btn`, `.btn-primario`, `.btn-secundario`, `.btn-peligro`, `.btn-fantasma`, `.btn-icono`, `.btn-sm`, `.grupo-botones` | Acciones con estados hover, focus-visible y disabled |
| **Formularios** | `.formulario`, `.campo`, `.etiqueta`, `.input`, `.select`, `.textarea`, `.mensaje-error`, `.ayuda`, `.input-error` | Campos alineados, accesibles y con feedback de error |
| **Avisos** | `.aviso`, `.aviso-error`, `.aviso-exito`, `.aviso-aviso`, `.aviso-info` | Banners de estado o alertas devueltas por la API |
| **Tablas** | `.tabla-contenedor`, `.tabla`, `.num`, `.celda-ajustable` | Filas limpias en una línea (la tabla se desplaza si no cabe); dentro de `Seccion` ocupa todo el ancho de la tarjeta |
| **Insignias** | `.insignia`, `.insignia-exito`, `.insignia-aviso`, `.insignia-error`, `.insignia-info` | Etiquetas redondeadas para estados |
| **Estado vacío** | `.estado-vacio`, `.estado-vacio-icono`, `.estado-vacio-titulo`, `.estado-vacio-desc` | Vista cuando no hay datos ("No hay productos") |
| **Carga** | `.spinner`, `.cargando` | Indicador giratorio o texto con spinner integrado |
| **Maquetación** | `.rejilla`, `.rejilla-2`, `.rejilla-3`, `.separador` | Grid responsivo de 2 o 3 columnas y separador horizontal |

### Ejemplo: Formulario con tarjeta y validación

```html
<div class="tarjeta">
  <div class="tarjeta-cabecera">
    <h2 class="tarjeta-titulo">Alta de producto</h2>
  </div>
  <form class="formulario">
    <div class="campo">
      <label class="etiqueta" for="nombre">Nombre</label>
      <input id="nombre" class="input" type="text" placeholder="Ej. Agua mineral 1L" required />
    </div>

    <div class="campo">
      <label class="etiqueta" for="categoria">Categoría</label>
      <select id="categoria" class="select">
        <option value="1">Bebidas</option>
        <option value="2">Snacks</option>
      </select>
    </div>

    <div class="campo">
      <label class="etiqueta" for="precio">Precio (€)</label>
      <input id="precio" class="input" type="number" step="0.01" required />
      <!-- Para mostrar un error de validación: -->
      <!-- <span class="mensaje-error">El precio debe ser mayor que cero</span> -->
    </div>

    <div class="tarjeta-pie">
      <button type="button" class="btn btn-secundario">Cancelar</button>
      <button type="submit" class="btn btn-primario">Guardar</button>
    </div>
  </form>
</div>
```

### Ejemplo: Tabla de datos con números alineados y estados

```html
<div class="tabla-contenedor">
  <table class="tabla">
    <thead>
      <tr>
        <th>Producto</th>
        <th>Categoría</th>
        <th class="num">Precio</th>
        <th class="num">Stock</th>
        <th>Estado</th>
      </tr>
    </thead>
    <tbody>
      <tr>
        <td><strong>Agua mineral 1L</strong></td>
        <td>Bebidas</td>
        <td class="num">12,50 €</td>
        <td class="num">40</td>
        <td><span class="insignia insignia-exito">Disponible</span></td>
      </tr>
      <tr>
        <td><strong>Detergente</strong></td>
        <td>Limpieza</td>
        <td class="num">8,95 €</td>
        <td class="num">0</td>
        <td><span class="insignia insignia-error">Agotado</span></td>
      </tr>
    </tbody>
  </table>
</div>
```

## Utilidades del backend (`backend/src/lib/`)

Una app completa se arma con estas piezas; no escribas CRUD, validación ni manejo de errores a mano.

- **`crearRecurso(db, opciones)`** (`recurso.js`): crea el CRUD completo de una tabla. Listado con búsqueda (`?q=`), filtros exactos, orden (`?orden=&dir=`), paginación (`?pagina=&porPagina=`, respuesta `{ datos, total, pagina, porPagina, paginas }`), `?todos=1` para selectores, `GET /exportar.csv`, `GET/PUT/DELETE /:id` y `POST /`. Borrar un registro en uso responde 409.
- **`validar(datos, esquema)`** (`validar.js`): tipos `texto`, `entero`, `numero`, `id`, `booleano`, `fecha`, `correo` y `opcion`, con `requerido`, `min`, `max` y `etiqueta`. Si algo falla responde 400 con `{ error, campos: { campo: mensaje } }`.
- **`crearError(status, mensaje)`**, `manejadorErrores` y `rutaNoEncontrada` (`errores.js`): los errores de SQLite (UNIQUE, FOREIGN KEY, CHECK) se traducen a 409 o 400 con mensajes claros y nunca se exponen trazas.
- **`crearResumen(db, consultas)`**: conteos y sumas para el tablero de Inicio.
- **`aCsv(filas, columnas)`** y **`enviarCsv(res, nombreArchivo, filas, columnas)`** (`csv.js`): exportación a CSV con separador `;` y BOM UTF-8. Antepone `'` a los textos que empiezan con `= + - @`, tabulador o retorno de carro; los números no se tocan.

```js
app.use('/api/productos', crearRecurso(db, {
  tabla: 'productos', nombre: 'Producto',
  esquema: {
    nombre: { tipo: 'texto', requerido: true, max: 80, etiqueta: 'Nombre' },
    precio: { tipo: 'numero', requerido: true, min: 1, etiqueta: 'Precio' },
    categoria_id: { tipo: 'id', requerido: true, etiqueta: 'Categoría' },
  },
  seleccion: 'productos.*, categorias.nombre AS categoria',
  desde: 'productos JOIN categorias ON categorias.id = productos.categoria_id',
  buscarEn: ['productos.nombre', 'categorias.nombre'],
  ordenables: ['productos.nombre', 'productos.precio'],
  filtros: ['productos.categoria_id'],
  reglas: { alEliminar: (db, actual) => { /* crearError(409, '…') si no se permite */ } },
}));
```

Las pruebas siguen `backend/tests/recurso.test.js`: servidor en un socket Unix, nunca TCP.

## Utilidades de negocio (para los proyectos tipo Business Solutions)

| Necesidad | Backend (`backend/src/lib/`) | Frontend | Patrón |
|---|---|---|---|
| Usuarios, sesión y roles | `auth.js`: `prepararAuth`, `crearUsuario`, `rutasAuth` (`/login`, `/logout`, `/yo`), `requiereSesion`, `requiereRol`. Contraseñas con scrypt, token guardado solo como SHA-256, sesión de 8 h y bloqueo tras 5 intentos | `ProveedorSesion`, `useSesion`, `RutaProtegida`, `PaginaLogin` (`components/app/Sesion.jsx`); `APP.autenticacion = true` y `roles` en los enlaces de `app/navegacion.js` | `/patrones/login` |
| Estados con flujo | `estados.js`: `crearFlujo({ transiciones, roles })` y `rutasFlujo` (`POST /:id/estado`, `GET /:id/historial`, `GET /flujo`). Transición inválida → 409; rol sin permiso → 403 | `flujoApi(base)`, `Kanban` | `/patrones/flujo` |
| Historial / bitácora | `historial.js`: `prepararHistorial`, `registrarHistorial`, `leerHistorial` (solo agregar) | `Historial` | `/patrones/flujo` |
| Agenda sin traslapes | `agenda.js`: `sinTraslapes({ tabla, recurso })` como `reglas` de `crearRecurso`; tipo `fechahora` en `validar` | `Agenda` (día y semana, huecos libres), `huecosDelDia` | `/patrones/agenda` |
| Reportes por periodo | `reportes.js`: `crearReporte` (`?desde&hasta&periodo=dia|semana|mes`) | `GraficoArea`, `GraficoBarras`, `TablaRecurso` | `/patrones/tablero` |
| Alertas | `alertas.js`: `crearAlertas([{ tipo, sql, titulo, enlace }])` | `ListaPendientes` | `/patrones/flujo` |

Ejemplo con todo junto (mesa de ayuda):

```js
prepararAuth(db); prepararHistorial(db);
const flujo = crearFlujo({ tabla: 'tickets', nombre: 'Ticket',
  transiciones: { abierto: ['en_proceso'], en_proceso: ['resuelto', 'abierto'], resuelto: ['cerrado'], cerrado: [] },
  roles: { cerrado: ['admin'] } });
app.use('/api/auth', rutasAuth(db));
app.use('/api/tickets', requiereSesion(db), rutasFlujo(db, flujo), crearRecurso(db, { tabla: 'tickets', nombre: 'Ticket', esquema: {...} }));
app.use('/api/alertas', requiereSesion(db), crearAlertas(db, [{ tipo: 'sla', sql: "SELECT id, titulo FROM tickets WHERE estado = 'abierto' AND creado < datetime('now', '-1 day')", titulo: (t) => t.titulo, enlace: (t) => `/tickets?id=${t.id}` }]));
```

Las pruebas de referencia están en `backend/tests/negocio.test.js` y `frontend/tests/Negocio.test.jsx`.

## Despliegue y documentación

- **`Dockerfile`**: compila el frontend y lo sirve desde el backend en un solo contenedor (`FRONTEND_DIST`), con la base SQLite en el volumen `/datos` (`DB_PATH`). Render y Railway lo detectan solos.
- **`.env.example`**: variables `PORT`, `DB_PATH` y `FRONTEND_DIST`. Cada variable nueva de la app se agrega aquí.
- **`.github/workflows/ci.yml`**: pruebas del backend y del frontend, build y comprobación de que los diagramas estén al día en cada push.
- **`node scripts/diagramas.mjs`**: genera `docs/diagramas.md` con el diagrama entidad-relación (desde `schema.sql` y las tablas de autenticación e historial si se usan) y el de arquitectura, en Mermaid.
- **`docs/README-APP.md`**: estructura del README final de la app, con las secciones de la rúbrica. Las secciones de investigación las completa la persona; el motor no inventa entrevistas ni datos.

## Utilidades del frontend

- **`recursoApi('/api/productos')`** (`services/api.js`): `listar`, `todos`, `obtener`, `crear`, `actualizar`, `eliminar` y `urlCsv`. Los errores llegan como `ErrorApi` con `status` y `campos`.
- **`useRecurso(fuente, { nombre })`** (`hooks/useRecurso.js`): estado del listado (búsqueda con espera, filtros, orden y paginación) y acciones con avisos y recarga automática.
- **`TablaRecurso`**: la tabla conectada a `useRecurso`, con búsqueda, columnas ordenables, paginación, exportación a CSV y acciones por fila.
- **`useFormulario({ inicial, validar })`**: valores, errores por campo (propios y del servidor) y envío.
- **`useAvisos()`** y **`useConfirmar()`** (`components/app/Interaccion.jsx`): avisos emergentes y confirmación antes de borrar. **`Dialogo`**: ventana modal para editar sin salir del listado.
- **`crearFuenteMemoria`** (`lib/fuenteMemoria.js`): la misma interfaz que `recursoApi`, en memoria, para patrones y pruebas.

El patrón **`/patrones/crud`** («Gestión completa») une todo: métricas, alta, listado, filtro, orden, paginación, edición en diálogo, eliminación con confirmación y avisos.

## Patrones de página

La plantilla proporciona componentes reutilizables de distribución en `frontend/src/components/layout` para estructurar pantallas completas de manera uniforme. Estos patrones se inspiran en las soluciones de composición de Tabler y shadcn/ui (ambos con licencia MIT; consulta la atribución completa en [`design-references/README.md`](design-references/README.md)), implementados al 100% con nuestro sistema de diseño sin requerir dependencias externas como Bootstrap o Tailwind:

- **Listado con alta (`RejillaListaFormulario`):** Para vistas operativas de catálogo con métricas superiores (`Metricas`), formulario de creación en una columna y tabla de registros con estados (`EstadoDatos`, `CampoSelect`).
- **Detalle (`Pagina`, `Seccion`):** Cabecera con acciones principales, datos clave organizados en una rejilla de dos columnas (`.rejilla.rejilla-2`) e historial de movimientos en una tabla cronológica.
- **Panel ejecutivo (`Metricas`, `Seccion`):** Resumen de indicadores numéricos y dos secciones con tablas compactas para actividad reciente y alertas.
- **Tabla de datos completa (`TablaDatos`, `MenuAcciones`):** Para tablas con búsqueda en tiempo real, selector de filtros, truncado de texto en una línea con `title`, paginación y menú desplegable de acciones por fila.
- **Formulario en secciones (`FormularioSecciones`, `FormularioSeccion`):** Para configuración y formularios complejos con título y contexto explicativo a la izquierda y controles a la derecha en escritorio.
- **Disposición con barra lateral (`DisposicionLateral`):** Para aplicaciones con múltiples módulos o secciones, con menú vertical persistente en escritorio y colapsable en móvil.
- **Cabecera con migas de pan (`CabeceraPagina`):** Para navegación jerárquica con ruta de migas, título `h1`, descripción y acciones alineadas a la derecha.
- **Métricas con tendencia (`Metricas`):** Tarjetas de indicadores numéricos con ícono (`icono`) y variación (`tendencia.valor` y `tendencia.tipo: 'exito' | 'error' | 'neutro'`). Toda página de listado empieza con 2 a 4 métricas que resumen sus datos.
- **Tablero con gráficos (`/patrones/tablero`):** saludo según la hora (`saludoSegunHora`), gráfico de área con detalle al pasar el cursor (`GraficoArea`), panel de pendientes (`ListaPendientes`), control segmentado para cambiar serie o periodo (`Segmentado`), métricas teñidas con minigráfico y número animado (`Metricas` con `tono`, `serie`, `numero` y `formato`) y gráfico de barras con umbrales (`GraficoBarras`). Los gráficos son SVG propios en `frontend/src/components/graficos/`, sin dependencias, con `titulo` y `resumen` accesibles obligatorios.
- **Animaciones:** las páginas entran escalonadas, las líneas se trazan y las barras crecen; todo se desactiva con `prefers-reduced-motion`. No agregues librerías de animación.
- **Estado vacío ilustrado (`EstadoVacioIlustrado`):** Para vistas sin datos con ilustración geométrica en CSS puro, sin imágenes externas ni emojis.

## Efectos (`frontend/src/components/efectos/` y `/patrones/efectos`)

Componentes animados inspirados en Magic UI (MIT, ver `components/efectos/LICENCIA-MAGICUI.md`), escritos en JSX con utilidades de Tailwind conectadas a los tokens y animaciones `@theme` (`--animate-efecto-*` en `styles/tailwind.css`), sin hojas CSS adicionales, sin colores fijos en las clases (`bg-[#...]`), sin dependencias externas ni `style={{`:

- **`Contador`:** `<Contador valor={1480} decimales={0} prefijo="" sufijo="" formato={fn} tono="neutro|acento|exito|aviso|apoyo" />` (`data-tono`; reutiliza `useContador.js`).
- **`BordeLuz`:** `<BordeLuz velocidad="lenta|media|rapida" tono="acento|exito|apoyo" tamano="sm|md|lg">{children}</BordeLuz>` (`data-velocidad`, `data-tono`, `data-tamano`).
- **`TarjetaFoco`:** `<TarjetaFoco titulo="..." subtitulo="..." tono="acento|apoyo|exito" intensidad="media|alta">{children}</TarjetaFoco>` (`data-zona`, `data-activo`, `data-tono`, `data-intensidad`).
- **`Aparecer`:** `<Aparecer direccion="arriba|abajo|izquierda|derecha" demora="0|1|2|3" duracion="rapida|media|lenta">{children}</Aparecer>` (`data-visible`, `data-direccion`, `data-demora`, `data-duracion`).
- **`RejillaBento` / `TarjetaBento`:** `<RejillaBento columnas="2|3|4" items={...}><TarjetaBento span="1|2|3" fila="1|2" tono="neutro|acento|apoyo" titulo="..." descripcion="..." insignia="..." /></RejillaBento>` (`data-columnas`, `data-span`, `data-fila`, `data-tono`).
- **`ListaAnimada`:** `<ListaAnimada items={[{ id, titulo, descripcion, meta, tono }]} velocidad="rapida|media|lenta" direccion="arriba" vacio="..." />` (`data-velocidad`, `data-direccion`, `data-orden`, `data-tono`).
- **`Marquesina`:** `<Marquesina items={[...]} velocidad="lenta|media|rapida" direccion="izquierda|derecha" pausarAlPasar />` (`data-velocidad`, `data-direccion`, `data-pausa`).
- **`FondoPatron`:** `<FondoPatron variante="puntos|cuadricula|hexagonos" mascara="radial|arriba|ninguna" tono="acento|neutro|secundario" densidad="baja|media|alta">{children}</FondoPatron>` (`data-variante`, `data-mascara`, `data-tono`, `data-densidad`).
- **`TextoBrillo`:** `<TextoBrillo velocidad="lenta|media|rapida" tono="acento|neutro" como="span">{children}</TextoBrillo>` (`data-velocidad`, `data-tono`).
- **`TextoDegradado`:** `<TextoDegradado velocidad="lenta|media|rapida" variante="acento|aurora|amanecer" como="span">{children}</TextoDegradado>` (`data-velocidad`, `data-variante`).

### Paletas configurables (`APP.paleta` en `app/navegacion.js` y `data-paleta` en `<html>`)

Todas las paletas están definidas en `frontend/src/styles/tokens.css`, fueron armadas a mano a partir de sus valores hex (no extraídas de la sección Explore de Coolors, que no se abrió), cumplen contraste WCAG AA (>= 4.5:1 en claro y oscuro) y no alteran los botones primarios de la plantilla:

| Paleta (`data-paleta`) | Tipo de aplicación | Acento claro / oscuro | Origen real | Enlace Coolors (armado a mano) |
|---|---|---|---|---|
| `violeta` (por defecto) | SaaS, productividad, mesas de ayuda y herramientas técnicas | `#585cd1` / `#8b8ff0` | Armada a mano a partir de los hex base de `tokens.css` (`6d419ca`) | https://coolors.co/585cd1-484cb8-3730a3-8b8ff0-c7d2fe |
| `oceano` | Finanzas, banca, logística, salud y portales institucionales | `#0369a1` / `#38bdf8` | Armada a mano a partir de `#0369a1`, `#075985`, `#38bdf8`, `#bae6fd`, `#475569` | https://coolors.co/0369a1-075985-38bdf8-bae6fd-475569 |
| `bosque` | Agroindustria, cooperativas, sostenibilidad, inventario y campo | `#15803d` / `#4ade80` | Armada a mano a partir de `#15803d`, `#166534`, `#4ade80`, `#bbf7d0`, `#4d5d53` | https://coolors.co/15803d-166534-4ade80-bbf7d0-4d5d53 |
| `arena` | Comercio, cafeterías, gastronomía, hotelería y cultura | `#b45309` / `#f59e0b` | Armada a mano a partir de `#b45309`, `#92400e`, `#f59e0b`, `#fde68a`, `#57534e` | https://coolors.co/b45309-92400e-f59e0b-fde68a-57534e |
| `pastel-menta` | Clínicas, bienestar, citas médicas, educación e infancia | `#95d5b2` / `#95d5b2` | Armada a mano a partir de `#95d5b2`, `#74c69d`, `#d8f3dc`, `#1b4332`, `#406054` | https://coolors.co/95d5b2-74c69d-d8f3dc-1b4332-52796f |
| `pastel-lavanda` | Estudios creativos, eventos, moda, belleza y portafolios | `#c8b6ff` / `#c8b6ff` | Armada a mano a partir de `#c8b6ff`, `#b8c0ff`, `#e7c6ff`, `#4a1d96`, `#5a527a` | https://coolors.co/c8b6ff-b8c0ff-e7c6ff-3c096c-5a527a |
| `coral` | Marketing, campañas comerciales, entregas y deportes | `#be123c` / `#fb7185` | Armada a mano a partir de `#be123c`, `#9f1239`, `#fb7185`, `#fecdd3`, `#57534e` | https://coolors.co/be123c-9f1239-fb7185-fecdd3-57534e |

### Ejemplo: Listado con alta (12 líneas)

```jsx
export function CatalogoPage({ productos, alCrear }) {
  return (
    <Pagina titulo="Inventario" descripcion="Control de existencias" acciones={<button className="btn btn-primario">Exportar</button>}>
      <Metricas metricas={[{ etiqueta: 'Total', valor: productos.length, icono: 'paquete' }, { etiqueta: 'Agotados', valor: '0', icono: 'alerta' }]} />
      <RejillaListaFormulario
        formulario={
          <Seccion titulo="Nuevo producto">
            <FormularioAlta onGuardar={alCrear} />
          </Seccion>
        }
        listado={
          <Seccion titulo="Existencias">
            <EstadoDatos vacio={productos.length === 0} accionVacio={<button className="btn btn-primario">Cargar</button>}>
              <TablaProductos items={productos} />
            </EstadoDatos>
          </Seccion>
        }
      />
    </Pagina>
  );
}
```

## Uso con Castor / ORCHESTOR

1. **Inicialización:** El operador copia esta plantilla en un nuevo repositorio de Git desechable y realiza el commit inicial.
2. **Instalación limpia:** Ejecutar en cada subproyecto la instalación determinista sin scripts de ciclo de vida:
   ```bash
   (cd backend && npm ci --ignore-scripts)
   (cd frontend && npm ci --ignore-scripts)
   ```
3. **Misiones autónomas supervisadas:** Se configura el archivo de política del planificador (`planner-policy.example.json`) en la variable `ORCHESTOR_PLANNER_POLICY`.

> **Nota:** F10 instala dependencias desde los lockfiles. Con `test_network: "unix"`, las pruebas HTTP del backend usan `ORCHESTOR_TEST_SOCKET_DIR` y `http.request({ socketPath })`: no abren puertos TCP. Las pruebas de productos usan `node:sqlite` sin red.

## Comandos disponibles

### Ejecución de pruebas
- **Pruebas del motor de Castor (`npm test` = `node --test`):**
  ```bash
  npm test
  ```
  Ejecuta `node --test` en la raíz del proyecto, que es exactamente el comando que valida el motor de Castor (contrato `"npm test (node --test)"`). Descubre y ejecuta las pruebas del backend (`backend/tests/app.test.js` y `backend/tests/productos.test.js`).
- **Todas las pruebas para uso humano (`npm run test:all`):**
  ```bash
  npm run test:all
  ```
  Ejecuta tanto las pruebas del backend con `node --test` como las del frontend con Vitest (`npm --prefix backend test && npm --prefix frontend test`).
- **Pruebas del backend de forma independiente (`node:test`):**
  ```bash
  npm --prefix backend test
  ```
- **Pruebas del frontend de forma independiente (`vitest run`):**
  ```bash
  npm --prefix frontend test
  ```

> **Pruebas de frontend:** Con `frontend_checks` y `package_roots: ["backend/", "frontend/"]`, Castor compila con Vite y ejecuta Vitest después de `node --test`, dentro del sandbox de pruebas. La lógica pura usa `node:test` en archivos `*-lib.test.js`; los componentes usan Vitest en `*.test.jsx`. La configuración de Vitest recoge solo estos últimos.

### Desarrollo local
- **Iniciar servidor backend (puerto 3000 o `PORT`):**
  ```bash
  npm --prefix backend start
  ```
- **Iniciar servidor frontend con Vite:**
  ```bash
  npm --prefix frontend run dev
  ```

### Construcción de producción
- **Compilar frontend:**
  ```bash
  npm --prefix frontend run build
  ```

## Probar componentes

Para validar componentes que consumen la API o presentan interacciones complejas, la plantilla incluye el helper `mockFetch` en `tests/helpers/mockFetch.js`:

```javascript
import { mockFetch } from './helpers/mockFetch.js';

const restore = mockFetch({
  'GET /api/productos': { status: 200, body: [{ id: 1, nombre: 'Agua' }] },
});

render(<ListaProductos />);
expect(await screen.findByText('Agua')).toBeDefined();
expect(restore.llamadas[0].url).toBe('/api/productos');
restore();
```

Cualquier ruta no declarada responde `404` con `{ error }`, lo que evidencia de inmediato cualquier endpoint olvidado o mal configurado.

### Reglas para consultas de Testing Library
1. **Prioridad 1 (`getByRole` con `name`):** Es la forma recomendada para elementos interactivos y semánticos (`button`, `combobox`, `table`, `alert`). Identifica elementos de manera unívoca.
   > **Advertencia (colisiones por etiqueta):** Usar `getByLabelText(/categoría/i)` falla con *multiple elements found* si la pantalla incluye tanto el campo del formulario como una sección o bloque con nombre accesible similar (ej. un `<section>` con `aria-label="Resumen por categoría"`, demostrado en `tests/Ejemplo.test.jsx`). La forma robusta y específica es `getByRole('combobox', { name: /categoría/i })`.
2. **Prioridad 2 (`getByLabelText`):** Empléalo solo cuando la etiqueta sea estrictamente única en todo el árbol DOM (ej. «Nombre del producto»).
3. **Prioridad 3 (`getByText`):** Para textos estáticos, encabezados o descripciones informativas.

### Acciones desactivadas según el estado
Las operaciones imposibles deben desactivarse directamente en la interfaz, no depender únicamente del rechazo HTTP del backend. Por ejemplo, en una fila de producto con stock 0, el botón de acción «Descontar» debe tener el atributo `disabled` y proveer una explicación accesible mediante `title` o `aria-describedby`:

```html
<button type="button" class="btn btn-sm" disabled title="No se puede descontar: producto agotado">
  Descontar
</button>
```
