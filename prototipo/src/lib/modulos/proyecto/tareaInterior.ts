import { estadoTarea } from '$lib/estado/tareasModelo';
import { decidirAccionesFase } from '../persistente/accionesFaseModelo';
import { botonesReintento, presentarFase } from '../persistente/presentacionFaseModelo';
import { corridaDetenida } from '../persistente/corridaDetenida';
import { puedeIntegrarFase } from '../persistente/faseModelo';
import { accionReanudarProyecto, ejecucionAutomatica } from '../persistente/modelo';
import { faseViva, motivoLegible } from './tableroModelo';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';

export const herramientasTarea = {
  claves: 'Claves privadas',
  permisos: 'Permisos y autonomía',
  administrar: 'Administrar tarea',
} as const;

export type HerramientaTarea = keyof typeof herramientasTarea;

export function decisionTarea(objetivo: ObjetivoPersistente) {
  if (objetivo.cancelado || objetivo.vencido) return null;
  const fases = objetivo.tareas;
  let indice = fases.findIndex(fase => botonesReintento(objetivo, fase).length > 0);
  if (indice < 0 && estadoTarea(objetivo) !== 'necesita') return null;
  if (indice < 0) indice = fases.findIndex(fase => fase.estado === 'esperando_aprobacion' || fase.estado === 'bloqueada' || corridaDetenida(fase));
  if (indice < 0 && !ejecucionAutomatica(objetivo)) {
    indice = fases.findIndex(fase => fase.estado === 'pendiente' && fase.revision_manual && fase.intentos === 0 &&
      (fase.depende_de ?? []).every(id => fases.some(dependencia => dependencia.id === id && dependencia.estado === 'verificada')));
  }
  if (indice < 0 && objetivo.estado === 'esperando_operador') {
    indice = fases.findIndex(fase => puedeIntegrarFase(fase) || fase.estado === 'fallida' || fase.estado === 'parcial');
  }
  // La revisión que quedó a medias también espera a la persona: el aviso lleva a la fase, no gasta cuota.
  if (indice < 0) indice = fases.findIndex(fase => fase.estado === 'auditoria_incompleta');
  if (indice < 0) return null;
  const fase = fases[indice];
  const accion = decidirAccionesFase(objetivo, fase);
  const presentacion = presentarFase(objetivo, fase, true);
  return {
    id: fase.id, numero: indice + 1,
    clave: JSON.stringify([fase.id, fase.estado, fase.intentos, fase.mision, fase.motivo]),
    motivo: presentacion.reintento.length ? presentacion.resumen
      : (accion.porIntegrar ? accion.motivo : motivoLegible(fase.motivo)) || accion.motivo,
    porQue: presentacion.porQue,
    reintento: presentacion.reintento,
    accion: presentacion.accion === 'reintentar' ? presentacion.accion
      : accion.principal === 'continuar' && !accion.deshabilitada && !accion.confirmarBase ? 'aprobar'
        : 'revisar',
  };
}

export function accionAvisoChat(
  objetivo: ObjetivoPersistente,
  decision: Pick<NonNullable<ReturnType<typeof decisionTarea>>, 'id' | 'accion'> | null,
  acciones: {
    continuar: Parameters<typeof accionReanudarProyecto>[1];
    fase: (id: string, fase: string) => Promise<unknown>;
    aprobar: (id: string, fase: string, origen: string) => Promise<unknown>;
    revisar: (fase: string) => void;
  },
) {
  const proyecto = accionReanudarProyecto(objetivo, acciones.continuar);
  if (proyecto) return proyecto;
  if (!decision || objetivo.cancelado || objetivo.vencido) return null;
  if (decision.accion === 'revisar' || decision.accion === 'reintentar') return { texto: 'Revisar fase', ejecutar: () => acciones.revisar(decision.id) };
  return { texto: 'Reanudar fase', ejecutar: () => decision.accion === 'reanudar'
    ? acciones.fase(objetivo.id, decision.id)
    : acciones.aprobar(objetivo.id, decision.id, 'boton:TarjetaAprobacion') };
}

export function numeroFase(objetivo: ObjetivoPersistente, decision: ReturnType<typeof decisionTarea>) {
  if (decision) return decision.numero;
  const activa = faseViva(objetivo.tareas, estadoTarea(objetivo));
  if (activa >= 0) return activa + 1;
  const siguiente = objetivo.tareas.findIndex(fase => fase.estado !== 'verificada' && fase.estado !== 'descartada');
  return siguiente >= 0 ? siguiente + 1 : objetivo.tareas.length;
}
