import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
import type { EstadoObjetivo, EstadoTarea } from '$lib/modulos/persistente/contrato';
import { colorEstado } from './estadoColorModelo';

const estilo = {
  necesita: { color: colorEstado('necesita'), duracion: 5, etiqueta: 'Te necesita' },
  curso: { color: colorEstado('en_curso'), duracion: 4, etiqueta: 'En curso' },
  error: { color: colorEstado('fallida'), duracion: 3, etiqueta: 'Bloqueado o con error' },
  terminado: { color: colorEstado('verificada'), duracion: 0, etiqueta: 'Verificado' },
} as const;

export type EstadoHaz = keyof typeof estilo | 'inactivo';

export function estiloHaz(estado: EstadoHaz) {
  return estado === 'inactivo' ? null : estilo[estado];
}

export function estadoHazProyecto(tareas: readonly {
  estado: EstadoTarjeta;
  objetivo: { estado?: EstadoObjetivo; tareas: readonly { estado: EstadoTarea }[] };
}[]): EstadoHaz {
  const fases = tareas.flatMap(t => t.objetivo.tareas);
  if (!fases.length) return 'inactivo';
  if (tareas.some(t => t.objetivo.estado === 'bloqueado')
    || fases.some(f => f.estado === 'bloqueada' || f.estado === 'fallida_auditoria' || f.estado === 'fallida' || f.estado === 'parcial')) return 'error';
  if (tareas.some(t => t.estado === 'necesita') || fases.some(f => f.estado === 'esperando_aprobacion')) return 'necesita';
  if (tareas.some(t => t.estado === 'trabajando') || fases.some(f => f.estado === 'en_curso')) return 'curso';
  return fases.every(f => f.estado === 'verificada') ? 'terminado' : 'inactivo';
}

export function desfaseHaz(id: string) {
  let hash = 2166136261;
  for (const letra of id) hash = Math.imul(hash ^ letra.codePointAt(0)!, 16777619);
  return (hash >>> 0) / 2 ** 32;
}
