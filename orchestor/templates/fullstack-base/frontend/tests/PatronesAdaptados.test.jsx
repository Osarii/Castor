import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import React, { useState } from 'react';
import {
  TablaDatos,
  MenuAcciones,
  Metricas,
  EstadoVacioIlustrado,
  CabeceraPagina,
  FormularioSecciones,
  FormularioSeccion,
  DisposicionLateral,
} from '../src/components/layout';
import PatronTablaDatos from '../src/pages/patrones/PatronTablaDatos.jsx';
import PatronFormularioSecciones from '../src/pages/patrones/PatronFormularioSecciones.jsx';
import PatronBarraLateral from '../src/pages/patrones/PatronBarraLateral.jsx';

describe('Patrón de tabla de datos completa (adaptado de shadcn/ui y Tabler)', () => {
  const COLUMNAS_PRUEBA = [
    { clave: 'codigo', titulo: 'Código' },
    { clave: 'nombre', titulo: 'Producto' },
    { clave: 'stock', titulo: 'Stock', alineacion: 'num' },
  ];

  const DATOS_PRUEBA = [
    { id: 1, codigo: 'P-01', nombre: 'Café Tarrazú 500g', stock: 40 },
    { id: 2, codigo: 'P-02', nombre: 'Piña Golden', stock: 60 },
    { id: 3, codigo: 'P-03', nombre: 'Queso Turrialba', stock: 15 },
    { id: 4, codigo: 'P-04', nombre: 'Salsa Lizano', stock: 25 },
    { id: 5, codigo: 'P-05', nombre: 'Palmito en conserva', stock: 10 },
  ];

  it('renderiza encabezados, filas y datos alineados', () => {
    render(
      <TablaDatos
        columnas={COLUMNAS_PRUEBA}
        datos={DATOS_PRUEBA.slice(0, 3)}
        ariaLabel="Tabla de prueba de inventario"
      />
    );

    const tabla = screen.getByRole('table', { name: 'Tabla de prueba de inventario' });
    expect(tabla).toBeDefined();

    expect(screen.getByRole('columnheader', { name: 'Código' })).toBeDefined();
    expect(screen.getByRole('columnheader', { name: 'Producto' })).toBeDefined();
    expect(screen.getByRole('columnheader', { name: 'Stock' })).toBeDefined();

    expect(screen.getByText('Café Tarrazú 500g')).toBeDefined();
    expect(screen.getByText('Piña Golden')).toBeDefined();
    expect(screen.getByText('Queso Turrialba')).toBeDefined();
  });

  it('filtra registros con el campo de búsqueda', () => {
    function ComponenteConBusqueda() {
      const [busqueda, setBusqueda] = useState('');
      const filtrados = DATOS_PRUEBA.filter((d) =>
        d.nombre.toLowerCase().includes(busqueda.toLowerCase())
      );
      return (
        <TablaDatos
          columnas={COLUMNAS_PRUEBA}
          datos={filtrados}
          filtroBusqueda={busqueda}
          onBusqueda={setBusqueda}
          placeholderBusqueda="Buscar en inventario…"
        />
      );
    }

    render(<ComponenteConBusqueda />);

    const inputBusqueda = screen.getByRole('searchbox', { name: 'Buscar en inventario…' });
    expect(inputBusqueda).toBeDefined();

    // Inicialmente están todos
    expect(screen.getByText('Café Tarrazú 500g')).toBeDefined();
    expect(screen.getByText('Salsa Lizano')).toBeDefined();

    // Filtrar por "salsa"
    fireEvent.change(inputBusqueda, { target: { value: 'salsa' } });
    expect(screen.getByText('Salsa Lizano')).toBeDefined();
    expect(screen.queryByText('Café Tarrazú 500g')).toBeNull();
  });

  it('pagina registros correctamente al navegar entre páginas', () => {
    function ComponenteConPaginacion() {
      const [pagina, setPagina] = useState(1);
      const porPagina = 2;
      const totalPags = Math.ceil(DATOS_PRUEBA.length / porPagina);
      const inicio = (pagina - 1) * porPagina;
      const paginados = DATOS_PRUEBA.slice(inicio, inicio + porPagina);

      return (
        <TablaDatos
          columnas={COLUMNAS_PRUEBA}
          datos={paginados}
          paginaActual={pagina}
          totalPaginas={totalPags}
          totalRegistros={DATOS_PRUEBA.length}
          onPaginaAnterior={() => setPagina((p) => Math.max(1, p - 1))}
          onPaginaSiguiente={() => setPagina((p) => Math.min(totalPags, p + 1))}
        />
      );
    }

    render(<ComponenteConPaginacion />);

    expect(screen.getByText('Café Tarrazú 500g')).toBeDefined();
    expect(screen.getByText('Piña Golden')).toBeDefined();
    expect(screen.queryByText('Queso Turrialba')).toBeNull();

    const btnSiguiente = screen.getByRole('button', { name: 'Siguiente' });
    const btnAnterior = screen.getByRole('button', { name: 'Anterior' });

    expect(btnAnterior.disabled).toBe(true);
    expect(btnSiguiente.disabled).toBe(false);

    // Ir a página 2
    fireEvent.click(btnSiguiente);
    expect(screen.getByText('Queso Turrialba')).toBeDefined();
    expect(screen.getByText('Salsa Lizano')).toBeDefined();
    expect(screen.queryByText('Café Tarrazú 500g')).toBeNull();
    expect(btnAnterior.disabled).toBe(false);
  });

  it('muestra estado vacío ilustrado cuando no hay registros', () => {
    render(<TablaDatos columnas={COLUMNAS_PRUEBA} datos={[]} />);

    expect(screen.getByRole('heading', { level: 3, name: 'No se encontraron registros' })).toBeDefined();
    expect(screen.getByText(/prueba modificando los términos de búsqueda/i)).toBeDefined();
  });
});

