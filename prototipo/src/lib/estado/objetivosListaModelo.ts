import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import type { ConversacionProyecto } from './chats.svelte';
import type { ImportacionProyecto } from '$lib/modulos/importacion/importacionModelo';
import { porCuadro } from '$lib/ui/movimiento/cuadro';

export function idsObjetivosVinculados(conversacion?: ConversacionProyecto, importacion?: ImportacionProyecto): string[] {
  return [...new Set([
    importacion?.estado === 'aceptado' ? importacion.id : undefined,
    conversacion?.objetivoActivoId,
    ...(conversacion?.mensajes ?? []).flatMap(mensaje => [mensaje.planObjetivoCreadoId, mensaje.objetivoId]),
  ].filter((id): id is string => !!id))];
}

type ProyectoConCarpeta = { id: string; repo?: string };
const carpeta = (ruta?: string) => ruta?.trim().replace(/[\\/]+$/, '') || undefined;

/** Carpeta de trabajo del objetivo; nada si sus fases no coinciden en una sola. */
function carpetaObjetivo(objetivo: ObjetivoPersistente) {
  const rutas = new Set(objetivo.tareas.flatMap(t => t.variantes ?? [])
    .map(v => carpeta((v.manifiesto as { project?: { repo?: string } } | null)?.project?.repo)));
  return rutas.size === 1 ? [...rutas][0] : undefined;
}

/**
 * El enlace entre proyecto y objetivo vive en el chat, que es local de cada instalación. Los objetivos que
 * ningún chat conoce se reconocen por su carpeta, solo si pertenece a un único proyecto.
 */
export function objetivosPorCarpeta(proyectos: readonly ProyectoConCarpeta[], objetivos: readonly ObjetivoPersistente[],
  conocidos: ReadonlySet<string>): Map<string, string[]> {
  const duenos = new Map<string, string | null>();
  for (const { id, repo } of proyectos) {
    const ruta = carpeta(repo);
    if (ruta) duenos.set(ruta, duenos.has(ruta) ? null : id);
  }
  const enlaces = new Map<string, string[]>();
  for (const objetivo of objetivos) {
    if (conocidos.has(objetivo.id)) continue;
    const dueno = duenos.get(carpetaObjetivo(objetivo) ?? '');
    if (dueno) enlaces.set(dueno, [...enlaces.get(dueno) ?? [], objetivo.id]);
  }
  return enlaces;
}

export function conciliarObjetivos(actuales: ObjetivoPersistente[], nuevos: ObjetivoPersistente[]) {
  return conciliarFilas(actuales, nuevos, (previo, nuevo) => {
    if (previo === nuevo || iguales(previo, nuevo)) return previo;
    return {
      ...nuevo,
      avisos: iguales(previo.avisos, nuevo.avisos) ? previo.avisos : nuevo.avisos,
      politica: iguales(previo.politica, nuevo.politica) ? previo.politica : nuevo.politica,
      tareas: previo.tareas === nuevo.tareas ? previo.tareas : conciliarFilas(previo.tareas, nuevo.tareas),
    };
  });
}

function iguales(a: unknown, b: unknown) {
  return a === b || JSON.stringify(a) === JSON.stringify(b);
}

function conciliarFilas<T extends { id: string }>(actuales: T[], nuevos: T[],
  conciliar: (previo: T, nuevo: T) => T = (previo, nuevo) => iguales(previo, nuevo) ? previo : nuevo) {
  const porId = new Map(actuales.map(fila => [fila.id, fila]));
  const filas = nuevos.map(nueva => {
    const previa = porId.get(nueva.id);
    return previa ? conciliar(previa, nueva) : nueva;
  });
  return filas.length === actuales.length && filas.every((fila, i) => fila === actuales[i]) ? actuales : filas;
}

export function agruparLecturasObjetivos(publicar: (lectura: ObjetivoPersistente[]) => void) {
  let ultima: ObjetivoPersistente[];
  const cuadro = porCuadro(() => publicar(ultima));
  return {
    recibir(lectura: ObjetivoPersistente[], inmediato = false) {
      ultima = lectura;
      if (inmediato) cuadro.aplicar();
      else cuadro.pedir();
    },
    cancelar: cuadro.cancelar,
  };
}
