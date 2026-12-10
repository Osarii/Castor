// Cliente único de Supabase para Quimera (solo clave anon, nunca service_role).
import { createClient, type SupabaseClient } from '@supabase/supabase-js';
import { urlSupabaseValida } from './util/urlSupabase';

const url = (import.meta.env.VITE_SUPABASE_URL ?? '').trim();
const anonKey = (import.meta.env.VITE_SUPABASE_ANON_KEY ?? '').trim();

export const supabaseConfigurado = Boolean(url && anonKey && urlSupabaseValida(url, import.meta.env.DEV) !== null);

export const supabase: SupabaseClient | null = supabaseConfigurado && !(
  typeof __QUIMERA_DEBUG__ !== 'undefined' && __QUIMERA_DEBUG__ &&
  typeof window !== 'undefined' && window.__QUIMERA_USUARIO_PRUEBA__
)
  ? createClient(url, anonKey, {
      auth: {
        // shortcut: persistencia en WebView; migrar al llavero con un adaptador nativo de sesiones.
        persistSession: true,
        autoRefreshToken: true,
        detectSessionInUrl: true,
        flowType: 'pkce',
      },
    })
  : null;
