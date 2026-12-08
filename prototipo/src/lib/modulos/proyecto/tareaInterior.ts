import { estadoTarea } from '$lib/estado/tareasModelo';
import { decidirAccionesFase } from '../persistente/accionesFaseModelo';
import { corridaDetenida } from '../persistente/corridaDetenida';
import { puedeIntegrarFase } from '../persistente/faseModelo';
import { faseViva, motivoLegible } from './tableroModelo';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';

export const herramientasTarea = {
  claves: 'Claves privadas',
  permisos: 'Permisos y autonomía',
  administrar: 'Administrar tarea',
} as const;

export type HerramientaTarea = keyof typeof herramientasTarea;

export function decisionTarea(objetivo: ObjetivoPersistente) {
  if (objetivo.cancelado || objetivo.vencido || estadoTarea(objetivo) !== 'necesita') return null;
  const fases = objetivo.tareas;
  let indice = fases.findIndex(fase => fase.estado === 'esperando_aprobacion' || fase.estado === 'bloqueada' || corridaDetenida(fase));
  if (indice < 0) {
    indice = fases.findIndex(fase => fase.estado === 'pendiente' && fase.revision_manual && fase.intentos === 0 &&
      (fase.depende_de ?? []).every(id => fases.some(dependencia => dependencia.id === id && dependencia.estado === 'verificada')));
  }
  if (indice < 0 && objetivo.estado === 'esperando_operador') {
    indice = fases.findIndex(fase => puedeIntegrarFase(fase) || fase.estado === 'fallida' || fase.estado === 'parcial');
  }
  if (indice < 0) return null;
  const fase = fases[indice];
  const accion = decidirAccionesFase(objetivo, fase);
  const reanudar = corridaDetenida(fase);
  return {
    id: fase.id, numero: indice + 1,
    clave: JSON.stringify([fase.id, fase.estado, fase.intentos, fase.mision, fase.motivo]),
    motivo: (accion.porIntegrar ? accion.motivo : motivoLegible(fase.motivo)) || accion.motivo,
    accion: reanudar ? 'reanudar'
      : accion.principal === 'continuar' && !accion.deshabilitada && !accion.confirmarBase ? 'aprobar'
        : 'revisar',
  };
}

export function numeroFase(objetivo: ObjetivoPersistente, decision: ReturnType<typeof decisionTarea>) {
  if (decision) return decision.numero;
  const activa = faseViva(objetivo.tareas, estadoTarea(objetivo));
  if (activa >= 0) return activa + 1;
  const siguiente = objetivo.tareas.findIndex(fase => fase.estado !== 'verificada' && fase.estado !== 'descartada');
  return siguiente >= 0 ? siguiente + 1 : objetivo.tareas.length;
}
