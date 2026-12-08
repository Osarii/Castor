import type { EstadoObjetivo, EstadoTarea } from '$lib/modulos/persistente/contrato';
import type { EstadoHaz } from '$lib/ui/hazBordeModelo';

export function faltaParaPlanificar({ proyecto, pedido, cuenta, ocupado, guardado }: {
  proyecto: string; pedido: string; cuenta: string; ocupado: boolean; guardado: boolean;
}) {
  const faltantes = [
    !proyecto && 'elegir un proyecto',
    !pedido.trim() && 'escribir el pedido',
    !cuenta && 'elegir una cuenta de Claude',
  ].filter((falta): falta is string => !!falta);
  const requisitos = faltantes.length > 1
    ? `${faltantes.slice(0, -1).join(', ')} y ${faltantes.at(-1)}`
    : faltantes[0];
  const frase = ocupado ? 'Espera a que termine la consulta'
    : guardado ? 'El plan ya se guardó: usa «Preparar otro pedido»'
    : requisitos ? `Falta ${requisitos}` : '';
  return { faltantes, frase, deshabilitado: ocupado || guardado || faltantes.length > 0 };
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
