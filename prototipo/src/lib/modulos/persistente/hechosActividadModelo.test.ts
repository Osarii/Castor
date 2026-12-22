import { expect, test } from 'bun:test';
import type { PasoActividadRust } from '$lib/servicios/vistaFases';
import { HechosActividad, hechoDeActividad, lenguajeLlano, resumenPruebas } from './hechosActividadModelo';
import { RegistroActividad } from './actividadVisibleModelo';

const paso = (datos: Partial<PasoActividadRust> = {}): PasoActividadRust => ({
  id: 'interno', tipo: 'salida', titulo: 'codex · implementer', fallo: false, en_curso: false, ...datos,
});

test('agrupa hechos repetidos incluso entre páginas, sin exponer los eventos', () => {
  const modelo = new RegistroActividad();
  const archivo = paso({ tipo: 'archivo', ruta: 'src/datos/tickets.ts', en_curso: true, cuerpo: '{"type":"patch"}' });
  modelo.agregar([archivo]);
  modelo.agregar([{ ...archivo, id: 'otro' }]);
  expect(modelo.resumen()).toEqual({ hechos: ['Escribió src/datos/tickets.ts (2 veces)'], restantes: 0 });
  expect(modelo.pagina().grupos[0].eventos).toHaveLength(2);
});

test('resume pruebas reales aunque la invocación exterior siga activa', () => {
  const cuerpo = JSON.stringify({ type: 'item.completed', item: { type: 'command_execution',
    command: 'rtk bun test', status: 'completed', aggregated_output: '\u001b[32m23 pass\u001b[0m\n0 fail' } });
  expect(hechoDeActividad(paso({ cuerpo, en_curso: true })))
    .toBe('Corrió las pruebas: 23 pasaron, 0 fallaron');
  expect(resumenPruebas('23 passed\n0 failed')).toBe('Corrió las pruebas: 23 pasaron, 0 fallaron');
  expect(resumenPruebas('pruebas iniciadas')).toBe('');
});

test('omite eventos vacíos, parciales y mensajes que solo citan resultados de pruebas', () => {
  for (const datos of [ {}, { cuerpo: '' }, { cuerpo: '23 pass\n0 fail', en_curso: true },
    { cuerpo: JSON.stringify({ type: 'item.started', item: { aggregated_output: '23 pass\n0 fail' } }) },
    { cuerpo: JSON.stringify({ type: 'agent_message', text: '23 pass\n0 fail' }) },
    { cuerpo: JSON.stringify({ type: 'command_execution', command: 'cat test.txt', status: 'in_progress', aggregated_output: '23 pass\n0 fail' }) },
  ]) expect(hechoDeActividad(paso(datos))).toBe('');
});

test('resume la revisión y limita la lista a ocho hechos', () => {
  const modelo = new HechosActividad();
  modelo.agregar([paso({ cuerpo: JSON.stringify({ reviewed_files: Array.from({ length: 18 }, (_, i) => `src/${i}.ts`) }) })]);
  modelo.agregar(Array.from({ length: 12 }, (_, i) => paso({ tipo: 'archivo', ruta: `src/${i}.ts` })));
  expect(modelo.resumen().hechos[0]).toBe('Revisó 18 archivos');
  expect(modelo.resumen().hechos).toHaveLength(8);
  expect(modelo.resumen().restantes).toBe(5);
});

test('ningún hecho deja pasar roles, comandos, metadatos o rutas internas', () => {
  const modelo = new HechosActividad();
  for (const ruta of ['fiber/datos.ts', '.fiber-tmp/x', 'src/implementer.ts', 'src/rtk.ts', 'ts', '../secreto', '/tmp/privado']) {
    modelo.agregar([paso({ tipo: 'archivo', ruta })]);
  }
  modelo.agregar([paso({ cuerpo: '{"type":"item.completed","ts":123,"truncado":true}' })]);
  expect(modelo.resumen().hechos).toEqual([]);
  for (const texto of ['rtk bun test', '{"type": "item.completed"}', 'fiber/privado', '.fiber-tmp/x', 'ts: 12']) {
    expect(lenguajeLlano(texto)).toBe('No se pudo completar este paso. Vuelve a intentarlo.');
  }
});

test('las pruebas no quedan ocultas detrás de los archivos cambiados', () => {
  const modelo = new HechosActividad();
  modelo.agregar(Array.from({ length: 20 }, (_, i) => paso({ tipo: 'archivo', ruta: `src/${i}.ts` })));
  modelo.agregar([paso({ cuerpo: '23 pass\n0 fail' })]);
  expect(modelo.resumen().hechos[0]).toBe('Corrió las pruebas: 23 pasaron, 0 fallaron');
  expect(modelo.resumen().hechos).toHaveLength(8);
});

test('las superficies de actividad no ofrecen abrir ni copiar eventos crudos', async () => {
  for (const ruta of ['./RegistroActividad.svelte', './DetalleTecnico.svelte', './ActividadEnVivo.svelte',
    './LineaTiempoTraza.svelte', './EvidenciaVisibleFase.svelte', './ModalEventos.svelte',
    '../../ui/DetalleTecnicoTraza.svelte', '../../shell/FalloVista.svelte']) {
    const fuente = await Bun.file(new URL(ruta, import.meta.url)).text();
    expect(fuente).not.toMatch(/Ver registro|Ver detalle técnico|Copiar detalle|<pre\b|JSON\.stringify/);
  }
  const fases = await Bun.file(new URL('./FasesResumen.svelte', import.meta.url)).text();
  expect(fases).not.toMatch(/Ver registro|Ver detalle técnico|Copiar detalle|registroTraza|pasoVivo\.agente \? 'agente'/);
});

test('la palabra auditoría no se confunde con el rol auditor', () => {
  expect(lenguajeLlano('La fase pasó las pruebas y la auditoría.')).toBe('La fase pasó las pruebas y la auditoría.');
  expect(lenguajeLlano('auditor: PASS')).toBe('No se pudo completar este paso. Vuelve a intentarlo.');
});
