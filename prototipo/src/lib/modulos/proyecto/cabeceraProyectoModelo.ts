import { estadoTarea } from '$lib/estado/tareasModelo';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import { numeroCR } from '$lib/shell/navegacionModelo';
import { decisionTarea, numeroFase } from './tareaInterior';

export type SenalTarea = { texto: string; tono?: 'curso' | 'atencion' };

/** Cómo va una tarea, en pocas palabras, para la cabecera. Sin fases todavía no hay nada que contar. */
export function senalTarea(objetivo: ObjetivoPersistente): SenalTarea | undefined {
  const total = objetivo.tareas.length;
  if (!total) return;
  if (objetivo.cancelado) return { texto: 'Cancelado' };
  const estado = estadoTarea(objetivo);
  const numero = numeroFase(objetivo, decisionTarea(objetivo));
  if (estado === 'necesita' || estado === 'error') return { texto: `Fase ${numero} te necesita`, tono: 'atencion' };
  if (estado === 'hecha') return { texto: 'Terminado' };
  if (objetivo.pausado) return { texto: 'En pausa' };
  if (estado === 'trabajando') return { texto: `Trabaja en la fase ${numero} de ${total}`, tono: 'curso' };
  return { texto: 'En espera' };
}

type Git = { rama: string; cambios: number; adelante: number; atras: number } | null | undefined;

/** Rama y commit base: datos de consulta, en la ayuda del nombre. */
export const ayudaProyecto = (git: Git, base?: string) =>
  [git?.rama && `Rama ${git.rama}`, base && `Base ${base.slice(0, 12)}`].filter(Boolean).join(' · ') || undefined;

export const ayudaCambios = (git: NonNullable<Git>) =>
  `${numeroCR.format(git.cambios)} ${git.cambios === 1 ? 'cambio' : 'cambios'} sin guardar · ${numeroCR.format(git.adelante)} por subir · ${numeroCR.format(git.atras)} por bajar`;

let chatPedido: string | undefined;
/** Abrir una tarea muestra su Portada; quien pide el chat a propósito lo anota acá antes de navegar. */
export function pedirChat(tarea: string) { chatPedido = tarea; }
export function tomarChatPedido(tarea?: string | null) {
  const pedido = !!tarea && chatPedido === tarea;
  chatPedido = undefined;
  return pedido;
}
