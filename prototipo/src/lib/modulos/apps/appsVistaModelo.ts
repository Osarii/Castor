import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import type { Proyecto } from '$lib/tipos';
import { ladosProyecto, type TonoLado } from '$lib/modulos/hoy/portadaHoyModelo';
import { esPedidoApp, pedidoApp, type TipoApp } from './nuevaAppModelo';

export { esPedidoApp, pedidoApp, type TipoApp };

export type EstadoAppClave = 'espera_aprobacion' | 'trabajando' | 'verificada' | 'detenida' | 'planificando';

export type AccionPrincipalApp =
  | { id: 'planificar'; etiqueta: 'Planificar' }
  | { id: 'aprobar'; etiqueta: 'Aprobar lo que espera'; tareaId: string; faseId?: string }
  | { id: 'probar'; etiqueta: 'Probar la app' }
  | { id: 'ver'; etiqueta: 'Ver el proyecto'; tareaId?: string };

export interface TareaAppFuente {
  id: string;
  estado: EstadoTarjeta;
  proyecto: Pick<Proyecto, 'id' | 'nombre' | 'repo' | 'subtitulo'>;
  objetivo: Pick<ObjetivoPersistente, 'estado' | 'tareas'> &
    Partial<Pick<ObjetivoPersistente, 'creado_en' | 'pausado' | 'cancelado' | 'vencido'>>;
}

export interface FilaApp {
  id: string;
  nombre: string;
  carpeta: string;
  tipoOStack: string;
  tipoDoctor: string;
  claveEstado: EstadoAppClave;
  estadoTexto: string;
  fasesTotal: number;
  fasesVerificadas: number;
  fasesResumen: string;
  tareaPrincipalId?: string;
  faseAtencionId?: string;
  accionPrincipal: AccionPrincipalApp;
  faseVisibleId?: string;
  faseVisibleTitulo?: string;
  faseVisibleDato?: string;
  lados: TonoLado[];
  esperaAprobacion: boolean;
  requiereDecision: boolean;
  fechaReciente: number;
}

export const tonoApp = {
  espera_aprobacion: 'atencion', trabajando: 'trabaja', verificada: 'listo',
  detenida: 'error', planificando: 'pendiente',
} as const;

export function focoDeApps(filas: FilaApp[], ultimaUsada: string, actividad: Record<string, string | undefined>) {
  return filas.find(f => f.requiereDecision)
    ?? filas.find(f => f.claveEstado === 'trabajando')
    ?? filas.find(f => f.id === ultimaUsada)
    ?? filas.reduce<FilaApp | undefined>((reciente, fila) => {
      const fecha = (app: FilaApp) => Math.max(Date.parse(actividad[app.id] ?? '') || 0, app.fechaReciente);
      return !reciente || fecha(fila) > fecha(reciente) ? fila : reciente;
    }, undefined);
}

export function etiquetaAccionApp(app: FilaApp, accion: AccionPrincipalApp) {
  if (accion.id === 'probar') return 'Probar';
  if (accion.id === 'aprobar' && app.esperaAprobacion) return 'Aprobar';
  if (accion.id === 'planificar') return accion.etiqueta;
  return accion.tareaId ? 'Ver la fase' : 'Abrir proyecto';
}

export function estadoVisibleApp(app: FilaApp) {
  if (app.claveEstado === 'trabajando' && app.faseVisibleId) return 'Trabajando';
  if (app.claveEstado === 'espera_aprobacion' && !app.esperaAprobacion) {
    return app.requiereDecision ? 'La revisión quedó incompleta' : 'Detenida';
  }
  return app.estadoTexto;
}

export interface ManifiestoBase {
  base_commit: string;
  manifiesto: {
    tipo: string;
    red: boolean;
    preparar: string[][];
    probar: string[];
    arrancar: { argv: string[]; url?: string };
  };
}

export const TIPOS_DEPENDENCIAS: readonly { id: string; nombre: string }[] = [
  { id: 'web-servidor', nombre: 'Web con servidor' },
  { id: 'web-estatica', nombre: 'Web estática' },
  { id: 'consola', nombre: 'Consola' },
  { id: 'escritorio', nombre: 'Escritorio (Tauri)' },
  { id: 'android', nombre: 'Android' },
];

const MARCA_ESCRITORIO = 'Construir la app de escritorio «';

export function extraerTipoAppDeCriterio(criterio: string): string {
  const limpio = criterio.trim();
  if (!limpio) return '';
  if (limpio.startsWith(MARCA_ESCRITORIO)) return 'Escritorio';
  const coincidencia = limpio.match(/^Tipo de app:\s*(.+)$/m);
  if (!coincidencia) return '';
  const valor = coincidencia[1].trim();
  if (!valor) return '';
  return valor.charAt(0).toUpperCase() + valor.slice(1);
}

