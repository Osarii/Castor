import { nombres, ventanas } from '$lib/modulos/cuotas/modelo';
import { faseConAuditoriaIncompleta } from '$lib/modulos/persistente/auditoriaModelo';
import type { TareaObjetivo } from '$lib/modulos/persistente/contrato';
import { ultimoIntegrado } from '$lib/modulos/proyecto/cierre/recorridoModelo';
import type { ListadoConsumo, Precios } from '$lib/servicios/consumo';
import type {
  AccionProyectoHoy,
  AvanceFaseActiva,
  CategoriaProyectoHoy,
  ResumenCuotaCuenta,
  ResumenObjetivoHoy,
  TonoCuota,
} from '$lib/servicios/planVivo';
import { textoReinicio } from '$lib/shell/armazonModelo';
import type { CuotaCuenta } from '$lib/shell/cuotaEstadoModelo';
import type { Proyecto } from '$lib/tipos';
import { agruparTareas, type TareaProyecto } from './hoyModelo';
import {
  fasesEnCurso,
  fasesEnEspera,
  ultimaActividad,
  type BitacoraHoy,
  type CierresHoy,
} from './panoramaHoyModelo';
import { nombreAgenteFase, type EncabezadoHoy, type EstadoOrbeHoy } from './planVivoHoyModelo';
import { consumoHoy } from './recursosHoyModelo';

export const RAZON_SIN_DATO_HOY = 'Revisá la fase para ver el detalle';

export interface TarjetaProyectoHoy<T extends TareaProyecto = TareaProyecto> {
  proyecto: Proyecto;
  tarea?: T;
  fase?: TareaObjetivo;
  categoria: CategoriaProyectoHoy;
  etiquetaEstado: string;
  estadoPastilla: 'fallida' | 'pausado' | 'terminado' | 'en_curso' | 'sin_fases_todavia';
  razon: string;
  accion: AccionProyectoHoy;
  necesitaDeVos: boolean;
  fecha?: number;
}

const dolaresDosDecimales = new Intl.NumberFormat('es-CR', {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});

const fallida = (f: TareaObjetivo) =>
  ['fallida', 'fallida_auditoria', 'auditoria_incompleta', 'bloqueada', 'parcial'].includes(f.estado);

function estadoPastillaDe(categoria: CategoriaProyectoHoy): TarjetaProyectoHoy['estadoPastilla'] {
  switch (categoria) {
    case 'fallo': return 'fallida';
    case 'pausado': return 'pausado';
    case 'terminado': return 'terminado';
    case 'en_curso': return 'en_curso';
    default: return 'sin_fases_todavia';
  }
}

/** Línea de estado del encabezado simple: fase activa con brillo o estado de reposo con conteo de proyectos que necesitan atención. */
export function encabezadoSimpleHoy<T extends TareaProyecto>(
  tareas: readonly T[],
  avances: ReadonlyMap<string, AvanceFaseActiva>,
  proyectosQueNecesitan: number,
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

  if (proyectosQueNecesitan > 0) {
    const detalle = proyectosQueNecesitan === 1
      ? '1 proyecto necesita de vos'
      : `${proyectosQueNecesitan} proyectos necesitan de vos`;
    return {
      orbe: 'esperando',
      linea: `Todo en reposo · ${detalle}`,
      vivo: false,
    };
  }

  return { orbe: 'reposo', linea: 'Todo en reposo', vivo: false };
}

/** Formatea el consumo del día en una sola línea con dos decimales: «hoy ≈ USD 7,42». */
export function textoConsumoLineaHoy(
  uso: { listado: ListadoConsumo; precios: Precios } | undefined,
  ahora: number,
): string | null {
  if (!uso) return null;
  const delDia = consumoHoy(uso.listado.filas, uso.precios, new Date(ahora));
  if (delDia.costo.disponible) {
    const monto = dolaresDosDecimales.format(delDia.costo.valor).replace('.', ',');
    return `hoy ≈ USD ${monto}`;
  }
  if (delDia.llamadas > 0) {
    return `hoy · ${delDia.llamadas} ${delDia.llamadas === 1 ? 'llamada' : 'llamadas'}`;
  }
  return 'hoy ≈ USD 0,00';
}

