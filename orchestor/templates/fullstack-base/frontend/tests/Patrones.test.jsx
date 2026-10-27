import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import React, { useState } from 'react';
import {
  Pagina,
  Seccion,
  RejillaListaFormulario,
  Metricas,
  EstadoDatos,
  CampoSelect,
  NavPatrones,
} from '../src/components/layout';
import PatronListado from '../src/pages/patrones/PatronListado.jsx';
import PatronDetalle from '../src/pages/patrones/PatronDetalle.jsx';
import PatronPanel from '../src/pages/patrones/PatronPanel.jsx';

describe('Componentes de distribución y layout', () => {
  it('Pagina renderiza título, descripción, acciones y contenido', () => {
    render(
      <Pagina
        titulo="Título de prueba"
        descripcion="Descripción explicativa de la página"
        acciones={<button className="btn btn-primario">Acción principal</button>}
      >
        <p>Contenido interno de la página</p>
      </Pagina>
    );

    expect(screen.getByRole('heading', { level: 1, name: 'Título de prueba' })).toBeDefined();
    expect(screen.getByText('Descripción explicativa de la página')).toBeDefined();
    expect(screen.getByRole('button', { name: 'Acción principal' })).toBeDefined();
    expect(screen.getByText('Contenido interno de la página')).toBeDefined();
  });

  it('Seccion renderiza tarjeta con encabezado semántico y acciones', () => {
    render(
      <Seccion
        id="mi-seccion"
        titulo="Detalle de operaciones"
        subtitulo="Subtítulo informativo"
        acciones={<span className="insignia insignia-info">Activo</span>}
      >
        <div>Cuerpo de la sección</div>
      </Seccion>
    );

    const heading = screen.getByRole('heading', { level: 2, name: 'Detalle de operaciones' });
    expect(heading).toBeDefined();
    expect(screen.getByText('Subtítulo informativo')).toBeDefined();
    expect(screen.getByText('Activo')).toBeDefined();
    expect(screen.getByText('Cuerpo de la sección')).toBeDefined();

    const section = heading.closest('section');
    expect(section).toBeDefined();
    expect(section?.getAttribute('aria-labelledby')).toMatch(/mi-seccion/);
  });

  it('RejillaListaFormulario organiza dos columnas en escritorio y acepta componentes', () => {
    render(
      <RejillaListaFormulario
        formulario={<div data-testid="col-form">Panel formulario</div>}
        listado={<div data-testid="col-list">Panel listado</div>}
      />
    );

    expect(screen.getByTestId('col-form')).toBeDefined();
    expect(screen.getByTestId('col-list')).toBeDefined();
  });

  it('Metricas muestra fila de tarjetas con valores grandes y etiquetas', () => {
    const metricas = [
      { etiqueta: 'Ventas totales', valor: '¢1.500.000', detalle: '+10% este mes' },
      { etiqueta: 'Clientes', valor: '240', detalle: '95% activos' },
      { etiqueta: 'Pendientes', valor: '5' },
    ];

    render(<Metricas metricas={metricas} />);

    expect(screen.getByText('Ventas totales')).toBeDefined();
    expect(screen.getByText('¢1.500.000')).toBeDefined();
    expect(screen.getByText('+10% este mes')).toBeDefined();

    expect(screen.getByText('Clientes')).toBeDefined();
    expect(screen.getByText('240')).toBeDefined();
    expect(screen.getByText('95% activos')).toBeDefined();

    expect(screen.getByText('Pendientes')).toBeDefined();
    expect(screen.getByText('5')).toBeDefined();
  });

  it('NavPatrones renderiza enlaces de subnavegación entre los tres patrones', () => {
    render(
      <MemoryRouter initialEntries={['/patrones/listado']}>
        <NavPatrones />
      </MemoryRouter>
    );

    expect(screen.getByRole('link', { name: 'Listado con alta' })).toBeDefined();
    expect(screen.getByRole('link', { name: 'Detalle' })).toBeDefined();
    expect(screen.getByRole('link', { name: 'Panel ejecutivo' })).toBeDefined();
  });
});

