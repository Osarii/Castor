import { faseConAuditoriaIncompleta } from '$lib/modulos/persistente/auditoriaModelo';
import { clasificarFallo } from '$lib/modulos/persistente/clasificadorFalloModelo';
import type { TareaObjetivo } from '$lib/modulos/persistente/contrato';
import { nombreProveedor } from '$lib/modulos/persistente/resumenFases';
import { textoHumano } from '$lib/modulos/persistente/textoHumanoModelo';
import { decisionTarea } from '$lib/modulos/proyecto/tareaInterior';
import { abreviarTokens, type ListadoConsumo, type Precios } from '$lib/servicios/consumo';
import type { AvanceFase, AvanceFaseActiva, EventoAgrupado, PasoPlanAvance } from '$lib/servicios/planVivo';
import { resumirCuotas, type CuotaCuenta } from '$lib/shell/cuotaEstadoModelo';
import type { EstadoOrbe } from '$lib/ui/orbe/orbeModelo';
import type { TareaProyecto } from './hoyModelo';
import { fasesEnCurso, fasesEnEspera, lineaHoy, type BitacoraHoy, type CierresHoy } from './panoramaHoyModelo';
import { consumoHoy, textoCostoHoy } from './recursosHoyModelo';

export type EstadoOrbeHoy = Extract<EstadoOrbe, 'escribiendo' | 'reintentando' | 'esperando' | 'reposo'>;

export interface EncabezadoHoy {
  orbe: EstadoOrbeHoy;
  linea: string;
  vivo: boolean;
}

export interface CifrasEncabezadoHoy {
  verificadasHoy: number;
  consumoLlamadas: number;
  consumoDetalle: string;
  cuotaBaja: {
    restante: number;
    proveedor: string;
    reinicio: string;
    detalle: string;
    agotada: boolean;
  } | null;
}

export interface SiguienteFaseHoy<T extends TareaProyecto = TareaProyecto> {
  tarea: T;
  fase: TareaObjetivo;
  indice: number;
  total: number;
  pausada: boolean;
}

export type TipoNecesidadHoy = 'auditoria' | 'cierre_fallido' | 'supuestos' | 'decision' | 'pausada';

export interface NecesidadHoy<T extends TareaProyecto = TareaProyecto> {
  id: string;
  tipo: TipoNecesidadHoy;
  titulo: string;
  proyecto: string;
  detalle: string;
  accion: 'Volver a auditar' | 'Ir a la fase' | 'Reanudar' | 'Revisar';
  tarea: T;
  fase?: TareaObjetivo;
  supuestos?: readonly string[];
}

export interface FilaDiaAgrupada<T extends TareaProyecto = TareaProyecto> {
  id: string;
  tarea: T;
  fase?: string;
  proyecto: string;
  titulo: string;
  fecha: number;
  resumen: string;
  tipo: 'cierre' | 'integrada' | 'verificada' | 'fallida' | 'cuota' | 'iniciada';
  detalle?: string;
}

function plural(n: number, singular: string, pluralTexto: string) {
  return `${n} ${n === 1 ? singular : pluralTexto}`;
}

export function nombreAgenteFase(fase: TareaObjetivo, avance?: AvanceFaseActiva) {
  const crudo = avance?.agente_constructor
    || fase.variantes?.[fase.variante ?? 0]?.agente
    || fase.agentes?.[0]
    || '';
  return crudo ? nombreProveedor(crudo) : 'Un agente';
}

export function nombreRevisorFase(fase: TareaObjetivo, avance?: AvanceFaseActiva) {
  const manifiesto = fase.variantes?.[fase.variante ?? 0]?.manifiesto as { auditor?: string } | undefined;
  const crudo = avance?.agente_revisor || manifiesto?.auditor || 'claude';
  return nombreProveedor(crudo);
}

