import { expect, test } from 'bun:test';
import { colorEstado } from './estadoColorModelo';

test('cada estado usa el token compartido y actividad difiere de verificación', () => {
  for (const [estados, token] of [
    [['verificada', 'integrada', 'hecha', 'verificado'], '--ok'],
    [['en_curso', 'En curso', 'enCurso', 'trabajando'], '--traza-en-curso'],
    [['pendiente', 'desconocido'], '--txt2'],
    [['detenida', 'Requiere atención', 'esperando_aprobacion', 'bloqueada'], '--atn'],
    [['fallida', 'fallida_auditoria', 'error'], '--rojo'],
    [['descartada'], '--txt3'],
  ] as const) for (const estado of estados) expect(colorEstado(estado)).toBe(`var(${token})`);
  expect(colorEstado('en_curso')).not.toBe(colorEstado('verificada'));
});

test('Fases, Portada y Hoy consumen el mismo mapa', async () => {
  for (const ruta of ['../modulos/persistente/FasesResumen.svelte', '../modulos/proyecto/FasesPortada.svelte',
    '../modulos/proyecto/TiraFasesProyecto.svelte', '../modulos/hoy/AvanceHoy.svelte']) {
    const fuente = await Bun.file(new URL(ruta, import.meta.url)).text();
    expect(fuente).toContain('colorEstado(');
  }
});
