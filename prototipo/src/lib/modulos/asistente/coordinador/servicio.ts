import { invoke } from '@tauri-apps/api/core';
import { servicioObjetivos } from '$lib/servicios/objetivos';
import { validarRespuesta } from '../modelo';
import { leerPlan, mensajePlanificacion, type ContextoCoordinador } from './modelo';
import type { NuevoObjetivoInput } from '$lib/servicios/objetivos';

export function crearServicioCoordinador(invocar: typeof invoke = invoke, objetivos = servicioObjetivos) {
  return {
    async planificar(id: string, pedido: string, contexto: ContextoCoordinador, cuenta: string, confirmado: boolean) {
      if (!confirmado || !cuenta) throw new Error('Confirma la cuenta y el consumo de cuota para planificar.');
      const captura = { proyectos: [], tareas: [], ventanas: [] };
      const valor = await invocar('asistente_consultar', { id, proveedor: 'claude', cuenta, planificar: true, confirmado: true, mensaje: mensajePlanificacion(pedido, contexto), contexto: captura });
      const respuesta = validarRespuesta(valor, captura);
      if (respuesta.acciones.length) throw new Error('La planificación solo admite un borrador, sin acciones.');
      return invocar<NuevoObjetivoInput>('coordinador_borrador', { contexto, fases: respuesta.texto });
    },
    async revisar(texto: string) {
      const plan = leerPlan(texto);
      return { texto, plan, previa: await objetivos.previsualizar(plan) };
    },
    async guardar(texto: string, revision: { texto: string }, confirmado: boolean) {
      if (!confirmado || texto !== revision.texto) throw new Error('Revisa y confirma de nuevo el plan modificado.');
      return objetivos.crear(leerPlan(texto));
    },
    async continuar(id: string, confirmado: boolean, tarea?: string) {
      if (!confirmado) throw new Error('Confirma las cuentas y el consumo de cuota antes de continuar.');
      return tarea ? objetivos.aprobarTarea(id, tarea, 'coordinador-panda') : objetivos.continuar(id, true);
    },
    detener: (id: string) => objetivos.pausar(id),
    cancelarPlanificacion: (id: string) => invocar('asistente_cancelar', { id }),
  };
}
export const servicioCoordinador = crearServicioCoordinador();
