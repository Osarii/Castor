// Estado real del empresario conectado a Supabase (trabajos, eventos, audios en Storage y avisos Realtime).
import { construirTituloSolicitud } from '$lib/util/tituloSolicitud';
import { obtenerServicioMovil } from '../datos/servicio';
import type { AudioSubido, AvisoDb, EventoTrabajoDb, TrabajoDb } from '../datos/tipos';
import { sesion } from './sesion.svelte';

export type PasoContar = 'elegir' | 'escuchando' | 'resumen' | 'antes_enviar' | 'enviado';
export type EtapaEscucha = 'escuchando' | 'entendiendo' | 'armando';

const STOPWORDS = new Set([
  'para', 'como', 'esta', 'este', 'esto', 'pero', 'porque', 'cuando', 'donde',
  'quieren', 'quiero', 'todos', 'todas', 'mucho', 'poco', 'cada', 'sobre', 'desde', 'hasta',
]);

export function extraerPalabrasClave(texto: string): string[] {
  const limpias = texto
    .split(/[\s,.;:!?¿¡()"]+/)
    .map((w) => w.trim())
    .filter((w) => w.length >= 5 && !STOPWORDS.has(w.toLowerCase()));
  const unicas: string[] = [];
  for (const w of limpias) {
    if (!unicas.some((u) => u.toLowerCase() === w.toLowerCase())) unicas.push(w);
    if (unicas.length >= 4) break;
  }
  return unicas;
}

export const empresario = $state({
  pasoContar: 'elegir' as PasoContar,
  etapaEscucha: 'escuchando' as EtapaEscucha,
  respuestas: { quitaTiempo: '', comoHoy: '', queQuisieras: '' },
  tituloProblema: '',
  resumenEditable: '',
  palabrasResaltadas: [] as string[],
  audioSubido: null as AudioSubido | null,
  subiendoAudio: false,
  audioBorrado: false,
  enviando: false,

  trabajos: [] as TrabajoDb[],
  trabajoActivoId: null as string | null,
  eventos: [] as EventoTrabajoDb[],
  avisos: [] as AvisoDb[],
  bannerAviso: null as AvisoDb | null,
  cargando: false,
  confirmacionPropuesta: null as string | null,
  error: null as string | null,
});

let cancelarRealtime: (() => void) | null = null;

export function trabajoActivoEmpresario(): TrabajoDb | null {
  return (
    empresario.trabajos.find((t) => t.id === empresario.trabajoActivoId) ??
    empresario.trabajos[0] ??
    null
  );
}

export function armarTextoDesdeRespuestas(): string {
  const partes: string[] = [];
  if (empresario.respuestas.quitaTiempo.trim()) {
    partes.push(`Lo que más tiempo quita: ${empresario.respuestas.quitaTiempo.trim()}.`);
  }
  if (empresario.respuestas.comoHoy.trim()) {
    partes.push(`Cómo se hace hoy: ${empresario.respuestas.comoHoy.trim()}.`);
  }
  if (empresario.respuestas.queQuisieras.trim()) {
    partes.push(`Lo que se busca lograr: ${empresario.respuestas.queQuisieras.trim()}.`);
  }
  return partes.join(' ');
}

export async function cargarDatosEmpresario(userId: string) {
  const srv = obtenerServicioMovil();
  empresario.cargando = true;
  empresario.error = null;
  try {
    const [trabajos, avisos] = await Promise.all([
      srv.listarTrabajos(),
      srv.listarAvisos(userId),
    ]);
    empresario.trabajos = trabajos;
    empresario.avisos = avisos;
    if (!empresario.trabajoActivoId && trabajos.length > 0) {
      empresario.trabajoActivoId = trabajos[0].id;
    }
    const activo = trabajoActivoEmpresario();
    if (activo) {
      empresario.eventos = await srv.listarEventos(activo.id);
    } else {
      empresario.eventos = [];
    }
  } catch (err) {
    empresario.error = err instanceof Error ? err.message : String(err);
  } finally {
    empresario.cargando = false;
  }

  if (cancelarRealtime) cancelarRealtime();
  cancelarRealtime = srv.suscribirAvisos(userId, (nuevo) => {
    if (!empresario.avisos.some((a) => a.id === nuevo.id)) {
      empresario.avisos = [nuevo, ...empresario.avisos];
    }
    empresario.bannerAviso = nuevo;
  });
}

export function detenerRealtimeEmpresario() {
  if (cancelarRealtime) {
    cancelarRealtime();
    cancelarRealtime = null;
  }
}

export async function seleccionarTrabajoEmpresario(trabajoId: string) {
  empresario.trabajoActivoId = trabajoId;
  empresario.confirmacionPropuesta = null;
  empresario.error = null;
  try {
    empresario.eventos = await obtenerServicioMovil().listarEventos(trabajoId);
  } catch (err) {
    empresario.error = err instanceof Error ? err.message : String(err);
  }
}

export async function subirArchivoAudioEmpresario(userId: string, archivo: Blob, nombre: string) {
  empresario.subiendoAudio = true;
  empresario.error = null;
  try {
    const subido = await obtenerServicioMovil().subirAudio(userId, archivo, nombre);
    empresario.audioSubido = subido;
    empresario.audioBorrado = false;
    return subido;
  } catch (err) {
    empresario.error = err instanceof Error ? err.message : String(err);
    return null;
  } finally {
    empresario.subiendoAudio = false;
  }
}

export function iniciarResumenContar(textoDirecto?: string): boolean {
  empresario.error = null;
  const texto = (textoDirecto ?? '').trim() || armarTextoDesdeRespuestas();
  if (!texto) {
    empresario.error = 'Escribe o dicta al menos una respuesta antes de armar el resumen.';
    return false;
  }
  empresario.resumenEditable = texto;
  empresario.palabrasResaltadas = extraerPalabrasClave(texto);
  empresario.etapaEscucha = 'escuchando';
  empresario.pasoContar = 'escuchando';
  return true;
}

export function fijarEtapaEscucha(etapa: EtapaEscucha) {
  empresario.etapaEscucha = etapa;
}

export function mostrarResumenEditable() {
  empresario.pasoContar = 'resumen';
}

export function actualizarResumenEditable(texto: string) {
  empresario.resumenEditable = texto;
  empresario.palabrasResaltadas = extraerPalabrasClave(texto);
}

export function irAntesDeEnviar() {
  empresario.pasoContar = 'antes_enviar';
}

export async function borrarAudioEmpresario(): Promise<boolean> {
  empresario.error = null;
  if (!empresario.audioSubido) {
    empresario.audioBorrado = true;
    return true;
  }
  try {
    await obtenerServicioMovil().borrarAudio(empresario.audioSubido.ruta);
    empresario.audioSubido = null;
    empresario.audioBorrado = true;
    return true;
  } catch (err) {
    empresario.error = err instanceof Error ? err.message : String(err);
    return false;
  }
}

export async function enviarProblemaEmpresario(userId: string): Promise<TrabajoDb | null> {
  const resumen = empresario.resumenEditable.trim();
  if (!resumen) {
    empresario.error = 'El resumen no puede estar vacío.';
    return null;
  }
  const titulo = construirTituloSolicitud(sesion.perfil);

  empresario.enviando = true;
  empresario.error = null;
  try {
    const creado = await obtenerServicioMovil().crearTrabajoEmpresario(userId, titulo, resumen);
    empresario.trabajos = [creado, ...empresario.trabajos];
    empresario.trabajoActivoId = creado.id;
    empresario.eventos = await obtenerServicioMovil().listarEventos(creado.id);
    empresario.pasoContar = 'enviado';
    return creado;
  } catch (err) {
    empresario.error = err instanceof Error ? err.message : String(err);
    return null;
  } finally {
    empresario.enviando = false;
  }
}

export function volverAContar() {
  empresario.pasoContar = 'elegir';
  empresario.etapaEscucha = 'escuchando';
  empresario.error = null;
}

export async function aceptarPropuestaEmpresario(trabajoId: string): Promise<TrabajoDb | null> {
  empresario.error = null;
  try {
    const actualizado = await obtenerServicioMovil().aceptarPropuestaEmpresario(trabajoId);
    empresario.trabajos = empresario.trabajos.map((t) => (t.id === trabajoId ? actualizado : t));
    empresario.eventos = await obtenerServicioMovil().listarEventos(trabajoId);
    empresario.confirmacionPropuesta =
      '¡Propuesta aceptada! Tu consultor ya recibió la confirmación para poner el proyecto en marcha.';
    return actualizado;
  } catch (err) {
    empresario.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export async function resolverAvisoEmpresario(avisoId: string): Promise<AvisoDb | null> {
  empresario.error = null;
  try {
    const res = await obtenerServicioMovil().resolverAviso(avisoId);
    empresario.avisos = empresario.avisos.map((a) => (a.id === avisoId ? res : a));
    if (empresario.bannerAviso?.id === avisoId) empresario.bannerAviso = null;
    return res;
  } catch (err) {
    empresario.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export function cerrarBannerEmpresario() {
  empresario.bannerAviso = null;
}

export function reiniciarEstadoEmpresario() {
  detenerRealtimeEmpresario();
  empresario.pasoContar = 'elegir';
  empresario.etapaEscucha = 'escuchando';
  empresario.respuestas = { quitaTiempo: '', comoHoy: '', queQuisieras: '' };
  empresario.tituloProblema = '';
  empresario.resumenEditable = '';
  empresario.palabrasResaltadas = [];
  empresario.audioSubido = null;
  empresario.subiendoAudio = false;
  empresario.audioBorrado = false;
  empresario.enviando = false;
  empresario.trabajos = [];
  empresario.trabajoActivoId = null;
  empresario.eventos = [];
  empresario.avisos = [];
  empresario.bannerAviso = null;
  empresario.cargando = false;
  empresario.confirmacionPropuesta = null;
  empresario.error = null;
}
