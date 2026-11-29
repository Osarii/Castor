// Cliente único de Supabase para Quimera (solo clave anon, nunca service_role).
import { createClient, type SupabaseClient } from '@supabase/supabase-js';

const url = (import.meta.env.VITE_SUPABASE_URL ?? '').trim();
const anonKey = (import.meta.env.VITE_SUPABASE_ANON_KEY ?? '').trim();

// Una URL mal copiada (sin https://, con comillas…) no debe tumbar el arranque: se trata como «sin configurar».
function urlValida(valor: string): boolean {
  try {
    const u = new URL(valor);
    return u.protocol === 'https:' || u.protocol === 'http:';
  } catch {
    return false;
  }
}

export const supabaseConfigurado = Boolean(url && anonKey && urlValida(url));

export const supabase: SupabaseClient | null = supabaseConfigurado
  ? createClient(url, anonKey, {
      auth: {
        persistSession: true,
        autoRefreshToken: true,
        detectSessionInUrl: true,
        // El HTML móvil conserva su flujo actual, incluidas las sesiones de Android.
        flowType: typeof document !== 'undefined' && document.body.classList.contains('app-movil-body') ? 'implicit' : 'pkce',
      },
    })
  : null;
