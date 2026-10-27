import { describe, it, expect, afterEach, beforeAll } from 'vitest';
import { render, screen, within, fireEvent } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { mockFetch } from './helpers/mockFetch.js';
import { ProveedorInteraccion } from '../src/components/app/Interaccion.jsx';
import { ProveedorSesion } from '../src/components/app/Sesion.jsx';
import { PaginaFacturacion } from '../src/modulos/facturacion/modulo.jsx';


beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function mockShowModal() { this.open = true; };
  HTMLDialogElement.prototype.close = function mockClose() { this.open = false; };
});
let restaurar = null;
afterEach(() => {
  restaurar?.();
  restaurar = null;
});

const FACTURAS = [
  {
    id: 1,
    numero: 'FAC-0001',
    cliente: 'Coope Tarrazú',
    cliente_cedula: '3-004-112233',
    fecha_emision: '2026-09-01',
    fecha_vencimiento: '2026-10-01',
    estado: 'emitida',
    total: 96050,
    saldo: 96050,
    vencida: 1,
  },
];

describe('módulo facturación', () => {
  it('muestra métricas, alertas de vencimiento, listado y cálculo dinámico al agregar líneas', async () => {
    restaurar = mockFetch({
      'GET /api/facturas?todos=1': { status: 200, body: { datos: FACTURAS, total: 1, pagina: 1, porPagina: 1000, paginas: 1 } },
      'GET /api/facturas?pagina=1&porPagina=15&dir=asc': { status: 200, body: { datos: FACTURAS, total: 1, pagina: 1, porPagina: 15, paginas: 1 } },
      'GET /api/facturacion-resumen': {
        status: 200,
        body: { por_cobrar: 96050, vencido: 96050, cobrado_mes: 50000, facturas_emitidas: 1 },
      },
      'GET /api/facturacion-alertas': {
        status: 200,
        body: [{ id: 'factura_vencida-1', tono: 'error', icono: 'alerta', titulo: 'FAC-0001 vencida · Coope Tarrazú', descripcion: 'Saldo: ₡96050', to: null }],
      },
      'GET /api/clientes-fact?todos=1': {
        status: 200,
        body: { datos: [{ id: 1, nombre: 'Coope Tarrazú', identificacion: '3-004-112233' }] },
      },
      'GET /api/servicios?todos=1': {
        status: 200,
        body: { datos: [{ id: 1, nombre: 'Mantenimiento preventivo', precio_unitario: 50000, aplica_iva: 1 }] },
      },
    });

    render(
      <MemoryRouter>
        <ProveedorInteraccion>
          <ProveedorSesion usuario={{ id: 1, nombre: 'Daniela Mora', rol: 'admin' }}>
            <PaginaFacturacion />
          </ProveedorSesion>
        </ProveedorInteraccion>
      </MemoryRouter>
    );

    // Métricas y alertas
    expect(await screen.findByText('FAC-0001 vencida · Coope Tarrazú')).toBeDefined();
    expect(screen.getByText('FAC-0001')).toBeDefined();

    // Interacción: Abrir modal de nueva factura
    fireEvent.click(screen.getByRole('button', { name: 'Nueva factura' }));

    const dialogo = await screen.findByRole('dialog', { name: 'Nueva factura' });
    expect(dialogo).toBeDefined();

    // Comprobar que existe la primera línea e interactuar agregando una segunda línea
    const botonAgregarLinea = within(dialogo).getByRole('button', { name: '+ Agregar línea' });
    fireEvent.click(botonAgregarLinea);

    // Escribir cantidad y precio en la primera línea
    const inputCantidad = within(dialogo).getByRole('spinbutton', { name: 'Cantidad fila 1' });
    const inputPrecio = within(dialogo).getByRole('spinbutton', { name: 'Precio unitario fila 1' });
    const inputDesc = within(dialogo).getByRole('textbox', { name: 'Descripción fila 1' });

    fireEvent.change(inputDesc, { target: { value: 'Consultoría TI' } });
    fireEvent.change(inputCantidad, { target: { value: '2' } });
    fireEvent.change(inputPrecio, { target: { value: '10000' } });

    // 2 * 10.000 = 20.000 + 13% IVA (2.600) = 22.600
    // Verificamos que el total calculado se refleje en pantalla
    expect(within(dialogo).getAllByText(/22\.600|22 600/).length).toBeGreaterThanOrEqual(1);
  });
});
