import { expect, test } from 'bun:test';
import type { AvancePorPartes, CoberturaPlan, FasePrevista } from '$lib/servicios/vistaFases';
import { guardarAvance, leerAvance, type AvancePlan } from './avancePlanModelo';
import { asignarPunto, editarCriterios, faltaResolver, fasesConRespuestas, hayPlanEnCurso, mensajeAvancePlan, nuevaRevision,
  recuperarPunto, resumenCobertura, retirarPunto, seguirPlanEnCurso, usaPlanPorPartes } from './coberturaPlanModelo';
import { DECIDE_QUIMERA } from './datosNegocioModelo';
import { editarEstructura, explicitarDependencias } from './planFasesModelo';
import { pieNuevaTarea } from '$lib/layout/nuevaTareaModelo';

const plan = (extra: Partial<CoberturaPlan> = {}): CoberturaPlan => ({
  puntos: [1, 2, 3, 4, 5].map(n => ({ id: `F${n}`, texto: n === 4 ? '- Exportá\n  un ZIP\n' : `- Punto ${n}\n`, titulos: [0] })),
  titulos: ['# Taller'],
  fuera: [{ id: 'F5', tipo: 'proceso', motivo: 'Orden de trabajo' }],
  ...extra,
});
/** F1, F2 y F3 cubiertos, F4 olvidado y F5 fuera. */
const tresFases = () => explicitarDependencias([1, 2, 3].map((n): FasePrevista => ({
  id: `fase-${n}`, titulo: `Fase ${n}`, area: 'docs', detalle: '', archivos: [`${n}.md`], pasos: ['Redactar', 'Revisar'],
  criterios: ['Común', `Criterio ${n}`], cubre: [{ punto: `F${n}`, criterio: 2 }],
})));
const faltan = (revision: ReturnType<typeof nuevaRevision>, fases: FasePrevista[]) => resumenCobertura(revision, fases).faltan.map(p => p.id);

test('el umbral se mide en bytes', () => {
  expect(usaPlanPorPartes('á'.repeat(2_000))).toBe(false);
  expect(usaPlanPorPartes('á'.repeat(2_001))).toBe(true);
});

test('asignar agrega el punto como criterio y lo saca de los pendientes', () => {
  const revision = nuevaRevision('pedido', plan());
  const fases = tresFases();
  expect(resumenCobertura(revision, fases)).toMatchObject({ total: 4, cubiertos: 3 });
  expect(faltaResolver(revision, fases)).toBe('Queda 1 punto del pedido sin resolver');
  const listo = asignarPunto(revision, fases, 'F4', 'fase-2');
  expect(listo.fases[1].criterios).toEqual(['Común', 'Criterio 2', 'Exportá un ZIP']);
  expect(listo.fases[1].cubre).toEqual([{ punto: 'F2', criterio: 2 }, { punto: 'F4', criterio: 3 }]);
  expect(listo.fases[0]).toBe(fases[0]);
  expect(resumenCobertura(listo.revision, listo.fases)).toEqual({ total: 4, cubiertos: 4, faltan: [] });
  expect(faltaResolver(listo.revision, listo.fases)).toBe('');
  expect(asignarPunto(revision, fases, 'F4', 'no-existe')).toEqual({ revision, fases });

  const conFuera = asignarPunto(listo.revision, listo.fases, 'F5', 'fase-1');
  expect(conFuera.revision.plan.fuera).toEqual([]);
  expect(resumenCobertura(conFuera.revision, conFuera.fases)).toMatchObject({ total: 5, cubiertos: 5 });
});

test('retirar resuelve el punto y recuperarlo lo vuelve a pedir', () => {
  const retirado = retirarPunto(nuevaRevision('pedido', plan()), 'F4');
  expect(resumenCobertura(retirado, tresFases())).toEqual({ total: 3, cubiertos: 3, faltan: [] });
  expect(faltan(recuperarPunto(retirado, 'F4'), tresFases())).toEqual(['F4']);
  expect(asignarPunto(retirado, tresFases(), 'F4', 'fase-1').revision.retirados).toEqual([]);
});

test('mover, unir y partir conservan la cobertura; quitar devuelve los puntos', () => {
  const revision = retirarPunto(nuevaRevision('pedido', plan()), 'F4');
  const unidas = editarEstructura(tresFases(), 0, 'unir');
  expect(unidas[0].criterios).toEqual(['Común', 'Criterio 1', 'Criterio 2']);
  expect(unidas[0].cubre).toEqual([{ punto: 'F1', criterio: 2 }, { punto: 'F2', criterio: 3 }]);
  const partidas = editarEstructura(unidas, 0, 'partir', 'continuacion');
  expect(partidas[1].cubre).toEqual(partidas[0].cubre);
  expect(faltan(revision, partidas)).toEqual([]);
  expect(faltan(revision, editarEstructura(partidas, 0, 'quitar'))).toEqual([]);
  expect(faltan(revision, editarEstructura(partidas, 2, 'quitar'))).toEqual(['F3']);
  expect(faltan(revision, editarEstructura(tresFases(), 1, 'subir'))).toEqual([]);
});