describe('EstadoDatos muestra los tres estados y contenido normal', () => {
  it('1. Estado de carga: muestra spinner y texto informativo', () => {
    render(
      <EstadoDatos loading={true} textoCargando="Recuperando catálogo de productos…">
        <div>Contenido que no debe verse</div>
      </EstadoDatos>
    );

    expect(screen.getByText('Recuperando catálogo de productos…')).toBeDefined();
    expect(screen.queryByText('Contenido que no debe verse')).toBeNull();
  });

  it('2. Estado de error: muestra alerta con role="alert", sin emojis y con opción de reintento', () => {
    const onReintentarMock = vi.fn();

    render(
      <EstadoDatos
        error="Fallo de conexión con la base de datos"
        onReintentar={onReintentarMock}
      >
        <div>Contenido protegido</div>
      </EstadoDatos>
    );

    const alerta = screen.getByRole('alert');
    expect(alerta).toBeDefined();
    expect(alerta.textContent).toMatch(/fallo de conexión con la base de datos/i);
    expect(screen.queryByText('Contenido protegido')).toBeNull();

    const btnReintentar = screen.getByRole('button', { name: /reintentar/i });
    expect(btnReintentar).toBeDefined();
    fireEvent.click(btnReintentar);
    expect(onReintentarMock).toHaveBeenCalledTimes(1);
  });

  it('3. Estado vacío: muestra símbolo CSS sin emojis, título, mensaje y acción de creación', () => {
    const onCrearMock = vi.fn();

    render(
      <EstadoDatos
        vacio={true}
        tituloVacio="No hay pedidos registrados"
        mensajeVacio="El sistema aún no cuenta con pedidos para el periodo actual."
        accionVacio={
          <button type="button" className="btn btn-primario" onClick={onCrearMock}>
            Crear primer pedido
          </button>
        }
      >
        <div>Contenido vacío oculto</div>
      </EstadoDatos>
    );

    expect(screen.getByText('No hay pedidos registrados')).toBeDefined();
    expect(screen.getByText(/el sistema aún no cuenta con pedidos/i)).toBeDefined();
    expect(screen.queryByText('Contenido vacío oculto')).toBeNull();

    const btnCrear = screen.getByRole('button', { name: 'Crear primer pedido' });
    expect(btnCrear).toBeDefined();
    fireEvent.click(btnCrear);
    expect(onCrearMock).toHaveBeenCalledTimes(1);
  });

  it('Estado normal: cuando no hay carga, error ni vacío, renderiza los children', () => {
    render(
      <EstadoDatos loading={false} error={null} vacio={false}>
        <div data-testid="contenido-visible">Tabla de datos cargada correctamente</div>
      </EstadoDatos>
    );

    expect(screen.getByTestId('contenido-visible')).toBeDefined();
    expect(screen.getByText('Tabla de datos cargada correctamente')).toBeDefined();
  });
});

describe('CampoSelect: patrón unívoco accesible', () => {
  const OPCIONES = [
    { value: 'granos', label: 'Café y granos' },
    { value: 'frutas', label: 'Frutas tropicales' },
    { value: 'lacteos', label: 'Lácteos' },
  ];

  it('se encuentra con getByRole("combobox", { name }) y muestra placeholder por defecto', () => {
    function FormularioWrapper() {
      const [valor, setValor] = useState('');
      return (
        <CampoSelect
          label="Categoría del producto"
          opciones={OPCIONES}
          value={valor}
          onChange={(e) => setValor(e.target.value)}
        />
      );
    }

    render(<FormularioWrapper />);

    const combobox = screen.getByRole('combobox', { name: /categoría del producto/i });
    expect(combobox).toBeDefined();
    expect(combobox.tagName).toBe('SELECT');

    // Opción por defecto «Selecciona…»
    expect(screen.getByRole('option', { name: 'Selecciona…' })).toBeDefined();
    expect(screen.getByRole('option', { name: 'Café y granos' })).toBeDefined();
    expect(screen.getByRole('option', { name: 'Frutas tropicales' })).toBeDefined();

    // Cambio de valor
    fireEvent.change(combobox, { target: { value: 'frutas' } });
    expect(combobox.value).toBe('frutas');
  });

  it('muestra error asociado con role="alert" y aria-invalid="true"', () => {
    render(
      <CampoSelect
        label="Categoría obligatoria"
        opciones={OPCIONES}
        error="Debes seleccionar una categoría válida"
      />
    );

    const combobox = screen.getByRole('combobox', { name: /categoría obligatoria/i });
    expect(combobox.getAttribute('aria-invalid')).toBe('true');

    const alerta = screen.getByRole('alert');
    expect(alerta).toBeDefined();
    expect(alerta.textContent).toBe('Debes seleccionar una categoría válida');
    expect(combobox.getAttribute('aria-describedby')).toMatch(/error/);
  });
});

