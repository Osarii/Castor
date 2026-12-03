import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import { esAgenteValido, NOMBRE_AGENTE } from '$lib/util/rolesAgentes';
import { puedeIntegrarFase } from './faseModelo';

export function resumirFases(objetivo: Pick<ObjetivoPersistente, 'tareas'>) {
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

    return {
      id: tarea.id,
      nombre: tarea.criterio || `Fase ${i + 1}`,
      estado: tarea.estado,
      categoria,
      proveedores: [...new Set(tarea.agentes ?? [])]
        .map(agente => esAgenteValido(agente) ? NOMBRE_AGENTE[agente] : agente).join(', ') || 'No informados',
      cuenta: tarea.cuenta ? `Cuenta: ${tarea.cuenta}` : 'Cuenta no informada',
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

type ResumenFases = ReturnType<typeof resumirFases>;

export function textoProgreso({ verificadas, revision, enCurso, bloqueadas }: ResumenFases, total: number) {
  if (total === 0) return ['0 fases'];
  const cantidad = verificadas === total ? String(verificadas) : `${verificadas} de ${total}`;
  const textos = [`${cantidad} ${verificadas === 1 ? 'verificada' : 'verificadas'}`];
  if (revision > 0) textos.push(`${revision} por revisar`);
  if (enCurso > 0) textos.push(`${enCurso} ${enCurso === 1 ? 'fase' : 'fases'} en curso`);
  if (bloqueadas > 0) textos.push(`${bloqueadas} ${bloqueadas === 1 ? 'bloqueada' : 'bloqueadas'}`);
  return textos;
}

export function faseAbiertaInicial(resumen: ResumenFases): string | null {
  return resumen.accesos[0]?.id ?? null;
}
