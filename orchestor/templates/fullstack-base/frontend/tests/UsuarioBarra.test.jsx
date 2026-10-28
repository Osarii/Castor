import { describe, it, expect, beforeEach } from 'vitest';
import { render, screen, fireEvent, within } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { Shell } from '../src/components/app/Shell.jsx';
import { ProveedorSesion, useSesion } from '../src/components/app/Sesion.jsx';
import { APP } from '../src/app/navegacion.js';

describe('Usuario en la barra superior (Shell)', () => {
  beforeEach(() => {
    try {
      sessionStorage.clear();
    } catch {
      // sin almacenamiento
    }
  });

  it('sin sesión y sin APP.usuario, el Shell se renderiza sin errores y no hay ningún .app-usuario ni el texto Daniela Mora', () => {
    const { container } = render(
      <MemoryRouter>
        <Shell>
          <div>Contenido principal de la app</div>
        </Shell>
      </MemoryRouter>
    );

    expect(screen.getByText('Contenido principal de la app')).toBeDefined();
    expect(container.querySelector('.app-usuario')).toBeNull();
    expect(screen.queryByText(/daniela mora/i)).toBeNull();
  });

  it('con una sesión simulada la barra muestra el nombre y el rol de la persona que inició sesión', async () => {
    const cliente = {
      login: async () => ({
        token: 'token-prueba',
        usuario: { id: 1, nombre: 'Carlos Ruiz', rol: 'Operaciones' },
      }),
      logout: async () => null,
      yo: async () => ({ id: 1, nombre: 'Carlos Ruiz', rol: 'Operaciones' }),
    };

    function VistaPrueba() {
      const { iniciar } = useSesion();
      return (
        <Shell>
          <button type="button" onClick={() => iniciar('carlos@correo.cr', 'clave-123')}>
            Entrar al sistema
          </button>
        </Shell>
      );
    }

    render(
      <MemoryRouter>
        <ProveedorSesion cliente={cliente}>
          <VistaPrueba />
        </ProveedorSesion>
      </MemoryRouter>
    );

    expect(screen.queryByText('Carlos Ruiz')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Entrar al sistema' }));

    const nombre = await screen.findByText('Carlos Ruiz');
    expect(nombre).toBeDefined();
    expect(screen.getByText('Operaciones')).toBeDefined();

    const bloqueUsuario = document.querySelector('.app-usuario');
    expect(bloqueUsuario).not.toBeNull();
    expect(within(bloqueUsuario).getByText('Carlos Ruiz')).toBeDefined();
    expect(within(bloqueUsuario).getByText('Operaciones')).toBeDefined();
  });

  it('APP no tiene la clave usuario', () => {
    expect('usuario' in APP).toBe(false);
    expect(APP.usuario).toBeUndefined();
  });
});
