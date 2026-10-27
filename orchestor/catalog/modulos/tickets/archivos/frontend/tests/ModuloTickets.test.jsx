import { describe, it, expect, afterEach } from 'vitest';
import { render, screen, within, fireEvent } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { mockFetch } from './helpers/mockFetch.js';
import { ProveedorInteraccion } from '../src/components/app/Interaccion.jsx';
import { PaginaTickets } from '../src/modulos/tickets/modulo.jsx';

let restaurar = null;
afterEach(() => { restaurar?.(); restaurar = null; });

const TICKETS = [
  { id: 1, titulo: 'No imprime', solicitante: 'Hotel Arenal', prioridad: 'alta', estado: 'abierto', agente: null },
  { id: 3, titulo: 'Antivirus vencido', solicitante: 'Clínica', prioridad: 'alta', estado: 'en_proceso', agente: 'Esteban Rojas' },
];

describe('módulo tickets', () => {
  it('muestra métricas, alertas de SLA y el tablero por estado', async () => {
    restaurar = mockFetch({
      'GET /api/tickets?todos=1': { status: 200, body: { datos: TICKETS, total: 2, pagina: 1, porPagina: 1000, paginas: 1 } },
      'GET /api/tickets?pagina=1&porPagina=10&dir=asc': { status: 200, body: { datos: TICKETS, total: 2, pagina: 1, porPagina: 10, paginas: 1 } },
      'GET /api/tickets-resumen': { status: 200, body: { activos: 2, fuera_sla: 1, resueltos: 0, horas_promedio_resolucion: 4.5 } },
      'GET /api/tickets-alertas': { status: 200, body: [{ id: 'sla-1', tono: 'error', icono: 'alerta', titulo: '#1 fuera de SLA', descripcion: 'No imprime · Hotel Arenal', to: null }] },
    });
    render(<MemoryRouter><ProveedorInteraccion><PaginaTickets /></ProveedorInteraccion></MemoryRouter>);
    expect(await screen.findByText('#1 fuera de SLA')).toBeDefined();
    expect(await screen.findByText('4,5')).toBeDefined();
    const enProceso = await screen.findByRole('region', { name: 'En proceso' });
    expect(within(enProceso).getByText('Antivirus vencido')).toBeDefined();
    fireEvent.click(screen.getByRole('button', { name: 'Mover No imprime' }));
    expect(within(screen.getByRole('group', { name: 'Mover a' })).getAllByRole('button').map((b) => b.textContent)).toEqual(['En proceso']);
  });
});
