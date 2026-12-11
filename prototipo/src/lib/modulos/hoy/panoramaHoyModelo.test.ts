import { expect, test } from 'bun:test';
import type { Proyecto } from '$lib/tipos';
import type { TareaVisible } from '$lib/estado';
import type { EventoObjetivo, TareaObjetivo } from '$lib/modulos/persistente/contrato';
import type { CierreProyecto } from '$lib/modulos/proyecto/cierre/recorridoModelo';
import { verificacionesDesdeBitacora } from '$lib/shell/actividadModelo';
import { comandoTeclado } from '$lib/shell/armazonModelo';
import { colaDeVerificaciones } from './colaHoyModelo';
import { actividadHoy, atencionHoy, avanceHoy, estadoHoy, fasesEnCurso, lineaHoy, proyectosHoy, saludoHoy, segmentosAvanceHoy, ultimoPasoHoy, vigilarBrilloHoy } from './panoramaHoyModelo';

const hoy = new Date(2026, 11, 9, 14);
const ayer = new Date(2026, 11, 8, 23);
const antes = new Date(2026, 11, 4, 8);
const proyecto = { id: 'proyecto', nombre: 'Generador' } as Proyecto;
const importado = { id: 'github', nombre: 'Repositorio importado' } as Proyecto;

function fase(n: number, estado: TareaObjetivo['estado'], extra: Partial<TareaObjetivo> = {}) {
  return { id: `fase-${n}`, estado, motivo: '', ...extra } as TareaObjetivo;
}

function tarea(id: string, fases: TareaObjetivo[], estado: TareaVisible['estado'] = 'necesita', extra = {}) {
  return { id, proyecto, estado, objetivo: { id, creado_en: antes.toISOString(), tareas: fases, ...extra } } as TareaVisible;
}

function evento(tipo: string, fecha: Date, fases: TareaObjetivo[]): EventoObjetivo {
  return { tipo, fecha: fecha.toISOString(), documento: { tareas: fases.map(({ id, plan_fase, ...f }) =>
    ({ ...f, entrada: { id, plan_fase } })) } };
}

const terminada = { estado: 'terminado', terminado_en: hoy.toISOString() } as CierreProyecto;

test('la frase y el orbe reflejan trabajo concurrente, espera, decisión, reposo y lecturas sin datos', () => {
  const curso = tarea('t', [fase(1, 'verificada'), fase(2, 'pendiente'), fase(3, 'en_curso')]);
  expect(saludoHoy(9)).toBe('Buenos días');
  expect(saludoHoy(14)).toBe('Buenas tardes');
  expect(saludoHoy(19)).toBe('Buenas noches');
  expect(estadoHoy([curso], 0, true)).toEqual({
    orbe: 'segundoPlano', texto: 'Quimera está trabajando en la fase 3 de Generador · 1 de 3 fases listas',
  });
  const simultaneas = tarea('t', [fase(1, 'en_curso'), fase(2, 'en_curso')]);
  expect(fasesEnCurso([simultaneas]).map(f => [f.indice, f.total])).toEqual([[0, 2], [1, 2]]);
  expect(estadoHoy([simultaneas], 0, true).texto).toContain('2 fases');
  const espera = tarea('q', [fase(1, 'pendiente', { espera_cuota: { agente: 'codex', hasta_unix: 1 } })]);
  expect(estadoHoy([espera], 0, true)).toEqual({ orbe: 'esperando', texto: 'La fase 1 de Generador espera cuota' });
  expect(estadoHoy([], 1, true).texto).toBe('Una tarea espera tu decisión');
  expect(estadoHoy([], 0, true).orbe).toBe('reposo');
  expect(estadoHoy([], 0, true, 1)).toEqual({ orbe: 'segundoPlano', texto: 'Hay un agente trabajando' });
  expect(estadoHoy([], 0, false).texto).toContain('sin datos actualizados');
});

test('la actividad en vivo da etapa, agente y tiempo, con causa real del último paso fallido', () => {
  expect(fasesEnCurso([])).toEqual([]);
  expect(actividadHoy(undefined, undefined, 5000).tiempo).toBeUndefined();
  expect(actividadHoy({ paso_vivo: { tipo: 'invocacion', agente: 'codex', rol: 'implementer', inicio_ms: 1000 } }, 0, 65000))
    .toEqual({ agente: 'Codex', etapa: 'Implementando', tiempo: '1:05', desdePaso: false });
  expect(actividadHoy({ paso_vivo: { tipo: 'pruebas', agente: null, rol: null, inicio_ms: 1000 } }, undefined, 2500))
    .toMatchObject({ etapa: 'Probando', tiempo: '0:01', desdePaso: true });
  expect(ultimoPasoHoy([])).toBeUndefined();
  const fallo = { id: 'x', tipo: 'comando', titulo: 'Ejecutó pruebas', codigo_salida: 127, cuerpo: 'command not found: bun', fallo: true, en_curso: false };
  expect(ultimoPasoHoy([fallo, { ...fallo, id: 'y', en_curso: true }])?.fallo?.causa).toContain('Falta `bun`');
});