/** Determina el estado del `<Orbe>`, la línea principal con brillo suave y si está viva. */
export function estadoEncabezadoHoy<T extends TareaProyecto>(
  tareas: readonly T[],
  avances: ReadonlyMap<string, AvanceFaseActiva>,
  decisiones: number,
  disponible: boolean,
  agentesActivos = 0,
): EncabezadoHoy {
  if (!disponible) {
    return { orbe: 'reposo', linea: 'Actividad sin datos actualizados.', vivo: false };
  }

  const curso = fasesEnCurso(tareas);
  if (curso.length) {
    const primera = curso[0];
    const avance = avances.get(`${primera.tarea.id}:${primera.fase.id}`);
    const agente = nombreAgenteFase(primera.fase, avance);
    const estados = curso.map(c => avances.get(`${c.tarea.id}:${c.fase.id}`)?.ahora.estado);
    const reintentando = estados.some(e => e === 'reintentando');
    const esperando = !reintentando && estados.length > 0 && estados.every(e => e === 'esperando_cuota');
    const verbo = reintentando ? 'reintenta' : esperando ? 'espera cuota en' : 'construye';
    const base = `${agente} ${verbo} ${primera.tarea.proyecto.nombre} · fase ${primera.indice + 1}`;
    const linea = curso.length === 1 ? base : `${base} (+${curso.length - 1} en marcha)`;
    const orbe: EstadoOrbeHoy = reintentando ? 'reintentando' : esperando ? 'esperando' : 'escribiendo';
    return { orbe, linea, vivo: !esperando };
  }

  if (agentesActivos > 0) {
    return {
      orbe: 'escribiendo',
      linea: agentesActivos === 1 ? 'Hay un agente construyendo ahora' : `Hay ${agentesActivos} agentes construyendo ahora`,
      vivo: true,
    };
  }

  const espera = fasesEnEspera(tareas);
  if (espera.length) {
    const { tarea, indice } = espera[0];
    const linea = espera.length === 1
      ? `${tarea.proyecto.nombre} · fase ${indice + 1} espera cuota`
      : `${espera.length} fases esperan cuota`;
    return { orbe: 'esperando', linea, vivo: false };
  }

  if (decisiones > 0) {
    return {
      orbe: 'esperando',
      linea: decisiones === 1 ? 'Hay 1 punto que necesita de vos' : `Hay ${decisiones} puntos que necesitan de vos`,
      vivo: false,
    };
  }

  return { orbe: 'reposo', linea: 'Todo en calma. Listo para la próxima fase.', vivo: false };
}

/** Calcula las tres cifras del encabezado de Hoy: verificadas hoy, consumo del día y cuota más baja. */
export function cifrasEncabezadoHoy(
  verificadasHoy: number,
  uso: { listado: ListadoConsumo; precios: Precios } | undefined,
  cuentas: ReadonlyMap<string, CuotaCuenta>,
  ahora: number,
): CifrasEncabezadoHoy {
  const hoy = new Date(ahora);
  const delDia = uso ? consumoHoy(uso.listado.filas, uso.precios, hoy) : undefined;
  const llamadas = delDia?.llamadas ?? 0;
  const costo = delDia ? textoCostoHoy(delDia.costo) : undefined;
  const totalTokens = delDia && (delDia.total.entrada != null || delDia.total.salida != null)
    ? (delDia.total.entrada ?? 0) + (delDia.total.salida ?? 0)
    : undefined;
  const consumoDetalle = costo
    ?? (totalTokens != null && totalTokens > 0 ? `${abreviarTokens(totalTokens)} tokens` : llamadas === 1 ? '1 llamada' : `${llamadas} llamadas`);

  const resumen = resumirCuotas(cuentas.values(), ahora);
  const cuotaBaja = resumen.menor
    ? {
        restante: Math.round(resumen.menor.restante),
        proveedor: resumen.menor.proveedor,
        reinicio: resumen.menor.reinicio,
        detalle: resumen.cuota.detalle,
        agotada: resumen.cuota.agotada,
      }
    : null;

  return {
    verificadasHoy,
    consumoLlamadas: llamadas,
    consumoDetalle,
    cuotaBaja,
  };
}

