import { authFde } from './authEscritorio.svelte';
// Estado de reuniones de Quimera (sesiones grabadas y transcritas).
import { servicios } from '$lib/servicios';
import type { Reunion } from '$lib/tipos';
import { normalizarErrorServidor, type ErrorServidorQuimera } from './servidor';

export const reuniones = $state({
  lista: [] as Reunion[],
  cargado: false,
  cargando: false,
  error: null as ErrorServidorQuimera | null,
});

export async function cargarReuniones(): Promise<boolean> {
  const usuario = authFde.usuario;
  reuniones.cargando = true;
  reuniones.error = null;
  try {
    const lista = await servicios.listarReuniones();
    if (usuario !== authFde.usuario) return false;
    reuniones.lista = lista;
    reuniones.cargado = true;
    return true;
  } catch (err) {
    if (usuario !== authFde.usuario) return false;
    const errorNorm = normalizarErrorServidor(err);
    reuniones.error = errorNorm;
    reuniones.lista = [];
    return false;
  } finally {
    if (usuario === authFde.usuario) {
      reuniones.cargando = false;
    }
  }
}

export function reiniciarReuniones() {
  reuniones.lista = [];
  reuniones.cargado = false;
  reuniones.cargando = false;
  reuniones.error = null;
}
