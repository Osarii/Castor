// Estado de avisos «Necesitan tu decisión» (regla de las 3 reparaciones, aprobaciones y respuestas).
import { servicios } from '$lib/servicios';
import type { AvisoFde } from '$lib/tipos';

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

let contadorSimulados = 1;

export async function cargarAvisos() {
  avisos.error = null;
  try {
    avisos.lista = await servicios.listarAvisos();
    avisos.cargado = true;
  } catch (err) {
    avisos.error = err instanceof Error ? err.message : String(err);
  }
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

export function cerrarBannerAviso() {
  avisos.bannerActivo = null;
}

/** Genera un aviso simulado nuevo y dispara el banner interno (y aviso del navegador si hay permiso). */
export function simularAvisoNuevo(): AvisoFde {
  const n = contadorSimulados++;
  const nuevo: AvisoFde = {
    id: `aviso-sim-${Date.now()}-${n}`,
    tipo: 'reparaciones',
    trabajoId: 'ferreteria-inventario',
    trabajoNombre: 'Inventario y ventas conectados en una ferretería',
    cliente: 'Ferretería Los Álamos',
    titulo: 'Se agotaron las 3 reparaciones, necesito que decidas',
    detalle:
      'El escritorio se detuvo tras 3 intentos en la sincronización de ventas. Decide si reintentar o revisarlo tú.',
    cuando: 'Ahora mismo',
    leido: false,
    resuelto: false,
    acciones: [
      {
        id: 'revisar',
        etiqueta: 'Lo reviso yo',
        primaria: true,
        resultado: 'Marcado para tu revisión directa en el escritorio.',
      },
      {
        id: 'reintentar',
        etiqueta: 'Reintentar',
        primaria: false,
        resultado: 'Se reiniciaron los 3 intentos automáticos en tu escritorio.',
      },
    ],
  };

  avisos.lista = [nuevo, ...avisos.lista];
  avisos.bannerActivo = nuevo;

  if (typeof Notification !== 'undefined' && Notification.permission === 'granted') {
    try {
      new Notification('Castor necesita tu decisión', {
        body: `${nuevo.cliente}: ${nuevo.titulo}`,
      });
    } catch {
      // En algunos contextos (p. ej. WebView o sin permiso real) el banner interno es suficiente.
    }
  }
  return nuevo;
}

/** Resuelve un aviso simulado que solo existe en memoria local o delega al servicio. */
export async function atenderAviso(avisoId: string, accionId: string) {
  const local = avisos.lista.find((a) => a.id === avisoId);
  if (local && avisoId.startsWith('aviso-sim-')) {
    const accion = local.acciones.find((ac) => ac.id === accionId);
    if (!accion) {
      avisos.error = `Acción no válida: ${accionId}`;
      return null;
    }
    const actualizado: AvisoFde = {
      ...local,
      leido: true,
      resuelto: true,
      resolucion: accion.resultado,
    };
    const idx = avisos.lista.findIndex((a) => a.id === avisoId);
    if (idx !== -1) avisos.lista[idx] = actualizado;
    if (avisos.bannerActivo?.id === avisoId) avisos.bannerActivo = null;
    return actualizado;
  }
  return resolverAvisoActual(avisoId, accionId);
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
