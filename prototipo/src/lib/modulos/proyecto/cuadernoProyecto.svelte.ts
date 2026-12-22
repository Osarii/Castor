import { onMount } from 'svelte';
import { claveTableroProyecto, leerPreferenciasTablero, resolverPropuesta, type PropuestaTablero, type TarjetaManual, type VistaTareas } from './tarjetasManualesModelo';

type Nota = { id: string; texto: string };
type Paso = { id: string; texto: string; hecho: boolean };

/** Notas, pendientes y tarjetas de un proyecto. Comparten una sola clave guardada en este equipo. */
export function usarCuaderno(proyecto: string) {
  const clave = claveTableroProyecto(proyecto);
  let notas = $state<Nota[]>([]), pasos = $state<Paso[]>([]);
  let kanban: unknown = [];
  let preferencias = $state(leerPreferenciasTablero({}));
  let error = $state(false);
  let espera: ReturnType<typeof setTimeout> | undefined;

  try {
    const datos = JSON.parse(localStorage.getItem(clave) ?? '{}');
    notas = datos.notas ?? [];
    pasos = datos.pasos ?? [];
    kanban = datos.kanban ?? [];
    preferencias = leerPreferenciasTablero(datos);
  } catch { /* Sin datos guardados: notas vacías. */ }
  onMount(() => guardarSiPendiente);
  function guardar() {
    clearTimeout(espera);
    espera = undefined;
    try {
      localStorage.setItem(clave, JSON.stringify({
        notas: $state.snapshot(notas), pasos: $state.snapshot(pasos), kanban, ...$state.snapshot(preferencias),
      }));
      error = false;
    } catch { error = true; }
  }
  function guardarSiPendiente() { if (espera !== undefined) guardar(); }

  return {
    get nota() { return notas[0]?.texto ?? ''; },
    get pasos() { return pasos; },
    get preferencias() { return preferencias; },
    get error() { return error; },
    guardar, guardarSiPendiente,
    escribir(texto: string) {
      notas = notas.length ? [{ ...notas[0], texto }, ...notas.slice(1)] : [{ id: crypto.randomUUID(), texto }];
      clearTimeout(espera);
      espera = setTimeout(guardar, 300);
    },
    agregar(texto: string) {
      if (!texto.trim()) return;
      pasos = [...pasos, { id: crypto.randomUUID(), texto: texto.trim(), hecho: false }];
      guardar();
    },
    quitar(id: string) { pasos = pasos.filter(p => p.id !== id); guardar(); },
    cambiarVista(vista: VistaTareas) { preferencias.vistaTablero = vista; guardar(); },
    guardarManuales(tarjetas: TarjetaManual[]) { preferencias.manuales = tarjetas; guardar(); },
    resolver(propuesta: PropuestaTablero, aceptar: boolean) {
      preferencias = resolverPropuesta(preferencias, propuesta, aceptar ? crypto.randomUUID() : undefined);
      guardar();
    },
  };
}
