type Almacen = Pick<Storage, 'getItem' | 'setItem'>;

const clave = (app: string) => `quimera:lateral:${app}`;

export function leerPlegada(almacen: Almacen | undefined, app: string) {
  try { return almacen?.getItem(clave(app)) === '1'; }
  catch { return false; }
}

export function guardarPlegada(almacen: Almacen | undefined, app: string, plegada: boolean) {
  try { almacen?.setItem(clave(app), plegada ? '1' : '0'); }
  catch { /* Si el almacenamiento falla, la ventana conserva su estado en memoria. */ }
}

export function atajoLateral(e: Pick<KeyboardEvent, 'code' | 'key' | 'metaKey' | 'shiftKey' | 'altKey' | 'ctrlKey' | 'repeat'>) {
  return (e.code === 'KeyS' || e.key.toLowerCase() === 's') && e.metaKey && e.shiftKey && !e.altKey && !e.ctrlKey && !e.repeat;
}

export function posicionMenuLateral(caja: Pick<DOMRect, 'top' | 'right'>, alto: number, ventana: number) {
  return { x: caja.right, y: Math.max(8, Math.min(caja.top, ventana - alto - 8)) };
}
