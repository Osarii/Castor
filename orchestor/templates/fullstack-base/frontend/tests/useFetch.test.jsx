import { describe, it, expect, afterEach, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import React from 'react';
import { useFetch } from '../src/hooks/useFetch.js';
import { configurarSesion } from '../src/services/api.js';
import { mockFetch } from './helpers/mockFetch.js';

function VistaPrueba({ target }) {
  const { loading, error, data } = useFetch(target);

  if (loading) return <div>Cargando...</div>;
  if (error) return <div role="alert">{error}</div>;
  return <div>{data?.mensaje ?? JSON.stringify(data)}</div>;
}

describe('Hook useFetch con sesión y funciones estables', () => {
  let restore;

  afterEach(() => {
    configurarSesion({ token: null, onExpirar: null });
    if (restore) {
      restore();
      restore = null;
    }
  });

  it('con sesión activa, useFetch con string envía el encabezado Authorization', async () => {
    configurarSesion({ token: 'tok-prueba' });
    restore = mockFetch({
      'GET /api/algo': { status: 200, body: { mensaje: 'datos con sesion' } },
    });

    render(<VistaPrueba target="/api/algo" />);

    const el = await screen.findByText('datos con sesion');
    expect(el).toBeDefined();

    expect(restore.llamadas).toHaveLength(1);
    expect(restore.llamadas[0].init?.headers?.Authorization).toBe('Bearer tok-prueba');
  });

  it('sin sesión, la petición sale sin Authorization y los datos se muestran', async () => {
    configurarSesion({ token: null });
    restore = mockFetch({
      'GET /api/publico': { status: 200, body: { mensaje: 'datos publicos' } },
    });

    render(<VistaPrueba target="/api/publico" />);

    const el = await screen.findByText('datos publicos');
    expect(el).toBeDefined();

    expect(restore.llamadas).toHaveLength(1);
    expect(restore.llamadas[0].init?.headers?.Authorization).toBeUndefined();
  });

  it('si el backend responde 401 con error, muestra el mensaje y llama a onExpirar una vez', async () => {
    const onExpirar = vi.fn();
    configurarSesion({ token: 'tok-vencido', onExpirar });
    restore = mockFetch({
      'GET /api/protegido': { status: 401, body: { error: 'Sesión vencida' } },
    });

    render(<VistaPrueba target="/api/protegido" />);

    const alerta = await screen.findByRole('alert');
    expect(alerta.textContent).toBe('Sesión vencida');
    expect(onExpirar).toHaveBeenCalledTimes(1);
  });

  it('con una función estable, llama a la función y no a fetch directo', async () => {
    const fnLlamada = vi.fn().mockResolvedValue({ mensaje: 'datos de funcion' });
    restore = mockFetch({});

    render(<VistaPrueba target={fnLlamada} />);

    const el = await screen.findByText('datos de funcion');
    expect(el).toBeDefined();
    expect(fnLlamada).toHaveBeenCalledTimes(1);
    expect(restore.llamadas).toHaveLength(0);
  });
});
