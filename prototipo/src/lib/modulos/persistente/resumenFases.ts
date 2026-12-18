import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import { esAgenteValido, NOMBRE_AGENTE } from '$lib/util/rolesAgentes';
import { puedeIntegrarFase } from './faseModelo';

export function nombreProveedor(agente: string) {
  const nombre = agente === 'agy' ? 'antigravity' : agente;
  return esAgenteValido(nombre) ? NOMBRE_AGENTE[nombre] : agente;
}

export function etiquetaAhorroRtk(tokens?: number | null): string | undefined {
  if (tokens == null || tokens <= 0) return;
  return `RTK ahorró ~${tokens.toLocaleString('es-CR')} tokens`;
}

export function resumirFases(objetivo: Pick<ObjetivoPersistente, 'tareas' | 'cuenta_codex' | 'cuenta_claude' | 'cuenta_agy'>) {
  const verificadas = new Set(objetivo.tareas.filter(t => t.estado === 'verificada').map(t => t.id));
  const fases = objetivo.tareas.map((tarea, i) => {
    let categoria: 'enCurso' | 'revision' | 'bloqueadas' | null = null;
    if (tarea.estado === 'en_curso') categoria = 'enCurso';
    else if (tarea.estado === 'bloqueada') categoria = 'bloqueadas';
    else if (
      ['esperando_aprobacion', 'fallida', 'fallida_auditoria', 'auditoria_incompleta', 'parcial'].includes(tarea.estado) ||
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
        .map(nombreProveedor).join(', ') || 'No informados',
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
