import { esConsultor, AVISO_CONSULTOR } from '$lib/estado/authEscritorio.svelte';
// Servicio del módulo «Escucha»: integración de reportes, seguimiento con hash,
// adjuntos validados en Rust y creación de trabajos para Fiber.
import { supabase } from '$lib/supabase';
import { invoke } from '@tauri-apps/api/core';

export type TipoReporte = 'bug' | 'recomendacion' | 'experiencia';
export type EstadoReporte = 'nuevo' | 'en_revision' | 'planificado' | 'resuelto' | 'cerrado';
export type PrioridadReporte = 'baja' | 'media' | 'alta';

export interface HistorialEstado {
  status: EstadoReporte;
  at: string;
}

export interface PropuestaMisionFiber {
  schema: string;
  report_id: string;
  title: string;
  objective: string;
  criteria: string;
  requires_review: boolean;
}

export interface AdjuntoEscucha {
  id: string;
  reporte_id?: string;
  nombre: string;
  mime: string;
  datos: string;
  tamano: number;
  ancho?: number | null;
  alto?: number | null;
  creado?: string;
}

export interface ReporteEscucha {
  id: string;
  fde_id: string | null;
  kind: TipoReporte;
  title: string;
  description: string;
  steps: string;
  expected: string;
  version: string;
  platform: string;
  name: string;
  email: string;
  consent: boolean;
  status: EstadoReporte;
  priority: PrioridadReporte;
  notes: string;
  tracking_hash?: string;
  history: HistorialEstado[];
  mission: PropuestaMisionFiber | null;
  trabajo_id: string | null;
  adjuntos?: AdjuntoEscucha[];
  creado: string;
  actualizado: string;
}

export interface AuditoriaEscucha {
  id: string;
  fde_id: string | null;
  reporte_id: string | null;
  accion: string;
  detalle: string;
  creado: string;
}

export interface ComprobanteSeguimiento {
  id: string;
  tracking_token: string;
}

export const ETIQUETAS_ESTADO: Record<EstadoReporte, string> = {
  nuevo: 'Nuevo',
  en_revision: 'En revisión',
  planificado: 'Planificado',
  resuelto: 'Resuelto',
  cerrado: 'Cerrado',
};

export const ETIQUETAS_TIPO: Record<TipoReporte, string> = {
  bug: 'Error de software',
  recomendacion: 'Idea o mejora',
  experiencia: 'Experiencia de uso',
};

export const ETIQUETAS_ACCIONES: Record<string, string> = {
  create_report: 'Reporte registrado',
  triage_report: 'Seguimiento actualizado',
  rotate_tracking: 'Clave de seguimiento reemplazada',
  prepare_mission: 'Propuesta de misión guardada',
  create_job_fiber: 'Trabajo creado para Fiber',
};

export function esEntornoTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/** Calcula el hash SHA-256 de una cadena UTF-8 en formato hexadecimal. */
export async function calcularSha256(cadena: string): Promise<string> {
  if (esEntornoTauri()) {
    try {
      return await invoke<string>('hashear_clave_seguimiento', { token: cadena });
    } catch (err) {
      console.warn('Fallo en comando Tauri hashear_clave_seguimiento, usando WebCrypto:', err);
    }
  }
  const encoder = new TextEncoder();
  const data = encoder.encode(cadena);
  const hashBuffer = await crypto.subtle.digest('SHA-256', data);
  const hashArray = Array.from(new Uint8Array(hashBuffer));
  return hashArray.map((b) => b.toString(16).padStart(2, '0')).join('');
}

/** Genera un par de clave de seguimiento y hash seguro. */
export async function generarClave(): Promise<{ token: string; hash: string }> {
  if (esEntornoTauri()) {
    try {
      return await invoke<{ token: string; hash: string }>('generar_clave_seguimiento');
    } catch (err) {
      console.warn('Fallo en comando Tauri generar_clave_seguimiento, usando fallback:', err);
    }
  }
  const bytes = new Uint8Array(32);
  crypto.getRandomValues(bytes);
  const token = Array.from(bytes).map((b) => b.toString(16).padStart(2, '0')).join('');
  const hash = await calcularSha256(token);
  return { token, hash };
}

