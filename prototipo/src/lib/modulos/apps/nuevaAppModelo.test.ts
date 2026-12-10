import { describe, expect, test } from 'bun:test';
import type { EstadoCarpeta } from '$lib/layout/nuevaTareaModelo';
import {
  esPedidoApp,
  normalizarNombreCarpeta,
  pedidoApp,
  plantillaATipoApp,
  resolverCarpetaLibre,
  rutaCarpetaApp,
  rutaVisibleApp,
  tipoAppATipoProyecto,
} from './nuevaAppModelo';

describe('modelo de nueva app', () => {
  test('normaliza el nombre de carpeta a minúsculas, sin tildes y con guiones', () => {
    expect(normalizarNombreCarpeta('Control de Gastos 2026!')).toBe('control-de-gastos-2026');
    expect(normalizarNombreCarpeta('  Nómina & Facturación (CR)  ')).toBe('nomina-facturacion-cr');
    expect(normalizarNombreCarpeta('Año Nuevo / Niñez')).toBe('ano-nuevo-ninez');
    expect(normalizarNombreCarpeta('   ---   ')).toBe('mi-app');
  });

  test('resuelve sufijos -2 y -3 cuando la carpeta automática existe y no está vacía', async () => {
    const estados: Record<string, EstadoCarpeta> = {
      '/Users/jared/Quimera/Apps/notas': 'repositorio',
      '/Users/jared/Quimera/Apps/notas-2': 'sin_git',
      '/Users/jared/Quimera/Apps/notas-3': 'no_existe',
    };
    const libre = await resolverCarpetaLibre('/Users/jared', 'Notas', async (ruta) => estados[ruta] ?? 'no_existe');
    expect(libre).toBe('/Users/jared/Quimera/Apps/notas-3');

    const vacia = await resolverCarpetaLibre('/Users/jared', 'Agenda', async () => 'vacia');
    expect(vacia).toBe(rutaCarpetaApp('/Users/jared', 'Agenda', 1));
  });

  test('formatea la ruta visible con virgulilla cuando está dentro del directorio del usuario', () => {
    expect(rutaVisibleApp('', '/Users/jared', 'Mi App', false)).toBe('~/Quimera/Apps/mi-app');
    expect(rutaVisibleApp('/Users/jared/Quimera/Apps/mi-app-2', '/Users/jared', 'Mi App', false)).toBe(
      '~/Quimera/Apps/mi-app-2',
    );
    expect(rutaVisibleApp('/Users/jared/Proyectos/propia', '/Users/jared', 'Mi App', true)).toBe('~/Proyectos/propia');
    expect(rutaVisibleApp('/tmp/otra', '/Users/jared', 'Mi App', true)).toBe('/tmp/otra');
  });

  test('construye el pedido con y sin tipo y reconoce marcas nueva y vieja', () => {
    expect(pedidoApp('  Registros ', ' Guarda y exporta los registros. ')).toBe(
      'Construir la app «Registros».\n\nGuarda y exporta los registros.',
    );
    expect(pedidoApp('Registros', 'Guarda datos locales.', 'auto')).toBe(
      'Construir la app «Registros».\n\nGuarda datos locales.',
    );
    expect(pedidoApp('Registros', 'Guarda datos locales.', 'escritorio')).toBe(
      'Construir la app «Registros».\nTipo de app: escritorio\n\nGuarda datos locales.',
    );
    expect(pedidoApp('Facturador', 'Expone endpoints REST.', 'api')).toBe(
      'Construir la app «Facturador».\nTipo de app: API o servicio\n\nExpone endpoints REST.',
    );

    expect(esPedidoApp(pedidoApp('Registros', 'Exportar'))).toBe(true);
    expect(esPedidoApp('Construir la app de escritorio «Legacy».\n\nDetalle')).toBe(true);
    expect(esPedidoApp('Revisar documentación de la app')).toBe(false);
  });

  test('mapea el tipo de app al tipoProyecto de revisión', () => {
    expect(tipoAppATipoProyecto('auto')).toBeUndefined();
    expect(tipoAppATipoProyecto('web')).toBe('sitio_web');
    expect(tipoAppATipoProyecto('escritorio')).toBe('app_escritorio');
    expect(tipoAppATipoProyecto('movil')).toBe('app_movil');
    expect(tipoAppATipoProyecto('api')).toBe('api');
    expect(tipoAppATipoProyecto('terminal')).toBe('otro');
  });

  test('mapea cada plantilla de Apps a su tipo de app', () => {
    expect(plantillaATipoApp('web-estatica')).toBe('web');
    expect(plantillaATipoApp('web-servidor')).toBe('web');
    expect(plantillaATipoApp('escritorio')).toBe('escritorio');
    expect(plantillaATipoApp('android')).toBe('movil');
    expect(plantillaATipoApp('consola')).toBe('terminal');
    expect(plantillaATipoApp('desconocida')).toBe('auto');
  });
});
