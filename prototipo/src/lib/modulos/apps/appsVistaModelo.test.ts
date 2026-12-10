import { expect, test } from 'bun:test';
import { esPedidoApp, pedidoApp } from './appsVistaModelo';

test('el pedido del motor conserva el nombre, el tipo opcional y el alcance escrito para la app', () => {
  expect(pedidoApp('  Registros ', ' Guarda y exporta los registros. ')).toBe(
    'Construir la app «Registros».\n\nGuarda y exporta los registros.',
  );
  expect(pedidoApp('Registros', 'Guarda y exporta.', 'escritorio')).toBe(
    'Construir la app «Registros».\nTipo de app: escritorio\n\nGuarda y exporta.',
  );
});

test('la portada reconoce la marca nueva y la anterior guardadas en el criterio del motor', () => {
  expect(esPedidoApp(pedidoApp('Registros', 'Exportar registros'))).toBe(true);
  expect(esPedidoApp('Construir la app de escritorio «Registros».\n\nExportar registros')).toBe(true);
  expect(esPedidoApp('Revisar documentación de la app de escritorio')).toBe(false);
});