export function tipoDoctorDesdeTexto(tipo?: string): string {
  const normalizado = (tipo ?? '')
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .trim();
  if (normalizado.includes('escritorio') || normalizado.includes('tauri')) return 'escritorio';
  if (normalizado.includes('movil') || normalizado.includes('android')) return 'android';
  if (normalizado.includes('terminal') || normalizado.includes('consola') || normalizado.includes('cli')) return 'consola';
  if (normalizado.includes('estatica')) return 'web-estatica';
  return 'web-servidor';
}

export function estadoYAccionApp(
  tareas: readonly TareaAppFuente[],
  tieneManifiesto = true,
): {
  claveEstado: EstadoAppClave;
  estadoTexto: string;
  fasesTotal: number;
  fasesVerificadas: number;
  fasesResumen: string;
  tareaPrincipalId?: string;
  faseAtencionId?: string;
  accionPrincipal: AccionPrincipalApp;
} {
  const fases = tareas.flatMap(t => t.objetivo.tareas);
  const fasesTotal = fases.length;
  const fasesVerificadas = fases.filter(f => f.estado === 'verificada').length;
  const fasesResumen = fasesTotal === 0
    ? 'Sin fases todavía'
    : `${fasesVerificadas} de ${fasesTotal} ${fasesTotal === 1 ? 'fase verificada' : 'fases verificadas'}`;

  const tareaNecesita = tareas.find(t => t.estado === 'necesita');
  if (tareaNecesita) {
    const faseAtencion = tareaNecesita.objetivo.tareas.find(
      f => f.estado === 'esperando_aprobacion' || f.estado === 'auditoria_incompleta' || f.estado === 'bloqueada' || (f.estado === 'pendiente' && f.revision_manual && f.intentos === 0),
    );
    return {
      claveEstado: 'espera_aprobacion',
      estadoTexto: 'Espera tu aprobación',
      fasesTotal,
      fasesVerificadas,
      fasesResumen,
      tareaPrincipalId: tareaNecesita.id,
      faseAtencionId: faseAtencion?.id,
      accionPrincipal: {
        id: 'aprobar',
        etiqueta: 'Aprobar lo que espera',
        tareaId: tareaNecesita.id,
        ...(faseAtencion?.id ? { faseId: faseAtencion.id } : {}),
      },
    };
  }

  const tareaActiva = tareas.find(t => t.estado === 'trabajando' || t.objetivo.tareas.some(f => f.estado === 'en_curso'));
  if (tareaActiva) {
    const listaFases = tareaActiva.objetivo.tareas;
    const indice = listaFases.findIndex(f => f.estado === 'en_curso');
    const numero = indice >= 0 ? indice + 1 : Math.min(fasesVerificadas + 1, Math.max(listaFases.length, 1));
    const total = listaFases.length;
    const estadoTexto = total > 0 ? `Trabajando en la fase ${numero} de ${total}` : 'Planificando';
    return {
      claveEstado: 'trabajando',
      estadoTexto,
      fasesTotal,
      fasesVerificadas,
      fasesResumen,
      tareaPrincipalId: tareaActiva.id,
      accionPrincipal: { id: 'ver', etiqueta: 'Ver el proyecto', tareaId: tareaActiva.id },
    };
  }

  const tareaError = tareas.find(t => t.estado === 'error' || t.objetivo.estado === 'cancelado' || t.objetivo.estado === 'bloqueado');
  if (tareaError) {
    return {
      claveEstado: 'detenida',
      estadoTexto: 'Detenida',
      fasesTotal,
      fasesVerificadas,
      fasesResumen,
      tareaPrincipalId: tareaError.id,
      accionPrincipal: { id: 'ver', etiqueta: 'Ver el proyecto', tareaId: tareaError.id },
    };
  }

  if (tareas.length > 0 && tareas.every(t => t.estado === 'hecha')) {
    const ultima = tareas[0];
    return {
      claveEstado: 'verificada',
      estadoTexto: 'Verificada',
      fasesTotal,
      fasesVerificadas,
      fasesResumen,
      tareaPrincipalId: ultima.id,
      accionPrincipal: tieneManifiesto
        ? { id: 'probar', etiqueta: 'Probar la app' }
        : { id: 'ver', etiqueta: 'Ver el proyecto', tareaId: ultima.id },
    };
  }

  const primera = tareas[0];
  return {
    claveEstado: 'planificando',
    estadoTexto: primera ? 'Planificando' : 'Sin fases todavía',
    fasesTotal,
    fasesVerificadas,
    fasesResumen,
    tareaPrincipalId: primera?.id,
    accionPrincipal: primera ? { id: 'ver', etiqueta: 'Ver el proyecto', tareaId: primera.id } : { id: 'planificar', etiqueta: 'Planificar' },
  };
}

export function accionPrincipalConManifiesto(fila: FilaApp, tieneManifiesto: boolean): AccionPrincipalApp {
  if (fila.accionPrincipal.id === 'probar' && !tieneManifiesto) {
    return { id: 'ver', etiqueta: 'Ver el proyecto', ...(fila.tareaPrincipalId ? { tareaId: fila.tareaPrincipalId } : {}) };
  }
  return fila.accionPrincipal;
}

