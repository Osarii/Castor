import { supabase } from '$lib/supabase';
import { puedeIntegrarFase } from '$lib/modulos/persistente/faseModelo';
import type { ObjetivoPersistente } from './objetivos';

type FilaAviso = {
  destinatario_id: string;
  trabajo_id: null;
  clave_origen: string;
  tipo: 'aprobacion';
  titulo: string;
  detalle: string;
  resuelto: false;
};

export function avisosQueRequierenPersona(objetivos: ObjetivoPersistente[], usuarioId: string): FilaAviso[] {
  const filas: FilaAviso[] = [];
  for (const objetivo of objetivos) {
    if (objetivo.cancelado || objetivo.estado === 'cancelado' || objetivo.estado === 'verificado') continue;
    const base = {
      destinatario_id: usuarioId,
      trabajo_id: null,
      tipo: 'aprobacion' as const,
      titulo: 'Castor: necesita tu decisión',
      resuelto: false as const,
    };
    let fases = 0;
    for (const tarea of objetivo.tareas) {
      let detalle: string | null = null;
      if (tarea.estado === 'esperando_aprobacion') detalle = 'Una fase espera tu aprobación.';
      else if (['fallida', 'bloqueada', 'parcial'].includes(tarea.estado)) detalle = 'Una fase falló o quedó bloqueada. Revisa cómo continuar.';
      else if (puedeIntegrarFase(tarea)) detalle = 'Una fase verificada espera integración.';
      else if (tarea.estado === 'pendiente' && tarea.revision_manual && tarea.intentos === 0
        && tarea.depende_de.every((id) => objetivo.tareas.some((previa) => previa.id === id && previa.estado === 'verificada')))
        detalle = 'Una fase está lista para revisión manual.';
      if (!detalle) continue;
      fases++;
      filas.push({ ...base, clave_origen: `fase:${objetivo.id}:${tarea.id}:${tarea.estado}:${tarea.mision ?? tarea.historial_misiones?.at(-1) ?? ''}:${tarea.intentos}`, detalle });
    }
    if (!fases && ['esperando_operador', 'bloqueado'].includes(objetivo.estado)) {
      filas.push({ ...base, clave_origen: `objetivo:${objetivo.id}:${objetivo.estado}`, detalle: 'Un objetivo espera tu decisión.' });
    }
  }
  return filas;
}

export async function sincronizarAvisosRemotos(objetivos: ObjetivoPersistente[]): Promise<void> {
  if (!supabase) return;
  const { data: sesion } = await supabase.auth.getSession();
  const usuarioId = sesion.session?.user.id;
  if (!usuarioId) return;
  const filas = avisosQueRequierenPersona(objetivos, usuarioId);
  if (!filas.length) return;
  const { error } = await supabase.from('avisos').upsert(filas, {
    onConflict: 'destinatario_id,clave_origen',
    ignoreDuplicates: true,
  });
  if (error) throw error;
}
