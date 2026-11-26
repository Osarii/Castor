import { isTauri } from '@tauri-apps/api/core';
import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification';
import type { AvisoDb } from '../datos/tipos';

export type PermisoAlertas = 'concedido' | 'denegado' | 'sin_pedir' | 'no_soportado';
const CLAVE_PERMISO = 'castor.movil.alertas.permiso';
const vistos = new Map<string, Set<string>>();
const enviando = new Set<string>();

export async function estadoPermisoAlertas(): Promise<PermisoAlertas> {
  if (!isTauri()) return 'no_soportado';
  try {
    if (await isPermissionGranted()) return 'concedido';
    return localStorage.getItem(CLAVE_PERMISO) === 'denegado' ? 'denegado' : 'sin_pedir';
  } catch {
    return 'no_soportado';
  }
}

export async function pedirPermisoAlertas(): Promise<boolean> {
  if (!isTauri()) return false;
  try {
    if (await isPermissionGranted()) return true;
    const concedido = (await requestPermission()) === 'granted';
    localStorage.setItem(CLAVE_PERMISO, concedido ? 'concedido' : 'denegado');
    return concedido;
  } catch {
    return false;
  }
}

function vistosDe(usuarioId: string): Set<string> {
  let lista = vistos.get(usuarioId);
  if (!lista) {
    try {
      const guardados: unknown = JSON.parse(localStorage.getItem(`castor.movil.alertas.vistos.${usuarioId}`) ?? '[]');
      lista = new Set(Array.isArray(guardados) ? guardados.filter((id): id is string => typeof id === 'string') : []);
    } catch {
      lista = new Set();
    }
    vistos.set(usuarioId, lista);
  }
  return lista;
}

/** También se usa al reconectar: el identificador persistido evita avisar dos veces. */
export async function notificarAvisosNuevos(
  usuarioId: string,
  avisos: AvisoDb[],
  entregar = async (aviso: AvisoDb) => {
    if (await estadoPermisoAlertas() !== 'concedido') return false;
    await sendNotification({ title: aviso.titulo, body: aviso.detalle });
    return true;
  }
): Promise<void> {
  const vistosUsuario = vistosDe(usuarioId);
  for (const aviso of avisos) {
    const clave = `${usuarioId}:${aviso.id}`;
    if (aviso.destinatario_id !== usuarioId || aviso.resuelto || vistosUsuario.has(aviso.id) || enviando.has(clave)) continue;
    enviando.add(clave);
    try {
      if (await entregar(aviso)) {
        vistosUsuario.add(aviso.id);
        try { localStorage.setItem(`castor.movil.alertas.vistos.${usuarioId}`, JSON.stringify([...vistosUsuario])); }
        catch { /* se conserva en memoria durante esta sesión */ }
      }
    } catch { /* un fallo del sistema no interrumpe Realtime */ }
    finally { enviando.delete(clave); }
  }
}
