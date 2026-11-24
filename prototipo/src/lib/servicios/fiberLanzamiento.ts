import { invoke } from '@tauri-apps/api/core';
import { supabase } from '$lib/supabase';
import { servicioSupabaseMovil } from '../../movil/datos/supabaseMovil';
import type { LanzamientoDb, OrigenLanzamientoDb } from '../../movil/datos/tipos';

type Corrida = { run_id: string; status: string };
type Eventos = { status: string; events: unknown[] };

const siguiendo = new Set<string>();

export function seguirLanzamientoFiber(
  lanzamiento: LanzamientoDb,
  alCambiar?: (lanzamiento: LanzamientoDb) => void
): () => void {
  if (!supabase || !lanzamiento.run_id || siguiendo.has(lanzamiento.run_id)) return () => {};
  const runId = lanzamiento.run_id;
  siguiendo.add(runId);
  let ocupado = false;
  let fallosConsecutivos = 0;
  const detener = () => {
    clearInterval(timer);
    siguiendo.delete(runId);
  };
  const timer = setInterval(async () => {
    if (ocupado) return;
    ocupado = true;
    try {
      const eventos = await invoke<Eventos>('eventos_fiber', { runId });
      fallosConsecutivos = 0;
      if (eventos.status === 'RUNNING') return;
      const evidencia = await invoke<Record<string, unknown>>('evidencia_fiber', { runId });
      const estado = eventos.status === 'VERIFIED' ? 'verificado' : 'fallido';
      const { error } = await supabase!.from('lanzamientos').update({
        estado, resultado: { eventos: eventos.events, evidencia }, error: evidencia.error ?? null,
      }).eq('id', lanzamiento.id);
      if (error) throw error;
      detener();
      alCambiar?.({ ...lanzamiento, estado });
      await servicioSupabaseMovil.crearEvento(lanzamiento.trabajo_id, 'evento_fiber',
        `Fiber finalizó: ${eventos.status}.`);
    } catch (err) {
      fallosConsecutivos += 1;
      console.error('No se pudo publicar el resultado de Fiber', err);
      if (fallosConsecutivos >= 5) {
        detener();
      }
    } finally {
      ocupado = false;
    }
  }, 2000);
  return detener;
}

export async function lanzarTrabajoFiber(
  trabajoId: string,
  fdeId: string,
  objetivo: string,
  origen: OrigenLanzamientoDb,
  alCambiar?: (lanzamiento: LanzamientoDb) => void,
  /** Plantilla elegida y datos del proyecto con que Fiber rellena sus huecos (van al manifiesto de la misión). */
  plantilla?: { nombre: string; datos: Record<string, unknown> }
): Promise<LanzamientoDb> {
  const cliente = supabase;
  if (!cliente) throw new Error('Falta configurar Supabase.');
  const { data, error } = await cliente.auth.getSession();
  if (error || !data.session || data.session.user.id !== fdeId) {
    throw new Error('Inicia sesión como el FDE asignado.');
  }
  // El token guardado puede estar caducado: Tauri lo valida contra Supabase, así que se renueva antes.
  let sesion = data.session;
  if ((sesion.expires_at ?? 0) * 1000 < Date.now() + 120_000) {
    const { data: nueva, error: errRenovar } = await cliente.auth.refreshSession();
    if (errRenovar || !nueva.session) throw new Error('Tu sesión caducó. Cierra sesión y vuelve a entrar.');
    sesion = nueva.session;
  }
  const lanzamiento = await servicioSupabaseMovil.crearLanzamiento(trabajoId, fdeId, objetivo, origen);
  const actualizar = async (cambios: Record<string, unknown>) => {
    const { error: err } = await cliente.from('lanzamientos').update(cambios).eq('id', lanzamiento.id);
    if (err) throw err;
  };
  try {
    const corrida = await invoke<Corrida>('iniciar_mision_fiber', {
      trabajoId, lanzamientoId: lanzamiento.id, objetivo, accessToken: sesion.access_token,
      plantilla: plantilla?.nombre ?? null, datosProyecto: plantilla?.datos ?? null,
    });
    await actualizar({ estado: 'en_curso', run_id: corrida.run_id });
    const actual = { ...lanzamiento, estado: 'en_curso' as const, run_id: corrida.run_id };
    seguirLanzamientoFiber(actual, alCambiar);
    return actual;
  } catch (err) {
    await actualizar({ estado: 'fallido', error: String(err) });
    throw err;
  }
}
