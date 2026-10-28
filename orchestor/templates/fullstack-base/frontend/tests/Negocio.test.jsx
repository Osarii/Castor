import { describe, it, expect, afterEach } from 'vitest';
import { render, screen, fireEvent, within, waitFor } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { Kanban } from '../src/components/layout/Kanban.jsx';
import { Agenda, huecosDelDia } from '../src/components/layout/Agenda.jsx';
import { Historial } from '../src/components/layout/Historial.jsx';
import { ProveedorSesion, RutaProtegida, useSesion } from '../src/components/app/Sesion.jsx';
import { ProveedorInteraccion } from '../src/components/app/Interaccion.jsx';
import { ErrorApi } from '../src/services/api.js';
import PatronFlujo from '../src/pages/patrones/PatronFlujo.jsx';

afterEach(() => sessionStorage.clear());

describe('Kanban', () => {
  const columnas = [{ estado: 'abierto', titulo: 'Abiertos' }, { estado: 'en_proceso', titulo: 'En proceso' }, { estado: 'cerrado', titulo: 'Cerrados' }];
  const flujo = { abierto: ['en_proceso'], en_proceso: ['cerrado'], cerrado: [] };

  it('cuenta por columna y solo ofrece los movimientos permitidos', () => {
    const movidos = [];
    render(
      <Kanban
        columnas={columnas}
        items={[{ id: 1, titulo: 'Caso A', estado: 'abierto' }, { id: 2, titulo: 'Caso B', estado: 'cerrado' }]}
        siguientes={(i) => flujo[i.estado]}
        onMover={(item, estado) => movidos.push([item.id, estado])}
        renderTarjeta={(i) => <span>{i.titulo}</span>}
      />,
    );
    const abiertos = screen.getByRole('region', { name: 'Abiertos' });
    expect(within(abiertos).getByLabelText('1 elementos')).toBeDefined();
    expect(screen.queryByRole('button', { name: /Mover Caso B/ })).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: /Mover Caso A/ }));
    const opciones = screen.getByRole('group', { name: 'Mover a' });
    expect(within(opciones).getAllByRole('button').map((b) => b.textContent)).toEqual(['En proceso']);
    fireEvent.click(within(opciones).getByRole('button', { name: 'En proceso' }));
    expect(movidos).toEqual([[1, 'en_proceso']]);
  });
});

describe('Agenda', () => {
  const eventos = [{ id: 1, titulo: 'Laura', inicio: '2026-11-02T09:00', fin: '2026-11-02T10:00' }];

  it('marca huecos ocupados y libres sin traslapes', () => {
    const huecos = huecosDelDia('2026-11-02', eventos, { horaInicio: 8, horaFin: 11, minutosPorHueco: 30 });
    expect(huecos.map((h) => (h.evento ? (h.empieza ? 'E' : 'o') : '.')).join('')).toBe('..Eo..');
  });

  it('elige un hueco libre y cambia a la vista de semana', () => {
    const elegidos = [];
    let vista = 'dia';
    const { rerender } = render(
      <Agenda eventos={eventos} fecha="2026-11-02" vista="dia" horaInicio={8} horaFin={11} onCambiarFecha={() => {}} onCambiarVista={(v) => { vista = v; }} onElegirHueco={(i, f) => elegidos.push([i, f])} />,
    );
    expect(screen.getByText('Laura')).toBeDefined();
    fireEvent.click(screen.getByRole('button', { name: /Libre de 08:00 a 08:30/ }));
    expect(elegidos).toEqual([['2026-11-02T08:00', '2026-11-02T08:30']]);
    fireEvent.click(screen.getByRole('button', { name: 'Semana' }));
    expect(vista).toBe('semana');
    rerender(<Agenda eventos={eventos} fecha="2026-11-02" vista="semana" horaInicio={8} horaFin={11} onCambiarFecha={() => {}} onCambiarVista={() => {}} />);
    expect(screen.getAllByRole('region')).toHaveLength(7);
    expect(screen.getByText('4 huecos libres')).toBeDefined();
  });
});

describe('Historial', () => {
  it('muestra cada cambio con autor', () => {
    render(<Historial items={[{ id: 1, accion: 'estado', detalle: 'abierto → en_proceso', usuario: 'Ana', fecha: '2026-10-27T15:00:00Z' }]} />);
    expect(screen.getByText('abierto → en_proceso')).toBeDefined();
    expect(screen.getByText(/Ana ·/)).toBeDefined();
  });
});

describe('Sesión y roles', () => {
  const cliente = {
    login: async (correo, clave) => {
      if (clave !== 'clave-correcta') throw new ErrorApi('Correo o contraseña incorrectos', 401);
      return { token: 't1', usuario: { id: 1, nombre: 'Ana', correo, rol: correo.startsWith('admin') ? 'admin' : 'agente' } };
    },
    logout: async () => null,
    yo: async () => { throw new ErrorApi('Sin sesión', 401); },
  };

  function Contenido() {
    const { usuario, cerrar } = useSesion();
    return <div><p>Hola {usuario.nombre}</p><button type="button" onClick={cerrar}>Salir</button></div>;
  }

  it('pide login, muestra el error y entra con la clave correcta', async () => {
    render(<ProveedorSesion cliente={cliente}><RutaProtegida><Contenido /></RutaProtegida></ProveedorSesion>);
    fireEvent.click(screen.getByRole('button', { name: 'Ingresar' }));
    expect(await screen.findByText('Escribe tu correo')).toBeDefined();
    fireEvent.change(screen.getByLabelText('Correo'), { target: { value: 'agente@correo.cr' } });
    fireEvent.change(screen.getByLabelText('Contraseña'), { target: { value: 'mala' } });
    fireEvent.click(screen.getByRole('button', { name: 'Ingresar' }));
    expect(await screen.findByText('Correo o contraseña incorrectos')).toBeDefined();
    fireEvent.change(screen.getByLabelText('Contraseña'), { target: { value: 'clave-correcta' } });
    fireEvent.click(screen.getByRole('button', { name: 'Ingresar' }));
    expect(await screen.findByText('Hola Ana')).toBeDefined();
    fireEvent.click(screen.getByRole('button', { name: 'Salir' }));
    expect(await screen.findByRole('button', { name: 'Ingresar' })).toBeDefined();
  });

  it('bloquea una sección para un rol sin permiso', async () => {
    render(<ProveedorSesion cliente={cliente}><RutaProtegida roles={['admin']}><p>Panel admin</p></RutaProtegida></ProveedorSesion>);
    fireEvent.change(screen.getByLabelText('Correo'), { target: { value: 'agente@correo.cr' } });
    fireEvent.change(screen.getByLabelText('Contraseña'), { target: { value: 'clave-correcta' } });
    fireEvent.click(screen.getByRole('button', { name: 'Ingresar' }));
    expect(await screen.findByText('Sin permiso')).toBeDefined();
    expect(screen.queryByText('Panel admin')).toBeNull();
  });
});

describe('patrón de proceso por etapas', () => {
  it('mueve un ticket y registra el historial', async () => {
    render(<MemoryRouter><ProveedorInteraccion><PatronFlujo /></ProveedorInteraccion></MemoryRouter>);
    fireEvent.click(screen.getByRole('button', { name: /Mover No imprime/ }));
    fireEvent.click(within(screen.getByRole('group', { name: 'Mover a' })).getByRole('button', { name: 'En proceso' }));
    await waitFor(() => expect(within(screen.getByRole('region', { name: 'En proceso' })).getByText('No imprime la impresora de recepción')).toBeDefined());
    expect(screen.getByRole('status').textContent).toContain('Ticket #1 movido a en proceso');
  });
});
