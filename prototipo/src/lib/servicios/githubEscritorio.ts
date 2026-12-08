import { invoke } from '@tauri-apps/api/core';
import { supabase } from '$lib/supabase';
import { urlSupabaseValida } from '$lib/util/urlSupabase';
import { enTauri } from '$lib/util/tauri';

export const RETORNO_GITHUB = 'http://127.0.0.1:47613/auth/callback';

export async function comprobarProveedorGithub(signal: AbortSignal) {
  const control = new AbortController();
  const cancelar = () => control.abort();
  signal.addEventListener('abort', cancelar, { once: true });
  const plazo = setTimeout(cancelar, 15_000);
  try {
    signal.throwIfAborted();
    // signInWithOAuth construye la URL sin consultar si el proveedor está habilitado.
    const base = urlSupabaseValida((import.meta.env.VITE_SUPABASE_URL ?? '').trim(), import.meta.env.DEV);
    if (!base) throw new Error('configuracion');
    const respuesta = await fetch(new URL('/auth/v1/settings', base), {
      headers: { apikey: (import.meta.env.VITE_SUPABASE_ANON_KEY ?? '').trim() }, signal: control.signal,
    });
    if (!respuesta.ok) throw new Error('configuracion');
    const datos = await respuesta.json();
    if (datos.external?.github !== true) throw new Error('proveedor desactivado');
  } catch (error) {
    signal.throwIfAborted();
    if (error instanceof Error && error.message === 'proveedor desactivado') {
      throw new Error('El proveedor GitHub no está activado en Supabase. Avisa a quien administra Quimera.');
    }
    throw new Error('No se pudo consultar el acceso de GitHub. Revisa la conexión y la configuración de Supabase.');
  } finally {
    clearTimeout(plazo);
    signal.removeEventListener('abort', cancelar);
  }
}

export function errorGithub(error: unknown): string {
  const mensaje = error instanceof Error ? error.message : String(error);
  if (/provider.*(disabled|not enabled|not supported)|unsupported provider/i.test(mensaje)) {
    return 'El proveedor GitHub no está activado en Supabase. Avisa a quien administra Quimera.';
  }
  // Los errores remotos pueden incluir URLs o credenciales: solo se muestran mensajes propios.
  return 'No se pudo entrar con GitHub. Revisa la conexión y que el proveedor GitHub esté activado en Supabase.';
}

export async function iniciarGithub(signal: AbortSignal, alIntercambiar: () => void, reposPrivados = false) {
  if (!supabase) throw new Error('Falta configurar Supabase.');
  if (!enTauri()) {
    throw new Error('Para entrar con GitHub, abre la app de escritorio de Quimera.');
  }
  const id = await invoke<string>('github_preparar');
  const cancelar = () => { void invoke('github_cancelar', { id }).catch(() => {}); };
  signal.addEventListener('abort', cancelar, { once: true });
  try {
    signal.throwIfAborted();
    await comprobarProveedorGithub(signal);
    const { data, error } = await supabase.auth.signInWithOAuth({
      provider: 'github',
      options: { redirectTo: `${RETORNO_GITHUB}?intento=${id}`, skipBrowserRedirect: true, ...(reposPrivados ? { scopes: 'repo' } : {}) },
    });
    if (error || !data.url) throw new Error(errorGithub(error));
    signal.throwIfAborted();
    await invoke('github_abrir', { url: data.url });
    signal.throwIfAborted();
    const code = await invoke<string>('github_esperar', { id });
    signal.throwIfAborted();
    alIntercambiar();
    const { error: intercambio } = await supabase.auth.exchangeCodeForSession(code);
    if (intercambio) throw new Error('No se pudo completar la sesión de GitHub. Inicia un nuevo intento.');
  } finally {
    signal.removeEventListener('abort', cancelar);
    await invoke('github_cancelar', { id }).catch(() => {});
  }
}