describe('Patrón de menú de acciones accesible por fila', () => {
  it('el menú de acciones se abre, permite interactuar y se cierra con Escape', () => {
    const onDetalle = vi.fn();
    const onEliminar = vi.fn();

    render(
      <MenuAcciones
        label="Acciones de producto"
        acciones={[
          { etiqueta: 'Ver ficha', onClick: onDetalle },
          { etiqueta: 'Eliminar', peligro: true, onClick: onEliminar },
        ]}
      />
    );

    const btnTrigger = screen.getByRole('button', { name: 'Acciones de producto' });
    expect(btnTrigger.getAttribute('aria-expanded')).toBe('false');

    // Al hacer click, se despliega
    fireEvent.click(btnTrigger);
    expect(btnTrigger.getAttribute('aria-expanded')).toBe('true');

    const itemFicha = screen.getByRole('menuitem', { name: 'Ver ficha' });
    const itemEliminar = screen.getByRole('menuitem', { name: 'Eliminar' });
    expect(itemFicha).toBeDefined();
    expect(itemEliminar).toBeDefined();

    // Click en una acción ejecuta el callback y cierra el menú
    fireEvent.click(itemFicha);
    expect(onDetalle).toHaveBeenCalledTimes(1);
    expect(btnTrigger.getAttribute('aria-expanded')).toBe('false');

    // Reabrir y cerrar con Escape
    fireEvent.click(btnTrigger);
    expect(btnTrigger.getAttribute('aria-expanded')).toBe('true');
    fireEvent.keyDown(document, { key: 'Escape' });
    expect(btnTrigger.getAttribute('aria-expanded')).toBe('false');
  });
});

describe('Patrón de barra lateral colapsable (Tabler vertical layout / shadcn sidebar)', () => {
  it('renderiza barra lateral y alterna su visibilidad con el botón móvil', () => {
    render(
      <DisposicionLateral
        barraLateral={<nav data-testid="sidebar-content">Navegación de módulos</nav>}
      >
        <main data-testid="main-content">Contenido del centro de control</main>
      </DisposicionLateral>
    );

    expect(screen.getByTestId('sidebar-content')).toBeDefined();
    expect(screen.getByTestId('main-content')).toBeDefined();

    const btnToggle = screen.getByRole('button', { name: 'Alternar menú lateral' });
    expect(btnToggle).toBeDefined();
    expect(btnToggle.getAttribute('aria-expanded')).toBe('false');

    fireEvent.click(btnToggle);
    expect(btnToggle.getAttribute('aria-expanded')).toBe('true');

    fireEvent.click(btnToggle);
    expect(btnToggle.getAttribute('aria-expanded')).toBe('false');
  });
});

describe('Patrón de métricas con tendencia (adaptado de Tabler)', () => {
  it('renderiza tarjetas de métricas con porcentajes de variación semánticos', () => {
    const metricasConTendencia = [
      {
        etiqueta: 'Ventas de café',
        valor: '¢8.400.000',
        tendencia: { valor: '+15%', tipo: 'exito', etiqueta: 'vs mes anterior' },
      },
      {
        etiqueta: 'Rechazos de exportación',
        valor: '1 lote',
        tendencia: { valor: '-3%', tipo: 'error', etiqueta: 'bajo límite' },
      },
    ];

    render(<Metricas metricas={metricasConTendencia} />);

    expect(screen.getByText('Ventas de café')).toBeDefined();
    expect(screen.getByText('¢8.400.000')).toBeDefined();
    expect(screen.getByText('+15%')).toBeDefined();
    expect(screen.getByText('vs mes anterior')).toBeDefined();

    expect(screen.getByText('Rechazos de exportación')).toBeDefined();
    expect(screen.getByText('-3%')).toBeDefined();
  });
});

