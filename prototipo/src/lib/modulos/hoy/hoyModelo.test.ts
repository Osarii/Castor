import { expect, test } from 'bun:test';
import type { ObjetivoPersistente, TareaObjetivo } from '$lib/modulos/persistente/contrato';
import type { PasoActividadRust } from '$lib/servicios/vistaFases';
import type { Proyecto } from '$lib/tipos';
import { tareasEnHoy, guardarPlegadoHoy, leerPlegadoHoy, limitarTerminadas, llamadasRegistradasHoy, resumenEnCalma, seccionAbierta, actualizarAgentes, agruparTareas, faseActual, faseParaAprobar, fechaHoy, progresoProyecto, type TareaProyecto } from './hoyModelo';

const fase: TareaObjetivo = {
  id: 'fase', criterio: '', estado: 'pendiente', intentos: 0, intentos_agente: 0,
  intentos_totales: 0, depende_de: [], revision_manual: false, archivos_aceptacion: [], agentes: [], motivo: '',
};
const objetivo: ObjetivoPersistente = {
  id: 'registro', titulo: '', estado: 'esperando_operador', pausado: false, cancelado: false, vencido: false,
  creado_en: '', avisos: [], invocaciones_reservadas: 0, revision_plan: 1, tareas: [fase],
  politica: { modo: 'supervisado', intentos_por_agente: 2, intentos_totales: 3, sustituciones: 1, estancamiento: 1 },
};
function tarea(id: string, proyecto: string, tareas: TareaObjetivo[], extra: Partial<ObjetivoPersistente> = {}): TareaProyecto {
  return { id, proyecto: { id: proyecto } as Proyecto, estado: 'necesita', objetivo: { ...objetivo, id, tareas, ...extra } };
}

test('agrupa objetivos por proyecto, cuenta solo fases verificadas y prioriza las que esperan', () => {
  const completada = tarea('a', 'repo-a', [{ ...fase, estado: 'verificada' }]);
  const trabajando = tarea('b', 'repo-a', [{ ...fase, estado: 'en_curso' }, { ...fase, estado: 'esperando_aprobacion' }]);
  const otro = tarea('c', 'repo-b', [{ ...fase, estado: 'verificada' }]);
  const grupos = agruparTareas([completada, trabajando, otro]);
  expect(grupos.get('repo-a')).toEqual([completada, trabajando]);
  expect(progresoProyecto(grupos.get('repo-a')!)).toEqual({ hechas: 1, total: 3 });
  expect(faseActual(grupos.get('repo-a')!)).toBe(2);
  expect(faseActual([completada])).toBe(-1);
  expect(progresoProyecto([])).toEqual({ hechas: 0, total: 0 });
});

test('solo ofrece la autorización directa cuando la acción de la fase está disponible', () => {
  const espera = { ...fase, estado: 'esperando_aprobacion' as const };
  expect(faseParaAprobar(tarea('a', 'repo', [espera]))).toEqual(espera);
  expect(faseParaAprobar(tarea('a', 'repo', [espera], { cancelado: true }))).toBeUndefined();
  expect(faseParaAprobar(tarea('a', 'repo', [{ ...espera, motivo: 'BLOQUEO: revisar' }]))).toBeUndefined();
  expect(faseParaAprobar(tarea('a', 'repo', [{ ...espera, intentos: 3 }]))).toBeUndefined();
  expect(faseParaAprobar(tarea('a', 'repo', [{ ...espera, depende_de: ['anterior'] }]))).toBeUndefined();
  expect(faseParaAprobar(tarea('a', 'repo', [{ ...fase, estado: 'pendiente' }]))).toBeUndefined();
});

test('cuenta agentes de las invocaciones observadas y retira los que terminaron', () => {
  const paso = (tipo: string, titulo: string, en_curso: boolean): PasoActividadRust =>
    ({ id: titulo, tipo, titulo, en_curso, fallo: false });
  const activos = actualizarAgentes(new Map(), [
    paso('salida', 'Codex · implementador', true),
    paso('salida', 'Claude · auditor', true),
    paso('salida', 'Codex · implementador', true),
    paso('edicion', 'Archivo actualizado', true),
  ]);
  expect([...activos.values()]).toEqual([{ nombre: 'Codex', rol: 'implementador' }, { nombre: 'Claude', rol: 'auditor' }]);
  expect(actualizarAgentes(activos, [paso('salida', 'Codex · implementador', true)])).toBe(activos);
  expect([...actualizarAgentes(activos, [paso('fin', 'Codex · implementador', false)]).keys()]).toEqual(['Claude:auditor']);
  expect(activos.size).toBe(2);
});

