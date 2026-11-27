import { describe, expect, test } from 'bun:test';
import { bandejaMovil, cifrasMovil } from './resumen';
import type { AvisoDb, TrabajoDb } from '../datos/tipos';

const trabajo = (id: string, estado: TrabajoDb['estado']): TrabajoDb => ({
  id, estado, empresario_id: 'e', fde_id: null, titulo: id, resumen: '',
  reparaciones: 0, creado: '2026-01-01', actualizado: '2026-01-01',
});
const aviso = (id: string, resuelto: boolean, creado: string): AvisoDb => ({
  id, resuelto, creado, destinatario_id: 'f', trabajo_id: null,
  tipo: 'revision', titulo: id, detalle: '',
});

describe('estados del resumen y la bandeja móvil', () => {
  test('sin datos todos los contadores y listas son cero', () => {
    expect(cifrasMovil([], [])).toEqual({ activos: 0, pausados: 0, terminados: 0, pendientes: 0 });
    expect(bandejaMovil([])).toEqual({ pendientes: [], resueltos: [] });
  });

  test('separa trabajos activos, pausados y terminados sin contar avisos resueltos', () => {
    expect(cifrasMovil([
      trabajo('1', 'recibido'), trabajo('2', 'en_marcha'),
      trabajo('3', 'pausado'), trabajo('4', 'terminado'),
    ], [aviso('a', false, '2026-01-01'), aviso('b', true, '2026-01-02')])).toEqual({
      activos: 2, pausados: 1, terminados: 1, pendientes: 1,
    });
  });

  test('pone primero los avisos recientes de cada estado sin alterar la respuesta', () => {
    const origen = [
      aviso('viejo', false, '2026-01-01'),
      aviso('resuelto', true, '2026-01-03'),
      aviso('nuevo', false, '2026-01-04'),
    ];
    const bandeja = bandejaMovil(origen);
    expect(bandeja.pendientes.map((a) => a.id)).toEqual(['nuevo', 'viejo']);
    expect(bandeja.resueltos.map((a) => a.id)).toEqual(['resuelto']);
    expect(origen.map((a) => a.id)).toEqual(['viejo', 'resuelto', 'nuevo']);
  });
});