/** Calcula porcentaje y etiqueta «pasos hechos / total» para el anillo de progreso. */
export function progresoPlanVivo(avance: AvanceFase | undefined, respaldoPct = 0) {
  if (avance && avance.total_pasos > 0) {
    const porcentaje = Math.round((avance.pasos_hechos / avance.total_pasos) * 100);
    return {
      porcentaje,
      etiqueta: `${avance.pasos_hechos} / ${avance.total_pasos}`,
      determinado: true,
    };
  }
  return {
    porcentaje: respaldoPct,
    etiqueta: 'En curso',
    determinado: false,
  };
}

export interface VistaTarjetaPlanVivo {
  tituloFase: string;
  constructorNombre: string;
  revisorNombre: string;
  pasos: PasoPlanAvance[];
  progreso: ReturnType<typeof progresoPlanVivo>;
  fraseAhora: string;
  ultimosEventos: EventoAgrupado[];
  repeticiones: string | null;
  supuestos: string[];
  etiquetaSupuestos: string;
  tieneReporte: boolean;
}

/** Proyecta la respuesta de `avance_fases_en_curso` al estado exacto que pinta `TarjetaPlanVivo`. */
export function vistaTarjetaPlanVivo(
  fase: TareaObjetivo,
  indice: number,
  avance?: AvanceFaseActiva,
): VistaTarjetaPlanVivo {
  const pasos: PasoPlanAvance[] = avance?.avance.pasos.length
    ? avance.avance.pasos
    : (fase.plan_fase?.pasos ?? []).map((texto, idx) => ({
        indice: idx,
        texto,
        estado: 'pendiente' as const,
        evidencia: [],
      }));
  const supuestos = avance?.avance.supuestos ?? [];
  const etiquetaSupuestos = supuestos.length === 1
    ? '1 supuesto tomado por el agente'
    : `${supuestos.length} supuestos tomados por el agente`;
  return {
    tituloFase: avance?.fase_titulo || fase.plan_fase?.titulo || fase.criterio || `Fase ${indice + 1}`,
    constructorNombre: nombreAgenteFase(fase, avance),
    revisorNombre: nombreRevisorFase(fase, avance),
    pasos,
    progreso: progresoPlanVivo(avance?.avance, 35),
    fraseAhora: avance?.ahora.frase || 'Preparando el trabajo de la fase.',
    ultimosEventos: avance?.ahora.ultimos_eventos ?? [],
    repeticiones: avance?.ahora.resumen_repeticiones ?? null,
    supuestos,
    etiquetaSupuestos,
    tieneReporte: !!avance?.avance.tiene_reporte,
  };
}

/** Busca la próxima fase lista para arrancar cuando no hay fases en marcha. */
export function siguienteFaseHoy<T extends TareaProyecto>(tareas: readonly T[]): SiguienteFaseHoy<T> | null {
  for (const tarea of tareas) {
    const o = tarea.objetivo;
    if (o.cancelado || o.vencido || o.estado === 'verificado') continue;
    const verificadas = new Set(o.tareas.filter(f => f.estado === 'verificada').map(f => f.id));
    for (let indice = 0; indice < o.tareas.length; indice++) {
      const fase = o.tareas[indice];
      if (fase.estado !== 'pendiente' && fase.estado !== 'esperando_aprobacion') continue;
      if (fase.espera_cuota) continue;
      const lista = (fase.depende_de ?? []).every(dep => verificadas.has(dep));
      if (lista) {
        return { tarea, fase, indice, total: o.tareas.length, pausada: !!o.pausado };
      }
    }
  }
  return null;
}

