import { clasificarFallo } from '$lib/modulos/persistente/clasificadorFalloModelo';
import { agenteDelPaso, etiquetaEtapaViva, tiempoVivo, type CorridaViva } from '$lib/modulos/persistente/corridaVivaModelo';
import { nombreProveedor } from '$lib/modulos/persistente/resumenFases';
import type { TareaObjetivo } from '$lib/modulos/persistente/contrato';
import { ultimoIntegrado, type CierreProyecto } from '$lib/modulos/proyecto/cierre/recorridoModelo';
import type { HitoObjetivo, verificacionesDesdeBitacora } from '$lib/shell/actividadModelo';
import type { PasoActividadRust } from '$lib/servicios/vistaFases';
import type { Proyecto } from '$lib/tipos';
import { agruparTareas, type TareaProyecto } from './hoyModelo';

export type BitacoraHoy = Readonly<Record<string, ReturnType<typeof verificacionesDesdeBitacora>>>;
export type CierresHoy = Readonly<Record<string, CierreProyecto | null>>;
const INACTIVIDAD = 3 * 86_400_000;
const fallida = (fase: TareaObjetivo) => ['fallida', 'fallida_auditoria', 'auditoria_incompleta', 'bloqueada', 'parcial'].includes(fase.estado);
const esperaCuota = (fase: TareaObjetivo) => fase.estado === 'pendiente' ? fase.espera_cuota : undefined;

export function ultimaActividad(tarea: TareaProyecto, bitacora: BitacoraHoy, cierre?: CierreProyecto | null) {
  return Math.max(Date.parse(cierre?.terminado_en ?? '') || 0, bitacora[tarea.id]?.ultimaActividad ?? 0,
    Date.parse(tarea.objetivo.creado_en) || 0) || undefined;
}

export function atencionHoy<T extends TareaProyecto>(tareas: readonly T[], bitacora: BitacoraHoy, ahora: number) {
  const antiguas: T[] = [];
  const decisiones: T[] = [];
  for (const tarea of tareas) {
    const o = tarea.objetivo;
    if (o.cancelado || o.estado === 'cancelado' || o.estado === 'verificado') continue;
    const ultima = ultimaActividad(tarea, bitacora);
    const activa = o.tareas.some(f => f.estado === 'en_curso' || (!o.pausado && !o.vencido && esperaCuota(f)));
    if (!activa && ultima !== undefined && ahora - ultima >= INACTIVIDAD) antiguas.push(tarea);
    else if (tarea.estado === 'necesita') decisiones.push(tarea);
  }
  return { decisiones, antiguas };
}

export function fasesEnCurso<T extends TareaProyecto>(tareas: readonly T[]) {
  return tareas.flatMap(tarea => tarea.objetivo.tareas.flatMap((fase, indice) =>
    fase.estado === 'en_curso' ? [{ tarea, fase, indice, total: tarea.objetivo.tareas.length }] : []));
}

export function fasesEnEspera<T extends TareaProyecto>(tareas: readonly T[]) {
  return tareas.flatMap(tarea => {
    const o = tarea.objetivo;
    if (o.cancelado || o.pausado || o.vencido) return [];
    return o.tareas.flatMap((fase, indice) => {
      const espera = esperaCuota(fase);
      return espera ? [{ tarea, fase, indice, espera }] : [];
    });
  });
}

export function saludoHoy(hora: number) {
  return hora >= 5 && hora < 12 ? 'Buenos días' : hora >= 12 && hora < 19 ? 'Buenas tardes' : 'Buenas noches';
}

export function estadoHoy(tareas: readonly TareaProyecto[], decisiones: number, disponible: boolean, agentesActivos = 0) {
  const curso = fasesEnCurso(tareas);
  const espera = fasesEnEspera(tareas);
  if (!disponible) return { orbe: 'reposo', texto: 'Actividad sin datos actualizados.' } as const;
  const actual = curso[0];
  if (actual) {
    const { tarea, indice, total } = actual;
    const listas = tarea.objetivo.tareas.filter(f => f.estado === 'verificada').length;
    const texto = curso.length === 1 ? `Quimera está trabajando en la fase ${indice + 1} de ${tarea.proyecto.nombre}`
      : `Quimera está trabajando en ${curso.length} fases · Fase ${indice + 1} de ${tarea.proyecto.nombre}`;
    return { orbe: 'segundoPlano', texto: `${texto} · ${listas} de ${total} fases listas` } as const;
  }
  if (agentesActivos) return { orbe: 'segundoPlano', texto: agentesActivos === 1
    ? 'Hay un agente trabajando' : `Hay ${agentesActivos} agentes trabajando` } as const;
  if (espera.length) {
    const { tarea, indice } = espera[0];
    return { orbe: 'esperando', texto: espera.length === 1 ? `La fase ${indice + 1} de ${tarea.proyecto.nombre} espera cuota`
      : `${espera.length} fases esperan cuota` } as const;
  }
  return { orbe: decisiones ? 'esperando' : 'reposo', texto: decisiones === 1 ? 'Una tarea espera tu decisión'
    : decisiones > 1 ? `${decisiones} tareas esperan tu decisión` : 'Quimera está en reposo' } as const;
}

