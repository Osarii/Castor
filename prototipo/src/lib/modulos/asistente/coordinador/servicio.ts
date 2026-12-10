import { invoke } from '@tauri-apps/api/core';
import { servicioObjetivos } from '$lib/servicios/objetivos';
import { validarRespuesta } from '../modelo';
import { leerPlan, mensajePlanificacion, type ContextoCoordinador } from './modelo';
import type { NuevoObjetivoInput } from '$lib/servicios/objetivos';
import type { AgentePlan, CapaStack, FasePrevista } from '$lib/servicios/vistaFases';
import { detectarStack, leerDecisiones, manifiestosStack, terminosSkills, type SkillDisponible } from './decisionesModelo';

export function crearServicioCoordinador(invocar: typeof invoke = invoke, objetivos = servicioObjetivos) {
  return {
    async preparar(proyecto_id: string, repo?: string): Promise<ContextoCoordinador> {
      const c = await invocar<Omit<ContextoCoordinador, 'proyecto_id' | 'test_command'> & { comando_pruebas: string | null }>('coordinador_preparar', { proyectoId: proyecto_id, repo: repo || null });
      return { proyecto_id, repo: c.repo, base_commit: c.base_commit, archivos_codigo: c.archivos_codigo, archivos_pruebas: c.archivos_pruebas, test_command: c.comando_pruebas ?? '' };
    },
    async planificar(id: string, pedido: string, contexto: ContextoCoordinador, cuenta: string, confirmado: boolean) {
      if (!confirmado || !cuenta) throw new Error('Confirma la cuenta y el consumo de cuota para planificar.');
      const captura = { proyectos: [], tareas: [], ventanas: [] };
      const valor = await invocar('asistente_consultar', { id, proveedor: 'claude', cuenta, planificar: true, confirmado: true, mensaje: mensajePlanificacion(pedido, contexto), contexto: captura });
      const respuesta = validarRespuesta(valor, captura);
      if (respuesta.acciones.length) throw new Error('La planificación solo admite un borrador, sin acciones.');
      const propuesta = JSON.parse(respuesta.texto);
      if (propuesta && typeof propuesta.pregunta === 'string' && Object.keys(propuesta).length === 1) {
        throw new Error(propuesta.pregunta);
      }
      const { decisiones, ...borrador } = propuesta ?? {};
      const fases = decisiones === undefined ? respuesta.texto : JSON.stringify(borrador);
      const plan = await invocar<NuevoObjetivoInput>('coordinador_borrador', { contexto, fases });
      const resuelto: ContextoCoordinador = Array.isArray(propuesta) ? contexto : { ...contexto,
        archivos_codigo: propuesta.archivos_codigo, archivos_pruebas: propuesta.archivos_pruebas,
        test_command: contexto.test_command || propuesta.test_command };
      return { plan, contexto: resuelto, ...leerDecisiones(decisiones, []) };
    },
    async planificarDecisiones(pedido: string, contexto: ContextoCoordinador, agente: AgentePlan, cuenta: string, confirmado: boolean, modeloPlan?: string, proyectoPlan?: string, stackElegido?: CapaStack[]) {
      if (!confirmado || !cuenta) throw new Error('Confirma la cuenta y el consumo de cuota para planificar.');
      const repo = contexto.repo;
      const [{ arbol, contenido }, { servicioCatalogo }, { servicioInstalacion }, { servicioReforzado }, { puedeInstalarElemento }, { puedePrepararReforzado }] = await Promise.all([
        import('$lib/modulos/inspector/servicio'), import('$lib/modulos/skills/catalogoServicio'),
        import('$lib/modulos/skills/instalacionServicio'), import('$lib/modulos/skills/reforzadoServicio'),
        import('$lib/modulos/skills/instalacionModelo'), import('$lib/modulos/skills/reforzadoModelo'),
      ]);
      const [raiz, leidos, instalados, reforzados] = await Promise.all([
        arbol(repo),
        Promise.allSettled(manifiestosStack.map(ruta => contenido(repo, ruta))),
        servicioInstalacion().listarInstalados(contexto.proyecto_id).catch(() => null),
        servicioReforzado().listarReforzados(contexto.proyecto_id).catch(() => null),
      ]);
      const rutas = [...raiz.entradas.filter(e => !e.aviso && !e.carpeta).map(e => e.ruta), ...contexto.archivos_codigo];
      const stack = detectarStack(Object.fromEntries(leidos.flatMap((r, i) =>
        r.status === 'fulfilled' ? [[manifiestosStack[i], r.value]] : [])), rutas);
      const catalogo = servicioCatalogo();
      const consultas = await Promise.allSettled([
        catalogo.consultarCatalogo({ tipo: 'skills', limite: 60 }),
        catalogo.consultarCatalogo({ tipo: 'plugins', limite: 30 }),
        ...terminosSkills(pedido, stack).map(texto => catalogo.consultarCatalogo({ texto, limite: 30 })),
      ]);
      const skills = new Map<string, SkillDisponible>();
      for (const consulta of consultas) {
        if (consulta.status !== 'fulfilled') continue;
        for (const item of consulta.value.items) {
          if (item.tipo !== 'skills' && item.tipo !== 'plugins') continue;
          const permiso = item.tipo === 'skills' ? puedeInstalarElemento(item.tipo, item.skillspector)
            : puedePrepararReforzado(item.tipo, item.skillspector);
          if (!permiso.permitido) continue;
          skills.set(item.id, { id: item.id, nombre: item.name, tipo: item.tipo,
            descripcion: item.resumenEs || item.descriptionCorta, estado: 'disponible' });
        }
      }
      const bloqueadas = new Set(instalados?.revisiones?.filter(r => r.bloqueada).map(r => r.id));
      for (const el of instalados?.elementos ?? []) {
        if (el.tipo !== 'skills' || bloqueadas.has(el.id) || !puedeInstalarElemento(el.tipo, el.skillspector).permitido) continue;
        skills.set(el.id, { id: el.id, nombre: el.name, tipo: el.tipo, descripcion: el.description, estado: 'instalada' });
      }
      for (const el of reforzados?.elementos ?? []) {
        if (el.tipo !== 'plugins' || !puedePrepararReforzado(el.tipo, el.skillspector).permitido) continue;
        skills.set(el.id, { id: el.id, nombre: el.name, tipo: el.tipo, descripcion: el.description,
          estado: el.activo && el.dobleConfirmacion ? 'instalada' : 'inactiva' });
      }
      const incluidas: SkillDisponible[] = [];
      const mensaje = mensajePlanificacion(pedido, { ...contexto, test_command: stack?.test_command ?? (stack ? '' : contexto.test_command) },
        { detallado: true, stack, skills: [...skills.values()], incluidas });
      const respuesta = await invocar<{ fases?: FasePrevista[]; decisiones?: unknown; pregunta?: string }>('planificar_decisiones',
        { prompt: pedido, mensaje, repo, agente, cuenta, confirmado, modeloPlan, proyectoPlan,
          ...(stackElegido?.length ? { stackElegido } : {}) });
      if (respuesta.pregunta) return { pregunta: respuesta.pregunta };
      if (!respuesta.fases?.length) throw new Error('El coordinador no devolvió fases para revisar.');
      const detectado = stack ?? { archivos: [], test_command: contexto.test_command };
      const resultado = leerDecisiones(respuesta.decisiones, incluidas, detectado, respuesta.fases);
      const parcial = !instalados || !reforzados || consultas.slice(0, 2).some(c => c.status === 'rejected');
      return { fases: respuesta.fases, decisiones: resultado.decisiones,
        aviso: [resultado.aviso, parcial ? 'No se pudo consultar toda la biblioteca.' : ''].filter(Boolean).join(' ') };
    },
    async revisar(texto: string) {
      const plan = leerPlan(texto);
      await invocar('coordinador_validar', { plan });
      return { texto, plan, previa: await objetivos.previsualizar(plan) };
    },
    async guardar(texto: string, revision: { texto: string }, confirmado: boolean) {
      if (!confirmado || texto !== revision.texto) throw new Error('Revisa y confirma de nuevo el plan modificado.');
      const plan = leerPlan(texto);
      await invocar('coordinador_validar', { plan });
      const objetivo = await objetivos.crear(plan);
      return objetivos.continuar(objetivo.id, true);
    },
    async continuar(id: string, confirmado: boolean, tarea?: string) {
      if (!confirmado) throw new Error('Confirma las cuentas y el consumo de cuota antes de continuar.');
      return tarea ? objetivos.reanudarFase(id, tarea) : objetivos.continuar(id, true);
    },
    detener: (id: string) => objetivos.pausar(id),
    cancelarPlanificacion: (id: string) => invocar('asistente_cancelar', { id }),
  };
}
export const servicioCoordinador = crearServicioCoordinador();
