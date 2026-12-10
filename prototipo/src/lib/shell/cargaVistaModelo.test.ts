import { expect, test } from 'bun:test';
import { abrirVistaDiferida, vigilarEsqueleto } from './cargaVistaModelo';

test('la importación y su plazo funcionan sin esperar un fotograma', async () => {
  await expect(abrirVistaDiferida(async () => 'vista')).resolves.toBe('vista');
  await expect(abrirVistaDiferida(() => new Promise(() => {}), 5)).rejects.toThrow('tardó demasiado');
  await expect(abrirVistaDiferida(() => { throw new Error('falló la importación'); })).rejects.toThrow('falló la importación');
  await expect(abrirVistaDiferida(async () => 'reintento')).resolves.toBe('reintento');
});

test('vence un esqueleto persistente y cancela el plazo si se abandona la carga', async () => {
  const avisos: string[] = [];
  const cancelar = vigilarEsqueleto(() => avisos.push('descartada'), 1);
  cancelar();
  await new Promise<void>(resolver => vigilarEsqueleto(() => {
    avisos.push('vencida');
    resolver();
  }, 5));
  expect(avisos).toEqual(['vencida']);
});

test('permite reintentar una importación que termina después de vencer el plazo', async () => {
  let terminar!: (vista: string) => void;
  const importacion = new Promise<string>(resolver => { terminar = resolver; });
  await expect(abrirVistaDiferida(() => importacion, 5)).rejects.toThrow('tardó demasiado');
  terminar('principal');
  await expect(abrirVistaDiferida(() => importacion)).resolves.toBe('principal');
});
