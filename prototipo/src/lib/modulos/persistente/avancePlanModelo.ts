import type { Decisiones } from '$lib/modulos/asistente/coordinador/decisionesModelo';
import type { AvancePorPartes, DatoFaltante, FasePrevista } from '$lib/servicios/vistaFases';
import type { RevisionCobertura } from './coberturaPlanModelo';

/** Lo que el asistente lleva hecho y no cabe en el borrador: sobrevive a cerrar la ventana y a reiniciar. */
export interface AvancePlan {
  datosFaltantes?: DatoFaltante[];
  respuestasNegocio: Record<string, string>;
  pregunta: string;
  fases: FasePrevista[];
  planificado: string;
  planificadoStack: string;
  decisiones?: Decisiones;
  avisoDecisiones: string;
  error: string | null;
  cobertura?: RevisionCobertura;
  avancePorPartes?: { pedido: string; avance: AvancePorPartes };
}

interface Entrada { repo: string; original: string; avance: AvancePlan }

export const CLAVE_AVANCE_PLAN = 'quimera:avance-plan';
const MAX_ENTRADAS = 5;

type Almacen = Pick<Storage, 'getItem' | 'setItem'>;

function almacenLocal(): Almacen | null {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    return null;
  }
}

function leerEntradas(almacen: Almacen): Entrada[] {
  try {
    const valor: unknown = JSON.parse(almacen.getItem(CLAVE_AVANCE_PLAN) ?? '[]');
    return Array.isArray(valor)
      ? valor.filter((e): e is Entrada => typeof e?.original === 'string' && Array.isArray(e?.avance?.fases))
      : [];
  } catch {
    return [];
  }
}

function escribir(almacen: Almacen, entradas: Entrada[]) {
  try {
    almacen.setItem(CLAVE_AVANCE_PLAN, JSON.stringify(entradas.slice(0, MAX_ENTRADAS)));
  } catch {
    // Sin espacio: el plan sigue en pantalla y el backend conserva las respuestas.
  }
}

const sinEsta = (entradas: Entrada[], repo: string, original: string) =>
  entradas.filter(e => e.repo !== repo || e.original !== original);

export function guardarAvance(repo: string, original: string, avance: AvancePlan, almacen = almacenLocal()) {
  if (!almacen || !original) return;
  escribir(almacen, [{ repo, original, avance }, ...sinEsta(leerEntradas(almacen), repo, original)]);
}

/** El método anterior guardaba requisitos revisados aparte: su plan no se puede crear y se vuelve a armar. */
function adaptarAnterior(avance: AvancePlan): AvancePlan {
  const { revisionRequisitos, requisitosRetirados: _, ...resto } = avance as AvancePlan & { revisionRequisitos?: unknown; requisitosRetirados?: unknown };
  if (resto.avancePorPartes && !['plan', 'faltantes', 'guardando'].includes(resto.avancePorPartes.avance?.etapa)) delete resto.avancePorPartes;
  return revisionRequisitos ? { ...resto, fases: [], planificado: '', planificadoStack: '[]' } : resto;
}

export function leerAvance(repo: string, original: string, almacen = almacenLocal()): AvancePlan | undefined {
  if (!almacen || !original) return undefined;
  const avance = leerEntradas(almacen).find(e => e.repo === repo && e.original === original)?.avance;
  return avance && adaptarAnterior(avance);
}

export function olvidarAvance(repo: string, original: string, almacen = almacenLocal()) {
  if (!almacen || !original) return;
  escribir(almacen, sinEsta(leerEntradas(almacen), repo, original));
}
