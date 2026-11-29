import { afterEach, expect, test } from 'bun:test';

if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (valor: unknown) => valor;
const { authFde } = await import('./authEscritorio.svelte');
const { serviciosReales } = await import('$lib/servicios/supabaseEscritorio');
const { servicioEscucha } = await import('$lib/servicios/escucha');
const { crearLanzamientoActual, cargarUltimoLanzamientoActual } = await import('./trabajos.svelte');
afterEach(() => { authFde.usuario = null; });

test('sin consultor, los servicios fallan antes de consultar la nube', async () => {
  const original = globalThis.fetch;
  let consultas = 0;
  globalThis.fetch = (async () => { consultas++; throw new Error('No debe consultar la nube'); }) as unknown as typeof fetch;
  try {
    for (const usuario of [null, { id: 'usuario', nombre: 'Usuario', correo: '', esFde: false }]) {
      authFde.usuario = usuario;
      for (const operacion of [
        () => serviciosReales.listarTrabajos(),
        () => serviciosReales.obtenerPerfilFde(),
        () => serviciosReales.listarAvisos(),
        () => serviciosReales.resolverAviso('aviso', 'resolver'),
        () => serviciosReales.aceptarTrabajo('trabajo'),
        () => serviciosReales.renombrarTrabajo!('trabajo', 'Título'),
        () => serviciosReales.enviarInstruccionTrabajo('trabajo', 'Texto', 'texto'),
        () => serviciosReales.generarCodigoVinculacion(),
        () => serviciosReales.desvincularDispositivo('dispositivo'),
        () => servicioEscucha.listarReportes(),
      ]) await expect(operacion()).rejects.toThrow('administrador');
      expect(await crearLanzamientoActual('trabajo', 'usuario', 'Objetivo', 'trabajo')).toBeNull();
      expect(await cargarUltimoLanzamientoActual('trabajo')).toBeNull();
    }
    expect(consultas).toBe(0);
  } finally { globalThis.fetch = original; }
});
