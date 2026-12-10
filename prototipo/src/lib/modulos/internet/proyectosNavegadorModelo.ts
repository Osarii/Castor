export function direccionLocal(direccion?: string | null) {
  if (!direccion) return undefined;
  try {
    const url = new URL(direccion);
    if (['http:', 'https:'].includes(url.protocol) && ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname)
      && !url.username && !url.password) return url.href;
  } catch { /* Una captura puede tener una dirección que ya no se puede abrir. */ }
}

export function estadoServidor({ proceso, responde, estuvoActivo, esperando }: {
  proceso?: boolean; responde?: boolean; estuvoActivo: boolean; esperando: boolean;
}) {
  if (responde) return 'activo';
  if (proceso && esperando && !estuvoActivo) return 'levantando';
  if (proceso && responde === undefined && !estuvoActivo) return 'proceso';
  if (proceso || estuvoActivo || responde === false) return 'caido';
  return 'sin-dato';
}

export const textoServidor = {
  activo: 'Servidor activo', levantando: 'Levantando servidor…', proceso: 'Proceso iniciado · sin dirección comprobada',
  caido: 'Servidor sin respuesta', 'sin-dato': 'Sin servidor local detectado',
} as const;

export function capturaMasReciente<T extends { original: { screenshot?: string | null } }>(capturas: readonly T[]) {
  // Diseño devuelve las capturas más recientes primero.
  return capturas.find(captura => captura.original.screenshot);
}
