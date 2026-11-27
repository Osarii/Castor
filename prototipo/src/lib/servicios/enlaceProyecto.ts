// Enlace entre un proyecto del servidor Quimera y el trabajo de Supabase con el que Fiber guarda sus corridas
// (`project_id` = id del trabajo). El servidor Quimera no conoce los trabajos, así que el enlace vive en Supabase como un
// evento del trabajo (`eventos_trabajo`, tipo `enlace_proyecto`, texto = clave del proyecto). Sin migración de esquema.
import { supabase } from '$lib/supabase';
import type { Proyecto } from '$lib/tipos';

export const TIPO_ENLACE = 'enlace_proyecto';

/** Clave estable del proyecto: su sesión de origen si la tiene (el id «proy-…» deriva de ella). */
export function claveProyecto(p: Pick<Proyecto, 'id' | 'sesion_id'>): string {
  return p.sesion_id ?? (p.id.startsWith('proy-') ? p.id.slice(5) : p.id);
}

type FilaEnlace = { trabajo_id: string; texto: string; creado: string };

/** Ordena de más antiguo a más reciente: el último enlace de una clave gana. */
export function mapaDeEnlaces(filas: FilaEnlace[]): Record<string, string> {
  const mapa: Record<string, string> = {};
  for (const f of [...filas].sort((a, b) => a.creado.localeCompare(b.creado))) mapa[f.texto] = f.trabajo_id;
  return mapa;
}

/** Enlaces visibles para la cuenta con sesión; sin Supabase o sin sesión no hay enlaces (no se inventan). */
export async function cargarEnlacesProyecto(): Promise<Record<string, string>> {
  if (!supabase) return {};
  const { data: ses } = await supabase.auth.getSession();
  if (!ses.session) return {};
  const { data, error } = await supabase
    .from('eventos_trabajo')
    .select('trabajo_id, texto, creado')
    .eq('tipo', TIPO_ENLACE);
  if (error) throw error;
  return mapaDeEnlaces((data as FilaEnlace[]) ?? []);
}

export async function guardarEnlaceProyecto(p: Pick<Proyecto, 'id' | 'sesion_id'>, trabajoId: string): Promise<void> {
  if (!supabase) throw new Error('Falta configurar Supabase.');
  const { error } = await supabase
    .from('eventos_trabajo')
    .insert({ trabajo_id: trabajoId, tipo: TIPO_ENLACE, texto: claveProyecto(p) });
  if (error) throw error;
}

/** Rellena `trabajo_id` en los proyectos que tengan enlace y aún no lo traigan del servidor. */
export function aplicarEnlaces(lista: Proyecto[], enlaces: Record<string, string>): Proyecto[] {
  return lista.map((p) => (p.trabajo_id ? p : enlaces[claveProyecto(p)] ? { ...p, trabajo_id: enlaces[claveProyecto(p)] } : p));
}