describe('Patrón de formulario en secciones (adaptado de shadcn/ui settings)', () => {
  it('organiza grupos con título, descripción y campos', () => {
    render(
      <FormularioSecciones onSubmit={(e) => e.preventDefault()}>
        <FormularioSeccion
          id="sec-general"
          titulo="Información general"
          descripcion="Datos identificativos de la cooperativa agrícola."
        >
          <label htmlFor="inp-nombre">Nombre</label>
          <input id="inp-nombre" type="text" defaultValue="CoopeTarrazú" />
        </FormularioSeccion>
      </FormularioSecciones>
    );

    expect(screen.getByRole('heading', { level: 3, name: 'Información general' })).toBeDefined();
    expect(screen.getByText('Datos identificativos de la cooperativa agrícola.')).toBeDefined();
    expect(screen.getByLabelText('Nombre')).toBeDefined();
  });
});

describe('Patrón de cabecera con migas de pan', () => {
  it('renderiza migas de navegación jerárquica con enlaces semánticos', () => {
    render(
      <MemoryRouter>
        <CabeceraPagina
          migas={[
            { texto: 'Inicio', to: '/' },
            { texto: 'Catálogo', to: '/catalogo' },
            { texto: 'Lote especial' },
          ]}
          titulo="Expediente #CR-2026"
          descripcion="Descripción del lote"
          acciones={<button className="btn btn-primario">Descargar</button>}
        />
      </MemoryRouter>
    );

    const navMigas = screen.getByRole('navigation', { name: 'Migas de pan' });
    expect(navMigas).toBeDefined();
    expect(screen.getByRole('link', { name: 'Inicio' })).toBeDefined();
    expect(screen.getByRole('link', { name: 'Catálogo' })).toBeDefined();
    expect(screen.getByText('Lote especial')).toBeDefined();

    expect(screen.getByRole('heading', { level: 1, name: 'Expediente #CR-2026' })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Descargar' })).toBeDefined();
  });
});

describe('Páginas de ejemplo de G12', () => {
  it('PatronTablaDatos renderiza tabla completa, filtros, paginación y menú de acciones', () => {
    render(
      <MemoryRouter>
        <PatronTablaDatos />
      </MemoryRouter>
    );

    expect(screen.getByRole('heading', { level: 1, name: 'Catálogo comercial de productos agrícolas' })).toBeDefined();
    expect(screen.getByRole('searchbox', { name: 'Buscar por código o producto…' })).toBeDefined();
    expect(screen.getByRole('combobox', { name: 'Filtrar por categoría' })).toBeDefined();

    // Registros de Costa Rica en la primera página
    expect(screen.getByText('Café Tarrazú Reserva Especial 500g')).toBeDefined();
    expect(screen.getByText('Piña Golden madura para exportación')).toBeDefined();

    // Menú de acciones en la primera fila
    const btnAcciones = screen.getAllByRole('button', { name: /acciones para/i })[0];
    expect(btnAcciones).toBeDefined();
  });

  it('PatronFormularioSecciones renderiza formulario de configuración seccionado', () => {
    render(
      <MemoryRouter>
        <PatronFormularioSecciones />
      </MemoryRouter>
    );

    expect(screen.getByRole('heading', { level: 1, name: 'Configuración operativa de la cooperativa' })).toBeDefined();
    expect(screen.getByRole('heading', { level: 3, name: 'Identificación de la organización' })).toBeDefined();
    expect(screen.getByRole('heading', { level: 3, name: 'Gestión de existencias y moneda' })).toBeDefined();
    expect(screen.getByRole('heading', { level: 3, name: 'Logística de exportación' })).toBeDefined();

    expect(screen.getByLabelText('Nombre de la organización')).toBeDefined();
    expect(screen.getByRole('combobox', { name: /región agrícola principal/i })).toBeDefined();
  });

  it('PatronBarraLateral renderiza layout con barra lateral, métricas y tabla de despachos', () => {
    render(
      <MemoryRouter>
        <PatronBarraLateral />
      </MemoryRouter>
    );

    expect(screen.getByRole('heading', { level: 1, name: 'Centro de control y operaciones agrícolas' })).toBeDefined();
    expect(screen.getByRole('navigation', { name: 'Navegación de módulos' })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Resumen general' })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Catálogo de cosechas' })).toBeDefined();

    expect(screen.getByText('Ingresos del mes')).toBeDefined();
    expect(screen.getByText('+18%')).toBeDefined();

    expect(screen.getByRole('table', { name: 'Tabla de despachos programados' })).toBeDefined();
    expect(screen.getByText('DSP-2026-88')).toBeDefined();
  });
});