export function ultimoPasoHoy(pasos: readonly PasoActividadRust[]) {
  const paso = [...pasos].reverse().find(p => !p.en_curso && p.tipo !== 'pensamiento');
  if (!paso) return;
  const fallo = paso.fallo ? clasificarFallo({
    comando: paso.comando, codigoSalida: paso.codigo_salida, salida: paso.cuerpo,
    detail: paso.subtitulo, etiquetaPaso: paso.titulo,
  }) : undefined;
  return { titulo: paso.titulo, fallo };
}

const etapas = { supervisor: 'Planificando', planificador: 'Planificando', implementador: 'Implementando',
  auditor: 'Auditando', verificador: 'Probando', redactor: 'Redactando', ejecutor: 'Ejecutando' } as const;
export function actividadHoy(corrida: CorridaViva | undefined, inicio: number | undefined, ahora: number) {
  const paso = corrida?.paso_vivo;
  const agente = agenteDelPaso(paso);
  const marca = inicio ?? paso?.inicio_ms;
  const etapa = agente?.rol ? etapas[agente.rol] : paso && etiquetaEtapaViva(paso.tipo);
  return { agente: agente?.nombre, etapa, tiempo: marca != null ? tiempoVivo(ahora - marca) : undefined,
    desdePaso: inicio == null && !!paso };
}

export function avanceHoy(tareas: readonly TareaProyecto[]) {
  const avance = { integradas: 0, verificadas: 0, enCurso: 0, fallidas: 0, pendientes: 0, descartadas: 0 };
  for (const { objetivo } of tareas) for (const fase of objetivo.tareas) {
    if (fase.estado === 'verificada') avance[fase.integrada_en ? 'integradas' : 'verificadas']++;
    else if (fase.estado === 'en_curso' && !objetivo.cancelado && !objetivo.pausado && !objetivo.vencido) avance.enCurso++;
    else if (fallida(fase)) avance.fallidas++;
    else if (fase.estado === 'descartada') avance.descartadas++;
    else avance.pendientes++;
  }
  return avance;
}

export function segmentosAvanceHoy(avance: ReturnType<typeof avanceHoy>) {
  const total = Object.values(avance).reduce((suma, valor) => suma + valor, 0);
  let inicio = 0;
  const partes = Object.entries(avance).filter(([, valor]) => valor > 0).map(([estado, valor]) => {
    const fraccion = valor / total;
    const parte = { estado, valor, inicio, fraccion, activa: estado === 'enCurso', etiqueta: estado === 'enCurso' ? 'en curso' : estado };
    inicio += fraccion;
    return parte;
  });
  return { partes, porcentaje: total ? Math.round(avance.integradas / total * 100) : 0 };
}

export function vigilarBrilloHoy(ciclo: Pick<Animation, 'pause' | 'play'>, doc: Document) {
  const ventana = doc.defaultView;
  const sincronizar = () => {
    if (doc.hidden || !doc.hasFocus() || doc.documentElement.hasAttribute('data-ventana-inactiva')) ciclo.pause();
    else ciclo.play();
  };
  doc.addEventListener('visibilitychange', sincronizar);
  ventana?.addEventListener('focus', sincronizar);
  ventana?.addEventListener('blur', sincronizar);
  const observador = typeof MutationObserver === 'function' ? new MutationObserver(sincronizar) : undefined;
  observador?.observe(doc.documentElement, { attributes: true, attributeFilter: ['data-ventana-inactiva'] });
  sincronizar();
  return () => {
    doc.removeEventListener('visibilitychange', sincronizar);
    ventana?.removeEventListener('focus', sincronizar);
    ventana?.removeEventListener('blur', sincronizar);
    observador?.disconnect();
  };
}

