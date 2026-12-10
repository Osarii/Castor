import type { ObjetivoPersistente } from '$lib/modulos/persistente/contrato';

export interface PasoRecorrido {
  titulo: string;
  explicacion: string;
  ruta: string;
  estado: 'funciono' | 'fallido' | 'no_ejecutado';
  captura: string | null;
  respuesta: string | null;
  error: string | null;
}

export interface CierreProyecto {
  estado: 'pendiente' | 'resumen' | 'espera_cuota' | 'recorrido' | 'terminado' | 'fallido';
  resumen: string | null;
  espera: string | null;
  error: string | null;
  paso: number;
  total: number;
  web: boolean;
  pasos: PasoRecorrido[];
  terminado_en?: string | null;
  humo_superado?: boolean;
}

export function objetivoIntegrado(o: ObjetivoPersistente) {
  return o.estado === 'verificado' && !o.cancelado && o.tareas.length > 0 && o.tareas.every(t =>
    t.estado === 'verificada' && !t.rama_fase && !!t.integrada_en &&
    (t.plan_fase || /^fase-[1-9]\d*$/.test(t.id)));
}

export function ultimoIntegrado<T extends { objetivo: ObjetivoPersistente }>(tareas: readonly T[]): T | undefined {
  return tareas.reduce<T | undefined>((ultimo, tarea) =>
    objetivoIntegrado(tarea.objetivo) && (!ultimo || tarea.objetivo.creado_en > ultimo.objetivo.creado_en)
      ? tarea : ultimo, undefined);
}

export function navegarRecorrido(indice: number, total: number, delta = 0) {
  const actual = Math.min(Math.max(indice + delta, 0), Math.max(total - 1, 0));
  return { actual, anterior: actual > 0, siguiente: actual + 1 < total,
    indicador: total ? `${actual + 1} de ${total}` : '' };
}

export function textoPaso(estado: PasoRecorrido['estado']) {
  return { funciono: 'Funcionó', fallido: 'Fallido', no_ejecutado: 'No ejecutado' }[estado];
}

export function textoCierre(cierre: CierreProyecto | null) {
  switch (cierre?.estado) {
    case 'terminado': return 'Proyecto terminado';
    case 'fallido': return 'El cierre del proyecto falló';
    case 'espera_cuota': return cierre.espera ?? 'Esperando cuota de Claude';
    case 'recorrido': return cierre.total
      ? `${cierre.web ? 'Recorriendo la web' : 'Consultando el proyecto'}: paso ${cierre.paso} de ${cierre.total}`
      : 'Preparando el recorrido…';
    default: return 'Preparando el resumen…';
  }
}

export function seccionesResumen(texto: string) {
  return texto.trim().split(/^## /m).slice(1).flatMap(seccion => {
    const salto = seccion.indexOf('\n');
    return salto === -1 ? [] : [{ titulo: seccion.slice(0, salto), cuerpo: seccion.slice(salto + 1).trim() }];
  });
}

export function rutaNavegable(ruta?: string | null): boolean {
  return typeof ruta === 'string' && ruta.startsWith('/') && !ruta.startsWith('//');
}

export async function abrirEnNavegadorIntegrado(
  id: string,
  proyectoId: string,
  opciones: {
    paso?: number;
    preparar: (id: string, paso?: number) => Promise<string>;
    abrirDiseno: (proyectoId: string, url: string) => void;
    cerrarVisor?: () => void;
  },
): Promise<string> {
  const destino = await opciones.preparar(id, opciones.paso);
  opciones.cerrarVisor?.();
  opciones.abrirDiseno(proyectoId, destino);
  return destino;
}
