import { authFde } from './authEscritorio.svelte';
// Dispositivos de la cuenta: equipos de escritorio y celulares vinculados por QR.
import { servicios } from '$lib/servicios';
import type { CodigoVinculacion, Dispositivo } from '$lib/tipos';

export const dispositivos = $state({
  lista: [] as Dispositivo[],
  plegados: [] as string[],
  /** Estado del cliente delgado: si el celular tiene conexión viva con el escritorio. */
  escritorioConectado: true,
  codigoQr: null as CodigoVinculacion | null,
  segundosRestantes: 0,
  vinculando: false,
  recienVinculado: null as Dispositivo | null,
  error: null as string | null,
});

export async function cargarDispositivos() {
  const usuario = authFde.usuario;
  dispositivos.error = null;
  try {
    const lista = await servicios.listarDispositivos();
    if (usuario !== authFde.usuario) return;
    dispositivos.lista = lista;
  } catch (err) {
    if (usuario !== authFde.usuario) return false;
    dispositivos.error = err instanceof Error ? err.message : String(err);
  }
}

export function alternarPlegado(id: string) {
  const i = dispositivos.plegados.indexOf(id);
  if (i >= 0) dispositivos.plegados.splice(i, 1);
  else dispositivos.plegados.push(id);
}

export function nombreEscritorioPrincipal(): string {
  const principal = dispositivos.lista.find((d) => d.actual) ?? dispositivos.lista.find((d) => d.sistema !== 'movil');
  return principal?.nombre ?? 'Tu escritorio';
}

export function celularesVinculados(): Dispositivo[] {
  return dispositivos.lista.filter((d) => d.sistema === 'movil');
}

export async function generarQrVinculacion() {
  dispositivos.error = null;
  dispositivos.recienVinculado = null;
  try {
    const qr = await servicios.generarCodigoVinculacion();
    dispositivos.codigoQr = qr;
    dispositivos.segundosRestantes = qr.expiraEnSeg;
    return qr;
  } catch (err) {
    dispositivos.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export function descontarSegundoQr() {
  if (dispositivos.segundosRestantes > 0) {
    dispositivos.segundosRestantes--;
  }
}

export async function desvincularEquipo(id: string) {
  dispositivos.error = null;
  try {
    await servicios.desvincularDispositivo(id);
    dispositivos.lista = dispositivos.lista.filter((d) => d.id !== id);
    if (dispositivos.recienVinculado?.id === id) {
      dispositivos.recienVinculado = null;
    }
    return true;
  } catch (err) {
    dispositivos.error = err instanceof Error ? err.message : String(err);
    return false;
  }
}

export function desconectarEscritorio() {
  dispositivos.escritorioConectado = false;
}

export function reconectarEscritorio() {
  dispositivos.escritorioConectado = true;
  dispositivos.error = null;
}

export function limpiarDatosLocalesDispositivos() {
  dispositivos.codigoQr = null;
  dispositivos.segundosRestantes = 0;
  dispositivos.recienVinculado = null;
  dispositivos.lista = dispositivos.lista.filter((d) => d.sistema !== 'movil');
}
