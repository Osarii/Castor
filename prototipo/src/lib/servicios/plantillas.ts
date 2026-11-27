// Plantillas de Fiber: qué huecos tiene cada una y con qué dato del proyecto se rellena cada hueco.
// El motor (fiber-rs) es quien rellena y valida; aquí solo se muestra y se reúnen los datos. Nada se inventa:
// un hueco directo sin dato queda «falta» hasta que el FDE lo escribe.
import { invoke } from '@tauri-apps/api/core';
import type { Trabajo } from '$lib/tipos';

export type Hueco = {
  nombre: string;
  descripcion: string;
  /** `proyecto`: se rellena directo con un dato del proyecto; `redactar`: lo escribe el agente. */
  origen: 'proyecto' | 'redactar';
  /** Ruta del dato (p. ej. `empresa.nombre`) cuando el origen es `proyecto`. */
  dato: string | null;
  opcional: boolean;
};

export type Plantilla = {
  nombre: string;
  descripcion: string;
  huecos: Hueco[];
  archivos: string[];
  licencia: boolean;
};

export type ListaPlantillas = {
  plantillas: Plantilla[];
  errores: { nombre: string; error: string }[];
  configurada: boolean;
};

/** Datos planos por ruta con puntos (`contacto.correo`); `datosAObjeto` los anida para el manifiesto. */
export type DatosPlanos = Record<string, string>;

export type EstadoHueco = {
  hueco: Hueco;
  /** listo: hay dato · falta: obligatorio sin dato · opcional: sin dato, no bloquea · redactar: lo escribe el agente. */
  estado: 'listo' | 'falta' | 'opcional' | 'redactar';
  valor: string;
  /** De dónde viene el valor: el trabajo (entrevista) o lo que completó el FDE. */
  fuente: 'trabajo' | 'fde' | null;
};

export async function listarPlantillas(): Promise<ListaPlantillas> {
  return invoke<ListaPlantillas>('listar_plantillas_fiber');
}

const limpio = (v: string | undefined | null) => (v ?? '').trim();

/** Datos del proyecto que Quimera ya tiene en el trabajo (empresario y sector). No se rellena nada que no exista. */
export function datosDeTrabajo(t: Pick<Trabajo, 'sector' | 'empresario'>): DatosPlanos {
  const planos: DatosPlanos = {
    'empresa.nombre': limpio(t.empresario.negocio),
    'empresa.rubro': limpio(t.sector),
    'contacto.nombre': limpio(t.empresario.nombre),
  };
  return Object.fromEntries(Object.entries(planos).filter(([, v]) => v));
}

export function estadoDeHuecos(p: Plantilla, base: DatosPlanos, extras: DatosPlanos): EstadoHueco[] {
  return p.huecos.map((hueco) => {
    if (hueco.origen === 'redactar' || !hueco.dato) {
      return { hueco, estado: 'redactar', valor: '', fuente: null };
    }
    const delTrabajo = limpio(base[hueco.dato]);
    const delFde = limpio(extras[hueco.dato]);
    const valor = delTrabajo || delFde;
    const fuente = delTrabajo ? 'trabajo' : delFde ? 'fde' : null;
    return { hueco, estado: valor ? 'listo' : hueco.opcional ? 'opcional' : 'falta', valor, fuente };
  });
}

export function faltantes(estados: EstadoHueco[]): EstadoHueco[] {
  return estados.filter((e) => e.estado === 'falta');
}

/** Los huecos que escribe el agente (si no hay ninguno, Fiber no invoca al redactor). */
export function creativos(estados: EstadoHueco[]): EstadoHueco[] {
  return estados.filter((e) => e.estado === 'redactar');
}

/** Anida `{'contacto.correo': 'a'}` como `{contacto: {correo: 'a'}}`, que es la forma que lee el motor. */
export function datosAObjeto(planos: DatosPlanos): Record<string, unknown> {
  const raiz: Record<string, unknown> = {};
  for (const [ruta, valor] of Object.entries(planos)) {
    const v = limpio(valor);
    if (!v) continue;
    const partes = ruta.split('.');
    let nodo = raiz;
    for (const parte of partes.slice(0, -1)) {
      const sig = nodo[parte];
      nodo = typeof sig === 'object' && sig !== null ? (sig as Record<string, unknown>) : (nodo[parte] = {});
    }
    nodo[partes[partes.length - 1]] = v;
  }
  return raiz;
}

/** Datos finales del proyecto para el manifiesto: los del trabajo mandan; el FDE completa lo que falta. */
export function datosParaManifiesto(base: DatosPlanos, extras: DatosPlanos): Record<string, unknown> {
  const todos: DatosPlanos = { ...extras };
  for (const [k, v] of Object.entries(base)) if (limpio(v)) todos[k] = v;
  return datosAObjeto(todos);
}

const clave = (trabajoId: string) => `castor:plantilla-datos:${trabajoId}`;

/** Lo que el FDE completó para un trabajo (solo en este equipo; no se sube a ningún servidor). */
export function cargarExtras(trabajoId: string): DatosPlanos {
  try {
    const crudo = JSON.parse(localStorage.getItem(clave(trabajoId)) ?? '{}');
    return Object.fromEntries(Object.entries(crudo).filter(([, v]) => typeof v === 'string')) as DatosPlanos;
  } catch {
    return {};
  }
}

export function guardarExtras(trabajoId: string, extras: DatosPlanos) {
  try {
    localStorage.setItem(clave(trabajoId), JSON.stringify(extras));
  } catch {
    /* sin almacenamiento: el dato vale solo para este lanzamiento */
  }
}