/** Reúne todo lo que necesita de vos: auditorías incompletas, cierres con fallos, supuestos, decisiones y pausadas. */
export function necesitaDeVosHoy<T extends TareaProyecto>(
  tareas: readonly T[],
  cierres: CierresHoy,
  avances: ReadonlyMap<string, AvanceFaseActiva>,
  supuestosRevisados: ReadonlySet<string>,
): NecesidadHoy<T>[] {
  const items: NecesidadHoy<T>[] = [];
  const objetivosCubiertos = new Set<string>();

  // 1. Auditorías incompletas (prioridad alta con acción directa «Volver a auditar»).
  for (const tarea of tareas) {
    const o = tarea.objetivo;
    if (o.cancelado || o.vencido) continue;
    const auditoria = faseConAuditoriaIncompleta(o.tareas);
    if (!auditoria) continue;
    const indice = o.tareas.indexOf(auditoria);
    objetivosCubiertos.add(tarea.id);
    items.push({
      id: `auditoria:${tarea.id}:${auditoria.id}`,
      tipo: 'auditoria',
      titulo: auditoria.plan_fase?.titulo || `Fase ${indice + 1} · Auditoría incompleta`,
      proyecto: tarea.proyecto.nombre,
      detalle: textoHumano(auditoria.motivo).mensaje || 'La revisión quedó incompleta y necesita volver a auditarse.',
      accion: 'Volver a auditar',
      tarea,
      fase: auditoria,
    });
  }

  // 2. Cierres con fallos (antes perdidos como texto gris en tarjetas de proyectos).
  for (const tarea of tareas) {
    const cierre = cierres[tarea.id];
    if (cierre?.estado !== 'fallido') continue;
    objetivosCubiertos.add(tarea.id);
    items.push({
      id: `cierre:${tarea.id}`,
      tipo: 'cierre_fallido',
      titulo: 'Cierre con fallos',
      proyecto: tarea.proyecto.nombre,
      detalle: cierre.error ? textoHumano(cierre.error).mensaje : 'El cierre del proyecto terminó con un error.',
      accion: 'Ir a la fase',
      tarea,
      fase: tarea.objetivo.tareas.at(-1),
    });
  }

  // 3. Supuestos sin revisar de fases activas.
  for (const { tarea, fase, indice } of fasesEnCurso(tareas)) {
    const clave = `${tarea.id}:${fase.id}`;
    if (supuestosRevisados.has(clave)) continue;
    const avance = avances.get(clave);
    const supuestos = avance?.avance.supuestos ?? [];
    if (!supuestos.length) continue;
    items.push({
      id: `supuestos:${clave}`,
      tipo: 'supuestos',
      titulo: `Fase ${indice + 1} · ${plural(supuestos.length, 'supuesto sin revisar', 'supuestos sin revisar')}`,
      proyecto: tarea.proyecto.nombre,
      detalle: supuestos[0],
      accion: 'Revisar',
      tarea,
      fase,
      supuestos,
    });
  }

  // 4. Decisiones pendientes (aprobación, bloqueadas, fallidas o parciales).
  for (const tarea of tareas) {
    const o = tarea.objetivo;
    if (o.cancelado || o.vencido || o.estado === 'verificado' || objetivosCubiertos.has(tarea.id)) continue;
    if (tarea.estado !== 'necesita') continue;
    const decision = decisionTarea(o);
    const fase = o.tareas.find(f => f.id === decision?.id || f.estado === 'bloqueada' || f.estado === 'fallida' || f.estado === 'fallida_auditoria' || f.estado === 'parcial');
    const indice = fase ? o.tareas.indexOf(fase) : -1;
    objetivosCubiertos.add(tarea.id);
    items.push({
      id: `decision:${tarea.id}:${fase?.id ?? ''}`,
      tipo: 'decision',
      titulo: fase?.plan_fase?.titulo || (indice >= 0 ? `Fase ${indice + 1}` : tarea.objetivo.titulo),
      proyecto: tarea.proyecto.nombre,
      detalle: textoHumano(fase?.motivo).mensaje || decision?.motivo || 'Requiere revisión antes de seguir.',
      accion: 'Ir a la fase',
      tarea,
      fase,
    });
  }

  // 5. Fases / objetivos pausados con trabajo pendiente.
  for (const tarea of tareas) {
    const o = tarea.objetivo;
    if (!o.pausado || o.cancelado || o.vencido || o.estado === 'verificado' || objetivosCubiertos.has(tarea.id)) continue;
    const pendiente = o.tareas.find(f => f.estado !== 'verificada' && f.estado !== 'descartada');
    if (!pendiente) continue;
    const indice = o.tareas.indexOf(pendiente);
    objetivosCubiertos.add(tarea.id);
    items.push({
      id: `pausada:${tarea.id}`,
      tipo: 'pausada',
      titulo: pendiente.plan_fase?.titulo || `Fase ${indice + 1} pausada`,
      proyecto: tarea.proyecto.nombre,
      detalle: o.avisos?.[0] ? textoHumano(o.avisos[0]).mensaje : 'El plan quedó en pausa y puede reanudarse cuando quieras.',
      accion: 'Reanudar',
      tarea,
      fase: pendiente,
    });
  }

  return items;
}

