import { describe, it, expect, afterEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { mockFetch } from './helpers/mockFetch.js';
import { ProveedorInteraccion } from '../src/components/app/Interaccion.jsx';
import { ProveedorSesion } from '../src/components/app/Sesion.jsx';
import { PaginaUsuarios } from '../src/modulos/auth/modulo.jsx';

let restaurar = null;
afterEach(() => { restaurar?.(); restaurar = null; sessionStorage.clear(); });

describe('módulo auth', () => {
  it('la página de usuarios pide iniciar sesión', () => {
    render(<MemoryRouter><ProveedorInteraccion><ProveedorSesion><PaginaUsuarios /></ProveedorSesion></ProveedorInteraccion></MemoryRouter>);
    expect(screen.getByRole('button', { name: 'Ingresar' })).toBeDefined();
  });

  it('un admin ve la lista de usuarios', async () => {
    sessionStorage.setItem('castor.sesion', JSON.stringify({ token: 't', usuario: { id: 1, nombre: 'Daniela', rol: 'admin' } }));
    restaurar = mockFetch({
      'GET /api/auth/yo': { status: 200, body: { usuario: { id: 1, nombre: 'Daniela', correo: 'admin@correo.cr', rol: 'admin' } } },
      'GET /api/usuarios?pagina=1&porPagina=10&orden=nombre&dir=asc': { status: 200, body: { datos: [{ id: 2, nombre: 'Esteban Rojas', correo: 'agente@correo.cr', rol: 'agente', activo: 1 }], total: 1, pagina: 1, porPagina: 10, paginas: 1 } },
    });
    render(<MemoryRouter><ProveedorInteraccion><ProveedorSesion><PaginaUsuarios /></ProveedorSesion></ProveedorInteraccion></MemoryRouter>);
    expect(await screen.findByRole('cell', { name: 'Esteban Rojas' })).toBeDefined();
    expect(screen.getByRole('button', { name: 'Desactivar a Esteban Rojas' })).toBeDefined();
  });
});