export function proyectosHoy<T extends TareaProyecto>(proyectos: readonly Proyecto[], tareas: readonly T[], bitacora: BitacoraHoy, cierres: CierresHoy) {
  const grupos = agruparTareas(tareas);
  return proyectos.map(proyecto => {
    const grupo = (grupos.get(proyecto.id) ?? []).map(tarea => ({ tarea, fecha: ultimaActividad(tarea, bitacora, cierres[tarea.id]) }))
      .sort((a, b) => (b.fecha ?? 0) - (a.fecha ?? 0));
    const trabajo = grupo.map(g => g.tarea);
    const actual = fasesEnCurso(trabajo)[0];
    const espera = fasesEnEspera(trabajo)[0];
    const requiere = trabajo.find(t => t.estado === 'necesita');
    const pausada = trabajo.find(t => t.objetivo.pausado && t.objetivo.estado !== 'verificado' && !t.objetivo.cancelado && !t.objetivo.vencido);
    const integrada = ultimoIntegrado(trabajo);
    const cierre = integrada && cierres[integrada.id];
    const terminada = cierre?.estado === 'terminado' ? integrada : undefined;
    const tarea = actual?.tarea ?? espera?.tarea ?? requiere ?? pausada ?? grupo[0]?.tarea;
    const fase = actual?.fase ?? espera?.fase ?? tarea?.objetivo.tareas.find(f =>
      f.estado === 'esperando_aprobacion' || fallida(f) || f.estado === 'pendiente') ?? tarea?.objetivo.tareas.at(-1);
    const recorrido = !actual && !espera && !requiere && !pausada && terminada === tarea && !!terminada;
    const estado = actual ? 'En marcha' : espera ? 'En espera de cuota' : requiere ? 'Requiere revisión'
      : pausada ? 'Pausado' : recorrido ? 'Terminado' : tarea && integrada === tarea ?
        (cierre?.estado === 'fallido' ? 'Cierre con fallos' : cierre ? 'Preparando el cierre' : 'Fases integradas') :
        tarea?.objetivo.cancelado ? 'Cancelado' : tarea?.estado === 'error' ? 'Con fases detenidas'
          : tarea?.estado === 'hecha' ? 'Verificado' : tarea ? 'Con fases pendientes' : 'Sin fases registradas';
    const accion = recorrido ? 'Ver recorrido' : pausada && tarea === pausada && !requiere ? 'Reanudar'
      : fase ? 'Ir a la fase' : 'Abrir proyecto';
    return { proyecto, tarea, fase, estado, accion, avance: avanceHoy(trabajo), fecha: grupo[0]?.fecha, terminada,
      fechaCierre: terminada ? Date.parse(cierres[terminada.id]?.terminado_en ?? '') || undefined : undefined };
  }).sort((a, b) => (b.fecha ?? 0) - (a.fecha ?? 0));
}

const etiquetas = { iniciada: 'Fase iniciada', verificada: 'Fase verificada', integrada: 'Fase integrada',
  fallida: 'Falló una fase', cuota: 'Espera por cuota' };
export function lineaHoy<T extends TareaProyecto>(tareas: readonly T[], bitacora: BitacoraHoy, cierres: CierresHoy, hoy: Date) {
  type Evento = { id: string; tarea: T; fecha: number; fase?: string; tipo: HitoObjetivo['tipo'] | 'cierre';
    titulo: string; faseTitulo: string; detalle?: string };
  const desde = +new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate());
  const hasta = +new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() + 1);
  const esHoy = (fecha: number) => fecha >= desde && fecha < hasta;
  return tareas.flatMap(tarea => {
    const eventos = (bitacora[tarea.id]?.hitos ?? []).filter(h => esHoy(h.fecha)).map<Evento>(h => ({
      id: JSON.stringify([tarea.id, h.origen, h.fase, h.tipo]), tarea, fecha: h.fecha, fase: h.fase, tipo: h.tipo,
      titulo: etiquetas[h.tipo], faseTitulo: h.titulo || h.fase.replace(/^fase-([0-9]+)$/, 'Fase $1'),
      detalle: h.tipo === 'integrada' ? h.commit?.slice(0, 8) : h.tipo === 'fallida'
        ? clasificarFallo({ motivo: h.detalle, esFase: true }).causa : h.tipo === 'cuota' ? h.detalle : undefined,
    }));
    const cierre = cierres[tarea.id];
    const fecha = Date.parse(cierre?.terminado_en ?? '');
    if (cierre?.estado === 'terminado' && esHoy(fecha)) eventos.push({
      id: JSON.stringify([tarea.id, 'cierre']), tarea, fecha, tipo: 'cierre', titulo: 'Proyecto terminado', faseTitulo: '',
    });
    return eventos;
  }).sort((a, b) => b.fecha - a.fecha);
}

export function textoEspera(agente: string) {
  return `Espera cuota de ${nombreProveedor(agente)}`;
}
