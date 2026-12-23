import { expect, test } from 'bun:test';
import { agregarRequisito, coberturaRequisitos, editarRequisitos, hayPlanEnCurso, listaParaPedido,
  mensajeAvancePlan, seguirPlanEnCurso, usaPlanPorPartes } from './requisitosPlanModelo';
import { editarEstructura, explicitarDependencias } from './planFasesModelo';
import { guardarAvance, leerAvance, type AvancePlan } from './avancePlanModelo';
import type { AvancePorPartes, FasePrevista, RequisitoPlan } from '$lib/servicios/vistaFases';

const requisito = (n: number): RequisitoPlan => ({ id: `R${n}`, texto: `Entregable ${n}`, tipo: 'funcion', fragmentos: [`F${n}`] });

test('edita requisitos, convierte contexto y recupera la lista y la etapa del borrador', () => {
  expect(usaPlanPorPartes('á'.repeat(2_000))).toBe(false);
  expect(usaPlanPorPartes('á'.repeat(2_001))).toBe(true);
  const originales = [requisito(1), requisito(2)];
  const editados = editarRequisitos(editarRequisitos(originales, 'R1', { texto: 'Exportá un ZIP' }), 'R2');
  const agregado = agregarRequisito(editados, { id: 'F3', texto: 'Exportá el estado' });
  expect(agregado).toEqual({ id: 'R2', texto: 'Exportá el estado', tipo: 'funcion', fragmentos: ['F3'], de_la_persona: true });
  const manual = agregarRequisito([...editados, agregado]);
  expect(manual.fragmentos).toEqual([]);
  expect(manual.de_la_persona).toBe(true);
  const lista = { requisitos: [...editados, agregado], fragmentos: [], contexto: [], titulos: [] };
  const avance: AvancePlan = {
    respuestasNegocio: {}, pregunta: '', fases: [], planificado: '', planificadoStack: '[]', avisoDecisiones: '', error: null,
    revisionRequisitos: { pedido: 'pedido', lista }, avancePorPartes: { pedido: 'pedido', avance: { etapa: 'detalle', numero: 3, total: 6 } },
  };
  const datos = new Map<string, string>();
  const storage = { setItem: (k: string, v: string) => { datos.set(k, v); }, getItem: (k: string) => datos.get(k) ?? null };
  guardarAvance('/repo-simulado', 'original', avance, storage);
  const reabierto = leerAvance('/repo-simulado', 'original', storage);
  expect(reabierto).toEqual(avance);
  expect(listaParaPedido(reabierto?.revisionRequisitos, 'pedido')).toEqual(lista);
  expect(listaParaPedido(reabierto?.revisionRequisitos, 'pedido editado')).toBeUndefined();
  expect(mensajeAvancePlan(reabierto!.avancePorPartes!.avance)).toBe('Detallando la fase 3 de 6');
});

test('unir y partir conservan asignaciones y quitar detecta el requisito que queda afuera', () => {
  const requisitos = [requisito(1), requisito(2), requisito(3)];
  const fases = explicitarDependencias(requisitos.map((r, i): FasePrevista => ({
    id: `fase-${i}`, titulo: `Fase ${i}`, area: 'docs', detalle: r.texto, archivos: [`${i}.md`], pasos: ['Redactar', 'Revisar'], requisitos: [r.id],
  })));
  const unidas = editarEstructura(fases, 0, 'unir');
  expect(unidas[0].requisitos).toEqual(['R1', 'R2']);
  const partidas = editarEstructura(unidas, 0, 'partir', 'continuacion');
  expect(partidas[0].requisitos).toEqual(['R1', 'R2']);
  expect(partidas[1].requisitos).toEqual(['R1', 'R2']);
  const editadas = editarEstructura(partidas, 2, 'quitar');
  expect(coberturaRequisitos(requisitos, editadas)).toEqual({ total: 3, asignados: 2, faltan: [requisitos[2]] });
  expect(coberturaRequisitos(editarRequisitos(requisitos, 'R3'), editadas)).toEqual({ total: 2, asignados: 2, faltan: [] });
});

test('al reabrir se recupera la etapa activa sin lanzar otra consulta', async () => {
  const primera: AvancePorPartes[] = [];
  const reabierta: AvancePorPartes[] = [];
  let terminar!: () => void;
  const resultado = seguirPlanEnCurso('ensayo', avanzar => new Promise(resolve => {
    avanzar({ etapa: 'detalle', numero: 3, total: 4 });
    terminar = () => resolve([]);
  }), avance => primera.push(avance));
  await Promise.resolve();
  expect(hayPlanEnCurso('ensayo')).toBe(true);
  const segunda = seguirPlanEnCurso('ensayo', () => { throw new Error('consulta duplicada'); }, avance => reabierta.push(avance));
  expect(primera[0]).toEqual({ etapa: 'esqueleto' });
  expect(reabierta).toEqual([{ etapa: 'detalle', numero: 3, total: 4 }]);
  terminar();
  await Promise.all([resultado, segunda]);
  expect(hayPlanEnCurso('ensayo')).toBe(false);
});