/** Calcula el tono visual de una cuota: rojo (< 15 %), ámbar (< 40 %), verde (>= 40 %), neutro (sin dato). */
export function tonoCuotaSimple(disponible: number | null | undefined): TonoCuota {
  if (disponible == null || !Number.isFinite(disponible)) return 'neutro';
  if (disponible < 15) return 'rojo';
  if (disponible < 40) return 'ambar';
  return 'verde';
}

/** Combina el resumen de cuotas de Rust con el respaldo de `datos.cuentasCuota` mientras carga o en modo web. */
export function cuotasTarjetasHoy(
  desdeRust: readonly ResumenCuotaCuenta[],
  cuentasRespaldo: ReadonlyMap<string, CuotaCuenta>,
  ahora: number,
): ResumenCuotaCuenta[] {
  if (desdeRust.length) return [...desdeRust];
  return [...cuentasRespaldo].map(([id, { proveedor, nombre, lectura }]) => {
    const lista = ventanas(lectura, ahora);
    const sesion = lista.find(v => v.nombre === 'Sesión' && !v.reinicioPasado);
    const semana = lista.find(v => v.nombre === 'Semana' && !v.reinicioPasado);
    const sesionDisp = sesion?.restante != null ? Math.round(sesion.restante) : null;
    const semanaDisp = semana?.restante != null ? Math.round(semana.restante) : null;
    const referencia = sesionDisp ?? semanaDisp;
    const sinDato = referencia === null;
    const reinicioTxt = sesion?.marcaReinicio != null
      ? capitalizarReinicio(textoReinicio(sesion.marcaReinicio, ahora))
      : null;
    const semanaReinicioTxt = semana?.marcaReinicio != null
      ? capitalizarReinicio(textoReinicio(semana.marcaReinicio, ahora))
      : null;
    return {
      id,
      proveedor,
      proveedor_nombre: nombres[proveedor],
      cuenta_id: id.split(':')[1] ?? 'predeterminada',
      cuenta_nombre: nombre,
      sesion_disponible: sesionDisp,
      sesion_reinicio_unix: sesion?.marcaReinicio != null ? Math.floor(sesion.marcaReinicio / 1000) : null,
      sesion_reinicio_texto: reinicioTxt,
      semana_disponible: semanaDisp,
      semana_reinicio_unix: semana?.marcaReinicio != null ? Math.floor(semana.marcaReinicio / 1000) : null,
      semana_reinicio_texto: semanaReinicioTxt,
      tono: tonoCuotaSimple(referencia),
      sin_dato: sinDato,
      motivo: sinDato ? (lectura?.motivo ?? (lectura?.usoLocal ? 'Solo uso local' : null)) : null,
    };
  });
}

function capitalizarReinicio(texto: string): string {
  if (!texto || texto === 'sin hora de reinicio') return 'Sin hora de reinicio';
  const limpio = texto.replace(/^reinicia\b/i, 'Vuelve');
  return limpio.charAt(0).toUpperCase() + limpio.slice(1);
}

