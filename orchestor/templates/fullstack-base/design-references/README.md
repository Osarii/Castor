# Referencias de diseño y atribución de licencias

Este directorio documenta las fuentes de inspiración arquitectónica y visual empleadas para los patrones de interfaz de usuario de la plantilla full-stack de Castor.

## Fuentes de referencia (Licencia MIT)

1. **Tabler UI**
   - **Repositorio:** [https://github.com/tabler/tabler](https://github.com/tabler/tabler)
   - **Sitio oficial / Demo:** [https://tabler.io](https://tabler.io) | [https://preview.tabler.io](https://preview.tabler.io)
   - **Versión consultada:** `@tabler/core@1.7.1` (tag release oficial)
   - **Licencia:** MIT (ver archivo [`LICENSE-tabler.txt`](./LICENSE-tabler.txt))
   - **Descripción:** Sistema de panel administrativo y cuadros de mando con diseño sobrio, métricas compactas, navegación lateral y estados vacíos ilustrados.

2. **shadcn/ui**
   - **Repositorio:** [https://github.com/shadcn-ui/ui](https://github.com/shadcn-ui/ui)
   - **Sitio oficial:** [https://ui.shadcn.com](https://ui.shadcn.com)
   - **Commit / Versión consultada:** Commit `8f04138777c1b6996e709993362a7b0a12888ecf` (rama `main`)
   - **Licencia:** MIT (ver archivo [`LICENSE-shadcn-ui.txt`](./LICENSE-shadcn-ui.txt))
   - **Descripción:** Colección de bloques («blocks») y componentes de diseño atómico enfocados en tablas de datos completas, formularios seccionados de configuración y accesibilidad mediante roles semánticos.

## Cero dependencias externas

**No se instaló ni importó ninguna dependencia externa de las fuentes:**
- No se utiliza Bootstrap (dependencia original de Tabler).
- No se utiliza Tailwind ni Radix UI (dependencias originales de shadcn/ui).
- Todas las estructuras y composiciones fueron adaptadas desde cero utilizando exclusivamente:
  - Tokens y variables CSS de `frontend/src/styles/tokens.css`.
  - Clases semánticas de `frontend/src/styles/components.css`.
  - Componentes modulares y accesibles en `frontend/src/components/layout/`.

## Tabla de patrones adaptados

| Patrón | Fuente (URL exacta de la página o del bloque) | Nuestro archivo |
|---|---|---|
| **Tabla de datos completa** (búsqueda, filtro, paginación, texto en 1 línea y menú por fila) | [shadcn/ui Data Table](https://ui.shadcn.com/docs/components/data-table) & [Tabler Tables](https://preview.tabler.io/tables.html) | [`frontend/src/components/layout/TablaDatos.jsx`](../frontend/src/components/layout/TablaDatos.jsx) y [`frontend/src/pages/patrones/PatronTablaDatos.jsx`](../frontend/src/pages/patrones/PatronTablaDatos.jsx) |
| **Tarjetas de métricas con tendencia** (etiqueta, valor, porcentaje de variación y color semántico) | [Tabler Dashboard Cards](https://preview.tabler.io/index.html) | [`frontend/src/components/layout/Metricas.jsx`](../frontend/src/components/layout/Metricas.jsx) |
| **Formulario en secciones** (título/descripción a la izquierda, campos a la derecha en escritorio) | [Tabler Settings](https://preview.tabler.io/settings.html) & [shadcn/ui Forms](https://ui.shadcn.com/docs/components/form) | [`frontend/src/components/layout/FormularioSecciones.jsx`](../frontend/src/components/layout/FormularioSecciones.jsx) y [`frontend/src/pages/patrones/PatronFormularioSecciones.jsx`](../frontend/src/pages/patrones/PatronFormularioSecciones.jsx) |
| **Estado vacío ilustrado con CSS** (sin imágenes externas ni emojis, con ilustración geométrica) | [Tabler Empty States](https://preview.tabler.io/empty.html) | [`frontend/src/components/layout/EstadoVacioIlustrado.jsx`](../frontend/src/components/layout/EstadoVacioIlustrado.jsx) |
| **Cabecera de página con migas de pan** (ruta de navegación, título semántico y acciones) | [Tabler Page Headers](https://preview.tabler.io/page-headers.html) & [shadcn/ui Breadcrumb](https://ui.shadcn.com/docs/components/breadcrumb) | [`frontend/src/components/layout/CabeceraPagina.jsx`](../frontend/src/components/layout/CabeceraPagina.jsx) |
| **Disposición con barra lateral** (layout vertical para apps multi-sección, colapsable en móvil) | [Tabler Layout Vertical](https://preview.tabler.io/layout-vertical.html) & [shadcn/ui Sidebar](https://ui.shadcn.com/docs/components/sidebar) | [`frontend/src/components/layout/DisposicionLateral.jsx`](../frontend/src/components/layout/DisposicionLateral.jsx) y [`frontend/src/pages/patrones/PatronBarraLateral.jsx`](../frontend/src/pages/patrones/PatronBarraLateral.jsx) |
| **Menú de acciones por fila** (botón flotante con lista desplegable accesible por teclado) | [shadcn/ui Dropdown Menu](https://ui.shadcn.com/docs/components/dropdown-menu) & [Tabler Dropdowns](https://preview.tabler.io/dropdowns.html) | [`frontend/src/components/layout/MenuAcciones.jsx`](../frontend/src/components/layout/MenuAcciones.jsx) |
