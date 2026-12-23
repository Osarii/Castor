import type { AvancePorPartes, FasePrevista, RequisitoPlan, RevisionRequisitos } from '$lib/servicios/vistaFases';

// Debe coincidir con UMBRAL_PLAN_POR_PARTES de fiber-rs.
export const usaPlanPorPartes = (pedido: string) => new TextEncoder().encode(pedido).length > 4_000;

export function listaParaPedido(revision: { pedido: string; lista: RevisionRequisitos } | undefined, pedido: string) {
  return revision?.pedido === pedido ? revision.lista : undefined;
}

export function agregarRequisito(requisitos: RequisitoPlan[], fragmento?: { id: string; texto: string }): RequisitoPlan {
  const ids = new Set(requisitos.map(r => r.id));
  let numero = 1;
  while (ids.has(`R${numero}`)) numero++;
  return { id: `R${numero}`, texto: fragmento?.texto.trim() ?? '', tipo: 'funcion',
    fragmentos: fragmento ? [fragmento.id] : [], de_la_persona: true };
}

export function editarRequisitos(requisitos: RequisitoPlan[], id: string, cambios?: Partial<RequisitoPlan>) {
  return requisitos.flatMap(r => r.id === id ? (cambios ? [{ ...r, ...cambios }] : []) : [r]);
}

export function coberturaRequisitos(requisitos: RequisitoPlan[], fases: FasePrevista[]) {
  const asignados = new Set(fases.flatMap(f => f.requisitos ?? []));
  const obligatorios = requisitos.filter(r => r.tipo === 'funcion' || r.tipo === 'restriccion');
  const faltan = obligatorios.filter(r => !asignados.has(r.id));
  return { total: obligatorios.length, asignados: obligatorios.length - faltan.length, faltan };
}

export function mensajeAvancePlan(avance: AvancePorPartes) {
  switch (avance.etapa) {
    case 'extraccion': return 'Extrayendo los requisitos';
    case 'esqueleto': return 'Armando el esqueleto del plan';
    case 'detalle': return `Detallando la fase ${avance.numero} de ${avance.total}`;
    case 'control': return 'Controlando la asignación de requisitos y guardando el plan';
  }
}

interface PlanEnCurso {
  resultado: Promise<FasePrevista[]>;
  avance: AvancePorPartes;
  oyentes: Set<(avance: AvancePorPartes) => void>;
}
const planesEnCurso = new Map<string, PlanEnCurso>();

export const hayPlanEnCurso = (clave: string) => planesEnCurso.has(clave);

export function seguirPlanEnCurso(
  clave: string, iniciar: (alAvanzar: (avance: AvancePorPartes) => void) => Promise<FasePrevista[]>,
  alAvanzar: (avance: AvancePorPartes) => void,
) {
  let plan = planesEnCurso.get(clave);
  if (!plan) {
    const nuevo: PlanEnCurso = {
      avance: { etapa: 'esqueleto' }, oyentes: new Set(),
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