function respaldoSinRust<T extends TareaProyecto>(
  proyecto: Proyecto,
  grupo: readonly { tarea: T; fecha?: number }[],
  cierres: CierresHoy,
): TarjetaProyectoHoy<T> {
  const trabajo = grupo.map(g => g.tarea);
  const fecha = grupo[0]?.fecha;
  if (!trabajo.length) {
    return {
      proyecto,
      categoria: 'sin_fases',
      etiquetaEstado: 'Sin fases',
      estadoPastilla: 'sin_fases_todavia',
      razon: 'Sin fases registradas',
      accion: 'Abrir',
      necesitaDeVos: false,
      fecha,
    };
  }
  const actual = fasesEnCurso(trabajo)[0];
  if (actual) {
    return {
      proyecto,
      tarea: actual.tarea,
      fase: actual.fase,
      categoria: 'en_curso',
      etiquetaEstado: 'En marcha',
      estadoPastilla: 'en_curso',
      razon: `Fase ${actual.indice + 1} de ${actual.total} en curso`,
      accion: 'Ir a la fase',
      necesitaDeVos: false,
      fecha,
    };
  }
  for (const t of trabajo) {
    const aud = !t.objetivo.cancelado ? faseConAuditoriaIncompleta(t.objetivo.tareas) : undefined;
    if (aud) {
      return {
        proyecto,
        tarea: t,
        fase: aud,
        categoria: 'fallo',
        etiquetaEstado: 'Auditoría incompleta',
        estadoPastilla: 'fallida',
        razon: 'Auditoría incompleta: volvé a auditar la fase',
        accion: 'Volver a auditar',
        necesitaDeVos: true,
        fecha,
      };
    }
  }
  const falloTarea = trabajo.find(t =>
    !t.objetivo.cancelado && (t.objetivo.tareas.some(fallida) || cierres[t.id]?.estado === 'fallido'),
  );
  if (falloTarea) {
    const fase = falloTarea.objetivo.tareas.find(fallida) ?? falloTarea.objetivo.tareas.at(-1);
    return {
      proyecto,
      tarea: falloTarea,
      fase,
      categoria: 'fallo',
      etiquetaEstado: 'Falló',
      estadoPastilla: 'fallida',
      razon: RAZON_SIN_DATO_HOY,
      accion: 'Ir a la fase',
      necesitaDeVos: true,
      fecha,
    };
  }
  const espera = fasesEnEspera(trabajo)[0];
  if (espera) {
    return {
      proyecto,
      tarea: espera.tarea,
      fase: espera.fase,
      categoria: 'pausado',
      etiquetaEstado: 'Pausado',
      estadoPastilla: 'pausado',
      razon: 'Pausado por cuota del proveedor',
      accion: 'Ir a la fase',
      necesitaDeVos: false,
      fecha,
    };
  }
  const pausada = trabajo.find(t =>
    t.objetivo.pausado && !t.objetivo.cancelado && !t.objetivo.vencido && t.objetivo.estado !== 'verificado',
  );
  if (pausada) {
    const fase = pausada.objetivo.tareas.find(f => f.estado !== 'verificada' && f.estado !== 'descartada');
    return {
      proyecto,
      tarea: pausada,
      fase,
      categoria: 'pausado',
      etiquetaEstado: 'Pausado',
      estadoPastilla: 'pausado',
      razon: 'En pausa · listo para reanudar',
      accion: 'Reanudar',
      necesitaDeVos: true,
      fecha,
    };
  }
  const integrada = ultimoIntegrado(trabajo);
  const cierre = integrada ? cierres[integrada.id] : undefined;
  if (integrada && cierre?.estado === 'terminado') {
    return {
      proyecto,
      tarea: integrada,
      fase: integrada.objetivo.tareas.at(-1),
      categoria: 'terminado',
      etiquetaEstado: 'Terminado',
      estadoPastilla: 'terminado',
      razon: `${integrada.objetivo.tareas.length} ${integrada.objetivo.tareas.length === 1 ? 'fase integrada' : 'fases integradas'}`,
      accion: 'Ver recorrido',
      necesitaDeVos: false,
      fecha,
    };
  }
  const primera = trabajo[0];
  const verificada = primera.objetivo.estado === 'verificado'
    || (primera.objetivo.tareas.length > 0 && primera.objetivo.tareas.every(f => f.estado === 'verificada'));
  if (verificada) {
    return {
      proyecto,
      tarea: primera,
      fase: primera.objetivo.tareas.at(-1),
      categoria: 'terminado',
      etiquetaEstado: 'Terminado',
      estadoPastilla: 'terminado',
      razon: `${primera.objetivo.tareas.length} ${primera.objetivo.tareas.length === 1 ? 'fase verificada' : 'fases verificadas'}`,
      accion: 'Ir a la fase',
      necesitaDeVos: false,
      fecha,
    };
  }
  return {
    proyecto,
    tarea: primera,
    fase: primera.objetivo.tareas.find(f => f.estado === 'pendiente') ?? primera.objetivo.tareas.at(-1),
    categoria: 'sin_fases',
    etiquetaEstado: primera.objetivo.tareas.length ? 'Pendiente' : 'Sin fases',
    estadoPastilla: 'sin_fases_todavia',
    razon: primera.objetivo.tareas.length ? 'Con fases pendientes' : 'Sin fases registradas',
    accion: primera.objetivo.tareas.length ? 'Ir a la fase' : 'Abrir',
    necesitaDeVos: false,
    fecha,
  };
}

