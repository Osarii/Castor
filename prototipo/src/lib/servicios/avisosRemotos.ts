import type { SupabaseClient } from '@supabase/supabase-js';
import { supabase } from '$lib/supabase';
import { puedeIntegrarFase } from '$lib/modulos/persistente/faseModelo';
import type { ObjetivoPersistente } from './objetivos';

type FilaAviso = {
  destinatario_id: string;
  trabajo_id: null;
  clave_origen: string;
  tipo: 'aprobacion';
  titulo: string;
  detalle: string;
  resuelto: false;
};

type UltimaSincronizacion = {
  usuarioId: string;
  firma: string;
  claves: Set<string>;
  objetivosIds: Set<string>;
};

let ultimaSincronizacion: UltimaSincronizacion | null = null;
let enVuelo: Promise<void> | null = null;
let pendientes: ObjetivoPersistente[] | null = null;
let epoca = 0;

function construirEstadoLocal(objetivos: ObjetivoPersistente[]) {
  const filasBase = avisosQueRequierenPersona(objetivos, '');
  const objetivosIds = [...new Set(objetivos.map((o) => o.id))].sort();
  const claves = filasBase.map((f) => `${f.clave_origen}\0${f.detalle}`).sort();
  return {
    objetivosIds: new Set(objetivosIds),
    firma: JSON.stringify([objetivosIds, claves]),
  };
}

/** Olvida la última huella sincronizada (al cerrar/cambiar sesión o en pruebas). */
export function reiniciarAvisosRemotos(): void {
  epoca++;
  ultimaSincronizacion = null;
  pendientes = null;
}

export function avisosQueRequierenPersona(objetivos: ObjetivoPersistente[], usuarioId: string): FilaAviso[] {
  const filas: FilaAviso[] = [];
  for (const objetivo of objetivos) {
    if (objetivo.cancelado || objetivo.estado === 'cancelado' || objetivo.estado === 'verificado') continue;
    const base = {
      destinatario_id: usuarioId,
      trabajo_id: null,
      tipo: 'aprobacion' as const,
      titulo: 'Quimera: necesita tu decisión',
      resuelto: false as const,
    };
    let fases = 0;
    for (const tarea of objetivo.tareas) {
      let detalle: string | null = null;
      if (tarea.estado === 'esperando_aprobacion') detalle = 'Una fase espera tu aprobación.';
      else if (['fallida', 'bloqueada', 'parcial'].includes(tarea.estado)) detalle = 'Una fase falló o quedó bloqueada. Revisa cómo continuar.';
      else if (puedeIntegrarFase(tarea)) detalle = 'Una fase verificada espera integración.';
      else if (tarea.estado === 'pendiente' && tarea.revision_manual && tarea.intentos === 0
        && tarea.depende_de.every((id) => objetivo.tareas.some((previa) => previa.id === id && previa.estado === 'verificada')))
        detalle = 'Una fase está lista para revisión manual.';
      if (!detalle) continue;
      fases++;
      filas.push({ ...base, clave_origen: `fase:${objetivo.id}:${tarea.id}:${tarea.estado}:${tarea.mision ?? tarea.historial_misiones?.at(-1) ?? ''}:${tarea.intentos}`, detalle });
    }
    if (!fases && ['esperando_operador', 'bloqueado'].includes(objetivo.estado)) {
      filas.push({ ...base, clave_origen: `objetivo:${objetivo.id}:${objetivo.estado}`, detalle: 'Un objetivo espera tu decisión.' });
    }
  }
  return filas;
}

export function idsAvisosObsoletos(
  objetivos: ObjetivoPersistente[],
  vigentes: FilaAviso[],
  avisos: { id: string; clave_origen: string | null }[],
): string[] {
  const clavesVigentes = new Set(vigentes.map((aviso) => aviso.clave_origen));
  const prefijos = objetivos.flatMap((objetivo) => [`fase:${objetivo.id}:`, `objetivo:${objetivo.id}:`]);
  return avisos.filter((aviso) => aviso.clave_origen && !clavesVigentes.has(aviso.clave_origen)
    && prefijos.some((prefijo) => aviso.clave_origen!.startsWith(prefijo))).map((aviso) => aviso.id);
}