test('proyectos con o sin tareas muestran avance real, pausa y recorridos listos del cierre', () => {
  const verificadas = [fase(1, 'verificada', { integrada_en: 'abcd1234' })];
  const completada = tarea('fin', verificadas, 'hecha', { estado: 'verificado' });
  expect(proyectosHoy([proyecto, importado], [], {}, {}).map(p => p.estado)).toEqual(['Sin fases registradas', 'Sin fases registradas']);
  expect(proyectosHoy([proyecto], [completada], {}, {})[0]).toMatchObject({ estado: 'Fases integradas', accion: 'Ir a la fase' });
  expect(proyectosHoy([proyecto], [completada], {}, { fin: { ...terminada, estado: 'recorrido' } })[0].terminada).toBeUndefined();
  expect(proyectosHoy([proyecto], [completada], {}, { fin: terminada })[0]).toMatchObject({
    estado: 'Terminado', accion: 'Ver recorrido', fechaCierre: +hoy, terminada: completada,
  });
  const pausada = tarea('p', [fase(1, 'pendiente')], 'dormida', { pausado: true, estado: 'pausado' });
  expect(proyectosHoy([proyecto], [pausada], {}, {})[0]).toMatchObject({ estado: 'Pausado', accion: 'Reanudar' });
  expect(avanceHoy([tarea('t', [...verificadas, fase(2, 'verificada'), fase(3, 'pendiente'), fase(4, 'fallida'), fase(5, 'descartada')])]))
    .toEqual({ integradas: 1, verificadas: 1, enCurso: 0, pendientes: 1, fallidas: 1, descartadas: 1 });
});

test('tres días sin actividad apartan decisiones antiguas sin ocultar fases activas ni esperas', () => {
  const vieja = tarea('vieja', [fase(1, 'pendiente')], 'necesita', { estado: 'en_curso' });
  const reciente = tarea('reciente', [fase(1, 'esperando_aprobacion')]);
  const activa = tarea('activa', [fase(1, 'en_curso')], 'trabajando');
  const cuota = tarea('cuota', [fase(1, 'pendiente', { espera_cuota: { agente: 'codex', hasta_unix: +hoy / 1000 + 1 } })], 'dormida');
  const cancelada = tarea('cancelada', [fase(1, 'descartada')], 'error', { cancelado: true });
  const desconocida = tarea('sin-fecha', [], 'necesita', { creado_en: '' });
  const historia = { reciente: verificacionesDesdeBitacora([evento('pausar', ayer, reciente.objetivo.tareas)]) };
  expect(atencionHoy([vieja, reciente, activa, cuota, cancelada, desconocida], historia, +hoy))
    .toEqual({ decisiones: [reciente, desconocida], antiguas: [vieja] });
  expect(atencionHoy([], {}, +hoy)).toEqual({ decisiones: [], antiguas: [] });
});

test('la barra reparte las fases y distingue el trabajo activo de las fases pendientes o pausadas', () => {
  const integradas = tarea('listas', [fase(1, 'verificada', { integrada_en: 'abc' }), fase(2, 'verificada', { integrada_en: 'def' })]);
  const activa = tarea('activa', [fase(1, 'en_curso')]);
  const pausada = tarea('pausada', [fase(1, 'en_curso')], 'dormida', { pausado: true });
  expect(segmentosAvanceHoy(avanceHoy([integradas, activa, pausada]))).toEqual({ porcentaje: 50, partes: [
    { estado: 'integradas', activa: false, animacion: 'completada', etiqueta: 'integradas', valor: 2, inicio: 0, fraccion: .5 },
    { estado: 'enCurso', activa: true, animacion: 'en-curso', etiqueta: 'en curso', valor: 1, inicio: .5, fraccion: .25 },
    { estado: 'pendientes', activa: false, animacion: 'ninguna', etiqueta: 'pendientes', valor: 1, inicio: .75, fraccion: .25 },
  ] });
  expect(segmentosAvanceHoy(avanceHoy([integradas])).porcentaje).toBe(100);
  expect(segmentosAvanceHoy(avanceHoy([]))).toEqual({ porcentaje: 0, partes: [] });
});

test('cada estado declara su animación y deja estáticas las fases en cola, fallidas y descartadas', () => {
  const avance = avanceHoy([tarea('t', [fase(1, 'verificada', { integrada_en: 'abc' }),
    fase(2, 'verificada'), fase(3, 'en_curso'), fase(4, 'pendiente'), fase(5, 'fallida'), fase(6, 'descartada')])]);
  expect(segmentosAvanceHoy(avance).partes.map(({ estado, animacion }) => [estado, animacion])).toEqual([
    ['integradas', 'completada'], ['verificadas', 'completada'], ['enCurso', 'en-curso'],
    ['fallidas', 'ninguna'], ['pendientes', 'ninguna'], ['descartadas', 'ninguna'],
  ]);
});

