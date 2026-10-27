import { describe, it, expect } from 'vitest';
import { render, screen, fireEvent, within } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { GraficoArea } from '../src/components/graficos/GraficoArea.jsx';
import { GraficoBarras } from '../src/components/graficos/GraficoBarras.jsx';
import { ListaPendientes } from '../src/components/layout/ListaPendientes.jsx';
import { Segmentado } from '../src/components/layout/Segmentado.jsx';
import { Metricas } from '../src/components/layout/Metricas.jsx';
import { saludoSegunHora } from '../src/lib/saludo.js';
import PatronTablero from '../src/pages/patrones/PatronTablero.jsx';

const DATOS = [
  { etiqueta: '1 oct', valor: 10 },
  { etiqueta: '2 oct', valor: 30 },
  { etiqueta: '3 oct', valor: 20 },
];

describe('Gráficos y tablero', () => {
  it('GraficoArea es una imagen con título y resumen accesibles', () => {
    render(<GraficoArea datos={DATOS} titulo="Ventas diarias" resumen="Total de 60 en 3 días." />);
    const img = screen.getByRole('img', { name: /ventas diarias/i });
    expect(img.querySelector('desc').textContent).toBe('Total de 60 en 3 días.');
    expect(img.querySelector('.grafico-area-linea').getAttribute('d')).toMatch(/^M/);
  });

  it('GraficoBarras dibuja una barra por dato y los umbrales', () => {
    const { container } = render(
      <GraficoBarras datos={DATOS} titulo="Lotes" resumen="Tres grupos" umbrales={[{ indice: 1, etiqueta: '80' }]} />,
    );
    expect(container.querySelectorAll('.grafico-barra')).toHaveLength(3);
    expect(within(container.querySelector('.grafico-umbral')).getByText('80')).toBeDefined();
  });

  it('Segmentado marca la opción activa con aria-pressed y avisa el cambio', () => {
    let elegido = '7';
    render(
      <Segmentado etiqueta="Periodo" valor="7" onCambio={(v) => { elegido = v; }} opciones={[{ valor: '7', etiqueta: '7 d' }, { valor: '30', etiqueta: '30 d' }]} />,
    );
    const grupo = screen.getByRole('group', { name: 'Periodo' });
    expect(within(grupo).getByRole('button', { name: '7 d' }).getAttribute('aria-pressed')).toBe('true');
    fireEvent.click(within(grupo).getByRole('button', { name: '30 d' }));
    expect(elegido).toBe('30');
  });

  it('ListaPendientes muestra cada pendiente y el texto vacío', () => {
    const { rerender } = render(
      <MemoryRouter>
        <ListaPendientes items={[{ id: 'a', titulo: '3 pagos por aprobar', descripcion: 'Vencen el viernes', to: '/pagos' }]} />
      </MemoryRouter>,
    );
    expect(screen.getByRole('link', { name: /3 pagos por aprobar/i })).toBeDefined();
    rerender(<MemoryRouter><ListaPendientes items={[]} vacio="Todo al día" /></MemoryRouter>);
    expect(screen.getByText('Todo al día')).toBeDefined();
  });

  it('Metricas con numero y formato muestra el valor final (sin animación en pruebas)', () => {
    render(<Metricas metricas={[{ etiqueta: 'Productores', numero: 212, formato: (n) => String(Math.round(n)), serie: [1, 2, 3] }]} />);
    expect(screen.getByText('212')).toBeDefined();
  });

  it('saludoSegunHora cambia con la hora del día', () => {
    expect(saludoSegunHora(new Date(2026, 9, 27, 8))).toBe('Buenos días');
    expect(saludoSegunHora(new Date(2026, 9, 27, 15))).toBe('Buenas tardes');
    expect(saludoSegunHora(new Date(2026, 9, 27, 21))).toBe('Buenas noches');
  });

  it('el patrón Tablero cambia de serie con el control segmentado', () => {
    render(<MemoryRouter><PatronTablero /></MemoryRouter>);
    expect(screen.getByRole('heading', { level: 2, name: 'Ventas de café' })).toBeDefined();
    fireEvent.click(screen.getByRole('button', { name: 'Entregas' }));
    expect(screen.getByRole('heading', { level: 2, name: 'Entregas de productores' })).toBeDefined();
  });
});
