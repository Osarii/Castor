import { describe, it, expect, afterEach } from 'vitest';
import { render, screen, within, fireEvent } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { mockFetch } from './helpers/mockFetch.js';
import { ProveedorInteraccion } from '../src/components/app/Interaccion.jsx';
import { ProveedorSesion } from '../src/components/app/Sesion.jsx';
import { PaginaCrm } from '../src/modulos/crm/modulo.jsx';

let restaurar = null;
afterEach(() => {
  restaurar?.();
  restaurar = null;
});

const OPORTUNIDADES = [
  { id: 1, titulo: 'Renovación Britt', empresa: 'Café Britt', contacto: 'Mariana Valverde', monto: 12500000, estado: 'propuesta', responsable: 'Daniela Mora' },
  { id: 2, titulo: 'Rutas Monteverde', empresa: 'Monteverde', contacto: 'Esteban Mora', monto: 7800000, estado: 'negociacion', responsable: 'Esteban Rojas' },
];

describe('módulo crm', () => {
  it('muestra métricas, alertas y tablero kanban con interacción para mover oportunidad', async () => {
    restaurar = mockFetch({
      'GET /api/oportunidades?todos=1': { status: 200, body: { datos: OPORTUNIDADES, total: 2, pagina: 1, porPagina: 1000, paginas: 1 } },
      'GET /api/oportunidades?pagina=1&porPagina=15&dir=asc': { status: 200, body: { datos: OPORTUNIDADES, total: 2, pagina: 1, porPagina: 15, paginas: 1 } },
      'GET /api/crm-resumen': {
        status: 200,
        body: { monto_pipeline: 20300000, ganado_mes: 4200000, tasa_conversion: 0.67, porcentaje_conversion: 67, por_etapa: [] },
      },
      'GET /api/crm-alertas': {
        status: 200,
        body: [{ id: 'tarea_vencida-1', tono: 'error', icono: 'alerta', titulo: 'Tarea vencida: Enviar propuesta', descripcion: 'Renovación Britt', to: null }],
      },
      'POST /api/oportunidades/1/estado': {
        status: 200,
        body: { id: 1, titulo: 'Renovación Britt', estado: 'negociacion' },
      },
    });

    render(
      <MemoryRouter>
        <ProveedorInteraccion>
          <ProveedorSesion usuario={{ id: 1, nombre: 'Daniela Mora', rol: 'admin' }}>
            <PaginaCrm />
          </ProveedorSesion>
        </ProveedorInteraccion>
      </MemoryRouter>
    );

    // Métricas y alertas cargadas
    expect(await screen.findByText('Tarea vencida: Enviar propuesta')).toBeDefined();
    expect(await screen.findByText('67 %')).toBeDefined();

    // Columna de Kanban visible
    const columnaPropuesta = await screen.findByRole('region', { name: /propuesta/i });
    expect(within(columnaPropuesta).getByText('Renovación Britt')).toBeDefined();

    // Interacción: abrir el menú de mover y verificar que muestra las transiciones permitidas (negociación y perdida)
    const botonMover = screen.getByRole('button', { name: 'Mover Renovación Britt' });
    fireEvent.click(botonMover);

    const grupoMover = screen.getByRole('group', { name: 'Mover a' });
    const opcionesMover = within(grupoMover).getAllByRole('button').map((b) => b.textContent.toLowerCase());
    expect(opcionesMover.some((t) => t.includes('negociación'))).toBe(true);
    expect(opcionesMover.some((t) => t.includes('perdida'))).toBe(true);
  });
});
