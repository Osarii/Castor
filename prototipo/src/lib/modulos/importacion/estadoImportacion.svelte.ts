import { invoke } from '@tauri-apps/api/core';
import { authFde } from '$lib/estado/authEscritorio.svelte';
import { actividadImportacion, chats, obtenerContextoLocal, guardarContextoLocal } from '$lib/estado/chats.svelte';
import { proyectos, crearProyectoPropio } from '$lib/estado/proyectos.svelte';
import { cargarTareas } from '$lib/estado/tareas.svelte';
import { irProyecto, irTarea } from '$lib/estado/navegacion.svelte';
import { detectarRoles } from '$lib/modulos/persistente/detectarRoles';
import type { NuevoObjetivoInput, ObjetivoPersistente } from '$lib/servicios/objetivos';
import { aplicarRolesAManifiesto, NOMBRE_AGENTE, validarConfigRolesMision } from '$lib/util/rolesAgentes';
import type { Proyecto } from '$lib/tipos';
import type { AgenteAnalisis, Analisis, EtapaAnalisis, ImportacionProyecto, ProyectoImportado } from './importacionModelo';

export const agenteNombre = { ...NOMBRE_AGENTE, agy: NOMBRE_AGENTE.antigravity };

export async function agentesAnalisis() {
  const { agentes, cuentas } = await detectarRoles();
  return agentes.flatMap(agente => {
    if (agente === 'personalizado') return [];
    const id: AgenteAnalisis = agente === 'antigravity' ? 'agy' : agente;
    return [{ id, nombre: agenteNombre[id], cuenta: id === 'gemini' ? 'predeterminada' : cuentas[id] ?? 'predeterminada' }];
  });
}
export type OpcionAnalisis = Awaited<ReturnType<typeof agentesAnalisis>>[number];

function guardar(id: string, importacion: ImportacionProyecto) {
  const contexto = obtenerContextoLocal(id);
  guardarContextoLocal(id, { ...contexto, repo: importacion.repo, base_commit: importacion.head, importacion });
}

export async function registrarImportado(datos: ProyectoImportado): Promise<Proyecto> {
  const existente = proyectos.lista.find(p => p.repo === datos.repo || chats.contextos[p.id]?.repo === datos.repo);
  const proyecto = existente ?? await crearProyectoPropio({ nombre: [...datos.nombre].slice(0, 64).join(''), repo: datos.repo, base_commit: datos.head }, false, datos);
  if (!chats.contextos[proyecto.id]?.importacion) guardar(proyecto.id, { ...datos, estado: 'pendiente' });
  irProyecto(proyecto.id);
  return proyecto;
}

export async function analizarImportado(id: string, agente: OpcionAnalisis) {
  const importacion = chats.contextos[id]?.importacion;
  if (!importacion || actividadImportacion[id] || importacion.estado === 'aceptado') return;
  const usuario = authFde.usuario;
  actividadImportacion[id] = { inicio: Date.now(), agente: agente.id, etapa: 'preparando' };
  guardar(id, { ...importacion, estado: 'analizando', agente: agente.id, error: undefined });
  let desuscribir: (() => void) | undefined;
  try {
    desuscribir = await import('@tauri-apps/api/event').then(({ listen }) =>
      listen<{ proyecto: string; etapa: EtapaAnalisis }>('importacion:analisis', ({ payload }) => {
        const actividad = actividadImportacion[id];
        if (actividad && payload.proyecto === id) actividad.etapa = payload.etapa;
      })
    ).catch(() => undefined);
    await invoke<Analisis>('analizar_importacion', { repo: importacion.repo, proyecto: id, agente: agente.id, cuenta: agente.cuenta });
    if (usuario === authFde.usuario) guardar(id, { ...importacion, estado: 'listo', agente: agente.id, error: undefined });
  } catch (error) {
    if (usuario === authFde.usuario) guardar(id, { ...importacion, estado: 'error', agente: agente.id, error: String(error) });
  } finally {
    desuscribir?.();
    delete actividadImportacion[id];
  }
}

export function leerInforme(repo: string) {
  return invoke<Analisis | null>('informe_importacion', { repo });
}

export async function aprobarImportacion(proyecto: Proyecto, importacion: ImportacionProyecto, analisis: Analisis, objetivos: Record<string, string>) {
  const { roles, cuentas } = await detectarRoles();
  if (!roles) throw new Error('Conecta un agente en Ajustes para ejecutar y auditar las fases.');
  const validacion = validarConfigRolesMision(roles);
  if (!validacion.ok) throw new Error(validacion.error);
  const titulo = `Mejoras de ${proyecto.nombre}`;
  const archivos = [...new Set(analisis.informe.fases.filter(f => Object.hasOwn(objetivos, f.id)).flatMap(f => f.archivos))];
  const manifiesto = aplicarRolesAManifiesto({
    schema: 'orchestor.mission/v1', name: titulo,
    project: { id: proyecto.trabajo_id ?? proyecto.id, repo: importacion.repo, base_commit: analisis.head },
    objective: titulo, authorized_files: archivos,
    assignments: [{ id: 'principal', agent: roles.implementador.agente, write_scope: archivos }],
    budget: { max_provider_invocations: 3, max_repairs: 0 },
  }, roles);
  const plantilla: NuevoObjetivoInput = {
    solicitud_id: importacion.id, titulo,
    cuenta_codex: cuentas.codex, cuenta_claude: cuentas.claude, cuenta_agy: cuentas.agy,
    politica: { permisos: 'estricto', modo: 'supervisado', intentos_por_agente: 10, intentos_totales: 10, sustituciones: 0, estancamiento: 3 },
    tareas: [{ id: 'principal', criterio: titulo, depende_de: [], revision_manual: true,
      variantes: [{ agente: roles.implementador.agente, manifiesto }] }],
  };
  const objetivo = await invoke<ObjetivoPersistente>('aceptar_plan_importacion', {
    repo: importacion.repo, head: analisis.head, revision: analisis.revision, objetivos, plantilla,
  });
  guardar(proyecto.id, { ...importacion, estado: 'aceptado' });
  await cargarTareas(true);
  irTarea(proyecto.id, objetivo.id, 'fases');
}