test('editar criterios sigue al texto y borrar uno deja su punto sin cubrir', () => {
  const [fase] = tresFases();
  expect(editarCriterios(fase, ['Criterio 1', 'Común']).cubre).toEqual([{ punto: 'F1', criterio: 1 }]);
  expect(editarCriterios(fase, ['Común', 'Redacción nueva']).cubre).toEqual([{ punto: 'F1', criterio: 2 }]);
  expect(editarCriterios(fase, ['Común']).cubre).toEqual([]);
  // Dos criterios que terminan iguales no dejan citas repetidas.
  const doble = { ...fase, criterios: ['A', 'A'], cubre: [{ punto: 'F1', criterio: 1 }, { punto: 'F1', criterio: 2 }] };
  expect(editarCriterios(doble, ['A', 'B']).cubre).toEqual([{ punto: 'F1', criterio: 1 }]);
  expect(editarCriterios({ ...fase, cubre: undefined }, ['A'])).toEqual({ ...fase, cubre: undefined, criterios: ['A'] });
});

test('las preguntas que llegan con el plan bloquean hasta responderlas y viajan como criterio', () => {
  const datos_faltantes = [
    { clave: 'moneda', pregunta: '¿Qué moneda usa?', obligatorio: true, fase: 'fase-2' },
    { clave: 'nombre_negocio', pregunta: '¿Cómo se llama?', obligatorio: true },
  ];
  const revision = retirarPunto(nuevaRevision('pedido', plan({ datos: { palabras_skills: [], datos_faltantes } })), 'F4');
  const fases = tresFases();
  expect(faltaResolver(revision, fases)).not.toBe('');
  const respuestas = { moneda: 'Colones', nombre_negocio: DECIDE_QUIMERA };
  expect(faltaResolver({ ...revision, respuestas }, fases)).toBe('');
  const listas = fasesConRespuestas(fases, datos_faltantes, respuestas);
  expect(listas[1].criterios?.at(-1)).toBe('¿Qué moneda usa? Usa este dato de la persona: Colones');
  expect(listas[0].criterios?.at(-1)).toContain('Quimera lo decida');
  expect(listas.map(f => f.cubre)).toEqual(fases.map(f => f.cubre));
});

test('el pie bloquea la creación y dice qué falta mientras haya puntos sin resolver', () => {
  const datos: Parameters<typeof pieNuevaTarea>[1] = {
    crearProyecto: true, carpetaAutomatica: true, proyectoId: '', titulo: 'Taller', repo: '', criterio: 'Inventario',
    estadoCarpeta: '', deteccion: 'lista', planListo: true, planificando: false, creando: false, puedePlanificar: false,
    faltaPlan: faltaResolver(nuevaRevision('pedido', plan()), tresFases()), puedeCrear: false,
  };
  expect(pieNuevaTarea(3, datos)).toEqual({
    falta: 'Queda 1 punto del pedido sin resolver', etiqueta: 'Crear proyecto', deshabilitado: true,
  });
});

const almacen = () => {
  const datos = new Map<string, string>();
  return { setItem: (k: string, v: string) => { datos.set(k, v); }, getItem: (k: string) => datos.get(k) ?? null };
};
const avanceBase: AvancePlan = {
  respuestasNegocio: {}, pregunta: '', fases: [], planificado: '', planificadoStack: '[]', avisoDecisiones: '', error: null,
};

test('el borrador recupera la cobertura, lo resuelto y la etapa', () => {
  const storage = almacen();
  const { revision, fases } = asignarPunto(nuevaRevision('pedido', plan()), tresFases(), 'F4', 'fase-1');
  const avance: AvancePlan = { ...avanceBase, fases, planificado: 'pedido', cobertura: retirarPunto(revision, 'F2'),
    avancePorPartes: { pedido: 'pedido', avance: { etapa: 'faltantes', cantidad: 2 } } };
  guardarAvance('/repo', 'original', avance, storage);
  const reabierto = leerAvance('/repo', 'original', storage);
  expect(reabierto).toEqual(avance);
  expect(mensajeAvancePlan(reabierto!.avancePorPartes!.avance)).toBe('Completando 2 puntos olvidados con la segunda consulta');
});

test('un borrador del método anterior se abre sin su plan y conserva las respuestas', () => {
  const storage = almacen();
  const viejo = { ...avanceBase, fases: tresFases(), planificado: 'pedido', respuestasNegocio: { moneda: 'Colones' },
    revisionRequisitos: { pedido: 'pedido', lista: { requisitos: [], fragmentos: [], contexto: [], titulos: [] } },
    requisitosRetirados: ['R1'], avancePorPartes: { pedido: 'pedido', avance: { etapa: 'detalle', numero: 3, total: 6 } } };
  guardarAvance('/repo', 'original', viejo as unknown as AvancePlan, storage);
  expect(leerAvance('/repo', 'original', storage)).toEqual({ ...avanceBase, respuestasNegocio: { moneda: 'Colones' } });
});

test('al reabrir se recupera la etapa activa sin lanzar otra consulta', async () => {
  const primera: AvancePorPartes[] = [];
  const reabierta: AvancePorPartes[] = [];
  let terminar!: () => void;
  const resultado = seguirPlanEnCurso('ensayo', avanzar => new Promise(resolve => {
    avanzar({ etapa: 'faltantes', cantidad: 4 });
    terminar = () => resolve({ fases: [] });
  }), avance => primera.push(avance));
  await Promise.resolve();
  expect(hayPlanEnCurso('ensayo')).toBe(true);
  const segunda = seguirPlanEnCurso('ensayo', () => { throw new Error('consulta duplicada'); }, avance => reabierta.push(avance));
  expect(primera[0]).toEqual({ etapa: 'plan' });
  expect(reabierta).toEqual([{ etapa: 'faltantes', cantidad: 4 }]);
  terminar();
  await Promise.all([resultado, segunda]);
  expect(hayPlanEnCurso('ensayo')).toBe(false);
});
