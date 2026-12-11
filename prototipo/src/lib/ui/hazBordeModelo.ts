import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
import type { EstadoObjetivo, EstadoTarea } from '$lib/modulos/persistente/contrato';
import { colorEstado } from './estadoColorModelo';

const estilo = {
  necesita: { color: colorEstado('necesita'), duracion: 5, etiqueta: 'Te necesita' },
  curso: { color: colorEstado('en_curso'), duracion: 4, etiqueta: 'En curso' },
  error: { color: colorEstado('fallida'), duracion: 3, etiqueta: 'Con error' },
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
  if (fases.some(f => f.estado === 'fallida_auditoria' || f.estado === 'fallida')) return 'error';
  if (tareas.some(t => t.estado === 'necesita' || t.objetivo.estado === 'bloqueado')
    || fases.some(f => ['bloqueada', 'parcial', 'auditoria_incompleta', 'esperando_aprobacion'].includes(f.estado))) return 'necesita';
  if (tareas.some(t => t.estado === 'trabajando') || fases.some(f => f.estado === 'en_curso')) return 'curso';
  return fases.every(f => f.estado === 'verificada') ? 'terminado' : 'inactivo';
}

export function desfaseHaz(id: string) {
  let hash = 2166136261;
  for (const letra of id) hash = Math.imul(hash ^ letra.codePointAt(0)!, 16777619);
  return (hash >>> 0) / 2 ** 32;
}