/** Valida los adjuntos mediante el analizador de seguridad en Rust. */
export async function validarAdjuntos(adjuntos: AdjuntoEscucha[]): Promise<AdjuntoEscucha[]> {
  if (adjuntos.length === 0) return [];
  if (adjuntos.length > 3) throw new Error('Se admite un máximo de tres adjuntos por reporte.');

  const total = adjuntos.reduce((acc, a) => acc + (a.tamano || 0), 0);
  if (total > 3 * 1024 * 1024) throw new Error('Los adjuntos no deben exceder 3 MiB en total.');

  if (esEntornoTauri()) {
    const validados = await invoke<Array<{
      id: string;
      nombre: string;
      mime: string;
      tamano: number;
      ancho?: number | null;
      alto?: number | null;
    }>>('validar_adjuntos_escucha', {
      adjuntos: adjuntos.map((a) => ({
        id: a.id,
        nombre: a.nombre,
        mime: a.mime,
        datos: a.datos,
      })),
    });

    return adjuntos.map((a, i) => ({
      ...a,
      ancho: validados[i]?.ancho ?? null,
      alto: validados[i]?.alto ?? null,
      tamano: validados[i]?.tamano ?? a.tamano,
    }));
  }

  // Fallback para pruebas unitarias / navegador
  for (const a of adjuntos) {
    if (!['image/png', 'image/jpeg', 'image/webp', 'text/plain'].includes(a.mime)) {
      throw new Error(`Tipo de archivo no admitido: ${a.mime}`);
    }
    if (a.nombre.includes('/') || a.nombre.includes('\\')) {
      throw new Error('El nombre de archivo contiene caracteres inválidos.');
    }
  }
  return adjuntos;
}

/** Prepara la estructura formal de una propuesta para Fiber. */
export async function prepararPropuestaMision(
  reporteId: string,
  titulo: string,
  objetivo: string,
  criterios: string,
): Promise<PropuestaMisionFiber> {
  if (esEntornoTauri()) {
    try {
      return await invoke<PropuestaMisionFiber>('preparar_propuesta_mision', {
        reporteId,
        titulo,
        objetivo,
        criterios,
      });
    } catch (err) {
      console.warn('Fallo en comando Tauri preparar_propuesta_mision, usando fallback:', err);
    }
  }

  const obj = objetivo.trim();
  const crit = criterios.trim();
  if (!obj || obj.length > 5000) throw new Error('El objetivo debe tener entre 1 y 5000 caracteres.');
  if (!crit || crit.length > 3000) throw new Error('Los criterios deben tener entre 1 y 3000 caracteres.');

  return {
    schema: 'castor.crm.mission.v1',
    report_id: reporteId,
    title: titulo.trim(),
    objective: obj,
    criteria: crit,
    requires_review: true,
  };
}

/** Parsea el archivo JSON de un comprobante de seguimiento. */
export function parsearComprobante(texto: string): ComprobanteSeguimiento {
  if (new TextEncoder().encode(texto).length > 4096) {
    throw new Error('El comprobante es demasiado grande.');
  }
  let data: Record<string, unknown>;
  try {
    data = JSON.parse(texto);
  } catch {
    throw new Error('El comprobante no es un archivo JSON válido.');
  }
  const id = typeof data?.id === 'string' ? data.id : '';
  const token = typeof data?.tracking_token === 'string' ? data.tracking_token : '';
  if (!/^[a-f0-9-]{36}$/i.test(id) || !/^[a-f0-9]{64}$/i.test(token)) {
    throw new Error('El comprobante no contiene una referencia y una clave válidas.');
  }
  return { id, tracking_token: token };
}

/** Decodifica una cadena base64 a sus bytes originales sin recodificar en UTF-8. */
export function decodificarBase64(base64: string): Uint8Array<ArrayBuffer> {
  try {
    const binario = atob(base64);
    const bytes = new Uint8Array(binario.length);
    for (let i = 0; i < binario.length; i++) {
      bytes[i] = binario.charCodeAt(i);
    }
    return bytes;
  } catch {
    throw new Error('El contenido base64 del archivo adjunto no es válido.');
  }
}

