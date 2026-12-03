import { servicioObjetivos, type TareaObjetivo } from '$lib/servicios/objetivos';
import { enTauri } from '$lib/util/tauri';
import { actividadCorrida } from '$lib/servicios/vistaFases';
import { respondioTrasDespertar } from './corridaDetenida';

export const servicioCorridaDetenida = {
  reanudar: (objetivo: string, tarea: string) => servicioObjetivos.aprobarTarea(objetivo, tarea, 'boton:ReanudarCorrida'),
  cancelar: (objetivo: string, tarea: string) => servicioObjetivos.descartarTarea(objetivo, tarea),
  async comprobarSalida(mision: string, despertar: number, desde: number) {
    const actividad = await actividadCorrida(mision, desde);
    return { respondio: respondioTrasDespertar(actividad.pasos, despertar), desde: actividad.total };
  },
  async actuarDespierta(accion: 'reanudar' | 'cancelar', objetivo: string, tarea: TareaObjetivo) {
    if (tarea.estado !== 'en_curso') return servicioCorridaDetenida[accion](objetivo, tarea.id);
    if (accion === 'cancelar') return servicioObjetivos.cancelarFase(objetivo, tarea.id);
    await servicioObjetivos.prepararReanudacion(objetivo, tarea.id);
    // Esperar la conciliación impide aprobar mientras el proceso anterior aún sigue vivo.
    for (let i = 0; i < 30; i++) {
      const actual = (await servicioObjetivos.listar()).find(o => o.id === objetivo)?.tareas.find(t => t.id === tarea.id);
      if (actual && actual.estado !== 'en_curso') {
        if (actual.estado !== 'parcial') throw new Error('La corrida requiere revisión antes de reanudar.');
        return servicioCorridaDetenida.reanudar(objetivo, tarea.id);
      }
      await new Promise(resolve => setTimeout(resolve, 500));
    }
    throw new Error('El agente aún no terminó de detenerse. Espera y vuelve a reanudar.');
  },
};


export async function escucharDespertar(avisar: () => void): Promise<() => void> {
  if (!enTauri()) return () => {};
  const { listen } = await import('@tauri-apps/api/event');
  return listen('corridas-despertar', avisar);
}
