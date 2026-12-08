import { expect, test } from 'bun:test';
import { esPedidoAppEscritorio, pedidoAppEscritorio } from './appsVistaModelo';

test('el pedido del motor conserva el nombre y el alcance escrito para la app de escritorio', () => {
  expect(pedidoAppEscritorio('  Registros ', ' Guarda y exporta los registros. ')).toBe(
    'Construir la app de escritorio «Registros».\n\nGuarda y exporta los registros.',
  );
});

test('la portada reconoce la marca guardada en el criterio del motor', () => {
  expect(esPedidoAppEscritorio(pedidoAppEscritorio('Registros', 'Exportar registros'))).toBe(true);
  expect(esPedidoAppEscritorio('Revisar documentación de la app de escritorio')).toBe(false);
});
