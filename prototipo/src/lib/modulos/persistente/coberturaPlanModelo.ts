import type { AvancePorPartes, CoberturaPlan, DatoFaltante, FasePrevista, PlanRevisable, PuntoPlan } from '$lib/servicios/vistaFases';
import { DECIDE_QUIMERA, errorDatosNegocio } from './datosNegocioModelo';
import { citasUnicas } from './planFasesModelo';

// Debe coincidir con UMBRAL_PLAN_POR_PARTES de fiber-rs.
export const usaPlanPorPartes = (pedido: string) => new TextEncoder().encode(pedido).length > 4_000;

export const AVISO_CONSULTAS = 'Armar el plan usa una consulta. Si faltan puntos o la respuesta no sirve, usa una más: dos como máximo.';

/** Lo que devolvió Rust para un pedido largo y lo que la persona resolvió encima. */
export interface RevisionCobertura {
  pedido: string;
  plan: CoberturaPlan;
  retirados: string[];
  respuestas: Record<string, string>;
}

export function nuevaRevision(pedido: string, plan: CoberturaPlan): RevisionCobertura {
  const respuestas = Object.fromEntries((plan.datos?.datos_faltantes ?? []).map(d => [d.clave, '']));
  return { pedido, plan, retirados: [], respuestas };
}

export function resumenCobertura({ plan, retirados }: RevisionCobertura, fases: FasePrevista[]) {
  const citados = new Set(fases.flatMap(f => (f.cubre ?? []).filter(c => f.criterios?.[c.criterio - 1]).map(c => c.punto)));
  const resueltos = new Set([...plan.fuera.map(f => f.id), ...retirados]);
  const enPlan = plan.puntos.filter(p => citados.has(p.id) || !resueltos.has(p.id));
  const faltan = enPlan.filter(p => !citados.has(p.id));
  return { total: enPlan.length, cubiertos: enPlan.length - faltan.length, faltan };
}

/** Motivo por el que todavía no se puede crear el proyecto, o vacío. */
export function faltaResolver(revision: RevisionCobertura, fases: FasePrevista[]): string {
  const { faltan } = resumenCobertura(revision, fases);
  if (faltan.length) return faltan.length === 1 ? 'Queda 1 punto del pedido sin resolver' : `Quedan ${faltan.length} puntos del pedido sin resolver`;
  return errorDatosNegocio(revision.plan.datos?.datos_faltantes ?? [], revision.respuestas);
}

/** El punto en una línea y sin su viñeta: cada criterio ocupa un renglón al editarlo. */
export const textoCriterio = (punto: PuntoPlan) => punto.texto.replace(/\s+/g, ' ').trim().replace(/^(?:[-*+•]|\d+[.)]) /, '');

/** Agrega el punto como criterio de la fase; deja de contar como fuera o retirado. */
export function asignarPunto(revision: RevisionCobertura, fases: FasePrevista[], id: string, faseId: string) {
  const punto = revision.plan.puntos.find(p => p.id === id);
  if (!punto || !fases.some(f => f.id === faseId)) return { revision, fases };
  const texto = textoCriterio(punto);
  return {
    revision: {
      ...revision,
      plan: { ...revision.plan, fuera: revision.plan.fuera.filter(f => f.id !== id) },
      retirados: revision.retirados.filter(r => r !== id),
    },
    fases: fases.map(f => {
      if (f.id !== faseId) return f;
      const criterios = f.criterios?.includes(texto) ? f.criterios : [...(f.criterios ?? []), texto];
      return { ...f, criterios, cubre: [...(f.cubre ?? []), { punto: id, criterio: criterios.indexOf(texto) + 1 }] };
    }),
  };
}

export const retirarPunto = (revision: RevisionCobertura, id: string): RevisionCobertura =>
  ({ ...revision, retirados: [...new Set([...revision.retirados, id])] });

export const recuperarPunto = (revision: RevisionCobertura, id: string): RevisionCobertura =>
  ({ ...revision, retirados: revision.retirados.filter(r => r !== id) });

/** Corregir la redacción de un criterio conserva sus puntos; borrarlo los deja sin cubrir. */
export function editarCriterios(fase: FasePrevista, criterios: string[]): FasePrevista {
  const antes = fase.criterios ?? [];
  if (!fase.cubre) return { ...fase, criterios };
  const cubre = citasUnicas(fase.cubre.map(cita => {
    const igual = criterios.indexOf(antes[cita.criterio - 1]) + 1;
    return { ...cita, criterio: igual || (criterios.length === antes.length ? cita.criterio : 0) };
  }));
  return { ...fase, criterios, cubre };
}

/** Las respuestas viajan como criterios, así no hace falta volver a planificar. */
export function fasesConRespuestas(fases: FasePrevista[], datos: readonly DatoFaltante[], respuestas: Record<string, string>): FasePrevista[] {
  return datos.reduce((lista, dato) => {
    const respuesta = respuestas[dato.clave]?.replace(/\s+/g, ' ').trim();
    if (!respuesta) return lista;
    const criterio = respuesta === DECIDE_QUIMERA
      ? `${dato.pregunta} La persona eligió que Quimera lo decida: usa un valor realista y decláralo en la entrega.`
      : `${dato.pregunta} Usa este dato de la persona: ${respuesta}`;
    const destino = Math.max(0, lista.findIndex(f => f.id === dato.fase));
    return lista.map((f, i) => i === destino ? { ...f, criterios: [...(f.criterios ?? []), criterio] } : f);
  }, fases);
}

export function mensajeAvancePlan(avance: AvancePorPartes): string {
  switch (avance.etapa) {
    case 'plan': return 'Armando el plan completo';
    case 'faltantes': return avance.cantidad === 1
      ? 'Completando 1 punto olvidado con la segunda consulta'
      : `Completando ${avance.cantidad} puntos olvidados con la segunda consulta`;
    case 'guardando': return 'Guardando el plan';
  }
}

interface PlanEnCurso {
  resultado: Promise<PlanRevisable>;
  avance: AvancePorPartes;
  oyentes: Set<(avance: AvancePorPartes) => void>;
}
const planesEnCurso = new Map<string, PlanEnCurso>();

export const hayPlanEnCurso = (clave: string) => planesEnCurso.has(clave);

export function seguirPlanEnCurso(
  clave: string, iniciar: (alAvanzar: (avance: AvancePorPartes) => void) => Promise<PlanRevisable>,
  alAvanzar: (avance: AvancePorPartes) => void,
) {
  let plan = planesEnCurso.get(clave);
  if (!plan) {
    const nuevo: PlanEnCurso = {
      avance: { etapa: 'plan' }, oyentes: new Set(),
      resultado: Promise.resolve().then(() => iniciar(avance => {
        nuevo.avance = avance;
        for (const avisar of nuevo.oyentes) avisar(avance);
      })).finally(() => planesEnCurso.delete(clave)),
    };
    planesEnCurso.set(clave, nuevo);
    plan = nuevo;
  }
  alAvanzar(plan.avance);
  plan.oyentes.add(alAvanzar);
  const oyentes = plan.oyentes;
  return plan.resultado.finally(() => oyentes.delete(alAvanzar));
}
