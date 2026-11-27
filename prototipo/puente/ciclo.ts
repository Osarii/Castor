// Ciclo de sondeo y ejecución del puente Quimera → Fiber.
// Consulta lanzamientos 'pendiente' cada 5 s, los toma de forma atómica (pendiente → tomado),
// ejecuta la misión en Fiber, copia estado/eventos/resultado a lanzamientos y eventos_trabajo,
// y maneja errores sin dejar filas colgadas.
import type { SupabaseClient } from '@supabase/supabase-js';
import type { EventoFiber, IClienteFiber } from './fiber';
import { generarManifiestoDesdeArchivo, slugDesdeTexto } from './manifiesto';

export type LanzamientoPuente = {
  id: string;
  trabajo_id: string;
  fde_id: string;
  origen: 'trabajo' | 'proyecto_propio';
  objetivo: string;
  estado: 'pendiente' | 'tomado' | 'en_curso' | 'verificado' | 'fallido' | 'cancelado';
  run_id: string | null;
  resultado: Record<string, unknown>;
  error: string | null;
};

export interface IRepositorioPuente {
  buscarPendiente(): Promise<LanzamientoPuente | null>;
  tomarAtomicamente(id: string): Promise<LanzamientoPuente | null>;
  actualizarLanzamiento(id: string, cambios: Partial<LanzamientoPuente>): Promise<void>;
  registrarEvento(trabajoId: string, tipo: string, texto: string): Promise<void>;
}

/**
 * Repositorio de producción basado en el cliente Supabase con Service Role.
 * La toma atómica actualiza la fila únicamente si su estado sigue siendo 'pendiente'.
 */
export function crearRepositorioSupabase(supabase: SupabaseClient): IRepositorioPuente {
  return {
    async buscarPendiente(): Promise<LanzamientoPuente | null> {
      const { data, error } = await supabase
        .from('lanzamientos')
        .select('id, trabajo_id, fde_id, origen, objetivo, estado, run_id, resultado, error')
        .eq('estado', 'pendiente')
        .order('creado', { ascending: true })
        .limit(1)
        .maybeSingle();

      if (error || !data) return null;
      return data as LanzamientoPuente;
    },

    async tomarAtomicamente(id: string): Promise<LanzamientoPuente | null> {
      const { data, error } = await supabase
        .from('lanzamientos')
        .update({ estado: 'tomado', actualizado: new Date().toISOString() })
        .eq('id', id)
        .eq('estado', 'pendiente')
        .select('id, trabajo_id, fde_id, origen, objetivo, estado, run_id, resultado, error')
        .maybeSingle();

      if (error || !data) return null;
      return data as LanzamientoPuente;
    },

    async actualizarLanzamiento(id: string, cambios: Partial<LanzamientoPuente>): Promise<void> {
      const { error } = await supabase
        .from('lanzamientos')
        .update({ ...cambios, actualizado: new Date().toISOString() })
        .eq('id', id);

      if (error) {
        throw new Error(`Error al actualizar lanzamiento ${id}: ${error.message}`);
      }
    },

    async registrarEvento(trabajoId: string, tipo: string, texto: string): Promise<void> {
      try {
        await supabase.from('eventos_trabajo').insert({
          trabajo_id: trabajoId,
          tipo,
          texto,
        });
      } catch {
        // La bitácora secundaria no interrumpe el ciclo principal.
      }
    },
  };
}

/**
 * Busca el siguiente lanzamiento pendiente, lo toma atómicamente y ejecuta la misión.
 * Devuelve true si procesó un lanzamiento, false si no había pendientes o ya fue tomado.
 */
