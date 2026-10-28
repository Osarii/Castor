import { describe, it, expect, afterEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { mockFetch } from './helpers/mockFetch.js';
import { ProveedorInteraccion } from '../src/components/app/Interaccion.jsx';
import { PaginaInventario } from '../src/modulos/inventario/modulo.jsx';

let restaurar = null;
afterEach(() => { restaurar?.(); restaurar = null; });

describe('módulo inventario', () => {
  it('muestra métricas, alertas de stock mínimo y artículos con su estado de stock', async () => {
    const hoy = new Date().toISOString().slice(0, 10);
    const desde = new Date(Date.now() - 13 * 86400000).toISOString().slice(0, 10);
    restaurar = mockFetch({
      'GET /api/articulos?pagina=1&porPagina=10&orden=nombre&dir=asc': { status: 200, body: { datos: [{ id: 1, sku: 'QTU-400', nombre: 'Queso Turrialba', categoria: 'Lácteos', stock: 0, stock_minimo: 5, costo: 2600 }], total: 1, pagina: 1, porPagina: 10, paginas: 1 } },
      'GET /api/inventario-resumen': { status: 200, body: { articulos: 1, unidades: 0, valor: 0, bajo_minimo: 1 } },
      'GET /api/inventario-alertas': { status: 200, body: [{ id: 'stock_minimo-1', tono: 'aviso', icono: 'paquete', titulo: 'Queso Turrialba: agotado', descripcion: 'Mínimo 5', to: null }] },
      [`GET /api/inventario-reporte?desde=${desde}&hasta=${hoy}&periodo=dia`]: { status: 200, body: { periodo: 'dia', desde, hasta: hoy, filas: [], total: 0 } },
    });
    render(<MemoryRouter><ProveedorInteraccion><PaginaInventario /></ProveedorInteraccion></MemoryRouter>);
    expect(await screen.findByText('Queso Turrialba: agotado')).toBeDefined();
    expect(await screen.findByRole('cell', { name: 'Queso Turrialba' })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Movimientos de Queso Turrialba' })).toBeDefined();
  });
});
