import type { TareaObjetivo } from '$lib/servicios/objetivos';

export function leerAlcance(texto: string): string[] {
  return texto.trim() ? texto.split('\n').map(x => x.trim()).filter(Boolean) : ['**'];
}

export function resumirAlcance(alcance: unknown): string {
  if (!Array.isArray(alcance) || !alcance.length) return 'Sin alcance informado';
  return alcance.includes('**') ? 'Todo el proyecto' : alcance.join(', ');
}

export function alcanceTarea(tarea: TareaObjetivo): string {
  return [...new Set((tarea.variantes ?? []).map(v => resumirAlcance(v.manifiesto.authorized_files)))].join(' · ') || 'Sin alcance informado';
}

export function puedeAmpliarAlcance(tarea: TareaObjetivo): boolean {
  return !!tarea.variantes?.length && !tarea.variantes.every(v => Array.isArray(v.manifiesto.authorized_files) && v.manifiesto.authorized_files.includes('**'))
    && tarea.estado !== 'en_curso' && tarea.estado !== 'verificada' && !tarea.commit_fase && !tarea.checkpoint && !tarea.archivos_aceptacion.length;
}
