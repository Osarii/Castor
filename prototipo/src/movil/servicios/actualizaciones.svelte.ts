import { getVersion } from '@tauri-apps/api/app';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { verificarFirmaActualizacion } from './firmaActualizacion';

import { compararVersiones, validarManifiesto, type Manifiesto } from './actualizacionesModelo';
export { compararVersiones, validarManifiesto } from './actualizacionesModelo';

export const actualizacion = $state<{ instalada: string; disponible: Manifiesto | null }>({ instalada: '', disponible: null });
const BASE = import.meta.env.VITE_SUPABASE_URL?.replace(/\/$/, '');
let ultimaConsulta = 0;
let descartada = '';

export async function consultarActualizacion() {
  if (!isTauri() || !/Android/i.test(navigator.userAgent) || !BASE?.startsWith('https://')
    || !import.meta.env.VITE_ACTUALIZACIONES_CLAVE_PUBLICA || Date.now() - ultimaConsulta < 15 * 60_000) return;
  ultimaConsulta = Date.now();
  try {
    actualizacion.instalada ||= await getVersion();
    const respuesta = await fetch(`${BASE}/storage/v1/object/public/actualizaciones/movil.json`, {
      cache: 'no-store', signal: AbortSignal.timeout(8000)
    });
    if (!respuesta.ok) return;
    const manifiesto = validarManifiesto(await respuesta.json());
    actualizacion.disponible = manifiesto
      && await verificarFirmaActualizacion(manifiesto, import.meta.env.VITE_ACTUALIZACIONES_CLAVE_PUBLICA)
      && manifiesto.version !== descartada
      && compararVersiones(manifiesto.version, actualizacion.instalada) > 0 ? manifiesto : null;
  } catch { /* Sin conexión o manifiesto inválido: no interrumpir la app. */ }
}

export function descartarActualizacion() {
  descartada = actualizacion.disponible?.version ?? '';
  actualizacion.disponible = null;
}

export async function abrirActualizacion() {
  const manifiesto = actualizacion.disponible;
  if (!BASE?.startsWith('https://') || !manifiesto
    || !await verificarFirmaActualizacion(manifiesto, import.meta.env.VITE_ACTUALIZACIONES_CLAVE_PUBLICA ?? '')) return false;
  try {
    // shortcut: el navegador descarga el APK sin cotejar el digest; verificar bytes al implementar instalación nativa.
    await invoke('plugin:opener|open_url', {
      url: `${BASE}/storage/v1/object/public/actualizaciones/${manifiesto.archivo}`
    });
    return true;
  } catch { return false; }
}