test('el brillo sigue sin foco, solo se pausa al ocultar el documento y retira su oyente', () => {
  const ventana = new EventTarget();
  let enfocada = false;
  let oculta = false;
  const doc = Object.assign(new EventTarget(), {
    defaultView: ventana, hasFocus: () => enfocada, documentElement: { hasAttribute: () => true },
  });
  Object.defineProperty(doc, 'hidden', { get: () => oculta });
  const acciones: string[] = [];
  const retirar = vigilarBrilloHoy({ pause: () => acciones.push('pausa'), play: () => acciones.push('reproduce') }, doc as unknown as Document);
  ventana.dispatchEvent(new Event('blur'));
  doc.dispatchEvent(new Event('visibilitychange'));
  oculta = true;
  doc.dispatchEvent(new Event('visibilitychange'));
  enfocada = true;
  ventana.dispatchEvent(new Event('focus'));
  oculta = false;
  doc.dispatchEvent(new Event('visibilitychange'));
  retirar();
  doc.dispatchEvent(new Event('visibilitychange'));
  ventana.dispatchEvent(new Event('blur'));
  expect(acciones).toEqual(['reproduce', 'reproduce', 'pausa', 'reproduce']);
});

test('las fechas de las tres fases salen de instantáneas de Fiber, incluso con todos los objetivos todavía abiertos', () => {
  const a = fase(1, 'verificada');
  const integrada = { ...a, integrada_en: '112233445566' };
  const b = fase(2, 'verificada', { integrada_en: 'aaaabbbbcccc' });
  const c = fase(3, 'verificada', { integrada_en: 'eeeeffffaaaa' });
  const d = fase(4, 'en_curso');
  const historia = [
    evento('resultado_intento', ayer, [a, d]),
    evento('integracion_fase', ayer, [integrada, d]),
    evento('integracion_fase', hoy, [integrada, b, c, d]),
    evento('intento_reservado', new Date(+hoy + 30_000), [integrada, b, c, d]),
  ];
  const t = tarea('t', [integrada, b, c, d]);
  const resumen = verificacionesDesdeBitacora(historia);
  expect(resumen.fases).toEqual({ 'fase-1': +ayer, 'fase-2': +hoy, 'fase-3': +hoy });
  expect(colaDeVerificaciones([t], { t: resumen }, hoy).recientes.map(f => f.fase.id)).toEqual(['fase-2', 'fase-3', 'fase-1']);
  const sinFecha = { ...evento('resultado_intento', ayer, [a, d]), fecha: 'inválida' };
  expect(verificacionesDesdeBitacora([sinFecha, historia[1]]).fases['fase-1']).toBe(+ayer);
});

test('la línea del día respeta horas, commit, causa de fallo, cuota y fecha real del cierre', () => {
  const minuto = (min: number) => new Date(+hoy + min * 60000);
  const a = fase(1, 'en_curso', { mision: 'm' });
  const b = fase(2, 'en_curso');
  const historial = [
    evento('resultado_intento', ayer, [b]),
    evento('intento_reservado', minuto(-6), [a, b]),
    evento('resultado_intento', minuto(-5), [{ ...a, estado: 'verificada' }, b]),
    evento('integracion_fase', minuto(-4), [{ ...a, estado: 'verificada', integrada_en: 'abcd1234abcd' }, b]),
    evento('resultado_intento', minuto(-3), [fase(2, 'pendiente', { firma_error: 'FAILED', motivo: 'command not found: bun' })]),
    evento('resultado_intento', minuto(-2), [fase(3, 'pendiente', { espera_cuota: { agente: 'codex', hasta_unix: 1 }, motivo: 'Cuota agotada' })]),
  ];
  const t = tarea('t', []);
  const bitacora = { t: verificacionesDesdeBitacora(historial) };
  const eventos = lineaHoy([t], bitacora, { t: terminada }, hoy);
  expect(eventos.map(e => e.tipo)).toEqual(['cierre', 'cuota', 'fallida', 'integrada', 'verificada', 'iniciada']);
  expect(eventos.find(e => e.tipo === 'integrada')?.detalle).toBe('abcd1234');
  expect(eventos.find(e => e.tipo === 'fallida')?.detalle).toContain('Falta `bun`');
  expect(lineaHoy([t], {}, { t: { ...terminada, terminado_en: null } }, hoy)).toEqual([]);
  expect(lineaHoy([], {}, {}, hoy)).toEqual([]);
});

test('el atajo del botón nuevo coincide con el menú nativo y la alternativa para importar', () => {
  const evento = { key: 'N', code: 'KeyN', metaKey: true, shiftKey: true, altKey: false, ctrlKey: false };
  expect(comandoTeclado(evento, true)).toBe('nuevo-proyecto');
  expect(comandoTeclado({ ...evento, shiftKey: false, key: 'n' }, true)).toBe('agregar-proyecto');
});
