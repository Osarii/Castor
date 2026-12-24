import { enTauri } from '$lib/util/tauri';

export const esMac = typeof navigator !== 'undefined' && /Mac/.test(navigator.platform);
export const enEscritorio = enTauri();
export const interfaz = $state({
  error: '',
  fuentes: true,
  inspector: false,
  /** Pantalla abierta dentro de Ajustes. */
  pantallaAjustes: '',
  agente: '',
  accionAgentes: '',
  informeImportacion: undefined as { id: string; visible: boolean } | undefined,
  fase: '',
  evidencia: undefined as import('$lib/servicios/objetivos').EvidenciaFase | undefined,
  conversacion: null as string | null,
  ajuste: undefined as { tarea: string; fase: number } | undefined,
  skill: undefined as { id: string; nombre: string } | undefined,
});

export function informar(error: unknown) {
  interfaz.error = error instanceof Error ? error.message : String(error);
}

export type DestinoPrincipal =
  | { seccion: string }
  | { proyecto: string; tarea?: string; pestana: string };

export function leerLocal(clave: string) {
  try { return localStorage.getItem(clave); } catch { return null; }
}

export function guardarLocal(clave: string, valor: string) {
  try { localStorage.setItem(clave, valor); } catch { /* Preferencia de esta sesión. */ }
}

export const CLAVE_TRANSLUCIDEZ = 'quimera:translucidez';
export const CLAVE_ATAJO = 'quimera:atajo-global';
export const CLAVE_ERROR_ATAJO = 'quimera:atajo-global-error';

let registrado = '';
let colaAtajo = Promise.resolve();
export function registrarAtajo(valor: string) {
  const resultado = colaAtajo.then(async () => {
    try {
      const { register, unregister } = await import('@tauri-apps/plugin-global-shortcut');
      if (valor !== registrado) {
        if (valor) await register(valor, () => {});
        try { if (registrado) await unregister(registrado); }
        catch (error) { if (valor) await unregister(valor); throw error; }
        registrado = valor;
      }
      return '';
    } catch (error) {
      return `No se pudo registrar el atajo. ${String(error)}`;
    }
  });
  colaAtajo = resultado.then(() => {});
  return resultado.then(mensaje => { guardarLocal(CLAVE_ERROR_ATAJO, mensaje); return mensaje; });
}

export function iniciarAtajo() {
  const aplicar = () => void registrarAtajo(leerLocal(CLAVE_ATAJO) ?? 'Ctrl+Alt+Space');
  const alCambiar = (evento: StorageEvent) => { if (evento.key === CLAVE_ATAJO || evento.key === CLAVE_ATAJO + ':reintento') aplicar(); };
  aplicar();
  window.addEventListener('storage', alCambiar);
  return () => window.removeEventListener('storage', alCambiar);
}

export function buscarEnVista() {
  const buscar = [...document.querySelectorAll<HTMLElement>(':is(#seccion-activa,.controles-vista) :is(input[type="search"],button[data-buscar-vista])')]
    .find(campo => campo.getClientRects().length && !campo.closest('details:not([open])'));
  if (buscar) {
    if (buscar instanceof HTMLButtonElement) buscar.click();
    else buscar.focus();
    return true;
  }
  return false;
}