const etiquetaEstadoGrupo: Record<FilaDiaAgrupada['tipo'], (fase: string) => string> = {
  cierre: () => 'Proyecto terminado',
  integrada: fase => `${fase} integrada`,
  verificada: fase => `${fase} verificada`,
  fallida: fase => `${fase} con fallo`,
  cuota: fase => `${fase} en espera de cuota`,
  iniciada: fase => `${fase} iniciada`,
};

/** Agrupa la línea de tiempo del día por fase para mostrar un resumen compacto sin filas repetidas. */
export function lineaHoyAgrupada<T extends TareaProyecto>(
  tareas: readonly T[],
  bitacora: BitacoraHoy,
  cierres: CierresHoy,
  hoy: Date,
): FilaDiaAgrupada<T>[] {
  const crudos = lineaHoy(tareas, bitacora, cierres, hoy);
  type Acum = {
    id: string;
    tarea: T;
    fase?: string;
    faseNombre: string;
    fecha: number;
    tipo: FilaDiaAgrupada['tipo'];
    arranques: number;
    cuotas: number;
    fallos: number;
    detalle?: string;
  };

  const grupos = new Map<string, Acum>();
  for (const ev of crudos) {
    const clave = ev.tipo === 'cierre' ? `cierre:${ev.tarea.id}` : `fase:${ev.tarea.id}:${ev.fase ?? ''}`;
    const faseNombre = ev.fase
      ? ev.fase.replace(/^fase-(\d+)$/, 'Fase $1')
      : ev.faseTitulo || 'Fase';
    const existente = grupos.get(clave);
    if (!existente) {
      grupos.set(clave, {
        id: clave,
        tarea: ev.tarea,
        fase: ev.fase,
        faseNombre,
        fecha: ev.fecha,
        tipo: ev.tipo,
        arranques: ev.tipo === 'iniciada' ? 1 : 0,
        cuotas: ev.tipo === 'cuota' ? 1 : 0,
        fallos: ev.tipo === 'fallida' ? 1 : 0,
        detalle: ev.detalle,
      });
    } else {
      if (ev.fecha > existente.fecha) {
        existente.fecha = ev.fecha;
        existente.tipo = ev.tipo;
        existente.detalle = ev.detalle ?? existente.detalle;
      }
      if (ev.tipo === 'iniciada') existente.arranques++;
      if (ev.tipo === 'cuota') existente.cuotas++;
      if (ev.tipo === 'fallida') existente.fallos++;
    }
  }

  return [...grupos.values()]
    .map<FilaDiaAgrupada<T>>(g => {
      const partes: string[] = [];
      if (g.arranques > 0) partes.push(plural(g.arranques, 'arranque', 'arranques'));
      if (g.cuotas > 0) partes.push(plural(g.cuotas, 'espera de cuota', 'esperas de cuota'));
      if (g.fallos > 0) partes.push(plural(g.fallos, 'fallo', 'fallos'));
      if (!partes.length && g.detalle && g.tipo === 'integrada') partes.push(g.detalle);
      const detalle = g.tipo === 'fallida' && g.detalle
        ? clasificarFallo({ motivo: g.detalle, esFase: true }).causa
        : g.detalle;
      return {
        id: g.id,
        tarea: g.tarea,
        fase: g.fase,
        proyecto: g.tarea.proyecto.nombre,
        titulo: etiquetaEstadoGrupo[g.tipo](g.faseNombre),
        fecha: g.fecha,
        resumen: partes.join(' · '),
        tipo: g.tipo,
        detalle,
      };
    })
    .sort((a, b) => b.fecha - a.fecha);
}
