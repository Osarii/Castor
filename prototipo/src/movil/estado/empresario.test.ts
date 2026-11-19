import { beforeEach, describe, expect, test } from 'bun:test';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  aceptarPropuestaEmpresario,
  actualizarResumenEditable,
  borrarAudioEmpresario,
  empresario,
  enviarProblemaEmpresario,
  fijarEtapaEscucha,
  iniciarResumenContar,
  irAntesDeEnviar,
  mostrarResumenEditable,
  reiniciarEmpresario,
  resolverAvisoEmpresario,
} = await import('./empresario.svelte');

describe('flujo móvil del empresario (contar, resumen, borrar audio, enviar y mi trabajo)', () => {
  beforeEach(() => {
    reiniciarEmpresario();
  });

  test('iniciarResumenContar arma el resumen desde las 3 preguntas y extrae palabras clave', () => {
    empresario.respuestas.quitaTiempo = 'Cuadrar ventas e inventario cada semana';
    empresario.respuestas.comoHoy = 'En una libreta y una hoja de Excel';
    empresario.respuestas.queQuisieras = 'Descontar productos al cobrar';

    iniciarResumenContar({
      audio: { nombre: 'nota-ferreteria.webm', duracionSeg: 32, origen: 'voz' },
    });

    expect(empresario.pasoContar).toBe('escuchando');
    expect(empresario.etapaEscucha).toBe('escuchando');
    expect(empresario.resumenEditable).toContain('Cuadrar ventas e inventario');
    expect(empresario.palabrasResaltadas.length).toBeGreaterThan(0);

    fijarEtapaEscucha('entendiendo');
    expect(empresario.etapaEscucha).toBe('entendiendo');
    fijarEtapaEscucha('armando');
    expect(empresario.etapaEscucha).toBe('armando');

    mostrarResumenEditable();
    expect(empresario.pasoContar).toBe('resumen');
  });

  test('actualizarResumenEditable, borrarAudioEmpresario y enviarProblemaEmpresario completan el envío', () => {
    iniciarResumenContar({
      textoDirecto: 'Necesito alertas automáticas de inventario en la ferretería.',
      audio: { nombre: 'voz-maria.m4a', duracionSeg: 25, origen: 'archivo' },
    });
    mostrarResumenEditable();

    actualizarResumenEditable('Necesito alertas automáticas de inventario y ventas diarias.');
    expect(empresario.resumenEditable).toContain('ventas diarias');

    irAntesDeEnviar();
    expect(empresario.pasoContar).toBe('antes_enviar');
    expect(empresario.audioAdjunto?.nombre).toBe('voz-maria.m4a');

    borrarAudioEmpresario();
    expect(empresario.audioAdjunto).toBeNull();
    expect(empresario.audioBorrado).toBe(true);

    const enviado = enviarProblemaEmpresario();
    expect(enviado).toBe(true);
    expect(empresario.pasoContar).toBe('enviado');
    expect(empresario.trabajo.etapa).toBe('recibido');
    expect(empresario.trabajo.resumen).toContain('ventas diarias');
  });

  test('aceptarPropuestaEmpresario y resolverAvisoEmpresario actualizan etapa y avisos', () => {
    expect(empresario.trabajo.etapa).toBe('propuesta');
    aceptarPropuestaEmpresario();
    expect(empresario.trabajo.etapa).toBe('aceptado');
    expect(empresario.trabajo.confirmacion).toContain('Propuesta aceptada');

    const av2 = resolverAvisoEmpresario('emp-aviso-2', 'diario');
    expect(av2?.resuelto).toBe(true);
    expect(av2?.resolucion).toContain('cierre diario');
    expect(empresario.avisos.every((a) => a.resuelto)).toBe(true);
  });
});