export function armarFilasApps(
  tareas: readonly TareaAppFuente[],
  reposPorProyecto: Record<string, string | undefined> = {},
  proyectosApp: readonly TareaAppFuente['proyecto'][] = [],
): FilaApp[] {
  const tareasApp = tareas.filter(t => t.objetivo.tareas.some(fase => esPedidoApp(fase.criterio)));
  const porProyecto = new Map<string, TareaAppFuente[]>();
  for (const tarea of tareasApp) {
    const lista = porProyecto.get(tarea.proyecto.id);
    if (lista) lista.push(tarea);
    else porProyecto.set(tarea.proyecto.id, [tarea]);
  }

  const proyectos = new Map(proyectosApp.map(p => [p.id, p]));
  for (const tarea of tareasApp) proyectos.set(tarea.proyecto.id, tarea.proyecto);
  const filas: FilaApp[] = [];
  for (const [proyectoId, proyecto] of proyectos) {
    const grupo = porProyecto.get(proyectoId) ?? tareas.filter(t => t.proyecto.id === proyectoId);
    const carpeta = (proyecto.repo || reposPorProyecto[proyectoId] || '').trim();
    let tipoOStack = '';
    for (const tarea of grupo) {
      for (const fase of tarea.objetivo.tareas) {
        const encontrado = extraerTipoAppDeCriterio(fase.criterio);
        if (encontrado) {
          tipoOStack = encontrado;
          break;
        }
      }
      if (tipoOStack) break;
    }
    const estado = estadoYAccionApp(grupo);
    const objetivo = grupo.find(tarea => tarea.id === estado.tareaPrincipalId)?.objetivo;
    const fases = objetivo?.tareas.filter(f => f.estado !== 'descartada') ?? [];
    const indice = fases.findIndex(f => estado.faseAtencionId ? f.id === estado.faseAtencionId : f.estado === 'en_curso');
    const primeraPendiente = fases.findIndex(f => f.estado !== 'verificada');
    const posicion = indice >= 0 ? indice : primeraPendiente >= 0 ? primeraPendiente : fases.length - 1;
    const fase = fases[posicion];
    const puedeDecidir = estado.claveEstado === 'espera_aprobacion'
      && !objetivo?.pausado && !objetivo?.cancelado && !objetivo?.vencido;
    const esperaAprobacion = puedeDecidir && (fase?.estado === 'esperando_aprobacion'
      || (fase?.estado === 'pendiente' && fase.revision_manual && fase.intentos === 0));
    const requiereDecision = esperaAprobacion || (puedeDecidir && fase?.estado === 'auditoria_incompleta');
    filas.push({
      id: proyecto.id,
      nombre: proyecto.nombre,
      carpeta,
      tipoOStack,
      tipoDoctor: tipoDoctorDesdeTexto(tipoOStack),
      ...estado,
      faseVisibleId: fase?.id,
      faseVisibleTitulo: fase?.plan_fase?.titulo,
      faseVisibleDato: fase ? `Fase ${posicion + 1} de ${fases.length}` : undefined,
      lados: ladosProyecto(fases.map(f => ({
        estado: f.estado === 'verificada' || f.estado === 'en_curso' || f.estado === 'descartada' ? f.estado
          : f.estado === 'pendiente' && !(requiereDecision && f.id === fase?.id) ? 'pendiente' : 'atencion',
      }))),
      esperaAprobacion,
      requiereDecision,
      fechaReciente: grupo.reduce((fecha, t) => Math.max(fecha, Date.parse(t.objetivo.creado_en ?? '') || 0), 0),
    });
  }
  return filas;
}

function escaparArgumento(arg: string): string {
  if (!arg) return '""';
  if (/^[A-Za-z0-9_./:@=+-]+$/.test(arg)) return arg;
  return `"${arg.replace(/\\/g, '\\\\').replace(/"/g, '\\"')}"`;
}

export function formatearComando(argv: readonly string[]): string {
  return argv.map(escaparArgumento).join(' ').trim();
}

export function formatearComandosPreparacion(comandos: readonly (readonly string[])[]): string {
  return comandos
    .map(argv => formatearComando(argv))
    .filter(Boolean)
    .join(' && ');
}

export function textoConfirmacionEjecucion(
  accion: 'probar' | 'probar_tests' | 'preparar',
  comando: string,
  red: boolean,
): string {
  if (accion === 'preparar') {
    return `Se ejecutará \`${comando}\` en aislamiento, con red para descargar dependencias`;
  }
  if (accion === 'probar_tests') {
    return `Se ejecutará \`${comando}\` en aislamiento, sin red`;
  }
  return `Se ejecutará \`${comando}\` en aislamiento, ${red ? 'con red' : 'sin red'}`;
}
