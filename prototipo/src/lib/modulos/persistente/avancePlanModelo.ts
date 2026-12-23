import type { Decisiones } from '$lib/modulos/asistente/coordinador/decisionesModelo';
import type { AvancePorPartes, DatoFaltante, FasePrevista, RevisionRequisitos } from '$lib/servicios/vistaFases';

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
  revisionRequisitos?: { pedido: string; lista: RevisionRequisitos };
  avancePorPartes?: { pedido: string; avance: AvancePorPartes };
  requisitosRetirados?: string[];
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

export function leerAvance(repo: string, original: string, almacen = almacenLocal()): AvancePlan | undefined {
  if (!almacen || !original) return undefined;
  return leerEntradas(almacen).find(e => e.repo === repo && e.original === original)?.avance;
}

export function olvidarAvance(repo: string, original: string, almacen = almacenLocal()) {
  if (!almacen || !original) return;
  escribir(almacen, sinEsta(leerEntradas(almacen), repo, original));
}