async function ejecutarSincronizacion(
  objetivos: ObjetivoPersistente[],
  cliente: SupabaseClient,
): Promise<void> {
  const epocaInicial = epoca;
  const estadoLocal = construirEstadoLocal(objetivos);
  if (ultimaSincronizacion && ultimaSincronizacion.firma === estadoLocal.firma) return;
  const { data: sesion } = await cliente.auth.getSession();
  const usuarioId = sesion.session?.user.id;
  if (!usuarioId) return;
  const previa = ultimaSincronizacion && ultimaSincronizacion.usuarioId === usuarioId
    ? ultimaSincronizacion
    : null;
  if (previa && previa.firma === estadoLocal.firma) return;

  const filas = avisosQueRequierenPersona(objetivos, usuarioId);
  const clavesActuales = new Set(filas.map((f) => f.clave_origen));
  const filasNuevas = previa
    ? filas.filter((f) => !previa.claves.has(f.clave_origen))
    : filas;
  if (filasNuevas.length) {
    const { error } = await cliente.from('avisos').upsert(filasNuevas, {
      onConflict: 'destinatario_id,clave_origen',
      ignoreDuplicates: true,
    });
    if (error) throw error;
  }

  const desaparecioAlgunaClave = previa
    ? [...previa.claves].some((clave) => !clavesActuales.has(clave))
    : true;
  const hayObjetivoNuevo = previa
    ? [...estadoLocal.objetivosIds].some((id) => !previa.objetivosIds.has(id))
    : true;
  if (objetivos.length && (desaparecioAlgunaClave || hayObjetivoNuevo)) {
    const avisos: { id: string; clave_origen: string | null }[] = [];
    for (let desde = 0; ; desde += 500) {
      const { data, error } = await cliente.from('avisos').select('id,clave_origen')
        .eq('destinatario_id', usuarioId).is('trabajo_id', null).eq('resuelto', false)
        .order('id').range(desde, desde + 499);
      if (error) throw error;
      avisos.push(...(data ?? []));
      if (!data || data.length < 500) break;
    }
    const obsoletos = idsAvisosObsoletos(objetivos, filas, avisos);
    for (let indice = 0; indice < obsoletos.length; indice += 100) {
      const { error } = await cliente.from('avisos').update({ resuelto: true })
        .eq('destinatario_id', usuarioId).is('trabajo_id', null).eq('resuelto', false)
        .in('id', obsoletos.slice(indice, indice + 100));
      if (error) throw error;
    }
  }

  if (epoca === epocaInicial) {
    ultimaSincronizacion = {
      usuarioId,
      firma: estadoLocal.firma,
      claves: clavesActuales,
      objetivosIds: estadoLocal.objetivosIds,
    };
  }
}

export function sincronizarAvisosRemotos(
  objetivos: ObjetivoPersistente[],
  cliente: SupabaseClient | null = supabase,
): Promise<void> {
  if (!cliente) return Promise.resolve();
  if (!enVuelo && ultimaSincronizacion && construirEstadoLocal(objetivos).firma === ultimaSincronizacion.firma) {
    return Promise.resolve();
  }
  if (enVuelo) {
    pendientes = objetivos;
    return enVuelo;
  }
  enVuelo = (async () => {
    let actual: ObjetivoPersistente[] | null = objetivos;
    while (actual) {
      await ejecutarSincronizacion(actual, cliente);
      actual = pendientes;
      pendientes = null;
    }
  })().finally(() => {
    enVuelo = null;
    pendientes = null;
  });
  return enVuelo;
}
