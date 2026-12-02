import { authFde, esConsultor } from '$lib/estado/authEscritorio.svelte';
// Estado de avisos «Necesitan tu decisión» conectado a Supabase Realtime.
import { servicios } from '$lib/servicios';
import { mapearAvisoDb } from '$lib/servicios/supabaseEscritorio';
import type { AvisoFde } from '$lib/tipos';
import { servicioSupabaseMovil } from '../../movil/datos/supabaseMovil';

export type PermisoNotificacion = 'default' | 'granted' | 'denied' | 'no_soportado';

function permisoInicial(): PermisoNotificacion {
  if (typeof Notification === 'undefined') return 'no_soportado';
  return Notification.permission as PermisoNotificacion;
}

export const avisos = $state({
  lista: [] as AvisoFde[],
  cargado: false,
  bannerActivo: null as AvisoFde | null,
  permisoSistema: permisoInicial() as PermisoNotificacion,
  error: null as string | null,
});

let cancelarRealtime: (() => void) | null = null;
let usuarioSuscrito: string | null = null;
let alEstadoRealtime: ((conectado: boolean) => void) | undefined;
let seqRealtime = 0;

function limpiarRealtime() {
  if (cancelarRealtime) {
    cancelarRealtime();
    cancelarRealtime = null;
  }
  usuarioSuscrito = null;
}

export async function cargarAvisos() {
  const usuario = authFde.usuario;
  avisos.error = null;
  try {
    const lista = await servicios.listarAvisos();
    if (usuario !== authFde.usuario) return;
    avisos.lista = lista;
    avisos.cargado = true;
  } catch (err) {
    if (usuario !== authFde.usuario) return;
    avisos.error = err instanceof Error ? err.message : String(err);
  }
}

export async function iniciarRealtimeAvisos(alEstado?: (conectado: boolean) => void) {
  alEstadoRealtime = alEstado;
  if (!esConsultor()) {
    detenerRealtimeAvisos();
    return;
  }
  const usuario = authFde.usuario;
  if (usuario?.id && usuarioSuscrito === usuario.id && cancelarRealtime) return;
  const seq = ++seqRealtime;
  try {
    const ses = await servicioSupabaseMovil.obtenerSesion();
    if (seq !== seqRealtime) return;
    if (usuario !== authFde.usuario || !ses?.userId || ses.userId !== authFde.usuario?.id || !esConsultor()) return;
    if (usuarioSuscrito === ses.userId && cancelarRealtime) return;
    limpiarRealtime();
    usuarioSuscrito = ses.userId;
    cancelarRealtime = servicioSupabaseMovil.suscribirAvisos(
      ses.userId,
      (nuevoDb) => {
        if (seq !== seqRealtime || usuario !== authFde.usuario || ses.userId !== authFde.usuario?.id || !esConsultor()) return;
        const nuevo = mapearAvisoDb(nuevoDb);
        const idx = avisos.lista.findIndex((a) => a.id === nuevo.id);
        if (idx === -1) avisos.lista = [nuevo, ...avisos.lista];
        else avisos.lista = avisos.lista.map((a, i) => (i === idx ? nuevo : a));
        avisos.bannerActivo = nuevo;
      },
      (conectado) => {
        if (seq === seqRealtime) alEstadoRealtime?.(conectado);
      }
    );
  } catch {
    // Sin sesión activa todavía
  }
}

export function detenerRealtimeAvisos() {
  seqRealtime++;
  alEstadoRealtime = undefined;
  limpiarRealtime();
}

export function avisosPendientes(): AvisoFde[] {
  return avisos.lista.filter((a) => !a.resuelto);
}

export function conteoAvisosPendientes(): number {
  return avisosPendientes().length;
}

export async function resolverAvisoActual(avisoId: string, accionId: string) {
  avisos.error = null;
  try {
    const actualizado = await servicios.resolverAviso(avisoId, accionId);
    const idx = avisos.lista.findIndex((a) => a.id === avisoId);
    if (idx !== -1) avisos.lista[idx] = actualizado;
    if (avisos.bannerActivo?.id === avisoId) {
      avisos.bannerActivo = null;
    }
    return actualizado;
  } catch (err) {
    avisos.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export async function atenderAviso(avisoId: string, accionId: string) {
  return resolverAvisoActual(avisoId, accionId);
}

export function cerrarBannerAviso() {
  avisos.bannerActivo = null;
}

export async function solicitarPermisoNotificaciones() {
  if (typeof Notification === 'undefined') {
    avisos.permisoSistema = 'no_soportado';
    return avisos.permisoSistema;
  }
  try {
    const res = await Notification.requestPermission();
    avisos.permisoSistema = res as PermisoNotificacion;
  } catch {
    avisos.permisoSistema = 'no_soportado';
  }
  return avisos.permisoSistema;
}

export function limpiarAvisosLocales() {
  avisos.bannerActivo = null;
  avisos.lista = avisos.lista.map((a) => ({ ...a, leido: true }));
}
