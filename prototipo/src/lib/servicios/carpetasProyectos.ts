import { enTauri } from '$lib/util/tauri';
import { apps } from './apps';

export interface CarpetaProyecto {
  ruta: string;
  canonica: string | null;
  esApp: boolean;
}

export async function consultarCarpetasProyectos(rutas: string[]): Promise<CarpetaProyecto[]> {
  if (enTauri()) return apps('carpetas', { rutas });
  return rutas.map(ruta => ({ ruta, canonica: ruta.replace(/\/+$/, '') || (ruta.startsWith('/') ? '/' : null), esApp: false }));
}
