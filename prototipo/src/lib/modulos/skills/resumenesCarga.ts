import { esClaveGrupo, type EntradaResumen, type MapaResumenes } from './gruposModelo';

type ModuloResumenes = { default?: Record<string, unknown> } & Record<string, unknown>;

// Carga diferida: Vite genera fragmentos separados que solo se importan al abrir Skills.
const cargadoresResumenes = import.meta.glob<ModuloResumenes>('./resumenes/resumenes*.json');

let cacheResumenes: MapaResumenes | null = null;
let promesaCarga: Promise<MapaResumenes> | null = null;

function incorporarEntradas(destino: MapaResumenes, crudo: unknown) {
  if (!crudo || typeof crudo !== 'object' || Array.isArray(crudo)) return;
  for (const [id, valor] of Object.entries(crudo as Record<string, unknown>)) {
    if (!valor || typeof valor !== 'object' || Array.isArray(valor)) continue;
    const v = valor as Record<string, unknown>;
    if (esClaveGrupo(v.grupo) && typeof v.resumen === 'string' && v.resumen.trim()) {
      destino[id] = { grupo: v.grupo, resumen: v.resumen.trim() } satisfies EntradaResumen;
    }
  }
}

export function resumenesEnMemoria(): MapaResumenes {
  return cacheResumenes ?? {};
}

export async function cargarResumenes(): Promise<MapaResumenes> {
  if (cacheResumenes) return cacheResumenes;
  if (promesaCarga) return promesaCarga;

  promesaCarga = (async () => {
    const entradas = Object.entries(cargadoresResumenes);
    const unico = entradas.find(([ruta]) => ruta.endsWith('/resumenes.json'));
    const seleccion = unico ? [unico] : entradas.sort(([a], [b]) => a.localeCompare(b));
    const mapa: MapaResumenes = {};

    const modulos = await Promise.all(
      seleccion.map(async ([, cargar]) => {
        try {
          return await cargar();
        } catch {
          return null;
        }
      }),
    );

    for (const mod of modulos) {
      if (!mod) continue;
      incorporarEntradas(mapa, mod.default ?? mod);
    }

    cacheResumenes = mapa;
    return mapa;
  })();

  try {
    return await promesaCarga;
  } finally {
    promesaCarga = null;
  }
}
