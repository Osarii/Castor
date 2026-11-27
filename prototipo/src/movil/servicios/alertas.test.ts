import { expect, test } from 'bun:test';
import { notificarAvisosNuevos } from './alertas';
import type { AvisoDb } from '../datos/tipos';

test('avisa una vez por id y usuario, también tras repetir el listado de reconexión', async () => {
  const previo = globalThis.localStorage;
  const guardado = new Map<string, string>();
  globalThis.localStorage = {
    getItem: (clave: string) => guardado.get(clave) ?? null,
    setItem: (clave: string, valor: string) => { guardado.set(clave, valor); },
  } as Storage;
  const aviso: AvisoDb = {
    id: 'aviso-nuevo', destinatario_id: 'fde-prueba', trabajo_id: null,
    tipo: 'aprobacion', titulo: 'Quimera', detalle: 'Revisa una fase.',
    resuelto: false, creado: new Date().toISOString(),
  };
  const entregados: string[] = [];
  const entregar = async (a: AvisoDb) => { entregados.push(a.id); return true; };
  try {
    await notificarAvisosNuevos('fde-prueba', [aviso], entregar);
    await notificarAvisosNuevos('fde-prueba', [aviso], entregar);
    await notificarAvisosNuevos('fde-prueba', [{ ...aviso, id: 'resuelto', resuelto: true }], entregar);
    await notificarAvisosNuevos('otro-usuario', [aviso], entregar);
    expect(entregados).toEqual(['aviso-nuevo']);
    expect(JSON.parse(guardado.get('castor.movil.alertas.vistos.fde-prueba')!)).toEqual(['aviso-nuevo']);
  } finally {
    globalThis.localStorage = previo;
  }
});