test('la fecha completa usa una sola mayúscula en español de Costa Rica', () => {
  expect(fechaHoy(new Date(2026, 11, 4, 12))).toBe('Viernes, 4 de diciembre');
});

test('Hoy abre las secciones con registros y deja Terminadas hoy plegada de inicio', () => {
  const plegado = leerPlegadoHoy();
  expect(seccionAbierta(1, plegado.hoy)).toBe(true);
  expect(seccionAbierta(1, plegado['en-curso'])).toBe(true);
  expect(seccionAbierta(2, plegado['terminadas-hoy'])).toBe(false);
  expect(seccionAbierta(0, false)).toBe(false);
  expect(seccionAbierta(0, true)).toBe(false);
});

test('el plegado de Hoy se guarda y se restaura y los valores inválidos conservan los predeterminados', () => {
  const datos = new Map<string, string>();
  const almacen = { getItem: (clave: string) => datos.get(clave) ?? null, setItem: (clave: string, valor: string) => datos.set(clave, valor) };
  const plegado = { hoy: true, 'en-curso': false, 'terminadas-hoy': false };
  guardarPlegadoHoy(plegado, almacen);
  expect(leerPlegadoHoy(almacen)).toEqual(plegado);
  expect(leerPlegadoHoy({ getItem: () => '{"hoy":true,"en-curso":null,"terminadas-hoy":"false"}' }))
    .toEqual({ hoy: true, 'en-curso': false, 'terminadas-hoy': true });
  expect(leerPlegadoHoy({ getItem: () => '{' })).toEqual(leerPlegadoHoy());
});

test('Ver todas aparece a partir del noveno cierre y muestra el resto en el orden original', () => {
  const filas = [9, 8, 7, 6, 5, 4, 3, 2, 1];
  expect(limitarTerminadas(filas, false)).toEqual({ filas: filas.slice(0, 8), verTodas: true });
  expect(limitarTerminadas(filas, true)).toEqual({ filas, verTodas: false });
  expect(limitarTerminadas(filas.slice(0, 8), false).verTodas).toBe(false);
  expect(limitarTerminadas([], false)).toEqual({ filas: [], verTodas: false });
});

test('la tarea que necesita atención tiene prioridad y una autorización en curso conserva su fila', () => {
  const activa = { ...tarea('activa', 'repo', [{ ...fase, estado: 'en_curso' }]), estado: 'trabajando' } as const;
  const atencion = tarea('atencion', 'repo', [{ ...fase, estado: 'en_curso' }]);
  const verificada = { ...activa, id: 'verificada', objetivo: { ...activa.objetivo, estado: 'verificado' } } as const;
  expect(tareasEnHoy([activa, atencion, verificada], {})).toEqual({ necesitan: [atencion], enCurso: [activa] });
  expect(tareasEnHoy([activa, atencion], { activa, atencion })).toEqual({ necesitan: [atencion, activa], enCurso: [] });
  expect(tareasEnHoy([], {})).toEqual({ necesitan: [], enCurso: [] });
});

test('Hoy muestra el resumen sin pendientes y elige el último cierre con fecha comprobada', () => {
  const proyectos = Array.from({ length: 6 }, (_, i) => ({ id: String(i), estadoTexto: 'Proyecto creado' }));
  const verificadas = ['anterior', 'reciente', 'sin fecha'].map(id => tarea(id, 'repo', [], { estado: 'verificado' }));
  const trabajo = tarea('en curso', 'repo', []);
  const fechas = { anterior: 1000, reciente: 2000, 'sin fecha': NaN, 'en curso': 3000 };
  expect(resumenEnCalma(1, proyectos, verificadas, fechas)).toBeNull();
  expect(resumenEnCalma(0, [], [], {})).toEqual({ recientes: [], ultimoCierre: undefined });
  expect(resumenEnCalma(0, proyectos, [...verificadas, trabajo], fechas)).toEqual({
    recientes: proyectos.slice(0, 5), ultimoCierre: { tarea: verificadas[1], fecha: 2000 },
  });
});

test('el bloque de consumo solo cuenta recibos fechados en el día local', () => {
  const hoy = new Date(2026, 11, 6, 12);
  const ayer = new Date(2026, 11, 5, 12).getTime();
  const fila = { run_id: 'run', objetivo_id: null, objetivo_titulo: null, fase: null, fecha: ayer, en_curso: false, invocaciones: 8 };
  const recibos = [hoy.getTime(), hoy.getTime(), ayer, null].map(fecha_ms => ({ agent: 'codex', role: 'implementer', fecha_ms }));
  expect(llamadasRegistradasHoy([{ ...fila, recibos }], hoy)).toBe(2);
  expect(llamadasRegistradasHoy([{ ...fila, recibos: recibos.slice(2) }], hoy)).toBeUndefined();
});
