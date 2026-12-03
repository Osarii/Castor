import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import { esAgenteValido, NOMBRE_AGENTE } from '$lib/util/rolesAgentes';
import { puedeIntegrarFase } from './faseModelo';

export function resumirFases(objetivo: Pick<ObjetivoPersistente, 'tareas' | 'cuenta_codex' | 'cuenta_claude' | 'cuenta_agy'>) {
  const verificadas = new Set(objetivo.tareas.filter(t => t.estado === 'verificada').map(t => t.id));
  const fases = objetivo.tareas.map((tarea, i) => {
    let categoria: 'enCurso' | 'revision' | 'bloqueadas' | null = null;
    if (tarea.estado === 'en_curso') categoria = 'enCurso';
    else if (tarea.estado === 'bloqueada') categoria = 'bloqueadas';
    else if (
      ['esperando_aprobacion', 'fallida', 'parcial'].includes(tarea.estado) ||
      puedeIntegrarFase(tarea) ||
      (tarea.estado === 'pendiente' && tarea.revision_manual && tarea.intentos === 0 &&
        (tarea.depende_de ?? []).every(id => verificadas.has(id)))
    ) categoria = 'revision';

    const agente = tarea.uso_intentos?.at(-1)?.agente ?? tarea.agentes?.[0];
    const heredada = agente === 'codex' ? objetivo.cuenta_codex
      : agente === 'claude' ? objetivo.cuenta_claude
      : ['agy', 'antigravity'].includes(agente ?? '') ? objetivo.cuenta_agy : null;
    const cuenta = tarea.cuenta || heredada;
    return {
      id: tarea.id,
      nombre: tarea.criterio || `Fase ${i + 1}`,
      estado: tarea.estado,
      categoria,
      proveedores: [...new Set(tarea.agentes ?? [])]
        .map(agente => esAgenteValido(agente) ? NOMBRE_AGENTE[agente] : agente).join(', ') || 'No informados',
      cuenta: cuenta ? `Cuenta: ${cuenta}` : 'Cuenta no informada',
    };
  });
  return {
    fases,
    verificadas: verificadas.size,
    enCurso: fases.filter(f => f.categoria === 'enCurso').length,
    revision: fases.filter(f => f.categoria === 'revision').length,
    bloqueadas: fases.filter(f => f.categoria === 'bloqueadas').length,
    accesos: fases.filter(f => f.categoria !== null),
  };
}
