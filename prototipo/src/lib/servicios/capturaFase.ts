import { adjuntarCapturaFase, type ObjetivoPersistente } from './objetivos';
import { command, type Snapshot } from '$lib/modulos/design/service';

export type TransicionCaptura = { tarea: string; runId: string; momento: 'antes' | 'despues' };
export type EstadoDisenoCaptura = { projectId: string; page: Snapshot | null; urlVistaPrevia: string } | null;
let disenoActual: EstadoDisenoCaptura = null;
export function publicarSesionDiseno(projectId: string, page: Snapshot | null, urlVistaPrevia: string) {
  disenoActual = projectId ? { projectId, page, urlVistaPrevia } : null;
}
export function leerSesionDiseno(projectId: string): EstadoDisenoCaptura {
  return disenoActual?.projectId === projectId ? disenoActual : null;
}

export function transicionesCaptura(anterior: ObjetivoPersistente | null, actual: ObjetivoPersistente): TransicionCaptura[] {
  if (!anterior) return [];
  const reintentoVerificado = new Map<string, string>();
  for (const tarea of actual.tareas) {
    const previo = anterior.tareas.find((t) => t.id === tarea.id);
    const runId = tarea.mision ?? tarea.historial_misiones?.at(-1);
    if (tarea.estado === 'verificada' && previo && (previo.estado !== 'verificada' || previo.mision !== tarea.mision || previo.historial_misiones?.length !== tarea.historial_misiones?.length) && runId) {
      reintentoVerificado.set(tarea.id, runId);
    }
  }
  return actual.tareas.flatMap((tarea): TransicionCaptura[] => {
    if (tarea.estado === 'parcial' || tarea.plan_fase) return [];
    const viejo = anterior.tareas.find((t) => t.id === tarea.id);
    const runId = tarea.estado === 'verificada'
      ? reintentoVerificado.get(tarea.id)
      : tarea.mision ?? tarea.historial_misiones?.at(-1);
    if (!viejo || !runId || (viejo.estado === tarea.estado && !(tarea.estado === 'verificada' && reintentoVerificado.has(tarea.id)))) return [];
    if (tarea.estado === 'en_curso') return [{ tarea: tarea.id, runId, momento: 'antes' }];
    if (tarea.estado === 'verificada') return [{ tarea: tarea.id, runId, momento: 'despues' }];
    return [];
  });
}

export async function capturarTransiciones(
  transiciones: TransicionCaptura[], diseno: EstadoDisenoCaptura,
  completadas: Set<string>, enCurso = new Set<string>(),
): Promise<string[]> {
  const avisos: string[] = [];
  for (const t of transiciones) {
    const clave = `${t.runId}:${t.momento}`;
    if (completadas.has(clave) || enCurso.has(clave)) continue;
    if (!diseno?.page || !diseno.urlVistaPrevia || !/^https?:\/\//i.test(diseno.urlVistaPrevia)) {
      avisos.push(`Captura automática ${t.momento} omitida para ${t.tarea}: no hay sesión de Diseño o vista previa cargada.`);
      continue;
    }
    try {
      enCurso.add(clave);
      const captura = await command<{ id: string }>(diseno.projectId, 'capture_save', {
        session_id: diseno.page.session_id, drawings: [], comment: `Fase ${t.tarea} · ${t.momento}`,
      });
      await adjuntarCapturaFase(t.runId, diseno.projectId, captura.id, t.momento);
      completadas.add(clave);
    } catch (e) {
      avisos.push(`Captura automática ${t.momento} falló para ${t.tarea}: ${e instanceof Error ? e.message : String(e)}`);
    } finally {
      enCurso.delete(clave);
    }
  }
  return avisos;
}
