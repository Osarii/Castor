// Estado real de conexión con Supabase: navigator.onLine + estado del canal Realtime de avisos.

function navegadorOnlineInicial(): boolean {
  if (typeof navigator === 'undefined') return true;
  return navigator.onLine;
}

export const conexion = $state({
  navegadorEnLinea: navegadorOnlineInicial(),
  realtimeConectado: true,
});

let cancelarListeners: (() => void) | null = null;

export function estaEnLinea(): boolean {
  return conexion.navegadorEnLinea && conexion.realtimeConectado;
}

export function reportarEstadoRealtime(conectado: boolean) {
  conexion.realtimeConectado = conectado;
}

export function iniciarMonitorConexion() {
  if (typeof window === 'undefined') return () => {};
  conexion.navegadorEnLinea = navigator.onLine;
  const alOnline = () => {
    conexion.navegadorEnLinea = true;
    conexion.realtimeConectado = true;
  };
  const alOffline = () => {
    conexion.navegadorEnLinea = false;
  };
  window.addEventListener('online', alOnline);
  window.addEventListener('offline', alOffline);

  const limpiar = () => {
    window.removeEventListener('online', alOnline);
    window.removeEventListener('offline', alOffline);
  };
  if (cancelarListeners) cancelarListeners();
  cancelarListeners = limpiar;
  return limpiar;
}

export function detenerMonitorConexion() {
  if (cancelarListeners) {
    cancelarListeners();
    cancelarListeners = null;
  }
}

export async function reintentarConexion(alReintentar?: () => void | Promise<void>) {
  conexion.navegadorEnLinea = navegadorOnlineInicial();
  if (!conexion.navegadorEnLinea) return;
  conexion.realtimeConectado = true;
  if (alReintentar) await alReintentar();
}
