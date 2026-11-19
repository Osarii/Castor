// Servicios reales del escritorio: Supabase para FDE/trabajos/avisos/dispositivos
// y Tauri (servidor Go local) para proyectos, reuniones, transcripciones y casos.
import { supabase } from '$lib/supabase';
import type {
  AvisoFde,
  CodigoVinculacion,
  Dispositivo,
  EstadoTrabajo,
  MensajeTrabajo,
  NuevoTrabajoEntrada,
  PerfilFde,
  Trabajo,
} from '$lib/tipos';
import { construirCargaQr, generarCodigoSeguro, VIGENCIA_QR_MS } from '$lib/util/codigoQr';
import { servicioSupabaseMovil } from '../../movil/datos/supabaseMovil';
import type { AvisoDb, EstadoTrabajoDb, TrabajoDb } from '../../movil/datos/tipos';
import { serviciosTauri } from './tauri';
import type { Servicios } from './tipos';

export function enTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

function mapearEstadoTrabajo(est: EstadoTrabajoDb): EstadoTrabajo {
  if (est === 'terminado') return 'cerrado';
  if (est === 'recibido') return 'abierto';
  return 'en_curso';
}

function etiquetaEtapa(est: EstadoTrabajoDb): string {
  const mapa: Record<EstadoTrabajoDb, string> = {
    recibido: 'Recibido',
    revision: 'En revisión',
    propuesta: 'Propuesta enviada',
    aceptado: 'Propuesta aceptada',
    en_marcha: 'En marcha',
    pausado: 'Pausado · requiere decisión',
    terminado: 'Terminado',
  };
  return mapa[est] ?? est;
}

export function mapearTrabajoDb(t: TrabajoDb): Trabajo {
  return {
    id: t.id,
    titulo: t.titulo,
    sector: 'Servicios',
    publicado: new Date(t.creado).toLocaleDateString('es', { day: 'numeric', month: 'short' }),
    encaje: 0,
    resumenCorto: t.resumen || 'Sin resumen registrado.',
    resumenCompleto: t.resumen || 'Sin resumen registrado.',
    requisitos: 0,
    requisitosCumplidos: 0,
    porAclarar: 0,
    contradicciones: [],
    fueraDeAlcance: [],
    presupuestoMin: 0,
    presupuestoMax: 0,
    estado: mapearEstadoTrabajo(t.estado),
    empresario: { nombre: 'Cliente', calificacion: 0, trabajos: 0 },
    hitos: [],
    mensajes: [],
    esperandoFde: t.estado === 'pausado' || t.estado === 'recibido',
    etapaActual: etiquetaEtapa(t.estado),
    reparacionesUsadas: t.reparaciones,
    ultimoEvento: `Actualizado ${new Date(t.actualizado).toLocaleDateString('es', { day: 'numeric', month: 'short' })}`,
  };
}

export function mapearAvisoDb(a: AvisoDb): AvisoFde {
  const tipo =
    a.tipo === 'reparaciones' || a.tipo === 'aprobacion' || a.tipo === 'empresario'
      ? a.tipo
      : 'empresario';
  return {
    id: a.id,
    tipo,
    trabajoId: a.trabajo_id ?? '',
    trabajoNombre: a.titulo,
    cliente: 'Castor',
    titulo: a.titulo,
    detalle: a.detalle,
    cuando: new Date(a.creado).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' }),
    leido: a.resuelto,
    resuelto: a.resuelto,
    resolucion: a.resuelto ? 'Resuelto' : undefined,
    acciones: [
      { id: 'resolver', etiqueta: 'Marcar como resuelto', primaria: true, resultado: 'Aviso resuelto.' },
    ],
  };
}

async function obtenerUsuarioId(): Promise<string> {
  const ses = await servicioSupabaseMovil.obtenerSesion();
  if (!ses) throw new Error('Inicia sesión como FDE para continuar.');
  return ses.userId;
}

