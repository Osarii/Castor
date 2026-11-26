import { getVersion } from '@tauri-apps/api/app';
import { invoke, isTauri } from '@tauri-apps/api/core';

type Manifiesto = { version: string; archivo: string; notas: string };
export const actualizacion = $state<{ instalada: string; disponible: Manifiesto | null }>({ instalada: '', disponible: null });

const VERSION = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*))*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/;
const BASE = import.meta.env.VITE_SUPABASE_URL?.replace(/\/$/, '');
let ultimaConsulta = 0;
let descartada = '';

export function compararVersiones(a: string, b: string): number {
  if (!VERSION.test(a) || !VERSION.test(b)) throw new Error('Versión inválida');
  const [, mayorA, menorA, parcheA, previoA] = VERSION.exec(a)!;
  const [, mayorB, menorB, parcheB, previoB] = VERSION.exec(b)!;
  const partesA = [mayorA, menorA, parcheA], partesB = [mayorB, menorB, parcheB];
  for (let i = 0; i < 3; i++) {
    const diferencia = BigInt(partesA[i]) - BigInt(partesB[i]);
    if (diferencia) return diferencia > 0n ? 1 : -1;
  }
  if (!previoA || !previoB) return previoA ? -1 : previoB ? 1 : 0;
  const previosA = previoA.split('.'), previosB = previoB.split('.');
  for (let i = 0; i < Math.max(previosA.length, previosB.length); i++) {
    if (previosA[i] === undefined || previosB[i] === undefined) return previosA[i] === undefined ? -1 : 1;
    if (previosA[i] === previosB[i]) continue;
    const numericoA = /^\d+$/.test(previosA[i]), numericoB = /^\d+$/.test(previosB[i]);
    if (numericoA && numericoB) return BigInt(previosA[i]) > BigInt(previosB[i]) ? 1 : -1;
    if (numericoA !== numericoB) return numericoA ? -1 : 1;
    return previosA[i] > previosB[i] ? 1 : -1;
  }
  return 0;
}

export function validarManifiesto(valor: unknown): Manifiesto | null {
  if (!valor || typeof valor !== 'object') return null;
  const { version, archivo, notas } = valor as Record<string, unknown>;
  if (typeof version !== 'string' || !VERSION.test(version)
    || typeof archivo !== 'string' || !/^[A-Za-z0-9_-][A-Za-z0-9._-]*\.apk$/.test(archivo)
    || typeof notas !== 'string') return null;
  return { version, archivo, notas };
}

export async function consultarActualizacion() {
  if (!isTauri() || !/Android/i.test(navigator.userAgent) || !BASE || Date.now() - ultimaConsulta < 15 * 60_000) return;
  ultimaConsulta = Date.now();
  try {
    actualizacion.instalada ||= await getVersion();
    const respuesta = await fetch(`${BASE}/storage/v1/object/public/actualizaciones/movil.json`, {
      cache: 'no-store', signal: AbortSignal.timeout(8000)
    });
    if (!respuesta.ok) return;
    const manifiesto = validarManifiesto(await respuesta.json());
    actualizacion.disponible = manifiesto && manifiesto.version !== descartada
      && compararVersiones(manifiesto.version, actualizacion.instalada) > 0 ? manifiesto : null;
  } catch { /* Sin conexión o manifiesto inválido: no interrumpir la app. */ }
}

export function descartarActualizacion() {
  descartada = actualizacion.disponible?.version ?? '';
  actualizacion.disponible = null;
}

export async function abrirActualizacion() {
  if (!BASE || !actualizacion.disponible) return;
  try {
    await invoke('plugin:opener|open_url', {
      url: `${BASE}/storage/v1/object/public/actualizaciones/${actualizacion.disponible.archivo}`
    });
  } catch { /* El navegador externo puede no estar disponible. */ }
}
