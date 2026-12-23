import type { EstadoObjetivo, EstadoTarea } from '$lib/modulos/persistente/contrato';
import type { EstadoHaz } from '$lib/ui/hazBordeModelo';

export function faltaParaPlanificar({ proyecto, pedido, cuenta, ocupado, guardado, contexto, requisitoPlan }: {
  proyecto: string; pedido: string; cuenta: string; ocupado: boolean; guardado: boolean; contexto?: { repo: string; base: string }; requisitoPlan?: string;
}) {
  const faltantes = [
    !proyecto && 'elegir un proyecto',
    !pedido.trim() && 'escribir el pedido',
    (!contexto && !cuenta) && 'elegir una cuenta de Claude',
    proyecto && contexto && (!contexto.repo.trim() || !contexto.base.trim()) && 'preparar el proyecto',
    pedido.length > 2000 && 'acortar el pedido a 2 000 caracteres',
  ].filter((falta): falta is string => !!falta);
  const requisitos = faltantes.length > 1
    ? `${faltantes.slice(0, -1).join(', ')} y ${faltantes.at(-1)}`
    : faltantes[0];
  const frase = ocupado ? (contexto ? 'Esperá a que termine la consulta' : 'Espera a que termine la consulta')
    : guardado ? 'El plan ya se guardó: usa «Preparar otro pedido»'
    : requisitos ? `Falta ${requisitos}` : requisitoPlan || '';
  return { faltantes, frase, deshabilitado: ocupado || guardado || faltantes.length > 0 || !!requisitoPlan };
}

const estadosHaz = {
  pausado: 'inactivo', en_curso: 'curso', esperando_operador: 'necesita',
  verificado: 'terminado', cancelado: 'inactivo', bloqueado: 'error',
  pendiente: 'inactivo', esperando_aprobacion: 'necesita', verificada: 'terminado',
  fallida: 'error', fallida_auditoria: 'error', auditoria_incompleta: 'necesita', descartada: 'inactivo', bloqueada: 'error', parcial: 'error',
} satisfies Record<EstadoObjetivo | EstadoTarea, EstadoHaz>;

export function estadoHazSeguimiento(estado: EstadoObjetivo | EstadoTarea, revisionManual = false): EstadoHaz {
  return estado === 'pendiente' && revisionManual ? 'necesita' : estadosHaz[estado];
}

export function metricasSeguimiento(vinculados: readonly {
  objetivo: { estado: EstadoObjetivo; tareas: readonly { estado: EstadoTarea; revision_manual: boolean }[] };
}[]) {
  const objetivos = vinculados.map(v => v.objetivo);
  return {
    enCurso: objetivos.filter(o => o.estado === 'en_curso').length,
    necesitan: objetivos.flatMap(o => o.tareas).filter(t => estadoHazSeguimiento(t.estado, t.revision_manual) === 'necesita').length,
    verificados: objetivos.filter(o => o.estado === 'verificado').length,
  };
}

type Objetivo = import('$lib/modulos/persistente/contrato').ObjetivoPersistente;
type Fase = Objetivo['tareas'][number];

export function planCerrado(o: Objetivo) {
  return o.cancelado || o.vencido || o.estado === 'cancelado' || o.estado === 'verificado';
}

export function planEnPausa(o: Objetivo) {
  return !planCerrado(o) && (o.pausado || o.estado === 'pausado');
}

export function faseAtascada(t: Fase, o: Objetivo) {
  if (planCerrado(o)) return false;
  if (t.estado === 'pendiente') {
    return t.revision_manual && !t.intentos && t.depende_de.every(id =>
      o.tareas.some(f => f.id === id && f.estado === 'verificada'));
  }
  const estado = estadoHazSeguimiento(t.estado);
  return estado === 'necesita' || estado === 'error' || (planEnPausa(o) && t.estado === 'en_curso');
}

export function faseActual(o: Objetivo) {
  return o.tareas.find(t => t.estado === 'en_curso' && !planCerrado(o))
    ?? o.tareas.find(t => faseAtascada(t, o))
    ?? o.tareas.find(t => t.estado === 'pendiente' && !planCerrado(o));
}

export function motivoFase(t: Fase, o: Objetivo) {
  return faseAtascada(t, o) ? t.motivo : '';
}

export function accionSeguimiento(o: Objetivo, t?: Fase) {
  if (planCerrado(o)) return undefined;
  if (planEnPausa(o)) return t ? undefined : 'reanudar';
  if (t) return estadoHazSeguimiento(t.estado, t.revision_manual) === 'necesita' && faseAtascada(t, o) ? 'continuar' : undefined;
  return 'detener';
}

/** Solo la última preparación puede actualizar el contexto, incluso al volver al mismo proyecto. */
export function ultimaPreparacion() {
  let turno = 0;
  return {
    iniciar() {
      const actual = ++turno;
      return () => actual === turno;
    },
    invalidar() { turno++; },
  };
}

export function operacionCoordinador() {
  let enCurso = false;
  return async function ejecutar(fn: () => Promise<void>, informar: (error: string) => void) {
    if (enCurso) return;
    enCurso = true;
    informar('');
    try { await fn(); }
    catch (e) { informar(e instanceof Error ? e.message : String(e)); }
    finally { enCurso = false; }
  };
}

export function pedidoDictado(pedido: string, dictado: string) {
  return [pedido.trimEnd(), dictado.trim()].filter(Boolean).join(' ');
}
