import { describe, it, expect, beforeEach, afterEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import React from 'react';
import Ejemplo from '../src/pages/Ejemplo.jsx';
import EstadoApi from '../src/components/EstadoApi.jsx';
import { mockFetch } from './helpers/mockFetch.js';

// Componente de prueba para demostrar la colisión de etiquetas de FS6
function ComponenteConColision() {
  return (
    <div>
      <section aria-label="Resumen por categoría">
        <h3>Resumen por categoría</h3>
        <p>Total de productos: 60</p>
      </section>

      <form>
        <label htmlFor="campo-categoria">Categoría</label>
        <select id="campo-categoria">
          <option value="1">Bebidas</option>
          <option value="2">Snacks</option>
        </select>
      </form>
    </div>
  );
}

describe('Demostración de colisión de consultas (lección de FS6)', () => {
  it('getByLabelText(/categoría/i) falla con "multiple elements found" por colisión con la sección', () => {
    render(<ComponenteConColision />);

    // Falla porque encuentra tanto el <select> (por su <label>)
    // como el <section> (por su aria-label="Resumen por categoría")
    expect(() => screen.getByLabelText(/categoría/i)).toThrow(/multiple elements/i);
  });

  it('getByRole("combobox", { name: /categoría/i }) desambigua y encuentra el select unívocamente', () => {
    render(<ComponenteConColision />);

    const select = screen.getByRole('combobox', { name: /categoría/i });
    expect(select).toBeDefined();
    expect(select.tagName).toBe('SELECT');
  });
});

describe('Patrón de consultas en la página Ejemplo', () => {
  let restore;

  beforeEach(() => {
    restore = mockFetch({
      'GET /api/health': { status: 200, body: { ok: true } },
    });
  });

  afterEach(() => {
    if (restore) restore();
  });

  it('1. Prioridad getByRole con name: identifica elementos unívocamente por su rol semántico', () => {
    render(<Ejemplo />);

    // El combobox de categoría se busca por su rol y nombre accesible
    const selectCategoria = screen.getByRole('combobox', { name: /categoría/i });
    expect(selectCategoria).toBeDefined();
    expect(selectCategoria.tagName).toBe('SELECT');

    // Botones accesibles por su nombre de texto
    const btnGuardar = screen.getByRole('button', { name: /guardar producto/i });
    expect(btnGuardar).toBeDefined();

    // Tabla identificable por su rol semántico
    const tabla = screen.getByRole('table', { name: /tabla de productos/i });
    expect(tabla).toBeDefined();
  });

  it('2. getByLabelText solo cuando la etiqueta es única en todo el documento', () => {
    render(<Ejemplo />);

    // "Nombre del producto" es único en el formulario y no colisiona:
    const inputNombre = screen.getByLabelText(/nombre del producto/i);
    expect(inputNombre).toBeDefined();
    expect(inputNombre.getAttribute('type')).toBe('text');

    // "Precio (CRC)" también es una etiqueta unívoca:
    const inputPrecio = screen.getByLabelText(/precio \(crc\)/i);
    expect(inputPrecio).toBeDefined();
    expect(inputPrecio.getAttribute('type')).toBe('number');
  });

  it('3. getByText para textos estáticos, explicaciones y encabezados', () => {
    render(<Ejemplo />);

    expect(screen.getByText(/sistema de diseño castor/i)).toBeDefined();
    expect(screen.getByText(/filas alternas, cabecera fija/i)).toBeDefined();
  });

  it('4. Botón desactivado según el estado: la fila agotada tiene disabled y explicación accesible', () => {
    render(<Ejemplo />);

    // Fila con stock (Agua mineral 1L, stock 40): acción habilitada
    const btnDisponible = screen.getByRole('button', { name: /descontar stock de agua mineral 1l/i });
    expect(btnDisponible.disabled).toBe(false);

    // Fila agotada (Detergente ecológico, stock 0): acción obligatoriamente deshabilitada
    const btnAgotado = screen.getByRole('button', { name: /descontar stock de detergente ecológico/i });
    expect(btnAgotado.disabled).toBe(true);

    // Debe incluir explicación accesible mediante title y aria-describedby
    expect(btnAgotado.getAttribute('title')).toMatch(/no se puede descontar.*agotado/i);
    expect(btnAgotado.getAttribute('aria-describedby')).toBe('motivo-agotado-4');

    // La descripción asociada existe en el DOM
    const descripcion = document.getElementById('motivo-agotado-4');
    expect(descripcion).toBeDefined();
    expect(descripcion?.textContent).toMatch(/agotado/i);
  });
});

describe('Pruebas de componentes con datos de API usando mockFetch', () => {
  let restore;

  afterEach(() => {
    if (restore) restore();
  });

  it('caso de carga: muestra indicador de spinner mientras la API responde', () => {
    restore = mockFetch({
      'GET /api/health': new Promise(() => {}),
    });

    render(<EstadoApi />);

    expect(screen.getByText(/comprobando estado del servidor/i)).toBeDefined();
    expect(restore.llamadas).toHaveLength(1);
    expect(restore.llamadas[0].clave).toBe('GET /api/health');
  });

  it('caso con datos: muestra estado exitoso y comprueba endpoint correcto en llamadas', async () => {
    restore = mockFetch({
      'GET /api/health': { status: 200, body: { ok: true } },
    });

    render(<EstadoApi />);

    const badge = await screen.findByText(/servidor conectado/i);
    expect(badge).toBeDefined();
    expect(screen.getByText(/api operativa/i)).toBeDefined();

    expect(restore.llamadas).toHaveLength(1);
    expect(restore.llamadas[0].method).toBe('GET');
    expect(restore.llamadas[0].url).toBe('/api/health');
  });

  it('caso con error: muestra alerta con role="alert" cuando la API responde error', async () => {
    restore = mockFetch({
      'GET /api/health': { status: 500, body: { error: 'Error interno de base de datos' } },
    });

    render(<EstadoApi />);

    const alerta = await screen.findByRole('alert');
    expect(alerta).toBeDefined();
    expect(alerta.textContent).toMatch(/error interno de base de datos/i);

    expect(restore.llamadas).toHaveLength(1);
    expect(restore.llamadas[0].url).toBe('/api/health');
  });

  it('mockFetch parsea body de texto como JSON y lanza SyntaxError si no es JSON válido', async () => {
    restore = mockFetch({
      'GET /api/texto-valido': { status: 200, body: '{"mensaje": "hola mundo"}' },
      'GET /api/texto-invalido': { status: 200, body: 'cuerpo no serializado en json' },
    });

    // 1. JSON en formato string se parsea correctamente
    const resValido = await fetch('/api/texto-valido');
    const dataValida = await resValido.json();
    expect(dataValida).toEqual({ mensaje: 'hola mundo' });

    // 2. Texto que no es JSON válido lanza error al ejecutar res.json(), como el fetch real
    const resInvalido = await fetch('/api/texto-invalido');
    await expect(resInvalido.json()).rejects.toThrow(SyntaxError);
  });
});