/** Construye un Blob preservando bytes binarios o serializando objetos como JSON. */
export function crearBlobDescarga(datos: unknown, mime = 'application/json'): Blob {
  const contenido: BlobPart =
    datos instanceof Uint8Array
      ? new Uint8Array(datos)
      : datos instanceof ArrayBuffer || datos instanceof Blob || typeof datos === 'string'
        ? datos
        : JSON.stringify(datos, null, 2);
  return new Blob([contenido], { type: mime });
}

/** Descarga un archivo binario, de texto o JSON en el equipo. */
export function descargarArchivo(nombre: string, datos: unknown, mime = 'application/json'): void {
  if (typeof window === 'undefined') return;
  const blob = crearBlobDescarga(datos, mime);
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = nombre;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

// ---------------------------------------------------------------------------
// Operaciones con Supabase (autenticado como FDE)
// ---------------------------------------------------------------------------

function obtenerCliente() {
  if (!esConsultor()) throw new Error(AVISO_CONSULTOR);
  if (!supabase) throw new Error('Falta configurar Supabase en .env.local.');
  return supabase;
}

export const servicioEscucha = {
  /** Lista reportes pertenecientes al FDE autenticado. */
  async listarReportes(): Promise<ReporteEscucha[]> {
    const db = obtenerCliente();
    const { data, error } = await db
      .from('escucha_reportes')
      .select('*, escucha_adjuntos(*)')
      .order('creado', { ascending: false });

    if (error) throw new Error(error.message || 'No se pudieron consultar los reportes.');

    return (data || []).map((fila) => ({
      ...fila,
      adjuntos: fila.escucha_adjuntos || [],
      history: Array.isArray(fila.history) ? fila.history : [],
    })) as ReporteEscucha[];
  },

  /** Obtiene un reporte específico por su ID. */
  async obtenerReporte(id: string): Promise<ReporteEscucha | null> {
    const db = obtenerCliente();
    const { data, error } = await db
      .from('escucha_reportes')
      .select('*, escucha_adjuntos(*)')
      .eq('id', id)
      .single();

    if (error || !data) return null;

    return {
      ...data,
      adjuntos: data.escucha_adjuntos || [],
      history: Array.isArray(data.history) ? data.history : [],
    } as ReporteEscucha;
  },

  /** Crea un nuevo reporte con adjuntos validados y devuelve el comprobante. */
  async crearReporte(
    datos: {
      kind: TipoReporte;
      title: string;
      description: string;
      steps?: string;
      expected?: string;
      version?: string;
      platform?: string;
      name?: string;
      email?: string;
      consent?: boolean;
    },
    adjuntos: AdjuntoEscucha[] = [],
  ): Promise<{ reporte: ReporteEscucha; comprobante: ComprobanteSeguimiento }> {
    const db = obtenerCliente();
    const { data: sesion } = await db.auth.getSession();
    const fdeId = sesion?.session?.user?.id ?? null;

    // Validación rigurosa de adjuntos en Rust antes de persistir
    const adjuntosValidados = await validarAdjuntos(adjuntos);
    const { token, hash } = await generarClave();

    const ahora = new Date().toISOString();
    const { data, error } = await db
      .from('escucha_reportes')
      .insert({
        fde_id: fdeId,
        kind: datos.kind,
        title: datos.title.trim(),
        description: datos.description.trim(),
        steps: (datos.steps || '').trim(),
        expected: (datos.expected || '').trim(),
        version: (datos.version || '').trim(),
        platform: (datos.platform || '').trim(),
        name: (datos.name || '').trim(),
        email: (datos.email || '').trim(),
        consent: Boolean(datos.consent),
        status: 'nuevo',
        priority: 'media',
        notes: '',
        tracking_hash: hash,
        history: [{ status: 'nuevo', at: ahora }],
      })
      .select()
      .single();

    if (error || !data) throw new Error(error?.message || 'No se pudo crear el reporte.');

    const reporteId = data.id;

    if (adjuntosValidados.length > 0) {
      const filasAdjuntos = adjuntosValidados.map((a) => ({
        id: a.id,
        reporte_id: reporteId,
        nombre: a.nombre,
        mime: a.mime,
        datos: a.datos,
        tamano: a.tamano,
      }));
      const { error: errAdj } = await db.from('escucha_adjuntos').insert(filasAdjuntos);
      if (errAdj) {
        throw new Error(errAdj.message || 'El reporte se creó, pero no se pudieron guardar los adjuntos.');
      }
    }

    // Auditoría
    await db.from('escucha_auditoria').insert({
      fde_id: fdeId,
      reporte_id: reporteId,
      accion: 'create_report',
      detalle: `Reporte creado: ${datos.title.trim()}`,
    });

    const creado: ReporteEscucha = {
      ...data,
      adjuntos: adjuntosValidados,
      history: [{ status: 'nuevo', at: ahora }],
    };

    return {
      reporte: creado,
      comprobante: { id: reporteId, tracking_token: token },
    };
  },

  /** Actualiza la clasificación, notas e historial del reporte. */
  async actualizarSeguimiento(
    id: string,
    cambios: {
      status: EstadoReporte;
      priority: PrioridadReporte;
      notes: string;
    },
    historialActual: HistorialEstado[],
  ): Promise<ReporteEscucha> {
    const db = obtenerCliente();
    const { data: sesion } = await db.auth.getSession();
    const fdeId = sesion?.session?.user?.id ?? null;

    const ahora = new Date().toISOString();
    let nuevoHistorial = [...historialActual];
    const ultimoEstado = nuevoHistorial[nuevoHistorial.length - 1]?.status;

    if (ultimoEstado !== cambios.status) {
      nuevoHistorial.push({ status: cambios.status, at: ahora });
    }

    const { data, error } = await db
      .from('escucha_reportes')
      .update({
        status: cambios.status,
        priority: cambios.priority,
        notes: cambios.notes,
        history: nuevoHistorial,
        actualizado: ahora,
      })
      .eq('id', id)
      .select('*, escucha_adjuntos(*)')
      .single();

    if (error || !data) throw new Error(error?.message || 'No se pudo actualizar el seguimiento.');

    await db.from('escucha_auditoria').insert({
      fde_id: fdeId,
      reporte_id: id,
      accion: 'triage_report',
      detalle: `Estado: ${cambios.status}, Prioridad: ${cambios.priority}`,
    });

    return {
      ...data,
      adjuntos: data.escucha_adjuntos || [],
      history: data.history || [],
    } as ReporteEscucha;
  },

  /** Reemplaza la clave de seguimiento y devuelve el nuevo comprobante. */
  async rotarClaveSeguimiento(id: string): Promise<ComprobanteSeguimiento> {
    const db = obtenerCliente();
    const { data: sesion } = await db.auth.getSession();
    const fdeId = sesion?.session?.user?.id ?? null;

    const { token, hash } = await generarClave();

    const { error } = await db
      .from('escucha_reportes')
      .update({ tracking_hash: hash, actualizado: new Date().toISOString() })
      .eq('id', id);

    if (error) throw new Error(error.message || 'No se pudo reemplazar la clave de seguimiento.');

    await db.from('escucha_auditoria').insert({
      fde_id: fdeId,
      reporte_id: id,
      accion: 'rotate_tracking',
      detalle: 'Clave privada reemplazada y comprobante regenerado.',
    });

    return { id, tracking_token: token };
  },

  /** Guarda la propuesta revisada de misión para Fiber en el reporte. */
  async guardarPropuestaMision(
    reporteId: string,
    titulo: string,
    objetivo: string,
    criterios: string,
  ): Promise<PropuestaMisionFiber> {
    const db = obtenerCliente();
    const { data: sesion } = await db.auth.getSession();
    const fdeId = sesion?.session?.user?.id ?? null;

    const mision = await prepararPropuestaMision(reporteId, titulo, objetivo, criterios);

    const { error } = await db
      .from('escucha_reportes')
      .update({ mission: mision, actualizado: new Date().toISOString() })
      .eq('id', reporteId);

    if (error) throw new Error(error.message || 'No se pudo guardar la propuesta de misión.');

    await db.from('escucha_auditoria').insert({
      fde_id: fdeId,
      reporte_id: reporteId,
      accion: 'prepare_mission',
      detalle: `Propuesta de misión: ${titulo}`,
    });

    return mision;
  },

  /**
   * REPORTE → FIBER:
   * Crea un trabajo real en la tabla `trabajos` de Supabase a partir del reporte revisado,
   * asignado al FDE con su objetivo y criterios listos para ser lanzados con el flujo existente.
   */
  async crearTrabajoParaFiber(
    reporte: ReporteEscucha,
    objetivo: string,
    criterios: string,
  ): Promise<{ trabajoId: string; titulo: string }> {
    const db = obtenerCliente();
    const { data: sesion } = await db.auth.getSession();
    const fdeId = sesion?.session?.user?.id;
    if (!fdeId) throw new Error('Inicia sesión como FDE para crear el trabajo.');

    const resumenTrabajo = `Objetivo:\n${objetivo.trim()}\n\nCriterios de aceptación:\n${criterios.trim()}`;
    const idCorto = reporte.id.slice(0, 8);
    const tituloTrabajo = `[Escucha #${idCorto}] ${reporte.title.slice(0, 80)}`;

    // 1. Insertar trabajo en la tabla trabajos de Supabase
    const { data: trabajo, error: errTrabajo } = await db
      .from('trabajos')
      .insert({
        empresario_id: fdeId, // Asignado a sí mismo para el flujo de taller FDE
        fde_id: fdeId,
        titulo: tituloTrabajo,
        resumen: resumenTrabajo,
        estado: 'revision',
      })
      .select('id, titulo')
      .single();

    if (errTrabajo || !trabajo) {
      throw new Error(errTrabajo?.message || 'No se pudo crear el trabajo en Supabase.');
    }

    // 2. Insertar evento en la línea de tiempo del trabajo
    await db.from('eventos_trabajo').insert({
      trabajo_id: trabajo.id,
      tipo: 'reporte_escucha',
      texto: `Trabajo creado a partir del reporte de Escucha: ${reporte.title}`,
    });

    // 3. Vincular trabajo_id en el reporte de Escucha
    const { error: errVinculo } = await db
      .from('escucha_reportes')
      .update({ trabajo_id: trabajo.id, actualizado: new Date().toISOString() })
      .eq('id', reporte.id);

    if (errVinculo) {
      throw new Error(errVinculo.message || 'Se creó el trabajo, pero no se pudo vincular al reporte.');
    }

    // 4. Registrar en la auditoría de Escucha
    await db.from('escucha_auditoria').insert({
      fde_id: fdeId,
      reporte_id: reporte.id,
      accion: 'create_job_fiber',
      detalle: `Trabajo creado con ID ${trabajo.id}`,
    });

    return { trabajoId: trabajo.id, titulo: trabajo.titulo };
  },

  /** Consulta el estado público mediante RPC con el ID y la clave privada; el hash se calcula en la base de datos. */
  async consultarSeguimientoPublico(
    id: string,
    token: string,
  ): Promise<{
    id: string;
    title: string;
    kind: TipoReporte;
    status: EstadoReporte;
    history: HistorialEstado[];
    creado: string;
    actualizado: string;
  }> {
    const db = obtenerCliente();
    const { data, error } = await db.rpc('consultar_seguimiento_escucha', {
      p_reporte_id: id,
      p_clave: token.trim(),
    });

    if (error) throw new Error(error.message || 'No se pudo consultar el seguimiento.');

    const fila = Array.isArray(data) ? data[0] : data;
    if (!fila) {
      throw new Error('Comprobante no encontrado o clave privada incorrecta.');
    }

    return {
      id: fila.id,
      title: fila.title,
      kind: fila.kind,
      status: fila.status,
      history: Array.isArray(fila.history) ? fila.history : [],
      creado: fila.creado,
      actualizado: fila.actualizado,
    };
  },

  /** Lista la auditoría de acciones del FDE. */
  async listarAuditoria(reporteId?: string): Promise<AuditoriaEscucha[]> {
    const db = obtenerCliente();
    let q = db.from('escucha_auditoria').select('*').order('creado', { ascending: false }).limit(200);
    if (reporteId) q = q.eq('reporte_id', reporteId);

    const { data, error } = await q;
    if (error) throw new Error(error.message || 'No se pudo obtener la auditoría.');
    return (data || []) as AuditoriaEscucha[];
  },
};