const prioridadCategoria: Record<CategoriaProyectoHoy, number> = {
  en_curso: 0,
  fallo: 1,
  pausado: 2,
  terminado: 3,
  sin_fases: 4,
};

/**
 * Construye las tarjetas de proyectos para la cuadrícula bento de Hoy, combinando los resúmenes
 * calculados en Rust (`resumenesPorObjetivo`) con la lista de proyectos y fechas de actividad.
 * Ordena primero los proyectos que necesitan de vos y luego el resto por actividad reciente.
 */
export function tarjetasProyectosHoy<T extends TareaProyecto>(
  proyectos: readonly Proyecto[],
  tareas: readonly T[],
  bitacora: BitacoraHoy,
  cierres: CierresHoy,
  resumenesPorObjetivo: ReadonlyMap<string, ResumenObjetivoHoy>,
): TarjetaProyectoHoy<T>[] {
  const grupos = agruparTareas(tareas);
  const tarjetas = proyectos.map<TarjetaProyectoHoy<T>>(proyecto => {
    const grupo = (grupos.get(proyecto.id) ?? [])
      .map(tarea => ({ tarea, fecha: ultimaActividad(tarea, bitacora, cierres[tarea.id]) }))
      .sort((a, b) => (b.fecha ?? 0) - (a.fecha ?? 0));
    const fecha = grupo[0]?.fecha;

    const conResumen = grupo
      .map(item => ({ ...item, resumen: resumenesPorObjetivo.get(item.tarea.id) }))
      .filter((item): item is { tarea: T; fecha: number | undefined; resumen: ResumenObjetivoHoy } => Boolean(item.resumen));

    if (!conResumen.length) {
      return respaldoSinRust(proyecto, grupo, cierres);
    }

    // Elegir el objetivo más relevante del proyecto (en curso > necesita de vos > mayor prioridad > más reciente)
    conResumen.sort((a, b) => {
      const aCurso = a.resumen.categoria === 'en_curso' ? 0 : 1;
      const bCurso = b.resumen.categoria === 'en_curso' ? 0 : 1;
      if (aCurso !== bCurso) return aCurso - bCurso;
      const aNec = a.resumen.necesita_de_vos ? 0 : 1;
      const bNec = b.resumen.necesita_de_vos ? 0 : 1;
      if (aNec !== bNec) return aNec - bNec;
      const pDiff = prioridadCategoria[a.resumen.categoria] - prioridadCategoria[b.resumen.categoria];
      if (pDiff !== 0) return pDiff;
      return (b.fecha ?? 0) - (a.fecha ?? 0);
    });

    const elegido = conResumen[0];
    const r = elegido.resumen;
    const fase = r.fase_id
      ? elegido.tarea.objetivo.tareas.find(f => f.id === r.fase_id)
      : elegido.tarea.objetivo.tareas.at(-1);

    return {
      proyecto,
      tarea: elegido.tarea,
      fase,
      categoria: r.categoria,
      etiquetaEstado: r.etiqueta_estado,
      estadoPastilla: estadoPastillaDe(r.categoria),
      razon: r.razon || RAZON_SIN_DATO_HOY,
      accion: r.accion,
      necesitaDeVos: r.necesita_de_vos,
      fecha,
    };
  });

  // Orden: primero los que necesitan de vos (fallos antes que pausados), después los demás por actividad reciente.
  return tarjetas.sort((a, b) => {
    if (a.necesitaDeVos !== b.necesitaDeVos) return a.necesitaDeVos ? -1 : 1;
    if (a.necesitaDeVos && b.necesitaDeVos) {
      const pDiff = prioridadCategoria[a.categoria] - prioridadCategoria[b.categoria];
      if (pDiff !== 0) return pDiff;
    }
    return (b.fecha ?? 0) - (a.fecha ?? 0);
  });
}