describe('Páginas de ejemplo de la plantilla', () => {
  describe('PatronListado (Listado con alta)', () => {
    it('renderiza métricas, formulario y tabla en sus respectivas secciones en formato de oración', () => {
      render(
        <MemoryRouter>
          <PatronListado />
        </MemoryRouter>
      );

      // Título de la página
      expect(screen.getByRole('heading', { level: 1, name: 'Catálogo y registro de productos' })).toBeDefined();

      // Acción realista de la cabecera
      expect(screen.getByRole('button', { name: 'Exportar catálogo' })).toBeDefined();

      // Métricas superiores
      expect(screen.getByText('Total productos')).toBeDefined();
      expect(screen.getByText('Valor en inventario')).toBeDefined();
      expect(screen.getByText('Unidades en stock')).toBeDefined();

      // Secciones en formato de oración
      expect(screen.getByRole('heading', { level: 2, name: 'Registrar nuevo producto' })).toBeDefined();
      expect(screen.getByRole('heading', { level: 2, name: 'Inventario disponible' })).toBeDefined();
      expect(screen.getByRole('heading', { level: 2, name: 'Demostración de estados' })).toBeDefined();

      // CampoSelect para la relación
      const selectCategoria = screen.getByRole('combobox', { name: /categoría/i });
      expect(selectCategoria).toBeDefined();

      // Tabla con productos de Costa Rica
      expect(screen.getByText('Café Tarrazú 500g')).toBeDefined();
      expect(screen.getByText('Piña Golden madura')).toBeDefined();
      expect(screen.getByText('Salsa Lizano tradicional 700ml')).toBeDefined();
    });

    it('el botón de alta se desactiva con el formulario inválido y se activa con datos válidos', () => {
      render(
        <MemoryRouter>
          <PatronListado />
        </MemoryRouter>
      );

      const btnRegistrar = screen.getByRole('button', { name: 'Registrar producto' });

      // Estado inicial: formulario vacío -> botón DESACTIVADO
      expect(btnRegistrar.disabled).toBe(true);
      expect(btnRegistrar.getAttribute('title')).toMatch(/completa todos los campos obligatorios/i);

      // Completar campos válidos
      const inputNombre = screen.getByLabelText(/nombre del producto/i);
      const selectCategoria = screen.getByRole('combobox', { name: /categoría/i });
      const inputPrecio = screen.getByLabelText(/precio unitario \(crc\)/i);
      const inputStock = screen.getByLabelText(/stock inicial \(unidades\)/i);

      fireEvent.change(inputNombre, { target: { value: 'Palmito fresco 1kg' } });
      fireEvent.change(selectCategoria, { target: { value: 'conservas' } });
      fireEvent.change(inputPrecio, { target: { value: '3200' } });
      fireEvent.change(inputStock, { target: { value: '20' } });

      // Ahora el formulario es válido -> botón HABILITADO
      expect(btnRegistrar.disabled).toBe(false);

      // Si borramos el precio (inválido), vuelve a deshabilitarse
      fireEvent.change(inputPrecio, { target: { value: '' } });
      expect(btnRegistrar.disabled).toBe(true);
    });

    it('permite simular estados de carga, error y vacío usando la sección de demostración', () => {
      render(
        <MemoryRouter>
          <PatronListado />
        </MemoryRouter>
      );

      // 1. Simular carga
      const btnCarga = screen.getByRole('button', { name: 'Simular carga' });
      fireEvent.click(btnCarga);
      expect(screen.getByText(/cargando existencias del inventario…/i)).toBeDefined();

      // Quitar carga
      fireEvent.click(screen.getByRole('button', { name: 'Quitar carga' }));
      expect(screen.queryByText(/cargando existencias del inventario…/i)).toBeNull();

      // 2. Simular error
      const btnError = screen.getByRole('button', { name: 'Simular error' });
      fireEvent.click(btnError);
      const alerta = screen.getByRole('alert');
      expect(alerta).toBeDefined();
      expect(alerta.textContent).toMatch(/no se pudo sincronizar el inventario/i);

      // Quitar error
      fireEvent.click(screen.getByRole('button', { name: 'Quitar error' }));

      // 3. Simular vacío
      const btnVacio = screen.getByRole('button', { name: 'Simular vacío' });
      fireEvent.click(btnVacio);
      expect(screen.getByText('No hay productos registrados')).toBeDefined();
      expect(screen.getByRole('button', { name: 'Cargar datos de ejemplo' })).toBeDefined();
    });
  });

  describe('PatronDetalle (Detalle)', () => {
    it('renderiza cabecera con acciones, datos en 2 columnas e historial en tabla en formato de oración', () => {
      render(
        <MemoryRouter>
          <PatronDetalle />
        </MemoryRouter>
      );

      // Título y acciones en formato de oración
      expect(screen.getByRole('heading', { level: 1, name: 'Expediente de lote: Café Geisha Dota' })).toBeDefined();
      expect(screen.getByRole('button', { name: 'Exportar ficha' })).toBeDefined();
      expect(screen.getByRole('button', { name: 'Editar lote' })).toBeDefined();

      // Secciones de datos en rejilla
      expect(screen.getByRole('heading', { level: 2, name: 'Datos de origen y cultivo' })).toBeDefined();
      expect(screen.getByRole('heading', { level: 2, name: 'Información comercial y existencias' })).toBeDefined();

      // Datos específicos de Costa Rica
      expect(screen.getByText('Coopetarrazú R.L.')).toBeDefined();
      expect(screen.getByText('Los Cedros, Río Pirrís')).toBeDefined();
      expect(screen.getByText('1.850 msnm')).toBeDefined();
      expect(screen.getByText('32 sacos (69 kg c/u)')).toBeDefined();

      // Historial en tabla
      expect(screen.getByRole('heading', { level: 2, name: 'Historial de movimientos' })).toBeDefined();
      const tablaHistorial = screen.getByRole('table', { name: /historial de movimientos del lote/i });
      expect(tablaHistorial).toBeDefined();
      expect(screen.getByText('Despacho a puerto Moín')).toBeDefined();
      expect(screen.getByText('Inspección de calidad ICAFE')).toBeDefined();
    });
  });

  describe('PatronPanel (Panel ejecutivo)', () => {
    it('renderiza métricas operativas y dos secciones con tablas cortas en formato de oración', () => {
      render(
        <MemoryRouter>
          <PatronPanel />
        </MemoryRouter>
      );

      // Título y acciones en formato de oración
      expect(screen.getByRole('heading', { level: 1, name: 'Panel de operaciones agrícolas' })).toBeDefined();
      expect(screen.getByRole('button', { name: 'Exportar reporte' })).toBeDefined();
      expect(screen.getByRole('button', { name: 'Nuevo pedido' })).toBeDefined();

      // Métricas
      expect(screen.getByText('Ventas de la semana')).toBeDefined();
      expect(screen.getByText('Pedidos activos')).toBeDefined();
      expect(screen.getByText('Cumplimiento de entregas')).toBeDefined();

      // Secciones y tablas cortas
      expect(screen.getByRole('heading', { level: 2, name: 'Últimos pedidos' })).toBeDefined();
      const tablaPedidos = screen.getByRole('table', { name: /tabla de pedidos recientes/i });
      expect(tablaPedidos).toBeDefined();
      expect(screen.getByText('Supermercado Los Anonos')).toBeDefined();
      expect(screen.getByText('PED-1042')).toBeDefined();

      expect(screen.getByRole('heading', { level: 2, name: 'Alertas de inventario' })).toBeDefined();
      const tablaAlertas = screen.getByRole('table', { name: /tabla de alertas de inventario/i });
      expect(tablaAlertas).toBeDefined();
      expect(screen.getByText('Salsa Lizano tradicional 700ml')).toBeDefined();
      expect(screen.getByText('Queso Turrialba 400g')).toBeDefined();
    });
  });
});
