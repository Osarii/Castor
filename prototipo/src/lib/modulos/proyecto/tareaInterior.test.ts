import { expect, test } from 'bun:test';
import type { ObjetivoPersistente, TareaObjetivo } from '$lib/servicios/objetivos';
import { accionReanudarProyecto } from '../persistente/modelo';
import { accionAvisoChat, decisionTarea, numeroFase } from './tareaInterior';

const fase: TareaObjetivo = {
  id: 'fase', estado: 'pendiente', motivo: '', criterio: '',
  intentos: 0, intentos_agente: 0, intentos_totales: 0,
  revision_manual: true, agentes: [], depende_de: [], archivos_aceptacion: [],
};

const objetivo: ObjetivoPersistente = {
  id: 'tarea', titulo: 'Tarea', estado: 'pausado', pausado: true, cancelado: false,
  vencido: false, creado_en: '', avisos: [], invocaciones_reservadas: 0, revision_plan: 0,
  politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 3, sustituciones: 0, estancamiento: 1 },
  tareas: [fase],
};

test('el aviso de la tarea elige una sola fase y expresa el motivo legible', () => {
  const tarea: ObjetivoPersistente = { ...objetivo, tareas: [
    { ...fase, id: 'sin-base', depende_de: ['otra'] },
    { ...fase, id: 'en-espera', estado: 'esperando_aprobacion', motivo: 'AUDITOR_BLOCK: informe largo' },
    { ...fase, id: 'otra', estado: 'esperando_aprobacion' },
  ] };
  const decision = decisionTarea(tarea);
  expect(decision).toMatchObject({
    id: 'en-espera', numero: 2, accion: 'aprobar',
    motivo: 'La revisión encontró un problema que impide continuar.',
  });
  expect(numeroFase(tarea, decision)).toBe(2);
  expect(decisionTarea({ ...tarea, cancelado: true })).toBeNull();
  expect(decisionTarea({ ...tarea, vencido: true })).toBeNull();
});

test('el aviso conserva los pasos previos y la reanudación desde checkpoint', () => {
  expect(decisionTarea({ ...objetivo, tareas: [{ ...fase, depende_de: ['falta'] }] })).toBeNull();
  // La revisión a medias se avisa y solo lleva a la fase: no gasta cuota sola.
  expect(decisionTarea({ ...objetivo, tareas: [{ ...fase, estado: 'auditoria_incompleta' }] })?.accion).toBe('revisar');
  expect(decisionTarea({ ...objetivo, tareas: [{ ...fase, estado: 'bloqueada' }] })?.accion).toBe('revisar');
  const parcial = { ...fase, estado: 'parcial' as const, motivo: 'SILENCIO: agente detenido' };
  expect(decisionTarea({ ...objetivo, tareas: [parcial] })?.accion).toBe('reintentar');
  expect(decisionTarea({ ...objetivo, tareas: [{ ...parcial, checkpoint: { run_id: 'intento' } }] })?.accion).toBe('reintentar');
  expect(decisionTarea({ ...objetivo, estado: 'esperando_operador', tareas: [
    { ...fase, estado: 'verificada', rama_fase: 'castor/fase/test', commit_fase: 'a'.repeat(40) },
  ] })).toMatchObject({ accion: 'revisar', motivo: 'La fase está verificada y pendiente de integrar.' });
});

test('el aviso se monta en la barra compartida, fuera de las pestañas', async () => {
  const leer = (ruta: string) => Bun.file(new URL(ruta, import.meta.url)).text();
  const [proyecto, chat, ventana, fases] = await Promise.all([
    leer('./Proyecto.svelte'), leer('../chat/VistaChat.svelte'), leer('../../shell/Principal.svelte'),
    leer('../persistente/FasesResumen.svelte'),
  ]);
  expect(proyecto.match(/<TarjetaAprobacion\b/g)).toHaveLength(1);
  expect(proyecto.indexOf('<TarjetaAprobacion')).toBeLessThan(proyecto.indexOf('class="cuerpo-proyecto"'));
  for (const vista of [chat, ventana, fases]) expect(vista).not.toMatch(/<TarjetaAprobacion\b|Esta tarea te necesita/);
});

test('Reanudar proyecto aparece solo en pausa y llama a continuar con el ID del objetivo', async () => {
  const llamadas: Array<[string, true]> = [];
  const continuar = async (id: string, confirmado: true) => { llamadas.push([id, confirmado]); };
  const accion = accionReanudarProyecto(objetivo, continuar);
  expect(accion?.texto).toBe('Reanudar proyecto');
  await accion?.ejecutar();
  expect(llamadas).toEqual([['tarea', true]]);
  for (const cambio of [{ pausado: false }, { cancelado: true }, { vencido: true }]) {
    expect(accionReanudarProyecto({ ...objetivo, ...cambio }, continuar)).toBeNull();
  }
});

test('el aviso de chat reanuda el proyecto incluso con una acción de fase antigua o sin fase seleccionada', async () => {
  const llamadas: unknown[][] = [];
  const acciones = {
    continuar: async (id: string, confirmado: true) => { llamadas.push(['proyecto', id, confirmado]); },
    fase: async () => { llamadas.push(['fase']); },
    aprobar: async () => { llamadas.push(['aprobar']); },
    revisar: () => { llamadas.push(['revisar']); },
  };
  for (const accion of ['aprobar', 'reanudar', 'revisar'] as const) {
    const aviso = accionAvisoChat(objetivo, { id: 'fase', accion }, acciones);
    expect(aviso?.texto).toBe('Reanudar proyecto');
    await aviso?.ejecutar();
  }
  await accionAvisoChat(objetivo, null, acciones)?.ejecutar();
  expect(llamadas).toEqual(Array.from({ length: 4 }, () => ['proyecto', 'tarea', true]));
});
