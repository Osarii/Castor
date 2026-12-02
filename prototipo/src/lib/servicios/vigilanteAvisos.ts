import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification';
import type { ObjetivoPersistente } from './objetivos';
import { CLAVE_ACTIVOS, CLAVE_FOTO, transicionesAvisos, type AvisoSistema, type FotoAvisos } from './avisosSistema';
import { reiniciarAvisosRemotos, sincronizarAvisosRemotos } from './avisosRemotos';

let foto: FotoAvisos | null | undefined;
let permisoPedido = false;

function mismaFoto(anterior: FotoAvisos | null, siguiente: FotoAvisos): boolean {
  if (!anterior) return false;
  const claves = Object.keys(siguiente);
  return claves.length === Object.keys(anterior).length && claves.every((clave) => anterior[clave] === siguiente[clave]);
}

function leerFoto(): FotoAvisos | null {
  try {
    const guardada: unknown = JSON.parse(localStorage.getItem(CLAVE_FOTO) ?? 'null');
    if (!guardada || typeof guardada !== 'object' || Array.isArray(guardada)) return null;
    return Object.values(guardada).every((v) => typeof v === 'string') ? (guardada as FotoAvisos) : null;
  } catch { return null; }
}

export function avisosActivos(): boolean {
  try { return localStorage.getItem(CLAVE_ACTIVOS) !== 'false'; } catch { return true; }
}

export function fijarAvisosActivos(activos: boolean): void {
  try { localStorage.setItem(CLAVE_ACTIVOS, String(activos)); } catch { /* almacenamiento no disponible */ }
}

/** Pide permiso como mucho una vez por sesión; devuelve si se pueden mostrar avisos. */
export async function permisoAvisos(): Promise<boolean> {
  try {
    if (await isPermissionGranted()) return true;
    if (permisoPedido) return false;
    permisoPedido = true;
    return (await requestPermission()) === 'granted';
  } catch { return false; }
}

export async function enviarAvisosSistema(avisos: AvisoSistema[]): Promise<void> {
  if (!(await permisoAvisos())) return;
  try { for (const aviso of avisos) sendNotification({ title: aviso.titulo, body: aviso.cuerpo }); }
  catch { /* un aviso perdido no debe afectar a la app */ }
}

/** Recibe cada listado correcto de objetivos. La foto se guarda antes de avisar para no repetir tras recargar. */
export function procesarAvisos(objetivos: ObjetivoPersistente[], entregar = enviarAvisosSistema): void {
  if (foto === undefined) foto = leerFoto();
  const resultado = transicionesAvisos(foto, objetivos);
  const cambio = !mismaFoto(foto, resultado.foto);
  foto = resultado.foto;
  if (cambio) {
    try { localStorage.setItem(CLAVE_FOTO, JSON.stringify(foto)); } catch { /* se mantiene en memoria */ }
  }
  void sincronizarAvisosRemotos(objetivos).catch(() => { /* sin sesión o red, los avisos locales siguen funcionando */ });
  if (avisosActivos() && resultado.avisos.length) void entregar(resultado.avisos);
}

/** Olvida la foto en memoria, como al recargar la ventana (para pruebas). */
export function reiniciarAvisos(): void {
  foto = undefined;
  permisoPedido = false;
  reiniciarAvisosRemotos();
}
