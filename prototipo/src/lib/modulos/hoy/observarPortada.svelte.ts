import { untrack } from 'svelte';
import { portadaHoy, type CandidatoHoy, type PortadaHoy } from '$lib/servicios/planVivo';
import { sondear } from '$lib/util/sondeo';
import { memoriaHoy } from './memoriaHoy';

const memoriaPortada = memoriaHoy<PortadaHoy>();

/** Observa en solo lectura qué proyecto protagoniza Hoy. `firma` reúne los candidatos y los cambios de estado.
 * La primera lectura espera a `listo`: sin las fechas, la portada elegiría un proyecto y cambiaría enseguida a otro. */
export function observarPortadaHoy(candidatos: () => CandidatoHoy[], firma: () => string, listo: () => boolean, memoria = memoriaPortada) {
  let datos = $state.raw(memoria.leer());
  let error = $state(false);
  let anterior = '';
  const clave = $derived(JSON.stringify(candidatos()));

  $effect(() => {
    void firma();
    if (!listo() && !untrack(() => datos)) return;
    const pedidos: CandidatoHoy[] = JSON.parse(clave);
    let vigente = true;
    const detener = sondear(async () => {
      try {
        const lectura = await portadaHoy(pedidos);
        if (!vigente) return;
        const actual = JSON.stringify(lectura);
        if (actual !== anterior) { anterior = actual; datos = lectura; memoria.guardar(lectura); }
        error = false;
      } catch { if (vigente) error = true; }
    }, 2000, true, true);
    return () => { vigente = false; detener(); };
  });

  return { get datos() { return datos; }, get error() { return error; } };
}
