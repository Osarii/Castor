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

La plantilla incluye un sistema de diseño plano (sin Tailwind ni dependencias) inspirado en la estética sobria de Castor / Linear (fondo `#08090a`, superficies `#0f1011` / `#161718`, texto `#e6e8ee`, acento `#8b8ff0`, botón primario blanco y soporte automático para tema claro con `prefers-color-scheme`).

Los estilos residen en `frontend/src/styles/` (`tokens.css`, `base.css` y `components.css`) y se importan en `frontend/src/main.jsx`. Puedes ver todos los componentes en acción en la ruta `/estilo`.

### Clases reutilizables principales

| Componente | Clases | Propósito |
|---|---|---|
| **Estructura** | `.contenedor`, `.tarjeta`, `.tarjeta-cabecera`, `.tarjeta-titulo`, `.tarjeta-cuerpo`, `.tarjeta-pie` | Layout principal y tarjetas de superficie |
| **Navegación** | `.nav`, `.nav-interior`, `.nav-marca`, `.nav-enlaces`, `.nav-enlace`, `.activo` | Barra superior con indicador del enlace activo |
| **Botones** | `.btn`, `.btn-primario`, `.btn-secundario`, `.btn-peligro`, `.btn-sm`, `.grupo-botones` | Acciones con estados hover, focus-visible y disabled |
| **Formularios** | `.formulario`, `.campo`, `.etiqueta`, `.input`, `.select`, `.textarea`, `.mensaje-error`, `.ayuda`, `.input-error` | Campos alineados, accesibles y con feedback de error |
| **Avisos** | `.aviso`, `.aviso-error`, `.aviso-exito`, `.aviso-aviso`, `.aviso-info` | Banners de estado o alertas devueltas por la API |
| **Tablas** | `.tabla-contenedor`, `.tabla`, `.num` | Tablas con filas alternas y números alineados a la derecha |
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

## Patrones de página

La plantilla proporciona componentes reutilizables de distribución en `frontend/src/components/layout` para estructurar pantallas completas de manera uniforme. Estos patrones se inspiran en las soluciones de composición de Tabler y shadcn/ui (ambos con licencia MIT; consulta la atribución completa en [`design-references/README.md`](design-references/README.md)), implementados al 100% con nuestro sistema de diseño sin requerir dependencias externas como Bootstrap o Tailwind:

- **Listado con alta (`RejillaListaFormulario`):** Para vistas operativas de catálogo con métricas superiores (`Metricas`), formulario de creación en una columna y tabla de registros con estados (`EstadoDatos`, `CampoSelect`).
- **Detalle (`Pagina`, `Seccion`):** Cabecera con acciones principales, datos clave organizados en una rejilla de dos columnas (`.rejilla.rejilla-2`) e historial de movimientos en una tabla cronológica.
- **Panel ejecutivo (`Metricas`, `Seccion`):** Resumen de indicadores numéricos y dos secciones con tablas compactas para actividad reciente y alertas.
- **Tabla de datos completa (`TablaDatos`, `MenuAcciones`):** Para tablas con búsqueda en tiempo real, selector de filtros, truncado de texto en una línea con `title`, paginación y menú desplegable de acciones por fila.
- **Formulario en secciones (`FormularioSecciones`, `FormularioSeccion`):** Para configuración y formularios complejos con título y contexto explicativo a la izquierda y controles a la derecha en escritorio.
- **Disposición con barra lateral (`DisposicionLateral`):** Para aplicaciones con múltiples módulos o secciones, con menú vertical persistente en escritorio y colapsable en móvil.
- **Cabecera con migas de pan (`CabeceraPagina`):** Para navegación jerárquica con ruta de migas, título `h1`, descripción y acciones alineadas a la derecha.
- **Métricas con tendencia (`Metricas`):** Tarjetas de indicadores numéricos que muestran porcentaje de variación (`tendencia.valor` y `tendencia.tipo: 'exito' | 'error' | 'neutro'`).
- **Estado vacío ilustrado (`EstadoVacioIlustrado`):** Para vistas sin datos con ilustración geométrica en CSS puro, sin imágenes externas ni emojis.

### Ejemplo: Listado con alta (12 líneas)

```jsx
export function CatalogoPage({ productos, alCrear }) {
  return (
    <Pagina titulo="Inventario" descripcion="Control de existencias" acciones={<button className="btn btn-primario">Exportar</button>}>
      <Metricas metricas={[{ etiqueta: 'Total', valor: productos.length }, { etiqueta: 'Agotados', valor: '0' }]} />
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
