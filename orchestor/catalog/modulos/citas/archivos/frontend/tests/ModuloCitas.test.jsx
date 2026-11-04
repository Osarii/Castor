import { describe, it, expect, afterEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { mockFetch } from './helpers/mockFetch.js';
import { ProveedorInteraccion } from '../src/components/app/Interaccion.jsx';
import { PaginaAgenda } from '../src/modulos/citas/modulo.jsx';

let restaurar = null;
afterEach(() => { restaurar?.(); restaurar = null; });

describe('módulo citas', () => {
  it('carga profesionales y muestra la agenda del día con citas y huecos libres', async () => {
    const d = new Date();
    const hoy = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
    restaurar = mockFetch({
      'GET /api/profesionales?todos=1': { status: 200, body: { datos: [{ id: 1, nombre: 'Dra. Paula Céspedes', especialidad: 'Odontología', activo: 1 }], total: 1, pagina: 1, porPagina: 1000, paginas: 1 } },
      [`GET /api/citas?desde=${hoy}&hasta=${hoy}&profesional_id=1`]: { status: 200, body: { datos: [{ id: 7, profesional_id: 1, cliente: 'Laura Jiménez', inicio: `${hoy}T08:30`, fin: `${hoy}T09:30`, motivo: 'Limpieza', estado: 'confirmada' }], total: 1 } },
    });
    render(<MemoryRouter><ProveedorInteraccion><PaginaAgenda /></ProveedorInteraccion></MemoryRouter>);
    expect(await screen.findByRole('button', { name: 'Gestionar cita de Laura Jiménez' }, { timeout: 3000 })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Libre de 08:00 a 08:30, reservar' })).toBeDefined();
  });
});