export async function procesarSiguienteLanzamiento({
  repo,
  fiber,
  manifestPlantilla,
}: {
  repo: IRepositorioPuente;
  fiber: IClienteFiber;
  manifestPlantilla?: string;
}): Promise<boolean> {
  const pendiente = await repo.buscarPendiente();
  if (!pendiente) return false;

  const tomado = await repo.tomarAtomicamente(pendiente.id);
  if (!tomado) return false;

  await repo.actualizarLanzamiento(tomado.id, { estado: 'en_curso' });
  await repo.registrarEvento(
    tomado.trabajo_id,
    'lanzamiento_en_curso',
    'Lanzamiento tomado por el puente. Preparando entorno de Fiber.'
  );

  try {
    await fiber.bootstrap();
    const sessionId = await fiber.abrirSesion();
    const slug = slugDesdeTexto(`trabajo-${tomado.trabajo_id.slice(0, 8)}`);
    const proyecto = await fiber.crearProyecto(slug);

    if (manifestPlantilla) {
      try {
        generarManifiestoDesdeArchivo(manifestPlantilla, {
          proyectoId: proyecto.id,
          repoPath: proyecto.repo_root,
          baseCommit: proyecto.head,
          objetivo: tomado.objetivo,
          nombreTrabajo: tomado.trabajo_id,
        });
      } catch {
        // En entornos sin plantilla física se procede con la misión.
      }
    }

    const run = await fiber.iniciarMision(sessionId, proyecto.id, tomado.objetivo);
    await repo.actualizarLanzamiento(tomado.id, { run_id: run.run_id });
    await repo.registrarEvento(
      tomado.trabajo_id,
      'mision_iniciada',
      `Misión iniciada en Fiber (run ${run.run_id}).`
    );

    let ultimoEvento: EventoFiber | null = null;
    try {
      ultimoEvento = await fiber.escucharEventos(run.run_id, async (ev) => {
        if (ev.type === 'phase' || ev.type === 'finished') {
          await repo.registrarEvento(
            tomado.trabajo_id,
            'evento_fiber',
            `Fiber [${ev.phase ?? ev.type}]: ${ev.status ?? ''}`
          );
        }
      });
    } catch {
      // SSE cerrado o concluido
    }

    const evidencia = fiber.leerEvidencia(run.run_id);
    const resultadoGuardar: Record<string, unknown> = {
      ultimo_evento: ultimoEvento ?? null,
      evidencia: evidencia ?? null,
    };

    const esVerificado =
      ultimoEvento?.status === 'VERIFIED' ||
      (evidencia as Record<string, unknown> | null)?.verdict === 'PASS';

    const estadoFinal: 'verificado' | 'fallido' = esVerificado ? 'verificado' : 'fallido';
    const errorFinal = ultimoEvento?.error ?? (!esVerificado ? 'La misión no superó la verificación.' : null);

    await repo.actualizarLanzamiento(tomado.id, {
      estado: estadoFinal,
      resultado: resultadoGuardar,
      error: errorFinal,
    });

    await repo.registrarEvento(
      tomado.trabajo_id,
      estadoFinal === 'verificado' ? 'lanzamiento_verificado' : 'lanzamiento_fallido',
      `Misión de Fiber finalizada con estado ${estadoFinal}.`
    );

    return true;
  } catch (err) {
    const errorMsg = err instanceof Error ? err.message : String(err);
    await repo.actualizarLanzamiento(tomado.id, {
      estado: 'fallido',
      error: errorMsg,
    });
    await repo.registrarEvento(
      tomado.trabajo_id,
      'lanzamiento_fallido',
      `Error en el puente: ${errorMsg}`
    );
    return true;
  }
}

/**
 * Inicia el bucle periódico de sondeo cada intervaloMs (por defecto 5000 ms).
 */
export function iniciarCicloPuente({
  repo,
  fiber,
  intervaloMs = 5000,
  manifestPlantilla,
  alError,
}: {
  repo: IRepositorioPuente;
  fiber: IClienteFiber;
  intervaloMs?: number;
  manifestPlantilla?: string;
  alError?: (err: unknown) => void;
}): { detener: () => void } {
  let ocupado = false;
  const timer = setInterval(async () => {
    if (ocupado) return;
    ocupado = true;
    try {
      await procesarSiguienteLanzamiento({ repo, fiber, manifestPlantilla });
    } catch (err) {
      alError?.(err);
    } finally {
      ocupado = false;
    }
  }, intervaloMs);

  return {
    detener: () => clearInterval(timer),
  };
}
