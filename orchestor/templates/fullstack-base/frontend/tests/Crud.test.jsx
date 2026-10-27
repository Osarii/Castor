import { describe, it, expect, afterEach } from 'vitest';
import { render, screen, fireEvent, within, waitFor } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { mockFetch } from './helpers/mockFetch.js';
import { peticion, recursoApi, ErrorApi } from '../src/services/api.js';
import { ProveedorInteraccion } from '../src/components/app/Interaccion.jsx';
import PatronCrud from '../src/pages/patrones/PatronCrud.jsx';

let restaurar = null;
afterEach(() => { restaurar?.(); restaurar = null; });

function montarCrud() {
  return render(
    <MemoryRouter>
      <ProveedorInteraccion>
        <PatronCrud />
      </ProveedorInteraccion>
    </MemoryRouter>,
  );
}

describe('cliente de API', () => {
  it('convierte un 400 con campos en ErrorApi con errores por campo', async () => {
    restaurar = mockFetch({
      'POST /api/productos': { status: 400, body: { error: 'Revisa los datos', campos: { nombre: 'Nombre es obligatorio' } } },
    });
    const error = await peticion('POST', '/api/productos', {}).catch((e) => e);
    expect(error).toBeInstanceOf(ErrorApi);
    expect(error.status).toBe(400);
    expect(error.campos.nombre).toBe('Nombre es obligatorio');
  });

  it('recursoApi arma la consulta del listado y la URL del CSV', async () => {
    restaurar = mockFetch({
      'GET /api/clientes?q=ana&pagina=2': { status: 200, body: { datos: [], total: 0, pagina: 2, porPagina: 10, paginas: 1 } },
    });
    const clientes = recursoApi('/api/clientes');
    const r = await clientes.listar({ q: 'ana', pagina: 2, orden: '' });
    expect(r.pagina).toBe(2);
    expect(clientes.urlCsv({ q: 'ana' })).toBe('/api/clientes/exportar.csv?q=ana');
  });
});

describe('patrón de gestión completa', () => {
  it('lista, busca y pagina los registros', async () => {
    montarCrud();
    const tabla = await screen.findByRole('table', { name: 'Clientes' }, { timeout: 2000 });
    expect(within(tabla).getAllByRole('row')).toHaveLength(7); // encabezado + 6 por página
    expect(screen.getByText('Página 1 de 3')).toBeDefined();

    fireEvent.change(screen.getByRole('searchbox'), { target: { value: 'valeria' } });
    await waitFor(() => expect(screen.getByText('1 registro')).toBeDefined(), { timeout: 2000 });
    expect(screen.getByRole('cell', { name: 'Valeria Rojas' })).toBeDefined();
  });

  it('muestra errores por campo y avisa al crear', async () => {
    montarCrud();
    await screen.findByRole('table', { name: 'Clientes' }, { timeout: 2000 });
    fireEvent.click(screen.getByRole('button', { name: 'Agregar cliente' }));
    expect(await screen.findByText('El nombre es obligatorio')).toBeDefined();
    expect(screen.getByText('Selecciona una provincia')).toBeDefined();

    fireEvent.change(screen.getByLabelText(/Nombre/, { selector: '#Agregar\\ cliente-nombre' }), { target: { value: 'Ana Mora' } });
    fireEvent.change(screen.getAllByRole('combobox', { name: /Provincia/ })[0], { target: { value: 'Heredia' } });
    fireEvent.click(screen.getByRole('button', { name: 'Agregar cliente' }));
    expect(await screen.findByRole('status', {}, { timeout: 2000 })).toHaveProperty('textContent', expect.stringContaining('Cliente creado'));
  });

  it('ordena por columna con aria-sort', async () => {
    montarCrud();
    await screen.findByRole('table', { name: 'Clientes' }, { timeout: 2000 });
    const encabezado = screen.getByRole('columnheader', { name: /Saldo/ });
    fireEvent.click(within(encabezado).getByRole('button'));
    await waitFor(() => expect(encabezado.getAttribute('aria-sort')).toBe('ascending'));
    fireEvent.click(within(encabezado).getByRole('button'));
    await waitFor(() => expect(encabezado.getAttribute('aria-sort')).toBe('descending'));
  });
});