export const serviciosReales: Servicios = {
  async listarDispositivos(): Promise<Dispositivo[]> {
    if (enTauri()) return serviciosTauri.listarDispositivos();
    const ses = await servicioSupabaseMovil.obtenerSesion();
    if (!ses) return [];
    const lista = await servicioSupabaseMovil.listarDispositivos(ses.userId);
    return lista.map((d) => ({
      id: d.id,
      nombre: d.nombre,
      sistema: 'movil',
      detalle: `Vinculado el ${new Date(d.vinculado).toLocaleDateString('es')}`,
      enLinea: true,
    }));
  },

  async listarProyectos() {
    if (enTauri()) return serviciosTauri.listarProyectos();
    return [];
  },

  async propuestaPendiente() {
    if (enTauri()) return serviciosTauri.propuestaPendiente();
    return null;
  },

  async listarReuniones() {
    if (enTauri()) return serviciosTauri.listarReuniones();
    return [];
  },

  async obtenerTranscripcion(id) {
    if (enTauri()) return serviciosTauri.obtenerTranscripcion(id);
    return [];
  },

  async buscarCasos(consulta) {
    if (enTauri()) return serviciosTauri.buscarCasos(consulta);
    return [];
  },

  async recientesCastor() {
    if (enTauri()) return serviciosTauri.recientesCastor();
    return [];
  },

  async aceptarSesion(id) {
    if (enTauri()) return serviciosTauri.aceptarSesion(id);
    throw new Error('Disponible en la app de escritorio de Castor.');
  },

  async listarTrabajos(): Promise<Trabajo[]> {
    const ses = await servicioSupabaseMovil.obtenerSesion();
    if (!ses) return [];
    const filas = await servicioSupabaseMovil.listarTrabajos();
    return filas.map(mapearTrabajoDb);
  },

  async obtenerPerfilFde(): Promise<PerfilFde> {
    const uid = await obtenerUsuarioId();
    const perfil = await servicioSupabaseMovil.obtenerPerfil(uid);
    const nombre = perfil?.nombre?.trim() || 'Consultor FDE';
    const iniciales = nombre
      .split(/\s+/)
      .slice(0, 2)
      .map((p) => p[0]?.toUpperCase() ?? '')
      .join('') || 'FD';
    return {
      id: uid,
      nombre,
      iniciales,
      verificado: perfil?.rol === 'fde',
      especialidad: perfil?.negocio?.trim() || 'Consultor FDE',
      pais: '',
      idiomas: ['Español'],
      puntuacion: 0,
      nivel: 'Sin calificaciones todavía',
      senales: [],
      recientes: [],
    };
  },

  async aceptarTrabajo(id: string): Promise<Trabajo> {
    const uid = await obtenerUsuarioId();
    const actualizado = await servicioSupabaseMovil.aceptarTrabajoFde(id, uid);
    return mapearTrabajoDb(actualizado);
  },

  async crearTrabajo(entrada: NuevoTrabajoEntrada): Promise<Trabajo> {
    const uid = await obtenerUsuarioId();
    const creado = await servicioSupabaseMovil.crearTrabajoFde(uid, entrada.cliente, entrada.titulo);
    return mapearTrabajoDb(creado);
  },

  async enviarInstruccionTrabajo(
    id: string,
    texto: string,
    origen: 'texto' | 'voz'
  ): Promise<MensajeTrabajo> {
    const ev = await servicioSupabaseMovil.crearEvento(
      id,
      origen === 'voz' ? 'instruccion_voz' : 'instruccion',
      texto
    );
    return {
      id: ev.id,
      quien: 'fde',
      autor: origen === 'voz' ? 'FDE (dictado)' : 'FDE',
      hora: new Date(ev.creado).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' }),
      texto: ev.texto,
    };
  },

  async listarAvisos(): Promise<AvisoFde[]> {
    const ses = await servicioSupabaseMovil.obtenerSesion();
    if (!ses) return [];
    const filas = await servicioSupabaseMovil.listarAvisos(ses.userId);
    return filas.map(mapearAvisoDb);
  },

  async resolverAviso(avisoId: string): Promise<AvisoFde> {
    const res = await servicioSupabaseMovil.resolverAviso(avisoId);
    return mapearAvisoDb(res);
  },

  async generarCodigoVinculacion(): Promise<CodigoVinculacion> {
    const uid = await obtenerUsuarioId();
    if (!supabase) throw new Error('Falta configurar Supabase.');
    const codigo = generarCodigoSeguro();
    const expiraMs = Date.now() + VIGENCIA_QR_MS;
    const { error } = await supabase.from('codigos_vinculacion').insert({
      codigo,
      usuario_id: uid,
      expira: new Date(expiraMs).toISOString(),
      usado: false,
    });
    if (error) throw new Error('No se pudo generar el código QR.');
    return {
      codigo,
      cargaQr: construirCargaQr(codigo, (import.meta.env.VITE_URL_MOVIL ?? '').trim()),
      expiraEnSeg: Math.ceil(VIGENCIA_QR_MS / 1000),
      creadoEn: Date.now(),
    };
  },

  async vincularDispositivo(): Promise<Dispositivo> {
    throw new Error('La vinculación se completa desde el celular al escanear el QR.');
  },

  async desvincularDispositivo(id: string): Promise<void> {
    await servicioSupabaseMovil.desvincularDispositivo(id);
  },
};
