import { describe, it, expect, afterEach, beforeAll } from 'vitest';
import { render, screen, within, fireEvent } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { mockFetch } from './helpers/mockFetch.js';
import { ProveedorInteraccion } from '../src/components/app/Interaccion.jsx';
import { ProveedorSesion } from '../src/components/app/Sesion.jsx';
import { PaginaVacaciones } from '../src/modulos/vacaciones/modulo.jsx';


beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function mockShowModal() { this.open = true; };
  HTMLDialogElement.prototype.close = function mockClose() { this.open = false; };
});
let restaurar = null;
afterEach(() => {
  restaurar?.();
  restaurar = null;
  sessionStorage.clear();
});

const SOLICITUDES = [
  {
    id: 1,
    colaborador: 'Esteban Rojas',
    tipo: 'vacaciones',
    fecha_inicio: '2026-11-02',
    fecha_fin: '2026-11-06',
    dias_habiles: 5,
    estado: 'pendiente',
    motivo: 'Descanso familiar',
  },
];

describe('módulo vacaciones', () => {
  it('muestra métricas, alertas, listado y calcula los días hábiles en vivo en el formulario', async () => {
    restaurar = mockFetch({
      'GET /api/solicitudes?todos=1': { status: 200, body: { datos: SOLICITUDES, total: 1, pagina: 1, porPagina: 1000, paginas: 1 } },
      'GET /api/solicitudes?todos=1&estado=aprobada': { status: 200, body: { datos: [], total: 0 } },
      'GET /api/solicitudes?pagina=1&porPagina=15&dir=asc': { status: 200, body: { datos: SOLICITUDES, total: 1, pagina: 1, porPagina: 15, paginas: 1 } },
      'GET /api/vacaciones-resumen': {
        status: 200,
        body: { pendientes: 1, ausentes_hoy: 0, dias_aprobados_mes: 5, mi_saldo: 12 },
      },
      'GET /api/vacaciones-alertas': {
        status: 200,
        body: [{ id: 'solicitud_pendiente-1', tono: 'aviso', icono: 'calendario', titulo: 'Solicitud de Esteban Rojas pendiente', descripcion: '5 días', to: null }],
      },
    });

    const usuarioAdmin = { id: 1, nombre: 'Daniela Mora', rol: 'admin' };
    sessionStorage.setItem('castor.sesion', JSON.stringify({ token: 'tok', usuario: usuarioAdmin }));
    const clienteAuth = {
      yo: async () => usuarioAdmin,
      logout: async () => {},
    };

    render(
      <MemoryRouter>
        <ProveedorInteraccion>
          <ProveedorSesion cliente={clienteAuth}>
            <PaginaVacaciones />
          </ProveedorSesion>
        </ProveedorInteraccion>
      </MemoryRouter>
    );

    // Métricas y alertas
    expect(await screen.findByText('Solicitud de Esteban Rojas pendiente')).toBeDefined();
    expect(await screen.findByText('12 días')).toBeDefined();

    // Comprobar solicitud en la tabla
    expect(screen.getByText('Descanso familiar')).toBeDefined();

    // Interacción: abrir formulario de solicitud
    fireEvent.click(screen.getByRole('button', { name: 'Solicitar ausencia' }));

    const dialogo = await screen.findByRole('dialog', { name: 'Nueva solicitud de ausencia' });
    expect(dialogo).toBeDefined();

    // Cambiar fechas a una semana hábil: Lunes 2026-11-09 a Viernes 2026-11-13
    const inputInicio = within(dialogo).getByLabelText(/fecha de inicio/i);
    const inputFin = within(dialogo).getByLabelText(/fecha de fin/i);

    fireEvent.change(inputInicio, { target: { value: '2026-11-09' } });
    fireEvent.change(inputFin, { target: { value: '2026-11-13' } });

    // Días hábiles en vivo deben ser 5 días hábiles
    expect(within(dialogo).getByText('5 días hábiles')).toBeDefined();

    // Cambiar a fin de semana: Sábado 2026-11-14 a Domingo 2026-11-15 (0 días hábiles)
    fireEvent.change(inputInicio, { target: { value: '2026-11-14' } });
    fireEvent.change(inputFin, { target: { value: '2026-11-15' } });
    expect(within(dialogo).getByText('0 días hábiles')).toBeDefined();
  });
});
