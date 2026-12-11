import type { PasoActividadRust } from '$lib/servicios/vistaFases';
import { HechosActividad } from './hechosActividadModelo';
import type { HitoTraza } from './trazaHumanaModelo';

export const LIMITE_HITOS = 60;
export const LIMITE_MARCAS = 24;
export const LIMITE_REGISTROS = 60;

/** Conserva los padres de las filas recientes; el historial completo vive en el registro. */
export function limitarHitos(hitos: readonly HitoTraza[]) {
  const recientes = hitos.slice(-LIMITE_HITOS);
  const ids = new Set(recientes.flatMap(hito => [hito.id, hito.parentId]));
  return hitos.filter(hito => ids.has(hito.id));
}

export function marcasVisibles(hito: HitoTraza) {
  return hito.marcas.length ? hito.marcas.slice(-LIMITE_MARCAS) : [hito];
}

function iguales(a: unknown, b: unknown): boolean {
  return a === b || Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((valor, i) => valor === b[i]);
}

/** Svelte conserva las filas que no cambiaron aunque llegue otro evento. */
export function estabilizarHitos(anteriores: readonly HitoTraza[], nuevos: readonly HitoTraza[]) {
  const porId = new Map(anteriores.map(hito => [hito.id, hito]));
  return nuevos.map(hito => {
    const previo = porId.get(hito.id);
    return previo && (Object.keys(hito) as (keyof HitoTraza)[]).every(clave => iguales(previo[clave], hito[clave])) ? previo : hito;
  });
}

export interface GrupoActividad {
  id: string;
  eventos: readonly PasoActividadRust[];
}

/** Agrupa solo parches idénticos de la misma ruta, conservando cada ocurrencia completa. */
export class RegistroActividad {
  private grupos: GrupoActividad[] = [];
  private hechos = new HechosActividad();
  resumen() { return this.hechos.resumen(); }
  private archivos = new Map<string, number>();

  agregar(pasos: readonly PasoActividadRust[]) {
    this.hechos.agregar(pasos);
    for (const paso of pasos) {
      const clave = paso.tipo === 'archivo' && paso.ruta
        ? JSON.stringify([paso.ruta, paso.cuerpo_tipo, paso.cuerpo, paso.fallo]) : undefined;
      const indice = clave === undefined ? undefined : this.archivos.get(clave);
      if (indice !== undefined) {
        const grupo = this.grupos[indice];
        this.grupos[indice] = { ...grupo, eventos: [...grupo.eventos, paso] };
      } else {
        if (clave !== undefined) this.archivos.set(clave, this.grupos.length);
        this.grupos.push({ id: String(this.grupos.length), eventos: [paso] });
      }
    }
  }

  pagina(fin = this.grupos.length) {
    const hasta = Math.min(this.grupos.length, Math.max(0, fin));
    return { grupos: this.grupos.slice(Math.max(0, hasta - LIMITE_REGISTROS), hasta),
      desde: Math.max(0, hasta - LIMITE_REGISTROS), hasta, total: this.grupos.length };
  }
}
